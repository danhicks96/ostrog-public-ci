//! Minds under strain: thoughts from what happened, stress from a mood that stays low,
//! and breaks when it stacks up (a tantrum, withdrawal, wandering off, a fight). Breaks
//! are events others witness and remember.

use rand::Rng;

use crate::agents::{Agent, Species};
use crate::events::{BreakExplanation, EventKind, Severity};
use crate::ids::{AgentId, EventId, TilePos};
use crate::mind::bereavement::Tie;
use crate::mind::thoughts::ThoughtKind;
use crate::mind::{Activity, MemKind, Stay, Subject};
use crate::rng::{purpose, stream};
use crate::structures::Structure;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

/// A night in a room with less space than this (`houses::RoomStats::space`) is cramped (OST-317,
/// D105): about three floor tiles a sleeper or fewer. Set from `examples/sleep_room_census.rs`
/// (seeds 1-8, with floor dirt): 50% of bed nights at 200 days, 47% at 600.
pub const CRAMPED_SPACE: f32 = 0.025;
/// A night in a room more impressive than this is a night in a fine room (OST-317, D105): 44% of
/// bed nights at 200 days and 42% at 600 in the same census, so that with dirt counted the room
/// thoughts come to about +0.016 a bed night (above 0.25 they came to -0.019 and -0.009).
pub const FINE_ROOM: f32 = 0.2;

/// Thoughts from the events of this tick. Runs after flush, like culture::observe.
pub fn observe(w: &mut World) {
    // scaffold: forces nearby loss response uses same level and ten tiles.
    // scaffold: forces death assigns typed family grief or queues remote notice by kin link.
    // scaffold: forces exile distress treats kin at full weight and fixes eight days.
    let tick = w.meta.tick;
    let events = w.last_events.clone();
    for e in &events {
        let src = Some(e.id);
        match &e.kind {
            EventKind::Ate {
                agent,
                quality,
                at_table,
                starving,
                ..
            } => {
                if *quality >= 0.6 {
                    add(w, *agent, ThoughtKind::AteWell, src);
                }
                // OST-313: where the meal was eaten is felt only in a community with a table
                // (`community_has_a_table`), and not by one too hungry to wait.
                if !*starving && community_has_a_table(w, *agent) {
                    let kind = if *at_table {
                        ThoughtKind::AteAtTable
                    } else {
                        ThoughtKind::AteWithoutTable
                    };
                    add(w, *agent, kind, src);
                }
            }
            EventKind::Slept {
                agent,
                hours,
                in_bed,
            } => {
                let in_bed = *in_bed;
                // #274: a bed in a house of fine stone is a better night. OST-317: the room the
                // bed stands in is felt too: too little floor for its beds is a cramped night, a
                // room worth being in a fine one. (FineHouse is left to OST-366 to replace.)
                if *hours >= 6.0 && in_bed {
                    let fine = w
                        .agents
                        .iter()
                        .find(|a| a.id == *agent)
                        .is_some_and(|a| crate::houses::fine_stone(w, a.pos).is_some());
                    if fine {
                        add(w, *agent, ThoughtKind::FineHouse, src);
                    }
                    let room = w
                        .agents
                        .iter()
                        .find(|a| a.id == *agent)
                        .and_then(|a| crate::houses::room_at(w, a.pos));
                    if let Some(r) = room {
                        if r.space < CRAMPED_SPACE {
                            add(w, *agent, ThoughtKind::SleptCramped, src);
                        }
                        if r.impressiveness() > FINE_ROOM {
                            add(w, *agent, ThoughtKind::SleptInAFineRoom, src);
                        }
                    }
                }
                if *hours >= 6.0 {
                    if in_bed {
                        add(w, *agent, ThoughtKind::SleptInBed, src);
                        if let Some(a) = w.agents.iter_mut().find(|a| a.id == *agent) {
                            a.rough_nights = 0;
                        }
                    } else {
                        slept_rough(w, *agent, src);
                    }
                }
            }
            EventKind::Quarrelled { a, b } => {
                // OST-209: a quarrel names the other side, so repeats with one person tell.
                for (who, with) in [(*a, *b), (*b, *a)] {
                    if let Some(me) = w.agents.iter_mut().find(|x| x.id == who && x.alive) {
                        me.thoughts
                            .add_about(ThoughtKind::Quarrel, Some(with), tick, src);
                    }
                }
            }
            EventKind::Talked { a, b, warmth } if *warmth > 0.6 => {
                add(w, *a, ThoughtKind::GoodTalk, src);
                add(w, *b, ThoughtKind::GoodTalk, src);
            }
            EventKind::Tended { patient, .. } => add(w, *patient, ThoughtKind::Tended, src),
            EventKind::NewClothes { agent, .. } => add(w, *agent, ThoughtKind::NewClothes, src),
            EventKind::Crafted { agent, tier, .. } if *tier >= 3 => {
                add(w, *agent, ThoughtKind::MadeSomething, src);
            }
            EventKind::Paired { a, b } => {
                add(w, *a, ThoughtKind::Wedding, src);
                add(w, *b, ThoughtKind::Wedding, src);
            }
            EventKind::Born { mother, father, .. } => {
                add(w, *mother, ThoughtKind::NewChild, src);
                if let Some(f) = father {
                    add(w, *f, ThoughtKind::NewChild, src);
                }
            }
            EventKind::CaravanReturned { community, .. } => {
                let members: Vec<AgentId> = w
                    .agents
                    .iter()
                    .filter(|a| a.alive && a.community == Some(*community))
                    .map(|a| a.id)
                    .collect();
                for m in members {
                    add(w, m, ThoughtKind::PartyHome, src);
                }
            }
            // OST-431: an exile is felt by those who loved the one sent away.
            EventKind::Exiled { agent, .. } => {
                for (k, o, kin) in loved_by(w, *agent) {
                    let scale = if kin { 1.0 } else { o.clamp(0.0, 1.0) };
                    if let Some(a) = w.agents.iter_mut().find(|a| a.id == k && a.alive) {
                        a.thoughts
                            .add_shaped(ThoughtKind::LovedOneExiled, -0.4 * scale, 8.0, tick);
                        a.remember(
                            tick,
                            MemKind::Hardship,
                            Subject::Person(*agent),
                            -0.6 * scale,
                            1.0,
                            src,
                        );
                    }
                }
            }
            // OST-502: a partner, parent or child carried off is grieved as a person by those of
            // their kin who saw it, children too. The others feel it once they are told (`step`),
            // and no memory is laid on a camp they never saw (rule 8). `step` keeps the thought
            // while the captive is held.
            EventKind::Captured { agent, .. } => {
                let mut kin = captive_kin(w, *agent, e.tick);
                if let Some(at) = e.at {
                    let saw = crate::mind::perception::witnesses(
                        w,
                        at,
                        crate::accounts::WITNESS_WITHIN,
                        false,
                    );
                    let saw: Vec<AgentId> = saw.into_iter().map(|i| w.agents[i].id).collect();
                    kin.extend(kin_here(w, *agent).into_iter().filter(|k| saw.contains(k)));
                    kin.sort();
                    kin.dedup();
                }
                for k in kin {
                    if let Some(a) = w.agents.iter_mut().find(|a| a.id == k && a.alive) {
                        keep_taken(a, *agent, tick, src);
                    }
                }
            }
            // OST-502: the captive is let go and walks home; each returned captive clears only
            // their own `Taken`, and kin with no one else still held are relieved.
            // scaffold: forces kin know at once that a captive is home or held no more; meeting them is OST-520.
            EventKind::Returned { agent, .. } => {
                let still_held = w
                    .overworld
                    .sites
                    .iter()
                    .any(|s| s.captives.iter().any(|(id, _)| id != agent));
                for a in w.agents.iter_mut().filter(|a| a.alive) {
                    if !a.thoughts.has_about(ThoughtKind::Taken, Some(*agent), tick) {
                        continue;
                    }
                    a.thoughts.drop_about(ThoughtKind::Taken, Some(*agent));
                    if !still_held || !a.thoughts.has(ThoughtKind::Taken) {
                        a.thoughts.add(ThoughtKind::Relieved, tick, src);
                    }
                }
            }
            EventKind::Died { agent, .. } => {
                // Kin grieve; those who saw it carry it a while.
                let dead = w.agents.iter().find(|a| a.id == *agent).cloned();
                if let Some(d) = dead {
                    let mut kin: Vec<AgentId> = Vec::new();
                    kin.extend(d.partner);
                    kin.extend(d.mother);
                    kin.extend(d.father);
                    kin.extend(d.children.iter().copied());
                    for k in kin {
                        // A grown child mourning a parent carries it twenty days; one who
                        // lost a partner or a child, forty.
                        let tie = if d.children.contains(&k) {
                            Tie::Parent
                        } else if d.partner == Some(k) {
                            Tie::Partner
                        } else {
                            Tie::Child
                        };
                        if let Some(i) = w.agents.iter().position(|a| a.id == k && a.alive) {
                            mourn(w, i, *agent, tie, e.id);
                        } else if let Some(a) =
                            w.overworld.away.iter_mut().find(|a| a.id == k && a.alive)
                        {
                            // OST-227: nobody off the map has heard; `come_home` tells them.
                            a.unheard.push((*agent, tie, e.id));
                        }
                    }
                    let at = d.pos;
                    let witnesses: Vec<AgentId> = w
                        .agents
                        .iter()
                        .filter(|a| {
                            a.alive
                                && a.id != *agent
                                && a.species == Species::Person
                                && a.pos.dist(at) <= 10
                                && a.pos.z == at.z
                        })
                        .map(|a| a.id)
                        .collect();
                    for wit in witnesses {
                        add(w, wit, ThoughtKind::SawDeath, src);
                    }
                }
            }
            EventKind::Broke { agent, .. } => {
                let at = e.at;
                if let Some(at) = at {
                    // Hearing a disturbance is distinct from seeing who broke down.
                    for i in crate::mind::perception::witnesses(w, at, 8, false) {
                        let a = &w.agents[i];
                        if a.id == *agent {
                            continue;
                        }
                        let sight = super::perceive::sight_radius(w, a, tick);
                        if sight == 0 || a.pos.dist(at) > sight {
                            continue;
                        }
                        let a = &mut w.agents[i];
                        // #237: recent breaks suppress the thought, but the encounter still counts.
                        if a.last_break == 0
                            || tick.saturating_sub(a.last_break) >= 2 * TICKS_PER_DAY
                        {
                            a.thoughts.add(ThoughtKind::SawBreak, tick, src);
                        }
                        a.remember(
                            tick,
                            MemKind::Company,
                            Subject::Person(*agent),
                            -0.5,
                            0.7,
                            src,
                        );
                        a.relate(*agent, -0.1, 0.05, tick);
                    }
                }
            }
            _ => {}
        }
    }
}

/// `w.agents[i]` takes the loss of `dead`, their partner, parent or child (`death`, the `Died`
/// row), now: the thought, the bereavement and the long memory.
fn mourn(w: &mut World, i: usize, dead: AgentId, tie: Tie, death: EventId) {
    let tick = w.meta.tick;
    let src = Some(death);
    let a = &mut w.agents[i];
    a.thoughts.add(ThoughtKind::LostSomeone, tick, src);
    // How heavy grief lies depends on what earlier losses taught them.
    let g = a.beliefs.weight(crate::mind::beliefs::Topic::Death, 1.0);
    if let Some(t) = a
        .thoughts
        .list
        .iter_mut()
        .rev()
        .find(|t| t.kind == ThoughtKind::LostSomeone)
    {
        t.weight *= g;
    }
    let bond = a
        .relationships
        .get(&dead)
        .map(|r| r.opinion.clamp(0.2, 1.0))
        .unwrap_or(0.5);
    a.bereaved.push(crate::mind::bereavement::Bereavement {
        who: dead,
        tie,
        bond,
        since: tick,
    });
    a.remember(
        tick,
        MemKind::Hardship,
        Subject::Person(dead),
        -0.9,
        1.0,
        src,
    );
    // Losing one's own is a change that lasts: a little quieter, for good, within the cap
    // (OST-805; `mind::core_shift`).
    crate::mind::core_shift::drift(
        w,
        i,
        crate::mind::core_shift::Axis::Sociability,
        // Weighed by how close the two were and how heavily this person takes a death.
        crate::mind::core_shift::GRIEF_SOCIABILITY * bond * g.clamp(0.5, 1.5),
        src,
    );
}

/// OST-227: those back on the map grieve for the kin who died while they were away. One stage
/// after every way home (the deep, caravans, journeys, captivity), so they share it.
pub fn come_home(w: &mut World) {
    for i in 0..w.agents.len() {
        if !w.agents[i].alive || w.agents[i].unheard.is_empty() {
            continue;
        }
        for (dead, tie, death) in std::mem::take(&mut w.agents[i].unheard) {
            mourn(w, i, dead, tie, death);
            super::feel::grieve(w, i, dead, death);
        }
    }
}

/// A night on the ground (OST-357): the thought weighs a little more for each night in a row,
/// up to the seventh, so a week without a bed is not read as one bad night.
fn slept_rough(w: &mut World, who: AgentId, src: Option<crate::ids::EventId>) {
    let tick = w.meta.tick;
    let Some(a) = w.agents.iter_mut().find(|a| a.id == who && a.alive) else {
        return;
    };
    a.rough_nights = a.rough_nights.saturating_add(1);
    let (weight, days) = ThoughtKind::SleptRough.shape();
    let extra = 0.05 * f32::from(a.rough_nights.saturating_sub(1).min(6));
    a.thoughts
        .add_shaped(ThoughtKind::SleptRough, weight - extra, days, tick);
    if let Some(t) = a
        .thoughts
        .list
        .iter_mut()
        .find(|t| t.kind == ThoughtKind::SleptRough)
    {
        t.source = src;
    }
}

/// Those who hold `who` dear: partner, parents, children and siblings, and anyone whose
/// opinion of them is at least +0.6. Returns (person, their opinion, is kin), by id.
pub(crate) fn loved_by(w: &World, who: AgentId) -> Vec<(AgentId, f32, bool)> {
    // scaffold: forces loved-by set is kin or opinion at least .6.
    let Some(me) = w.agents.iter().find(|a| a.id == who) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for a in w.agents.iter().filter(|a| a.alive && a.id != who) {
        let kin = me.partner == Some(a.id)
            || me.mother == Some(a.id)
            || me.father == Some(a.id)
            || me.children.contains(&a.id)
            || (me.mother.is_some() && a.mother == me.mother)
            || (me.father.is_some() && a.father == me.father);
        let o = a.opinion_of(who);
        if kin || o >= 0.6 {
            out.push((a.id, o, kin));
        }
    }
    out.sort_by_key(|x| x.0);
    out
}

/// OST-502: those of `who`'s kin on the map who know of the capture at `since`: they hold an
/// account of it, seen or told (accounts.rs `saw_carried_off`, `break_news`). An account from
/// before `since` is of something else, such as an earlier capture.
fn captive_kin(w: &World, who: AgentId, since: u64) -> Vec<AgentId> {
    let mut kin = kin_here(w, who);
    kin.retain(|k| {
        w.agents.iter().any(|a| {
            a.id == *k
                && a.accounts
                    .iter()
                    .any(|x| x.of == Some(who) && x.heard >= since)
        })
    });
    kin
}

/// OST-502: the living partner, parents and children of `who` on the map, looked up whether
/// `who` is still here or already carried off into `overworld.away`.
fn kin_here(w: &World, who: AgentId) -> Vec<AgentId> {
    let Some(c) = w
        .agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == who)
    else {
        return Vec::new();
    };
    let mut kin: Vec<AgentId> = Vec::new();
    kin.extend(c.partner);
    kin.extend(c.mother);
    kin.extend(c.father);
    kin.extend(c.children.iter().copied());
    kin.sort();
    kin.dedup();
    kin.retain(|k| *k != who && w.agents.iter().any(|a| a.id == *k && a.alive));
    kin
}

/// OST-502: `a` holds `Taken` about `captive`, refreshed without moving its onset `since`.
fn keep_taken(a: &mut Agent, captive: AgentId, tick: u64, src: Option<EventId>) {
    if !a
        .thoughts
        .refresh_about(ThoughtKind::Taken, Some(captive), tick, src)
    {
        a.thoughts
            .add_about(ThoughtKind::Taken, Some(captive), tick, src);
    }
}

/// How far from a community's home its table can stand and still count as theirs (OST-313).
pub const TABLE_REACH: i32 = 40;

/// OST-313: whether `who`'s community has a finished table within `TABLE_REACH` tiles of its
/// home (across the ground, any level).
fn community_has_a_table(w: &World, who: AgentId) -> bool {
    let Some(cid) = w
        .agents
        .iter()
        .find(|a| a.id == who)
        .and_then(|a| a.community)
    else {
        return false;
    };
    let Some(home) = w.communities.iter().find(|c| c.id == cid).map(|c| c.home) else {
        return false;
    };
    w.structures.iter().any(|t| {
        t.kind == crate::structures::StructureKind::Table
            && t.progress >= 1.0
            && (t.pos.x - home.x).abs().max((t.pos.y - home.y).abs()) <= TABLE_REACH
    })
}

fn add(w: &mut World, who: AgentId, kind: ThoughtKind, src: Option<crate::ids::EventId>) {
    let tick = w.meta.tick;
    if let Some(a) = w.agents.iter_mut().find(|a| a.id == who && a.alive) {
        a.thoughts.add(kind, tick, src);
    }
}

/// The arrival (#392, QA 2026-10-26; polarized #395): survivors came through the portal at
/// mood 0 and stress 0, as if nothing had happened. Each now carries a thought of it that
/// weighs on mood over the first days: three to four and a half days at roughly -0.4 to
/// -0.8, shorter and lighter the calmer (a calm of 1 shakes it in two and a half days),
/// heavier for the cautious, shorter for the easygoing; and a spike of stress at once,
/// highest in the least calm. The shock is polarized by temperament (#395): the least calm
/// are the panic tail and tip straight over their break threshold (in ten, one or two are
/// non-functional at first), while the most calm snap to the survival pole instead
/// (`survival_urge`). Every survivor also carries a dread of the missing, the rest of the
/// party, unaccounted for.
pub fn arrival_shock(a: &mut crate::agents::Agent, now: u64) {
    use crate::mind::Trait;
    let calm = a.genome.calm();
    // FIXLOG 2026-11-01, branch 482-cave-mouths: survival gains must not erase the first-day shock.
    let mut weight = -0.55 * (1.2 - 0.4 * calm);
    let mut days = 3.5 * (1.3 - 0.6 * calm);
    if a.traits.has(Trait::Cautious) {
        weight *= 1.2;
    }
    if a.traits.has(Trait::Easygoing) {
        days *= 0.8;
    }
    a.thoughts
        .add_shaped(ThoughtKind::Arrival, weight, days, now);
    // The rest of the party is not here (#395, FIXLOG 2026-11-01): seven of the ten
    // came through somewhere else, and that dread sits in the background of the first
    // days the way the shock does, easing as a standing thought eases.
    a.thoughts.add(ThoughtKind::Missing, now, None);
    // The shock is a spike of stress at the arrival, highest in the least calm, which then
    // eases as any stress does; the thought itself is left out of the hourly build (`step`),
    // or a whole party broke in the first days (a first try: 6 to 18 breaks a seed in ten
    // days against 0 to 2).
    a.stress = (a.stress + 0.05 + 0.15 * (1.0 - calm)).min(1.0);
    // The panic tail (#395, FIXLOG 2026-11-01): the least calm go straight over their
    // break threshold, and the first hourly `step` below breaks them — freaking out,
    // freezing, wandering off, refusing work — as the first hour of an abrupt stranding
    // does. The threshold is their own, the same one `step` breaks people at; the spike,
    // not the thought, does it, so the calmer are untouched (the whole party breaking was
    // tried for #392 and reverted).
    if calm <= PANIC_LINE {
        let threshold = threshold(a);
        a.stress = a.stress.max((threshold + 0.05).min(1.0));
    }
}

/// At or below this temperament a survivor is the panic tail of the arrival shock
/// (#395, FIXLOG 2026-11-01): the spike tips them over their break threshold at once.
/// About one or two of ten.
pub const PANIC_LINE: f32 = 0.15;

/// While the arrival is fresh, the things that keep them alive come first (#392): 1.5 on the
/// day they came through, falling to 1 as the arrival thought fades; the survival-snap pole
/// of the shock runs a third stronger again (#395, FIXLOG 2026-11-01). Read by
/// `decide::choose` as a multiplier on eating, foraging, getting warm and the work of
/// shelter and food, and as the divisor that puts leisure off while the shock is fresh.
pub fn survival_urge(a: &crate::agents::Agent, now: u64) -> f32 {
    // The snap pole is a feature of the shock, so it fades with it. Unscaled it was a
    // permanent 1.35x on survival work for the steadiest, long after the arrival, and it
    // outvoted dispositions in settled people's choices (FIXLOG 2026-11-02 #548).
    let fresh = a.thoughts.left(ThoughtKind::Arrival, now);
    let snap = if snap(a) { fresh } else { 0.0 };
    (1.0 + 0.5 * fresh) * (1.0 + SNAP * snap)
}

/// How much harder the survival-snap pole's urgency runs (#395).
pub const SNAP: f32 = 0.35;
/// At or above this temperament a survivor is the survival-snap pole of the party
/// (#395, FIXLOG 2026-11-01): composed enough to lock onto water, shelter, warmth and
/// food at once and drag the rest.
pub const SNAP_LINE: f32 = 0.85;

/// The survival-snap pole of the bootstrap shock (#395, FIXLOG 2026-11-01): the steadiest
/// of the party.
fn snap(a: &crate::agents::Agent) -> bool {
    a.genome.calm() >= SNAP_LINE
}

/// Hourly: standing thoughts from states, stress from mood, breaks from stress.
/// The share of the bad thoughts' gross weight that builds stress whatever the mood (#237).
pub const HARD_SHARE: f32 = 0.2;
/// The extra hourly stress ease from a markedly calmer person nearby (#395).
pub const STEADY: f32 = 0.002;
/// Throttle key for asking after the missing (#395, FIXLOG 2026-11-01), once a day per
/// person.
const WONDER_KEY: u32 = 0x7200_0000;

/// What a breakdown was over: the strongest hard feeling (fear, grief, anger, shame) at
/// 0.3 or more, with its object; else the heaviest bad thought; else a need near empty; else
/// nothing anyone can name. Read-only: it changes nothing about how a person breaks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cause {
    Feeling(crate::mind::feelings::FeelingKind, Subject),
    Thought(ThoughtKind, Subject),
    Need(&'static str),
    Unknown,
}

pub fn break_cause(a: &crate::agents::Agent, now: u64) -> Cause {
    use crate::mind::feelings::FeelingKind as F;
    let hard = a
        .feelings
        .list
        .iter()
        .filter(|f| matches!(f.kind, F::Fear | F::Grief | F::Anger | F::Shame) && f.strength >= 0.3)
        .max_by(|x, y| x.strength.total_cmp(&y.strength));
    if let Some(f) = hard {
        let subject = f.about.map_or(Subject::None, Subject::Person);
        return Cause::Feeling(f.kind, subject);
    }
    let heaviest = a
        .thoughts
        .list
        .iter()
        .filter(|t| t.weight < 0.0 && t.kind != ThoughtKind::Arrival && t.live(now))
        .min_by(|x, y| {
            a.thoughts
                .sum_of(x.kind, now)
                .total_cmp(&a.thoughts.sum_of(y.kind, now))
        });
    if let Some(t) = heaviest {
        return Cause::Thought(t.kind, Subject::None);
    }
    let n = &a.needs;
    let low = [
        (n.hunger, "hunger"),
        (n.thirst, "thirst"),
        (n.rest, "weariness"),
        (n.warmth, "cold"),
        (n.social, "loneliness"),
        (n.comfort, "discomfort"),
    ]
    .into_iter()
    .filter(|(v, _)| *v < 0.2)
    .min_by(|x, y| x.0.total_cmp(&y.0));
    match low {
        Some((_, name)) => Cause::Need(name),
        None => Cause::Unknown,
    }
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 900 {
        return;
    }
    let seed = w.meta.seed;
    // OST-502: a captive's kin hold `Taken` while they are away. Held thoughts are kept fresh
    // hourly, and kin who have been told since, or are back from a journey with the word, take
    // it up within the hour.
    let captives: std::collections::BTreeMap<AgentId, u64> = w
        .overworld
        .sites
        .iter()
        .flat_map(|s| s.captives.iter().copied())
        .collect();
    let new_taken: Vec<(AgentId, Vec<AgentId>)> = captives
        .iter()
        .map(|(&id, &since)| (id, captive_kin(w, id, since)))
        .collect();
    let n = w.agents.len();
    let mut breaks: Vec<usize> = Vec::new();
    for i in 0..n {
        if !w.agents[i].alive || w.agents[i].species != Species::Person {
            continue;
        }
        // A steadier presence nearby eases the strain (#395, FIXLOG 2026-11-01, the
        // calm side of contagion): while the arrival dread is still on them, an awake
        // person of notably more even temperament within a few tiles steadies them a
        // little, every hour they are there. It is a bootstrap phenomenon, so it ends
        // with the Missing thought and never touches worlds without an arrival.
        let steadied = {
            let me = &w.agents[i];
            let calm = me.genome.calm();
            me.thoughts.has(ThoughtKind::Missing)
                && w.agents.iter().any(|o| {
                    o.alive
                        && o.id != me.id
                        && o.species == Species::Person
                        && !o.activity.is_asleep()
                        && o.pos.z == me.pos.z
                        && o.pos.dist(me.pos) <= 8
                        && o.genome.calm() >= calm + 0.3
                })
        };
        let a = &mut w.agents[i];
        if a.thoughts.has(ThoughtKind::Taken) {
            let grieving: Vec<AgentId> = a
                .thoughts
                .list
                .iter()
                .filter(|t| t.kind == ThoughtKind::Taken && t.live(tick))
                .filter_map(|t| t.about)
                .collect();
            for c in grieving {
                if captives.contains_key(&c) {
                    a.thoughts
                        .refresh_about(ThoughtKind::Taken, Some(c), tick, None);
                } else {
                    a.thoughts.drop_about(ThoughtKind::Taken, Some(c));
                }
            }
        }
        for (c, kin) in &new_taken {
            if kin.contains(&a.id) {
                keep_taken(a, *c, tick, None);
            }
        }
        a.thoughts.prune(tick);
        if a.needs.hunger < 0.2 {
            a.thoughts.add(ThoughtKind::Hungry, tick, None);
        }
        // #879: a person dying of thirst read as content (mood fed only on hunger, rest,
        // social and comfort). Same gate as Hungry.
        if a.needs.thirst < 0.2 {
            a.thoughts.add(ThoughtKind::Thirsty, tick, None);
        }
        // OST-1101: awake and starved of company; clears once the need recovers.
        if a.needs.social < 0.2 && !a.activity.is_asleep() {
            a.thoughts.add(ThoughtKind::Lonely, tick, None);
        }
        // OST-477: what the wounds hurt, in bands, so a bad injury weighs more than a graze: from
        // 0.15 `Hurt`, from 0.4 `InPain`, from 0.7 `Agony`. It is the body's one agreed pain
        // (#1344) with treatment and tending easing it, so a dressed and tended small cut is not
        // felt at all, less what has thoughts of its own: an illness is `Sick` and not counted a
        // second time here, and a scar or a bad back is not a pain that comes and goes, so it
        // cannot hold a thought over someone for good. One pass holds one band: the other two
        // are cleared, so a hurt that eases or worsens is not carried twice.
        // scaffold: forces three fixed cut-offs and three fixed weights on everyone, so mood jumps
        // at each line; to be replaced by a weight that follows the pain itself.
        let pain = a.body.wound_pain(tick, a.tended_until);
        let band = if pain >= 0.7 {
            Some(ThoughtKind::Agony)
        } else if pain >= 0.4 {
            Some(ThoughtKind::InPain)
        } else if pain >= 0.15 {
            Some(ThoughtKind::Hurt)
        } else {
            None
        };
        if let Some(kind) = band {
            a.thoughts.list.retain(|t| {
                t.kind == kind
                    || !matches!(
                        t.kind,
                        ThoughtKind::Hurt | ThoughtKind::InPain | ThoughtKind::Agony
                    )
            });
            a.thoughts.add(kind, tick, None);
        }
        if a.body.ill() >= 0.3 {
            a.thoughts.add(ThoughtKind::Sick, tick, None);
        }
        // Stress builds from hardship (the bad thoughts, hunger, pain) and eases with calm
        // and a good mood; a run of bad days breaks people, one bad day does not.
        // #237: stress builds from the net of what a person carries, the good offsetting the
        // bad, plus a fifth of the bad on its own (a hard thing still weighs on a good day).
        // From the gross bad alone, a contented village broke once a head every four days:
        // the build always beat the ease, and someone sleeping rough carried it for good.
        // OST-209: a stack counts here as it does in the net, not as that many troubles.
        let gross: f32 = a
            .thoughts
            .list
            .iter()
            .enumerate()
            .filter(|(_, t)| {
                t.weight < 0.0 && !matches!(t.kind, ThoughtKind::Arrival | ThoughtKind::Broke)
            })
            .map(|(i, t)| -t.weight * a.thoughts.share(i, tick))
            .sum::<f32>();
        // The arrival's stress came all at once (`arrival_shock`); its thought weighs on mood.
        // OST-241: the `Broke` thought weighs on mood only; as stress it would feed the next break.
        // OST-210: routine good thoughts offset trouble here in full, however ordinary mood finds
        // them; worn off, a contented person with one daily quarrel broke every few days.
        let net = a.thoughts.sum_unworn(tick)
            - a.thoughts.sum_of(ThoughtKind::Arrival, tick)
            - a.thoughts.sum_of(ThoughtKind::Broke, tick);
        let hardship: f32 = ((-net).max(0.0) + HARD_SHARE * gross).min(2.0);
        let calm = a.genome.calm();
        let build = hardship * 0.03 * (1.3 - calm);
        // OST-210: by mood with nothing worn off, as the build above reads the thoughts.
        let spirits = crate::systems::needs::mood_unworn(a, tick).max(0.0);
        let ease = 0.005 * (0.5 + calm) * (1.0 + spirits) + if steadied { STEADY } else { 0.0 };
        a.stress = (a.stress + build - ease).clamp(0.0, 1.0);
        let threshold = threshold(a);
        let child = a.is_child(tick);
        let rested = a.last_break == 0 || tick - a.last_break > TICKS_PER_DAY * 2;
        // Someone lying hurt can't storm off, smash things or walk out (#198).
        let down = matches!(a.activity, Activity::Down { .. });
        if a.stress >= threshold && rested && !child && !down {
            breaks.push(i);
        }
    }
    for i in breaks {
        let mut r = stream(
            seed,
            &[purpose::AGENT_SOCIAL, 0xB4EA, w.agents[i].id.0 as u64, tick],
        );
        let who = w.agents[i].id;
        let here = w.agents[i].pos;
        // OST-549: what the person feels leans the kind. Read once; the same value explains the
        // break below.
        let cause = break_cause(&w.agents[i], tick);
        // Anger about someone close by and awake points the break at them.
        let angry_at = match cause {
            Cause::Feeling(crate::mind::feelings::FeelingKind::Anger, Subject::Person(x)) => w
                .agents
                .iter()
                .find(|o| {
                    o.id == x
                        && o.alive
                        && o.species == Species::Person
                        && o.pos.dist(here) <= 8
                        && o.pos.z == here.z
                        && !o.activity.is_asleep()
                })
                .map(|o| o.id),
            _ => None,
        };
        // Someone nearby they think little of makes it a fight; otherwise temperament picks.
        let target = w
            .agents
            .iter()
            .filter(|o| {
                o.alive
                    && o.id != who
                    && o.species == Species::Person
                    && o.pos.dist(here) <= 8
                    && o.pos.z == here.z
                    && !o.activity.is_asleep()
            })
            .filter(|o| w.agents[i].opinion_of(o.id) < -0.2)
            .map(|o| o.id)
            .next();
        let target = angry_at.or(target);
        let roll: f32 = r.gen();
        let industrious = w.agents[i].traits.has(crate::mind::Trait::Industrious);
        let solitary = w.agents[i].traits.has(crate::mind::Trait::Solitary);
        let kind = if let Some(t) = target {
            // Whether a break turns on someone depends in part on what they learned about force;
            // one who holds firmly that you never raise a hand does not (P11: the restless dead
            // add to strain, and a village of the gentle came to blows in the threats gates).
            let lean = w.agents[i]
                .beliefs
                .lean(crate::mind::beliefs::Topic::Violence);
            let fight = if lean <= -0.6 {
                0.0
            } else {
                let base = 0.6
                    * w.agents[i]
                        .beliefs
                        .weight(crate::mind::beliefs::Topic::Violence, 1.0);
                // OST-549: fury at someone right there makes a fight three times as likely.
                if angry_at == Some(t) {
                    (base * 3.0).min(1.0)
                } else {
                    base
                }
            };
            if roll < fight {
                Break::Fight(t)
            } else {
                Break::Tantrum
            }
        } else {
            // #332: a bag of ways to break, weighted by who they are, and each person leaning
            // to one way of their own (by who they are, so the same person breaks alike).
            let a = &w.agents[i];
            let t = |x| a.traits.has(x);
            use crate::mind::Trait as T;
            let food_near = w.items.iter().any(|it| binge_reach(w, i, it));
            let lonely = a.relationships.values().all(|r| r.opinion < 0.3);
            let violent = a.beliefs.lean(crate::mind::beliefs::Topic::Violence) > 0.4;
            // One who came through within the day has nowhere to walk out to (#395,
            // FIXLOG 2026-11-01: the panic tail of the arrival breaks into wandering,
            // withdrawal or a daze, not out of the valley for good).
            let arrived_today = tick.saturating_sub(a.came) < TICKS_PER_DAY;
            let mut wt = [
                3.0 + if industrious { 2.0 } else { 0.0 },        // tantrum
                3.0,                                              // withdraw
                2.0 + if solitary { 3.0 } else { 0.0 },           // wander
                1.0 + if t(T::Gourmet) { 3.0 } else { 0.0 },      // binge
                1.0 + if t(T::Cautious) { 2.0 } else { 0.0 },     // daze
                if lonely && !arrived_today { 0.6 } else { 0.0 }, // walk out
                if violent { 0.4 } else { 0.0 },                  // fire
            ];
            let own = (a.id.0 as usize).wrapping_mul(2_654_435_761) % 5;
            wt[own] += 3.0;
            // OST-549: the feeling behind the break weights its kind (with no cause the bag is
            // untouched, so the same rolls pick the same kinds as before).
            {
                use crate::mind::feelings::FeelingKind as F;
                match cause {
                    Cause::Feeling(F::Anger, _) => wt[0] *= 2.0,
                    Cause::Feeling(F::Grief, Subject::Person(_)) => {
                        // Grief takes most of the bag: a daze, in the nine breaks out of fifteen.
                        let rest: f32 = wt.iter().sum::<f32>() - wt[4];
                        wt[4] = wt[4].max(1.5 * rest);
                    }
                    Cause::Feeling(F::Shame, _) => {
                        wt[1] *= 2.0;
                        wt[5] *= 2.0;
                    }
                    // A hungry person binges only where there is something to eat within the six
                    // tiles a binge reaches; a binge with nothing there would fill them for free.
                    Cause::Need("hunger") if food_near => wt[3] *= 3.0,
                    _ => {}
                }
            }
            let total: f32 = wt.iter().sum();
            let mut x = roll * total;
            let mut k = 0;
            while k < wt.len() - 1 && x >= wt[k] {
                x -= wt[k];
                k += 1;
            }
            match k {
                0 => Break::Tantrum,
                1 => Break::Withdraw,
                2 => Break::Wander,
                3 => Break::Binge,
                4 => Break::Daze,
                // Someone who should be in a bed being looked after (illness from 0.4, a wound
                // that needs tending or has gone bad) does not walk out of the valley when the
                // bag lands on it: they withdraw, as a person in that state would (OST-477).
                // scaffold: forces the one outcome whatever the person's fear, ties or will; to be
                // replaced by needing care lowering how likely walking out is in the draw.
                5 if a.body.needs_care() => Break::Withdraw,
                5 => Break::WalkOut,
                _ => Break::Firestart,
            }
        };
        let label = match kind {
            Break::Tantrum => "a tantrum",
            Break::Withdraw => "withdrawal",
            Break::Wander => "wandering off",
            Break::Fight(_) => "a fight",
            Break::Binge => "a binge",
            Break::Daze => "a daze",
            Break::WalkOut => "walking out",
            Break::Firestart => "setting a fire",
        };
        let explanation = match cause {
            Cause::Feeling(k, Subject::Person(about)) => BreakExplanation::Known {
                about: Some(about),
                cause: k.word().to_string(),
            },
            Cause::Feeling(k, _) => BreakExplanation::Known {
                about: None,
                cause: format!("from {}", k.word()),
            },
            Cause::Thought(k, _) => BreakExplanation::Known {
                about: None,
                cause: format!("because they were {}", k.label()),
            },
            Cause::Need(n) => BreakExplanation::Known {
                about: None,
                cause: format!("from {n}"),
            },
            Cause::Unknown => BreakExplanation::Unknown,
        };
        // OST-323: the stress the break came at sets how long a daze lasts.
        let stress_at_break = w.agents[i].stress;
        {
            let a = &mut w.agents[i];
            a.stress = 0.15;
            a.last_break = tick;
            // OST-241: a direct mood write was rebuilt away a game-minute later; the cost is
            // now the `Broke` thought added with the event below (see docs/history/FIXLOG.md).
        }
        // Whatever they were carrying for a job goes down where they stand, or the job's
        // materials would be in their hands for ever.
        for it in w.items.iter_mut() {
            if it.place == crate::items::ItemPlace::Carried(who) && !it.kind.is_food() {
                crate::legend::lay_down(it, here, tick);
            }
        }
        let eid = w.events.push(
            tick,
            Some(here),
            Severity::Major,
            EventKind::Broke {
                agent: who,
                kind: label.into(),
                // Do not consume a second event ID: some simulation draws use event IDs.
                explanation: Some(explanation),
            },
        );
        w.agents[i].remember(tick, MemKind::Hardship, Subject::None, -0.6, 0.8, Some(eid));
        w.agents[i]
            .thoughts
            .add(ThoughtKind::Broke, tick, Some(eid));
        match kind {
            Break::Tantrum => {
                // OST-226: anger at someone takes the tantrum to their things, on foot; with
                // nothing of theirs to go for, or no way there, it is what is nearest.
                let aim = match cause {
                    Cause::Feeling(
                        crate::mind::feelings::FeelingKind::Anger,
                        Subject::Person(x),
                    ) => aim_at(w, x).map(|at| (at, x)),
                    _ => None,
                };
                let mut walking = false;
                if let Some((at, over)) = aim {
                    w.reservations.release_all(who);
                    w.agents[i].path.clear();
                    let walk = Activity::Going {
                        to: at,
                        then: Box::new(Activity::Smashing { at, over }),
                    };
                    // As for a grief daze, check whether the walk actually started.
                    crate::systems::decide::commit(w, i, walk);
                    walking = matches!(w.agents[i].activity, Activity::Going { .. });
                }
                if !walking {
                    smash(w, i, None);
                }
            }
            Break::Binge => {
                // Everything to eat within six tiles, up to four helpings.
                let mut left = 4u32;
                let near: Vec<(crate::ids::ItemId, u32)> = w
                    .items
                    .iter()
                    .filter(|it| binge_reach(w, i, it))
                    .map(|it| (it.id, it.count))
                    .collect();
                for (id, n) in near {
                    if left == 0 {
                        break;
                    }
                    let k = n.min(left);
                    w.consume_item(id, k, "eaten in a binge");
                    left -= k;
                }
                w.agents[i].needs.hunger = 1.0;
                w.reservations.release_all(who);
                super::work::interrupt_cargo(w, i);
                w.agents[i].activity = Activity::Staying {
                    why: Stay::Sulking,
                    ticks_left: TICKS_PER_HOUR as u32,
                };
                w.agents[i].activity_ticks = 0;
                w.agents[i].path.clear();
            }
            Break::Daze => {
                w.reservations.release_all(who);
                w.agents[i].withdrawn_until = tick + 2 * TICKS_PER_DAY;
                // OST-323: two to six game-hours (more for more stress), not a whole day and night
                // awake on one spot; a daze that starts at night lasts an hour, then they sleep.
                // See docs/history/FIXLOG.md.
                let jitter: i64 = r.gen_range(-600..=600);
                let mut left = 2_400 + (stress_at_break.clamp(0.0, 1.0) * 4_800.0) as i64 + jitter;
                if w.agents[i].rest_time_at(tick) {
                    left = left.min(TICKS_PER_HOUR as i64);
                }
                let left = left.max(TICKS_PER_HOUR as i64) as u32;
                // OST-550: a daze of grief for someone they have lost is spent at their grave, if
                // they know where that is (#1819); otherwise it is spent in place.
                let grave = match &cause {
                    Cause::Feeling(
                        crate::mind::feelings::FeelingKind::Grief,
                        Subject::Person(d),
                    ) if w.agents[i].bereaved.iter().any(|b| b.who == *d) => {
                        crate::accounts::knows_grave_of(w, &w.agents[i], *d).map(|g| g.at)
                    }
                    _ => None,
                };
                w.agents[i].activity_ticks = 0;
                w.agents[i].path.clear();
                let mut walking = false;
                if let Some(at) = grave {
                    // A failed route must leave the full daze in place. Check the
                    // walk itself, independent of how the route failure is labelled.
                    let walk = Activity::Going {
                        to: at,
                        then: Box::new(Activity::Mourning {
                            at,
                            ticks_left: left,
                        }),
                    };
                    crate::systems::decide::commit(w, i, walk);
                    walking = matches!(w.agents[i].activity, Activity::Going { .. });
                }
                // Without a grave or a route to it, the full daze is spent here.
                if !walking {
                    super::work::interrupt_cargo(w, i);
                    w.agents[i].activity = Activity::Staying {
                        ticks_left: left,
                        why: Stay::Dazed,
                    };
                }
            }
            Break::WalkOut => {
                // Nobody holds them here: out of the valley, for good (society::leavers).
                w.reservations.release_all(who);
                w.leave_community(i);
                w.agents[i].leaving = true;
            }
            Break::Firestart => {
                let name = w.agents[i].name.clone();
                let spot = (1..=4)
                    .flat_map(|r| [(r, 0), (-r, 0), (0, r), (0, -r)].into_iter())
                    .map(|(dx, dy)| here.offset(dx, dy, 0))
                    .find(|p| crate::systems::hazards::fuel_at(w, *p) > 0);
                if let Some(p) = spot {
                    // #404 (2026-10-27 fix-404-feuds): one of the gravest offences, judged.
                    if w.ignite(p, &format!("set by {name} in a rage")) {
                        crate::justice::offence(w, i, None, crate::justice::ARSON, p);
                    }
                }
                w.reservations.release_all(who);
                super::work::interrupt_cargo(w, i);
                w.agents[i].activity = Activity::Staying {
                    why: Stay::Sulking,
                    ticks_left: TICKS_PER_HOUR as u32,
                };
                w.agents[i].activity_ticks = 0;
            }
            Break::Withdraw => {
                w.reservations.release_all(who);
                w.agents[i].withdrawn_until = tick + TICKS_PER_DAY;
                super::work::interrupt_cargo(w, i);
                w.agents[i].activity = Activity::Staying {
                    why: Stay::Withdrawn,
                    ticks_left: TICKS_PER_HOUR as u32 * 2,
                };
                w.agents[i].activity_ticks = 0;
                w.agents[i].path.clear();
            }
            Break::Wander => {
                super::work::interrupt_cargo(w, i);
                w.reservations.release_all(who);
                w.agents[i].withdrawn_until = tick + TICKS_PER_DAY;
                // Somewhere far from everyone.
                let g = &w.grid;
                let far = crate::ids::TilePos::new(
                    (here.x + r.gen_range(-30..=30)).clamp(2, g.width - 3),
                    (here.y + r.gen_range(-30..=30)).clamp(2, g.height - 3),
                    here.z,
                );
                let far = g.surface(far.x, far.y);
                if g.walkable(far) && w.path_agent_to(i, far) {
                    w.agents[i].activity = Activity::Wandering { to: far };
                } else {
                    w.agents[i].activity = Activity::Staying {
                        why: Stay::Withdrawn,
                        ticks_left: TICKS_PER_HOUR as u32 * 2,
                    };
                }
                w.agents[i].activity_ticks = 0;
            }
            Break::Fight(t) => fight(w, i, t, Some(eid), &mut r),
        }
    }
    // While the missing are still out there, the party is heard asking after them
    // (#395, FIXLOG 2026-11-01): a named "where are they", once a day per person, for
    // the chronicle the viewer reads. The dread itself is the `Missing` thought, seeded
    // at the arrival and decaying away with these first days; only community members ask
    // aloud.
    let lost: Vec<String> = w
        .survivor_pool
        .iter()
        .filter(|s| {
            matches!(
                s.state,
                crate::opening::SurvivorState::Lost { found: false, .. }
            )
        })
        .map(|s| crate::opening::slot_name(w.meta.seed, s.index, s.rerolls))
        .collect();
    if !lost.is_empty() || w.meta.crossing.is_some() {
        let askers: Vec<AgentId> = w
            .agents
            .iter()
            .filter(|a| {
                a.alive
                    && a.species == Species::Person
                    && a.community.is_some()
                    && a.thoughts.has(ThoughtKind::Missing)
                    && a.work_cooldowns.get(&WONDER_KEY).is_none_or(|t| *t <= tick)
            })
            .map(|a| a.id)
            .collect();
        for id in askers {
            let pos = w.agents.iter().find(|a| a.id == id).map(|a| a.pos);
            let personal;
            let who = if let Some(c) = &w.meta.crossing {
                let slots: Vec<_> = c.unresolved(id).collect();
                if slots.is_empty() || !c.is_founder(id) {
                    continue;
                }
                let slot = slots[id.0 as usize % slots.len()];
                let Some(s) = w.survivor_pool.iter().find(|s| s.index == slot) else {
                    continue;
                };
                personal = crate::opening::slot_name(w.meta.seed, slot, s.rerolls);
                &personal
            } else {
                &lost[id.0 as usize % lost.len()]
            };
            w.events.push(
                tick,
                pos,
                Severity::Minor,
                EventKind::Chose {
                    agent: id,
                    what: format!("wondered where {who} is"),
                    because: "the rest of the party is not here".into(),
                },
            );
            if let Some(a) = w.agents.iter_mut().find(|a| a.id == id) {
                a.work_cooldowns.insert(WONDER_KEY, tick + TICKS_PER_DAY);
            }
        }
    }
}

/// `i` starts a fight with `t` (C77: an offence, judged in the evening): both are bruised and
/// think the worse of each other. A break that turns on someone, or a quarrel between two who
/// bear each other ill will that comes to blows (systems/act.rs, #404).
pub fn fight(
    w: &mut World,
    i: usize,
    t: AgentId,
    eid: Option<crate::ids::EventId>,
    r: &mut impl Rng,
) {
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let here = w.agents[i].pos;
    crate::justice::offence(w, i, Some(t), "starting a fight", here);
    if let Some(j) = w.agents.iter().position(|o| o.id == t) {
        for (x, y) in [(i, j), (j, i)] {
            let other = w.agents[y].id;
            w.agents[x].relate(other, -0.3, 0.1, tick);
            w.agents[x].remember(
                tick,
                MemKind::Company,
                Subject::Person(other),
                -0.8,
                0.9,
                eid,
            );
            struck(w, y, x, r);
        }
        w.reservations.release_all(who);
        w.reservations.release_all(t);
        for k in [i, j] {
            if matches!(w.agents[k].activity, Activity::Down { .. }) {
                continue;
            }
            super::work::interrupt_cargo(w, k);
            w.agents[k].activity = Activity::Staying {
                why: Stay::CatchingBreath,
                ticks_left: TICKS_PER_HOUR as u32 / 2,
            };
            w.agents[k].activity_ticks = 0;
            w.agents[k].path.clear();
        }
        w.events.push(
            tick,
            Some(here),
            Severity::Major,
            EventKind::Fought { a: who, b: t },
        );
    }
}

/// `y` strikes `x` in a fight between people of the valley. Mostly a bruise; now and then a
/// cut from whatever is to hand or a broken bone; a spear if `y` carries one and holds that
/// force settles things. A blow on a part already hurt goes deeper (as `combat::blow`, #402).
/// The wound names who struck it and that it was struck in anger (#404): a death or a lost limb
/// from it is a killing or a maiming (health.rs, `justice::struck_down`).
fn struck(w: &mut World, y: usize, x: usize, r: &mut impl Rng) {
    // scaffold: forces unarmed fight wound kind: roll < 0.8 bruise, < 0.95 cut, else break.
    use crate::body::{Part, WoundKind};
    let by = w.agents[y].id;
    let before = w.agents[x].body.wounds.len();
    let armed = crate::systems::arms::edge(w, y).is_some()
        && w.agents[y]
            .beliefs
            .lean(crate::mind::beliefs::Topic::Violence)
            > 0.4;
    if armed {
        crate::systems::combat::blow(w, y, x, r, "in a fight");
    } else {
        let part = [Part::HEAD, Part::TORSO, Part::ARM_L, Part::ARM_R][r.gen_range(0..4)];
        let roll: f32 = r.gen();
        let (kind, sev, bleeding) = if roll < 0.8 {
            (WoundKind::Bruise, 0.15 + r.gen::<f32>() * 0.2, 0.0)
        } else if roll < 0.95 {
            (WoundKind::Cut, 0.2 + r.gen::<f32>() * 0.3, 0.1)
        } else {
            (WoundKind::Break, 0.4 + r.gen::<f32>() * 0.2, 0.0)
        };
        let open: f32 = w.agents[x]
            .body
            .wounds
            .iter()
            .filter(|wd| wd.part == part)
            .map(|wd| wd.severity)
            .sum();
        crate::systems::health::wound(
            w,
            x,
            part,
            kind,
            sev + 0.5 * open,
            bleeding,
            "in a fight",
            Some(by),
        );
    }
    if w.agents[x].body.wounds.len() > before {
        if let Some(wd) = w.agents[x].body.wounds.last_mut() {
            wd.in_anger = true;
        }
    }
}

/// How far from their bed, or from where they were, a tantrum over someone reaches (OST-226).
const AIM_REACH: i32 = 3;

/// How far a tantrum aimed at nobody reaches from where it breaks out.
const TANTRUM_REACH: i32 = 6;

/// The one a tantrum can be over (OST-226): a living person of the valley who is here, not a
/// beast, not one of a band of outsiders, not the dead or the gone.
fn resented(w: &World, x: AgentId) -> Option<&Agent> {
    w.agents
        .iter()
        .find(|o| o.id == x && o.alive && o.species == Species::Person && o.band.is_none())
}

/// The first of the nearest finished, breakable pieces within `reach` of `from`, same level.
fn nearest_breakable(w: &World, from: TilePos, reach: i32) -> Option<&Structure> {
    w.structures
        .iter()
        .filter(|s| {
            s.pos.dist(from) <= reach
                && s.pos.z == from.z
                && s.progress >= 1.0
                && s.kind.breakable_in_anger()
        })
        .min_by_key(|s| s.pos.dist(from))
}

/// Where a tantrum over `x` is taken (OST-226): the bed they last slept in, if it still
/// stands, or else where they are. `None` when there is nothing there to break.
fn aim_at(w: &World, x: AgentId) -> Option<TilePos> {
    let o = resented(w, x)?;
    let at = o
        .last_bed
        .and_then(|bed| w.structures.iter().find(|s| s.id == bed))
        .map_or(o.pos, |s| s.pos);
    nearest_breakable(w, at, AIM_REACH).map(|_| at)
}

/// The tantrum of `i` lands. `aim` is the place and the person it was taken to (OST-226): a
/// piece there goes, and they are the one wronged. With no aim, or nothing left to aim at, the
/// nearest piece to where `i` stands goes. Then `i` stands about for an hour.
pub(crate) fn smash(w: &mut World, i: usize, aim: Option<(TilePos, AgentId)>) {
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let aimed = aim
        .filter(|&(_, x)| resented(w, x).is_some())
        .and_then(|(at, x)| nearest_breakable(w, at, AIM_REACH).map(|s| (s, Some(x))));
    let found = aimed
        .or_else(|| nearest_breakable(w, w.agents[i].pos, TANTRUM_REACH).map(|s| (s, None)))
        .map(|(s, over)| (s.id, s.kind, s.pos, s.owner, over));
    if let Some((sid, skind, spos, sowner, over)) = found {
        w.structures.retain(|s| s.id != sid);
        let label = skind.noun();
        // #1791: an owner who is not the breaker, and saw it, is wronged by it, not
        // just a stranger finding wreckage; the thing is named theirs.
        let owner_ix = sowner
            .filter(|&o| o != who)
            .and_then(|o| w.agents.iter().position(|a| a.id == o));
        let what = match owner_ix {
            Some(oi) => format!("{}'s {}", w.agents[oi].name, label),
            None => label.to_owned(),
        };
        let eid = w.events.push(
            tick,
            Some(spos),
            Severity::Notable,
            EventKind::FurnitureBroken { agent: who, what },
        );
        let victim = owner_ix.filter(|&oi| {
            // The same `seen` test `offence` applies for an unnamed accuser:
            // alive, awake, same z, within 8 tiles of the breaking.
            let o = &w.agents[oi];
            o.alive && o.pos.z == spos.z && o.pos.dist(spos) <= 8 && !o.activity.is_asleep()
        });
        if let Some(oi) = victim {
            w.agents[oi].relate(who, -0.2, 0.0, tick);
            w.agents[oi].remember(
                tick,
                MemKind::Hardship,
                Subject::Person(who),
                -0.5,
                0.8,
                Some(eid),
            );
        }
        // OST-226: the one it was over carries it, whether or not they saw it happen.
        if let Some(o) = over.and_then(|x| w.agents.iter_mut().find(|a| a.id == x)) {
            o.relate(who, -0.1, 0.0, tick);
            o.remember(
                tick,
                MemKind::Company,
                Subject::Person(who),
                -0.6,
                0.8,
                Some(eid),
            );
        }
        crate::justice::offence(
            w,
            i,
            over.or(victim.map(|oi| w.agents[oi].id)),
            &format!("breaking the {label}"),
            spos,
        );
    }
    w.reservations.release_all(who);
    super::work::interrupt_cargo(w, i);
    w.agents[i].activity = Activity::Staying {
        why: Stay::Sulking,
        ticks_left: TICKS_PER_HOUR as u32,
    };
    w.agents[i].activity_ticks = 0;
    w.agents[i].path.clear();
}

enum Break {
    Tantrum,
    Withdraw,
    Wander,
    Fight(AgentId),
    /// #332: eats whatever food lies near.
    Binge,
    /// #332: sits staring for a day, work let go.
    Daze,
    /// #332: one with nobody close walks out of the valley for good.
    WalkOut,
    /// #332: one who holds that force settles things sets something alight.
    Firestart,
}

/// The stress at which this person breaks: the calmer, the higher.
pub fn threshold(a: &Agent) -> f32 {
    0.55 + a.genome.calm() * 0.35
}

/// Food a breaking person can binge on (W1122): lying within six tiles AND something they see
/// now or remember lying there (or at their feet). Food behind a wall they never looked past
/// is not food they know of, so it neither raises the weight nor is eaten.
fn binge_reach(w: &World, i: usize, it: &crate::items::Item) -> bool {
    let a = &w.agents[i];
    let crate::items::ItemPlace::Ground(p) = it.place else {
        return false;
    };
    if !it.kind.is_food() || p.dist(a.pos) > 6 {
        return false;
    }
    p.dist(a.pos) <= 1
        || (crate::mind::perception::has_sight(a)
            && crate::mind::perception::can_see(&w.grid, a.pos, p))
        || a.knowledge
            .get(crate::mind::Known::Item(it.id))
            .is_some_and(|b| b.pos.dist(p) <= 1)
}
