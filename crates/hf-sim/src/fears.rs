//! Where lasting fears come from (OST-347, #525); the fears themselves are `mind::fears`. Read
//! after `flush` from the tick's recorded events, every fear from one of them. This slice
//! (OST-350, #104) reads one source: a fall through the ice, feared by whoever lived through it
//! and by whoever was awake and in sight of the water when it happened.

use crate::events::{Event, EventKind, Severity};
use crate::ids::{AgentId, TilePos};
use crate::mind::fears::{FearOf, Formed};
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
