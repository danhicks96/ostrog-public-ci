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
use crate::work::DesignationId;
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
/// (OST-351, D107): the order weighs `1 - FEAR_WEIGHT * strength`.
pub const FEAR_WEIGHT: f32 = 0.7;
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
    w.designations.iter().any(|d| {
        d.id == did
            && matches!(d.kind, crate::work::DesignationKind::Fish)
            && crate::fish::is_ice(w, d.pos)
    })
}

/// What `a`'s fears do to the weight of taking the work order `did` (OST-351, D107),
/// `FEAR_FLOOR` to 1: an ice-fishing order weighs `1 - FEAR_WEIGHT * fear of the ice`; every
/// other order, and every order for one starving (`starving`, with their community's
/// `food_days`), 1. Goals other than work are not weighed by a fear yet (1).
pub fn lean(w: &World, a: &Agent, did: DesignationId, food_days: Option<f32>) -> f32 {
    let ice = a.fears.strength(FearOf::Ice);
    if ice <= 0.0 || starving(a, food_days) || !ice_fishing(w, did) {
        return 1.0;
    }
    (1.0 - FEAR_WEIGHT * ice).clamp(FEAR_FLOOR, 1.0)
}
