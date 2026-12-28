//! The social weave (#295): gossip, favours owed and repaid, and making it up.
//!
//! Talking, people pass on what they think of someone else, and the listener leans a little
//! toward it: a name travels, and a reputation is what most of the valley has come to think. A
//! good turn (tending, teaching) is owed; when the one owed goes hungry and the one who owes
//! has eaten, it is repaid with food. Two who think ill of each other, talking in good spirits,
//! now and then make it up.

use crate::events::{EventKind, Severity};
use crate::ids::AgentId;
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::World;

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
    // scaffold: forces unasked food fixes opinion gain at .15.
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
/// is awake within ten tiles on the same level with a clear line of sight to them (the same
/// reach as justice.rs's `witnessed`, #2006: a kin walled off from the quarrel takes no side)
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
            if ka.pos.z != z
                || ka.pos.dist(at) > 10
                || ka.activity.is_asleep()
                || !crate::mind::perception::can_see(&w.grid, ka.pos, at)
            {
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

/// #1953: how far a teller's account of someone must move before it counts again.
pub const RETOLD_MOVE: f32 = 0.25;

/// Whether what `teller` says of `of` (`kind` 0 an opinion, 1 a suspicion; `level` how strongly)
/// is news to the listener `li`: the first time, or when it has moved by `RETOLD_MOVE` since
/// the last. The same word again is hearsay repeated, not a new witness. Records what was said.
fn is_new_word(
    w: &mut World,
    li: usize,
    teller: AgentId,
    of: AgentId,
    kind: u8,
    level: f32,
) -> bool {
    let q = (level * 100.0).round() as i16;
    let said = &mut w.agents[li].heard_said;
    if let Some(e) = said
        .iter_mut()
        .find(|e| e.0 == teller && e.1 == of && e.2 == kind)
    {
        if (f32::from(q - e.3) / 100.0).abs() < RETOLD_MOVE {
            return false;
        }
        e.3 = q;
        return true;
    }
    said.push((teller, of, kind, q));
    if said.len() > 16 {
        said.remove(0);
    }
    true
}

/// `a` tells `b` what they think of the one they feel most strongly about.
fn gossip(w: &mut World, a: AgentId, b: AgentId) {
    // scaffold: forces gossip selects strongest absolute opinion at least .4.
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
        if !is_new_word(w, bi, a, of, 0, op) {
            // Still heard of, so still stamped (last heard of), but no new evidence.
            w.agents[bi].relate(of, 0.0, 0.0, tick);
            return;
        }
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
    // scaffold: forces suspicion requires at least .3.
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
    if !is_new_word(w, bi, a, of, 1, sure) {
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
    // scaffold: forces teaching eligibility starts at skill .3.
    // scaffold: forces if !r.gen_bool(0.25) { return; } (offer to explain known technique).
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
    if !crate::check::check(
        w,
        "social.tell_how",
        None,
        &mut r,
        crate::check::Mode::Bool(0.25),
    )
    .passed
    {
        return;
    }
    tell(w, ai, bi, What::Technique(t));
}

/// One telling from `ai` to `bi` (#487): withheld, refused, misheard or taken, and kept.
fn tell(w: &mut World, ai: usize, bi: usize, what: crate::mind::telling::What) {
    // scaffold: forces one-day telling cooldown.
    // scaffold: forces r.gen::<f32>() < MISHEAR (0.10) (believed technique misheard -> 0.03 skill).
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
        crate::check::check(
            w,
            "social.tell",
            None,
            &mut r,
            crate::check::Mode::Float32(crate::mind::telling::MISHEAR),
        )
        .passed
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

/// OST-832 (#317): resolve the social act `a` carries into a talk with `b` that did not sour
/// into a quarrel. The authoritative motive is `Agent::talk_act`, weighed when `Goal::Talk`
/// was chosen; only a spontaneous talk, a partner pulled into someone else's talk, or a
/// pre-field save with no stored choice falls back to weighing `choose` once here. Ordinary
/// chat changes nothing, so routine talks add no rows; a comfort eases the perceived loss and
/// warms the bereaved, and a needle stings a little. `Interacted` is always Minor.
pub fn resolve_interaction(w: &mut World, i: usize, j: usize) {
    use crate::mind::feelings::FeelingKind;
    use crate::mind::interactions::Interaction;
    if i == j || !w.agents[i].alive || !w.agents[j].alive {
        return;
    }
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    let planned = w.agents[i].talk_act.take().filter(|act| act.with == b);
    let (interaction, dead, because) = match planned {
        Some(act) => (act.interaction, act.dead, act.because),
        None => {
            let choice = crate::mind::interactions::choose(w, i, j);
            (choice.interaction, choice.dead, choice.because())
        }
    };
    let tick = w.meta.tick;
    let at = w.agents[i].pos;
    match interaction {
        Interaction::Chat => return,
        Interaction::Console => {
            // scaffold: forces the same quarter off the grief and +.05 opinion, whoever comforts.
            if let Some(dead) = dead {
                for f in w.agents[j]
                    .feelings
                    .list
                    .iter_mut()
                    .filter(|f| f.kind == FeelingKind::Grief && f.about == Some(dead))
                {
                    f.strength *= 0.75;
                }
                w.agents[j].feelings.list.retain(|f| f.strength >= 0.05);
                crate::mind::bereavement::eased_by_visit(&mut w.agents[j].bereaved, dead);
            }
            w.agents[j].relate(a, 0.05, 0.02, tick);
        }
        Interaction::Needle => {
            // scaffold: forces the same −.04 opinion and .15 anger, whoever needles.
            w.agents[j].relate(a, -0.04, 0.01, tick);
            let sting = 0.15 * crate::mind::feelings::gain(&w.agents[j], FeelingKind::Anger);
            w.agents[j]
                .feelings
                .feel(FeelingKind::Anger, Some(a), sting, tick, None);
        }
    }
    w.events.push(
        tick,
        Some(at),
        Severity::Minor,
        EventKind::Interacted {
            a,
            b,
            interaction,
            because: because.clone(),
        },
    );
    if let Some(t) = w.why.as_mut().filter(|t| t.agent == a) {
        if let Some(s) = t
            .cycles
            .iter_mut()
            .rev()
            .filter_map(|c| c.interaction.as_mut())
            .find(|s| s.with == b)
        {
            s.interaction = interaction;
            s.because = because;
        }
    }
}

fn make_up(w: &mut World, a: AgentId, b: AgentId, warmth: f32) {
    // scaffold: forces both receive the same .45 opinion recovery.
    // scaffold: forces flat 20% reconciliation after those gates.
    // scaffold: forces reconciliation requires both opinions below −.3, both moods above .3 and positive warmth.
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
    if !crate::check::check(
        w,
        "social.make_up",
        None,
        &mut r,
        crate::check::Mode::Bool(0.2),
    )
    .passed
    {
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
    // scaffold: forces automatic adjacent repayment from carried food at .6 fed versus below .3, vetoed by feud or opinion below −.3.
    // scaffold: forces daily social pass at noon plus 41 ticks batches sharing and relationship updates.
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != 12 * TICKS_PER_HOUR + 41 {
        return;
    }
    longing(w);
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
    // scaffold: forces no contact decay before three days.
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
    // scaffold: forces longing starts after three days, .6 opinion floor outside family, ten-day scale and one-third floor for partner or child.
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
