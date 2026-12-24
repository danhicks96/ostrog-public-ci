//! The social weave (#295): gossip, favours owed and repaid, and making it up.
//!
//! Talking, people pass on what they think of someone else, and the listener leans a little
//! toward it: a name travels, and a reputation is what most of the valley has come to think. A
//! good turn (tending, teaching) is owed; when the one owed goes hungry and the one who owes
//! has eaten, it is repaid with food. Two who think ill of each other, talking in good spirits,
//! now and then make it up.

use crate::events::{EventKind, Severity};
use crate::ids::AgentId;
use crate::mind::memory::TieKind;
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::World;
use rand::Rng;

fn idx(w: &World, id: AgentId) -> Option<usize> {
    w.agents.iter().position(|a| a.id == id && a.alive)
}

/// What a community thinks of `of`: the mean opinion of those who know them. Read by the
/// census only (`reputation_quartiles`) until OST-109 lets it steer anything.
pub fn reputation(w: &World, of: AgentId) -> f32 {
    let (mut sum, mut n) = (0.0, 0.0);
    for a in w.agents.iter().filter(|a| a.alive && a.id != of) {
        if let Some(r) = a.relationships.get(&of) {
            sum += r.opinion;
            n += 1.0;
        }
    }
    if n > 0.0 {
        sum / n
    } else {
        0.0
    }
}

/// How one pairing came about (OST-420): the days from the pair's first talk to the pairing,
/// and the talks between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Courtship {
    pub days: u64,
    pub talks: u32,
}

/// Read the courtships out of an event log (in tick order): for each `Paired`, the first
/// `Talked` of that pair (either order) before it and the talks since. A pairing whose pair
/// never talked on record is left out. Read-only; the census prints the median and quartiles.
pub fn courtship_stats(log: &[crate::events::Event]) -> Vec<Courtship> {
    use std::collections::BTreeMap;
    let key = |a: AgentId, b: AgentId| if a < b { (a, b) } else { (b, a) };
    let mut talks: BTreeMap<(AgentId, AgentId), (u64, u32)> = BTreeMap::new();
    let mut out = Vec::new();
    for e in log {
        match &e.kind {
            EventKind::Talked { a, b, .. } => {
                let t = talks.entry(key(*a, *b)).or_insert((e.tick, 0));
                t.1 += 1;
            }
            EventKind::Paired { a, b } => {
                if let Some((first, n)) = talks.get(&key(*a, *b)) {
                    out.push(Courtship {
                        days: e.tick.saturating_sub(*first) / TICKS_PER_DAY,
                        talks: *n,
                    });
                }
            }
            _ => {}
        }
    }
    out
}

/// The nearest-rank quartiles (first, median, third) of `values`, or `None` when empty.
pub fn quartiles(mut values: Vec<f64>) -> Option<(f64, f64, f64)> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let at = |q: f64| values[((values.len() - 1) as f64 * q) as usize];
    Some((at(0.25), at(0.5), at(0.75)))
}

/// OST-439: what the valley thinks of each living adult, by quartile (read by the census only
/// until reputation steers anything).
pub fn reputation_quartiles(w: &World) -> Option<(f64, f64, f64)> {
    let tick = w.meta.tick;
    quartiles(
        w.agents
            .iter()
            .filter(|a| a.alive && a.stage(tick) == crate::agents::LifeStage::Adult)
            .map(|a| f64::from(reputation(w, a.id)))
            .collect(),
    )
}

pub fn observe(w: &mut World) {
    let tick = w.meta.tick;
    let evs: Vec<EventKind> = w.last_events.iter().map(|e| e.kind.clone()).collect();
    for k in evs {
        match k {
            EventKind::Talked { a, b, warmth } => {
                gossip(w, a, b);
                gossip(w, b, a);
                tell_suspicion(w, a, b);
                tell_suspicion(w, b, a);
                tell_look_alike(w, a, b);
                tell_look_alike(w, b, a);
                tell_how(w, a, b);
                tell_how(w, b, a);
                make_up(w, a, b, warmth);
                crate::fears::told(w, a, b); // a fear told to the trusted (OST-352)
                crate::fears::told(w, b, a);
            }
            EventKind::Tended { healer, patient } => owe(w, patient, healer, tick),
            EventKind::Taught { teacher, pupil, .. } => owe(w, pupil, teacher, tick),
            // OST-379: food brought unasked is a good turn: the one fed thinks better of the
            // giver, and owes them.
            EventKind::GaveFood { by, to } => {
                if let Some(j) = idx(w, to) {
                    w.agents[j].relate(by, GIFT_WARMTH, 0.05, tick);
                }
                owe(w, to, by, tick);
            }
            EventKind::Quarrelled { a, b } | EventKind::Fought { a, b } => {
                kin_take_sides(w, a, b, tick)
            }
            _ => {}
        }
    }
}

/// #1806: a brother who watches his sister quarrel thinks no worse of her. When `a` and `b`
/// quarrel or fight and are not already each other's kin (feuds.rs `kin`: a family's own
/// quarrel takes no side), each living kin of either one, other than the two themselves, who
/// is awake within ten tiles on the same level (the same reach as justice.rs's `witnessed`)
/// takes a little against the other side: this shows before the feud machinery does
/// (feuds.rs, justice.rs `grievance`). At most once per (kin, other side) per day, as
/// `tell`'s cooldown above keys its line.
fn kin_take_sides(w: &mut World, a: AgentId, b: AgentId, tick: u64) {
    if crate::feuds::kin(w, a).contains(&b) {
        return;
    }
    for (side, other) in [(a, b), (b, a)] {
        let Some(si) = idx(w, side) else { continue };
        let (at, z) = (w.agents[si].pos, w.agents[si].pos.z);
        for k in crate::feuds::kin(w, side) {
            if k == side || k == other {
                continue;
            }
            let Some(ki) = idx(w, k) else { continue };
            let ka = &w.agents[ki];
            if ka.pos.z != z || ka.pos.dist(at) > 10 || ka.activity.is_asleep() {
                continue;
            }
            // Keyed by the other side's id (#1806), as `tell`'s 0x4870_0000 key above is kept
            // per teller: one line/change a day per kin toward the other side is enough.
            let key = 0x1806_0000 | (other.0 & 0x0000_ffff);
            if w.agents[ki]
                .work_cooldowns
                .get(&key)
                .is_some_and(|t| *t > tick)
            {
                continue;
            }
            w.agents[ki]
                .work_cooldowns
                .insert(key, tick + TICKS_PER_DAY);
            w.agents[ki].relate(other, -0.1, 0.02, tick);
        }
    }
}

/// How much better one brought food unasked thinks of the one who brought it (OST-379).
pub const GIFT_WARMTH: f32 = 0.15;

fn owe(w: &mut World, who: AgentId, to: AgentId, tick: u64) {
    if let Some(i) = idx(w, who) {
        let o = &mut w.agents[i].owes;
        if !o.iter().any(|x| x.0 == to) {
            o.push((to, tick));
            if o.len() > 6 {
                o.remove(0);
            }
        }
    }
}

/// `a` tells `b` what they think of the one they feel most strongly about.
fn gossip(w: &mut World, a: AgentId, b: AgentId) {
    let tick = w.meta.tick;
    let (Some(ai), Some(bi)) = (idx(w, a), idx(w, b)) else {
        return;
    };
    let said = w.agents[ai]
        .relationships
        .iter()
        .filter(|(x, r)| **x != b && r.opinion.abs() >= 0.4)
        .max_by(|x, y| {
            x.1.opinion
                .abs()
                .total_cmp(&y.1.opinion.abs())
                .then(y.0.cmp(x.0))
        })
        .map(|(x, r)| (*x, r.opinion));
    if let Some((of, op)) = said {
        // The listener leans toward it, more the more they think of the teller.
        let trust = (0.5 + w.agents[bi].opinion_of(a)).clamp(0.0, 1.5);
        w.agents[bi].relate(of, 0.12 * op * trust, 0.02, tick);
    }
}

/// #322 (2026-10-26 fix-322-rumour): `a` tells `b` who they suspect of letting the deep's
/// people up (societies.rs). The listener comes to suspect them too, the more the more they
/// think of the teller, and thinks the worse of them for it. The suspected are not told, and a
/// member of the society does not take up talk against another.
fn tell_suspicion(w: &mut World, a: AgentId, b: AgentId) {
    let tick = w.meta.tick;
    let (Some(ai), Some(bi)) = (idx(w, a), idx(w, b)) else {
        return;
    };
    let Some((of, sure)) = w.agents[ai]
        .suspects
        .iter()
        .copied()
        .filter(|x| x.0 != b && x.1 >= 0.3)
        .max_by(|x, y| x.1.total_cmp(&y.1).then(y.0.cmp(&x.0)))
    else {
        return;
    };
    if crate::societies::in_it_together(w, b, of) {
        return;
    }
    let trust = (0.5 + w.agents[bi].opinion_of(a)).clamp(0.0, 1.5);
    let had = w.agents[bi]
        .suspects
        .iter()
        .find(|x| x.0 == of)
        .map_or(0.0, |x| x.1);
    crate::societies::suspect(w, b, of, had + 0.4 * sure * trust);
    w.agents[bi].relate(of, -0.15 * sure * trust, 0.02, tick);
}

/// #286: `a` warns `b` of one look-alike plant `a` knows and `b` does not (herb lore, a
/// sickness, seeing one, or being told). Knowledge goes person to person (design rule 3), a
/// plant a talk. Since #487 it is offered only if `a` is willing and taken only if `b` believes
/// them (mind/telling.rs), and the telling is kept with its teller either way.
fn tell_look_alike(w: &mut World, a: AgentId, b: AgentId) {
    let (Some(ai), Some(bi)) = (idx(w, a), idx(w, b)) else {
        return;
    };
    let now = w.meta.tick;
    let told = crate::plants::PlantKind::ALL.iter().copied().find(|k| {
        k.look_alike().is_some()
            && crate::plants::knows_look_alike(&w.agents[ai], *k)
            && !crate::plants::knows_look_alike(&w.agents[bi], *k)
            && !crate::mind::telling::refused_lately(
                &w.agents[bi].told,
                crate::mind::telling::What::LookAlike(*k),
                a,
                now,
            )
    });
    if let Some(k) = told {
        tell(w, ai, bi, crate::mind::telling::What::LookAlike(k));
    }
}

/// The know-how a person explains in talk (#487): crisis techniques and foraging far, not the
/// bench crafts, which are taught at the bench (crafts.rs).
pub const TOLD_HOW: [crate::mind::Technique; 5] = [
    crate::mind::Technique::BeatFlames,
    crate::mind::Technique::CarryWater,
    crate::mind::Technique::Poultice,
    crate::mind::Technique::ForageFar,
    crate::mind::Technique::Shoring,
];

/// #487: `a` explains to `b` one technique `a` knows well enough and `b` does not, now and then
/// (a quarter of talks that could carry one), if willing; `b` takes it if they believe `a`.
fn tell_how(w: &mut World, a: AgentId, b: AgentId) {
    use crate::mind::telling::{refused_lately, What, EXPLAIN_SKILL};
    let (Some(ai), Some(bi)) = (idx(w, a), idx(w, b)) else {
        return;
    };
    let now = w.meta.tick;
    let Some(t) = TOLD_HOW.iter().copied().find(|t| {
        w.agents[ai].techniques.skill(*t) >= EXPLAIN_SKILL
            && !w.agents[bi].techniques.knows(*t)
            && !refused_lately(&w.agents[bi].told, What::Technique(*t), a, now)
    }) else {
        return;
    };
    let mut r = stream(
        w.meta.seed,
        &[purpose::AGENT_SOCIAL, 0x487A, a.0 as u64, b.0 as u64, now],
    );
    if !r.gen_bool(0.25) {
        return;
    }
    tell(w, ai, bi, What::Technique(t));
}

/// One telling from `ai` to `bi` (#487): withheld, refused, misheard or taken, and kept.
fn tell(w: &mut World, ai: usize, bi: usize, what: crate::mind::telling::What) {
    use crate::mind::telling::{remember, trust, willing, Told, Took, What, BELIEVE};
    let now = w.meta.tick;
    let (a, b) = (w.agents[ai].id, w.agents[bi].id);
    let feud = crate::feuds::across(w, a, b);
    if !willing(&w.agents[ai], b, feud) {
        // Said once a day per teller, as the other choice lines are.
        let key = 0x4870_0000;
        if w.agents[ai]
            .work_cooldowns
            .get(&key)
            .is_none_or(|t| *t <= now)
        {
            w.agents[ai].work_cooldowns.insert(key, now + TICKS_PER_DAY);
            let (name, at) = (w.agents[bi].name.clone(), w.agents[ai].pos);
            let because = if feud {
                format!("{name}'s family is at feud with theirs")
            } else {
                format!("they think ill of {name}")
            };
            w.events.push(
                now,
                Some(at),
                Severity::Minor,
                EventKind::Chose {
                    agent: a,
                    what: format!("kept {} to themselves", what.words()),
                    because,
                },
            );
        }
        return;
    }
    let trust = trust(&w.agents[bi], a);
    let took = if trust < BELIEVE {
        Took::Refused
    } else if matches!(what, What::Technique(_)) && {
        let mut r = stream(
            w.meta.seed,
            &[purpose::AGENT_SOCIAL, 0x487B, a.0 as u64, b.0 as u64, now],
        );
        r.gen::<f32>() < crate::mind::telling::MISHEAR
    } {
        Took::Misheard
    } else {
        Took::Taken
    };
    let teller = w.agents[ai].name.clone();
    let l = &mut w.agents[bi];
    match (what, took) {
        (_, Took::Refused) => {}
        (What::LookAlike(k), _) => l.shuns.push(k),
        (What::Technique(t), Took::Misheard) => {
            l.techniques.learn_from(
                t,
                crate::mind::techniques::Learned::Taught,
                crate::mind::telling::MISHEARD_SKILL,
                now,
                &teller,
            );
        }
        (What::Technique(t), Took::Taken) => {
            l.techniques.learn_from(
                t,
                crate::mind::techniques::Learned::Taught,
                crate::mind::telling::TOLD_SKILL,
                now,
                &teller,
            );
        }
    }
    remember(
        &mut l.told,
        Told {
            what,
            from: a,
            tick: now,
            trust,
            took,
        },
    );
}

fn make_up(w: &mut World, a: AgentId, b: AgentId, warmth: f32) {
    let tick = w.meta.tick;
    let (Some(ai), Some(bi)) = (idx(w, a), idx(w, b)) else {
        return;
    };
    let at_odds = w.agents[ai].opinion_of(b) < -0.3 && w.agents[bi].opinion_of(a) < -0.3;
    let spirits = w.agents[ai].mood > 0.3 && w.agents[bi].mood > 0.3;
    if !(at_odds && spirits && warmth > 0.0) {
        return;
    }
    let mut r = stream(
        w.meta.seed,
        &[purpose::AGENT_SOCIAL, 0x295A, a.0 as u64, b.0 as u64, tick],
    );
    if !r.gen_bool(0.2) {
        return;
    }
    w.agents[ai].relate(b, 0.45, 0.1, tick);
    w.agents[bi].relate(a, 0.45, 0.1, tick);
    w.agents[ai].met(b, tick);
    w.agents[bi].met(a, tick);
    let at = w.agents[ai].pos;
    w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::MadeUp { a, b },
    );
}

/// Once a day: a good turn owed is repaid when the one owed goes hungry, with a real meal,
/// not the two hunger numbers this used to move, and not across a feud or a camp (carrying it
/// the rest of the way is a separate piece of work).
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != 12 * TICKS_PER_HOUR + 41 {
        return;
    }
    longing(w);
    crate::courting::step(w);
    for i in 0..w.agents.len() {
        if !w.agents[i].alive || w.agents[i].needs.hunger < 0.6 {
            continue;
        }
        let me = w.agents[i].pos;
        let by = w.agents[i].id;
        let owed: Vec<AgentId> = w.agents[i].owes.iter().map(|x| x.0).collect();
        for to in owed {
            let Some(j) = idx(w, to) else { continue };
            if w.agents[j].needs.hunger >= 0.3 || w.agents[j].pos.dist(me) > 1 {
                continue;
            }
            if crate::feuds::across(w, by, to) || w.agents[i].opinion_of(to) < -0.3 {
                continue;
            }
            // A food item the repayer carries themselves, moved whole or split as hauling
            // does (`systems/work.rs` `Step::PickUp`). Food lying on the ground, such as a
            // store's, is not theirs to hand over.
            let Some(ix) = w.items.iter().position(|it| {
                it.kind.is_food()
                    && match it.place {
                        crate::items::ItemPlace::Carried(id) => id == by,
                        _ => false,
                    }
            }) else {
                continue;
            };
            let moved = give_portion(w, ix, to);
            w.agents[j]
                .knowledge
                .note(crate::mind::knowledge::Known::Item(moved), me, tick, 0);
            w.agents[i].owes.retain(|x| x.0 != to);
            w.agents[j].relate(by, 0.2, 0.05, tick);
            w.events.push(
                tick,
                Some(me),
                Severity::Notable,
                EventKind::Repaid { by, to },
            );
            break;
        }
    }
    fade_ties(w);
    label_ties(w);
    announce_ties(w);
}

/// Transfer exactly one portion from an already validated stack. Both
/// voluntary gifts and repayment preserve the original freshness and quality.
pub(crate) fn give_portion(w: &mut World, ix: usize, to: AgentId) -> crate::ids::ItemId {
    if w.items[ix].count > 1 {
        w.items[ix].count -= 1;
        let (kind, quality, material, rot) = (
            w.items[ix].kind,
            w.items[ix].quality,
            w.items[ix].material,
            w.items[ix].rot,
        );
        let nid = w.alloc_item_id();
        w.items.push(crate::items::Item {
            id: nid,
            kind,
            count: 1,
            place: crate::items::ItemPlace::Carried(to),
            quality,
            material,
            story: None,
            rot,
            flood_ticks: w.items[ix].flood_ticks,
            kept_by: None,
        });
        nid
    } else {
        w.items[ix].place = crate::items::ItemPlace::Carried(to);
        w.items[ix].id
    }
}

/// Opinion at which a tie becomes, and stops being, each derived kind (OST-403). The gap between
/// the two is the hysteresis: a label is set at the first and only cleared past the second, so an
/// opinion wandering about a threshold does not flicker the label. Guesses until the tie census
/// (OST-391) measures them.
pub const FRIEND_SET: f32 = 0.4;
pub const FRIEND_CLEAR: f32 = 0.25;
pub const CLOSE_SET: f32 = 0.8;
pub const CLOSE_CLEAR: f32 = 0.6;
/// A close friend is also well known: familiarity at least this to be set.
pub const CLOSE_FAMILIARITY: f32 = 0.5;
pub const RIVAL_SET: f32 = -0.3;
pub const RIVAL_CLEAR: f32 = -0.15;
pub const ENEMY_SET: f32 = -0.7;
pub const ENEMY_CLEAR: f32 = -0.5;
/// Days in a row the opinion must call for a label before it is set, and before it is cleared.
pub const SET_DAYS: u8 = 5;
pub const CLEAR_DAYS: u8 = 7;

/// What `kind` becomes for a tie with this opinion and familiarity, given whether it holds it now:
/// the set threshold when it does not, the clear threshold when it does (OST-403).
pub fn derived(kind: TieKind, held: bool, opinion: f32, familiarity: f32) -> bool {
    match kind {
        TieKind::Friend => opinion >= if held { FRIEND_CLEAR } else { FRIEND_SET },
        TieKind::CloseFriend => {
            if held {
                opinion >= CLOSE_CLEAR
            } else {
                opinion >= CLOSE_SET && familiarity >= CLOSE_FAMILIARITY
            }
        }
        TieKind::Rival => opinion <= if held { RIVAL_CLEAR } else { RIVAL_SET },
        TieKind::Enemy => opinion <= if held { ENEMY_CLEAR } else { ENEMY_SET },
        _ => held,
    }
}

/// Once a day: label every tie of the people here and away with the kinds its opinion gives
/// (Friend, CloseFriend, Rival, Enemy), with hysteresis and persistence: a kind is set after
/// `SET_DAYS` daily checks in a row that call for it and cleared after `CLEAR_DAYS` that do not
/// (OST-403). The other kinds are left as
/// they are. No rng, and nothing reads the labels yet: announcing them is OST-107, and the
/// decisions that use them come after.
pub fn label_ties(w: &mut World) {
    const DERIVED: [TieKind; 4] = [
        TieKind::Friend,
        TieKind::CloseFriend,
        TieKind::Rival,
        TieKind::Enemy,
    ];
    for a in w.agents.iter_mut().chain(w.overworld.away.iter_mut()) {
        if !a.alive {
            continue;
        }
        for r in a.relationships.values_mut() {
            for (n, kind) in DERIVED.into_iter().enumerate() {
                let held = r.has(kind);
                let want = derived(kind, held, r.opinion, r.familiarity);
                if want == held {
                    r.streak[n] = 0;
                    continue;
                }
                r.streak[n] = r.streak[n].saturating_add(1);
                if r.streak[n] >= if want { SET_DAYS } else { CLEAR_DAYS } {
                    r.set_kind(kind, want);
                    r.streak[n] = 0;
                }
            }
        }
    }
}

/// At most one telling of a pair's ties in this many ticks (OST-107).
pub const TELL_GAP: u64 = 10 * TICKS_PER_DAY;
/// The feed is told of a tie only on every this-many-th day, one telling at most (OST-107).
pub const TELL_EVERY_DAYS: u64 = 10;

/// Once a day, after the labelling: the feed is told when two people are close friends (both hold
/// it) or one counts the other an enemy, and when that is over (OST-107). At most one telling per
/// pair per ten days, so a tie wavering about its threshold is not narrated each time; the
/// state told is kept on the lower-id side's relation. Only pairs both here (not away). No rng.
pub fn announce_ties(w: &mut World) {
    let tick = w.meta.tick;
    let ix: std::collections::BTreeMap<AgentId, usize> = w
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| a.alive)
        .map(|(i, a)| (a.id, i))
        .collect();
    // (lower-id side's index, other, bit, now, kind, the one holding the enmity first)
    let mut told: Vec<(usize, AgentId, u8, bool, &'static str)> = Vec::new();
    let mut hater: std::collections::BTreeMap<(AgentId, AgentId), AgentId> = Default::default();
    for (&a, &i) in &ix {
        for (&b, r) in &w.agents[i].relationships {
            if a >= b {
                continue;
            }
            let Some(&j) = ix.get(&b) else { continue };
            let back = w.agents[j].relationships.get(&a);
            let close =
                r.has(TieKind::CloseFriend) && back.is_some_and(|x| x.has(TieKind::CloseFriend));
            let enemy = r.has(TieKind::Enemy) || back.is_some_and(|x| x.has(TieKind::Enemy));
            if tick.saturating_sub(r.told_at) < TELL_GAP && r.told_at != 0 {
                continue;
            }
            for (bit, now, kind) in [(1u8, close, "close friends"), (2u8, enemy, "enemy")] {
                let was = r.told & bit != 0;
                if now != was {
                    if bit == 2 && now {
                        let first = if r.has(TieKind::Enemy) { a } else { b };
                        hater.insert((a, b), first);
                    }
                    told.push((i, b, bit, now, kind));
                    break;
                }
            }
        }
    }
    // The feed gets one telling per ten days at most (OST-107: 5 to 60 per 600 days). Waiting
    // tellings stay unmarked, so they come out on later telling days; the strongest tie first.
    if !(tick / TICKS_PER_DAY).is_multiple_of(TELL_EVERY_DAYS) {
        told.clear();
    }
    told.sort_by(|x, y| {
        let w_of = |t: &(usize, AgentId, u8, bool, &'static str)| {
            let r = w.agents[t.0]
                .relationships
                .get(&t.1)
                .map_or(0.0, |r| r.opinion.abs());
            (r * 1000.0) as i64
        };
        w_of(y)
            .cmp(&w_of(x))
            .then(x.0.cmp(&y.0))
            .then(x.1.cmp(&y.1))
    });
    told.truncate(1);
    for (i, b, bit, now, kind) in told {
        let a = w.agents[i].id;
        if let Some(r) = w.agents[i].relationships.get_mut(&b) {
            r.told = if now { r.told | bit } else { r.told & !bit };
            r.told_at = tick;
        }
        // An enmity is told with the one who holds it first, so the feed names the right one.
        let (ea, eb) = match hater.get(&(a, b)) {
            Some(&h) if h == b => (b, a),
            _ => (a, b),
        };
        let ev = if now {
            EventKind::TieFormed {
                a: ea,
                b: eb,
                kind: kind.into(),
            }
        } else {
            EventKind::TieEnded {
                a,
                b,
                kind: kind.into(),
            }
        };
        w.events
            .push(tick, Some(w.agents[i].pos), Severity::Notable, ev);
    }
}

/// Days without meeting before an opinion starts to fade (OST-388).
pub const FADE_GRACE: u64 = 3 * TICKS_PER_DAY;
/// The daily fade factor is `FADE_PER_DAY + FADE_WARMTH * familiarity` (half-life about 46 to
/// 70 days); a guess until OST-390 measures it.
pub const FADE_PER_DAY: f32 = 0.985;
pub const FADE_WARMTH: f32 = 0.005;
/// What a tie to kin (partner, parents, children, foster kin, siblings) fades toward; others fade to 0.
pub const KIN_BASE: f32 = 0.3;

/// OST-388, OST-829: opinion of someone not met for three days or more fades toward a baseline,
/// once a day: kin (partner, parents, children, foster kin and siblings) toward +0.3, everyone
/// else toward 0 (a grudge cools the same way). People who left or were exiled (`!alive` with no
/// `death`) fade like anyone else; only the dead and ids the world no longer holds are left alone.
/// Living people away (`overworld.away`, D15) fade day for day too, so coming home after weeks
/// away does not find every tie untouched. No rng.
fn fade_ties(w: &mut World) {
    let tick = w.meta.tick;
    let all: Vec<&crate::agents::Agent> = w.agents.iter().chain(w.overworld.away.iter()).collect();
    let fading: std::collections::BTreeSet<AgentId> = all
        .iter()
        .filter(|a| a.alive || a.death.is_none())
        .map(|a| a.id)
        .collect();
    let sib = |a: &crate::agents::Agent, o: &crate::agents::Agent| {
        (a.mother.is_some() && a.mother == o.mother) || (a.father.is_some() && a.father == o.father)
    };
    let kin_of: std::collections::BTreeMap<AgentId, Vec<AgentId>> = all
        .iter()
        .map(|a| {
            let mut k: Vec<AgentId> = a.children.clone();
            k.extend(a.partner);
            k.extend(a.mother);
            k.extend(a.father);
            k.extend(a.foster);
            k.extend(
                all.iter()
                    .filter(|o| o.id != a.id && (sib(a, o) || o.foster == Some(a.id)))
                    .map(|o| o.id),
            );
            (a.id, k)
        })
        .collect();
    for a in w.agents.iter_mut().chain(w.overworld.away.iter_mut()) {
        if !a.alive {
            continue;
        }
        let Some(kin) = kin_of.get(&a.id) else {
            continue;
        };
        for (other, r) in a.relationships.iter_mut() {
            if !fading.contains(other) || r.met == 0 || tick.saturating_sub(r.met) <= FADE_GRACE {
                continue;
            }
            let base = if kin.contains(other) { KIN_BASE } else { 0.0 };
            let k = FADE_PER_DAY + FADE_WARMTH * r.familiarity.clamp(0.0, 1.0);
            r.opinion = base + (r.opinion - base) * k;
        }
    }
}

/// OST-399: a partner, parent, child or close friend who is away (not dead) is missed. Daily,
/// each living person who has not met such a one for three days or more carries a `Longing`
/// that weighs -0.15 x opinion, easing as 1 / (1 + ten-day periods apart); for a partner or
/// child it never falls below a third of its start. No rng.
fn longing(w: &mut World) {
    use crate::mind::ThoughtKind;
    let tick = w.meta.tick;
    let absent: std::collections::BTreeSet<AgentId> = w
        .overworld
        .away
        .iter()
        .filter(|a| a.alive)
        .map(|a| a.id)
        .chain(
            w.agents
                .iter()
                .filter(|a| !a.alive && a.death.is_none())
                .map(|a| a.id),
        )
        .collect();
    if absent.is_empty() {
        return;
    }
    let mut set: Vec<(usize, f32)> = Vec::new();
    for (i, a) in w.agents.iter().enumerate() {
        if !a.alive {
            continue;
        }
        let mut worst = 0.0_f32;
        for (other, r) in &a.relationships {
            if !absent.contains(other) || r.met == 0 {
                continue;
            }
            let apart = tick.saturating_sub(r.met);
            if apart < 3 * TICKS_PER_DAY {
                continue;
            }
            let near = a.partner == Some(*other)
                || a.mother == Some(*other)
                || a.father == Some(*other)
                || a.children.contains(other);
            if !near && r.opinion < 0.6 {
                continue;
            }
            let o = r.opinion.clamp(0.0, 1.0);
            let mut fade = 1.0 / (1.0 + apart as f32 / (10 * TICKS_PER_DAY) as f32);
            if a.partner == Some(*other) || a.children.contains(other) {
                fade = fade.max(1.0 / 3.0);
            }
            worst = worst.min(-0.15 * o * fade);
        }
        if worst < 0.0 {
            set.push((i, worst));
        }
    }
    for (i, weight) in set {
        w.agents[i]
            .thoughts
            .add_shaped(ThoughtKind::Longing, weight, 1.5, tick);
    }
}
