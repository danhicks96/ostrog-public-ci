//! Where lasting fears come from (OST-347, #525); the fears themselves are `mind::fears`. Read
//! after `flush` from the tick's recorded events, every fear from one of them. This slice
//! (OST-350, #104) reads one source: a fall through the ice, feared by whoever lived through it
//! and by whoever was awake and in sight of the water when it happened. A fear held weighs
//! the choice of the feared work (`lean`, OST-351, #120, D107): an ice-fishing order is taken
//! less by one who fears the ice, unless they are starving (rule 7).

use crate::agents::Agent;
use crate::events::{Event, EventKind, Severity};
use crate::ids::{AgentId, TilePos};
use crate::mind::fears::{FearOf, Formed};
use crate::work::{Designation, DesignationId, DesignationKind};
use crate::World;

/// How far off a fall through the ice is seen, in tiles.
pub const ICE_SEEN_WITHIN: i32 = 12;
/// Strength of a fear of the ice in one who went through it and climbed out.
pub const ICE_SURVIVED: f32 = 0.7;
/// In one who saw someone drown through it.
pub const ICE_SEEN_DROWN: f32 = 0.5;
/// In one who saw someone go through it and climb out.
pub const ICE_SEEN_FALL: f32 = 0.3;
/// Added when the one who fell was kin, or held dearer than `DEAR`.
pub const ICE_SEEN_DEAR: f32 = 0.2;
pub const DEAR: f32 = 0.5;

pub fn observe(w: &mut World) {
    let evs: Vec<Event> = w
        .last_events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::WentThroughIce { .. }))
        .cloned()
        .collect();
    for e in &evs {
        if let EventKind::WentThroughIce {
            agent,
            at,
            survived,
        } = e.kind
        {
            through_ice(w, e, agent, at, survived);
        }
    }
}

/// `who` went through the ice at the water tile `at`. Those who saw it are read at the water,
/// not where the faller stood; the faller is never among them, and a drowned faller, dead by
/// now, fears nothing.
fn through_ice(w: &mut World, e: &Event, who: AgentId, at: TilePos, survived: bool) {
    let mut gains: Vec<(usize, f32)> = Vec::new();
    if survived {
        if let Some(i) = w.agents.iter().position(|a| a.id == who && a.alive) {
            gains.push((i, ICE_SURVIVED));
        }
    }
    let base = if survived {
        ICE_SEEN_FALL
    } else {
        ICE_SEEN_DROWN
    };
    let family = crate::feuds::kin(w, who);
    for k in crate::mind::perception::witnesses(w, at, ICE_SEEN_WITHIN, false) {
        let a = &w.agents[k];
        if a.id == who {
            continue;
        }
        let dear = family.contains(&a.id) || a.opinion_of(who) > DEAR;
        gains.push((k, base + if dear { ICE_SEEN_DEAR } else { 0.0 }));
    }
    for (k, s) in gains {
        let s = s * temper(&w.agents[k]);
        let a = &mut w.agents[k];
        if a.fears.form(FearOf::Ice, s, e.tick, e.id) == Formed::New {
            let (id, pos) = (a.id, a.pos);
            w.events.push(
                w.meta.tick,
                Some(pos),
                Severity::Minor,
                EventKind::CameToFear {
                    agent: id,
                    of: FearOf::Ice,
                },
            );
        }
    }
}

/// How a person's temperament takes a fright: times (0.6 + caution), and 1.2 more when their
/// cheer is below 0.3. Core dispositions, not the mood of the moment; middling in an old save.
pub fn temper(a: &crate::agents::Agent) -> f32 {
    let d = a.dispositions.unwrap_or_default();
    (0.6 + d.caution.clamp(0.0, 1.0)) * if d.cheerfulness < 0.3 { 1.2 } else { 1.0 }
}

/// How much a full fear of the ice (strength 1) takes off the weight of an ice-fishing order
/// (OST-351, D107, D144): the order weighs `1 - FEAR_WEIGHT * strength`, never under
/// `FEAR_FLOOR`, which a fear of 0.61 or more reaches.
pub const FEAR_WEIGHT: f32 = 1.15;
/// The least a fear leaves of an order's weight: a fear holds back, it never forbids.
pub const FEAR_FLOOR: f32 = 0.3;
/// Below this hunger (`needs.hunger`, 1 fed, 0 starving) and with the stores under
/// `STARVING_DAYS`, a fear weighs nothing (rule 7, D56).
pub const STARVING_HUNGER: f32 = 0.3;
/// The community's food days under which the hungry go whatever they fear (rule 7).
pub const STARVING_DAYS: f32 = 1.0;

/// Whether `a` is starving with nothing in the stores to eat: hunger under `STARVING_HUNGER`
/// and their community's food days (`settlement::food_days`) under `STARVING_DAYS`, or no
/// stores known at all. Then no fear holds them back from the work that feeds them (rule 7).
pub fn starving(a: &Agent, food_days: Option<f32>) -> bool {
    a.needs.hunger < STARVING_HUNGER && food_days.is_none_or(|d| d < STARVING_DAYS)
}

/// Whether the order `did` is ice fishing: a `Fish` order at water that is ice now
/// (`fish::is_ice`).
pub fn ice_fishing(w: &World, did: DesignationId) -> bool {
    w.designations
        .iter()
        .find(|d| d.id == did)
        .is_some_and(|d| on_ice(w, d))
}

fn on_ice(w: &World, d: &Designation) -> bool {
    matches!(d.kind, DesignationKind::Fish) && crate::fish::is_ice(w, d.pos)
}

/// Look up a single order by ID. Scoring already has the order in hand.
pub fn lean(w: &World, a: &Agent, did: DesignationId, food_days: Option<f32>) -> f32 {
    w.designations
        .iter()
        .find(|d| d.id == did)
        .map_or(1.0, |d| lean_for_order(w, a, d, food_days))
}

/// What a fear does to the weight of the current order (OST-351, D107).
/// No search of the queue here, even for an unrelated job.
pub(crate) fn lean_for_order(w: &World, a: &Agent, d: &Designation, food_days: Option<f32>) -> f32 {
    if !matches!(d.kind, DesignationKind::Fish) {
        return 1.0;
    }
    let ice = a.fears.strength(FearOf::Ice);
    if ice <= 0.0 || starving(a, food_days) || !crate::fish::is_ice(w, d.pos) {
        return 1.0;
    }
    (1.0 - FEAR_WEIGHT * ice).clamp(FEAR_FLOOR, 1.0)
}

/// OST-352 (#123): a fear passes person to person, told in talk or taken up by a child. Only a
/// fear of a kind or of a place is passed; a fear of one person travels as an opinion
/// (`social::gossip`), not as a fear.
fn passable(of: FearOf) -> bool {
    !matches!(of, FearOf::Person(_))
}

/// The least a teller must fear a thing to tell it.
pub const TELL_AT: f32 = 0.5;
/// A told fear is the teller's strength times this, times the listener's trust in them (at
/// most 1): under `TELL_AT`, so a fear that was told is not told on again.
pub const TOLD_SHARE: f32 = 0.45;
/// The trust (`mind::telling::trust`) a listener must place in a teller to take up a fear from
/// their word: more than a plant warning asks (`telling::BELIEVE`), so a stranger's dread is
/// not taken up by anyone, however communal (a stranger is believed at 0.6 at most).
pub const FEAR_TRUST: f32 = 0.65;

/// `a` tells `b`, in talk, of the strongest thing `a` fears at `TELL_AT` or more that `b` would
/// fear the more for hearing it (the earlier held on a tie). `b` takes it up at `TOLD_SHARE` x
/// the teller's strength x trust, never more than the teller's, and pointing at the harm the
/// teller feared. Nothing passes when the teller is unwilling (`telling::willing`), the two
/// families are at feud (a warm teller's word is not taken across one either), or the listener
/// does not trust the teller to `FEAR_TRUST`. No rng.
pub fn told(w: &mut World, a: AgentId, b: AgentId) {
    let idx = |id: AgentId| w.agents.iter().position(|x| x.id == id && x.alive);
    let (Some(ai), Some(bi)) = (idx(a), idx(b)) else {
        return;
    };
    if w.agents[ai].fears.is_empty() || crate::feuds::across(w, a, b) {
        return;
    }
    if !crate::mind::telling::willing(&w.agents[ai], b, false) {
        return;
    }
    let trust = crate::mind::telling::trust(&w.agents[bi], a);
    if trust < FEAR_TRUST {
        return;
    }
    let listener = &w.agents[bi].fears;
    let Some((of, s, cause)) = w.agents[ai]
        .fears
        .iter()
        .filter(|f| f.strength >= TELL_AT && passable(f.of))
        .map(|f| {
            let s = (f.strength * TOLD_SHARE * trust.min(1.0)).min(f.strength);
            (f.of, s, f.cause)
        })
        .filter(|(of, s, _)| *s > listener.strength(*of))
        .fold(
            None,
            |best: Option<(FearOf, f32, crate::ids::EventId)>, x| match best {
                Some(b) if b.1 >= x.1 => Some(b),
                _ => Some(x),
            },
        )
    else {
        return;
    };
    take_up(w, bi, of, s, cause, a);
}

/// The fear `of` at `s` taken up by `w.agents[k]` from `from`; said when first held.
fn take_up(w: &mut World, k: usize, of: FearOf, s: f32, cause: crate::ids::EventId, from: AgentId) {
    let tick = w.meta.tick;
    let a = &mut w.agents[k];
    if a.fears.pass(of, s, tick, cause, from) == Formed::New {
        let (id, pos) = (a.id, a.pos);
        w.events.push(
            tick,
            Some(pos),
            Severity::Minor,
            EventKind::CameToFear { agent: id, of },
        );
    }
}

/// When in the day a child's evening with a parent is read (8 pm, the 352nd tick of the hour).
pub const CHILD_AT: u64 = 20 * crate::time::TICKS_PER_HOUR + 352;
/// How near a parent a child must be that evening, on the same level, in tiles: under one roof
/// or about the same hearth.
pub const CHILD_NEAR: i32 = 8;
/// A child's fear grows toward the parent's times this...
pub const CHILD_SHARE: f32 = 0.6;
/// ...by this much an evening together.
pub const CHILD_STEP: f32 = 0.05;
/// The least a parent must fear a thing for a child to take it up.
pub const CHILD_FROM: f32 = 0.3;
/// OST-352: once a day, each child past infancy (D101; an infant does not yet know what is
/// feared) spending the evening within
/// `CHILD_NEAR` of a living parent comes to fear a little more what that parent fears
/// (`CHILD_FROM` or more, of a kind or a place): `CHILD_STEP` an evening, up to `CHILD_SHARE` x
/// the parent's strength, so it takes days together, never passes the parent and stops when
/// they are apart. The fear points at the parent's `cause` and names them as `from`. No rng.
pub fn children(w: &mut World) {
    let tick = w.meta.tick;
    if tick % crate::time::TICKS_PER_DAY != CHILD_AT {
        return;
    }
    let held: Vec<usize> = (0..w.agents.len())
        .filter(|&k| w.agents[k].alive && !w.agents[k].fears.is_empty())
        .collect();
    if held.is_empty() {
        return;
    }
    let mut gains: Vec<(usize, FearOf, f32, crate::ids::EventId, AgentId)> = Vec::new();
    for (c, child) in w.agents.iter().enumerate() {
        if !child.alive
            || child.species != crate::agents::Species::Person
            || !matches!(
                child.childhood(tick),
                Some(crate::agents::Childhood::Small | crate::agents::Childhood::Older)
            )
        {
            continue;
        }
        for parent in [child.mother, child.father].into_iter().flatten() {
            let Some(&p) = held.iter().find(|&&k| w.agents[k].id == parent) else {
                continue;
            };
            let pa = &w.agents[p];
            if pa.pos.z != child.pos.z || pa.pos.dist(child.pos) > CHILD_NEAR {
                continue;
            }
            for f in pa.fears.iter() {
                if f.strength < CHILD_FROM || !passable(f.of) {
                    continue;
                }
                let to = f.strength * CHILD_SHARE;
                let had = child.fears.strength(f.of);
                if had < to {
                    gains.push((c, f.of, (had + CHILD_STEP).min(to), f.cause, pa.id));
                }
            }
        }
    }
    for (c, of, s, cause, from) in gains {
        take_up(w, c, of, s, cause, from);
    }
}
