//! Lasting change of a person's core dispositions (#201, OST-805): a loss or a fright moves
//! them a little for good, the change is kept as a short record naming its cause, and an event
//! announces it. The drift is small and capped per axis, so a life's shocks colour a person
//! without remaking them. What changed lives in the person it happened to.

use serde::{Deserialize, Serialize};

use crate::events::{EventKind, Severity};
use crate::ids::EventId;
use crate::world_state::World;

/// The most a person's core may move on one axis, up or down, over a life.
pub const CAP: f32 = 0.15;
/// How far losing a partner, parent or child quiets a person, on the sociability axis.
pub const GRIEF_SOCIABILITY: f32 = -0.03;
/// The most records one person keeps; older ones for an axis with a newer record are dropped.
pub const KEPT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Axis {
    Sociability,
    Industry,
    Curiosity,
    Caution,
    Warmth,
    Cheerfulness,
    Order,
    Independence,
}

impl Axis {
    /// The word for the axis when it rises and when it falls (the surface-label table's pairs).
    pub fn words(self) -> (&'static str, &'static str) {
        match self {
            Axis::Sociability => ("more sociable", "quieter"),
            Axis::Industry => ("more industrious", "more easygoing"),
            Axis::Curiosity => ("more curious", "more settled"),
            Axis::Caution => ("warier", "bolder"),
            Axis::Warmth => ("warmer", "more reserved"),
            Axis::Cheerfulness => ("more cheerful", "more downcast"),
            Axis::Order => ("more orderly", "more flexible"),
            Axis::Independence => ("more self-reliant", "more dependent on others"),
        }
    }

    /// The axis a `Changed` event names (its lower-case name).
    pub fn from_name(name: &str) -> Option<Axis> {
        [
            Axis::Sociability,
            Axis::Industry,
            Axis::Curiosity,
            Axis::Caution,
            Axis::Warmth,
            Axis::Cheerfulness,
            Axis::Order,
            Axis::Independence,
        ]
        .into_iter()
        .find(|a| format!("{a:?}").to_lowercase() == name)
    }

    fn slot(self, d: &mut crate::mind::Dispositions) -> &mut f32 {
        match self {
            Axis::Sociability => &mut d.sociability,
            Axis::Industry => &mut d.industry,
            Axis::Curiosity => &mut d.curiosity,
            Axis::Caution => &mut d.caution,
            Axis::Warmth => &mut d.warmth,
            Axis::Cheerfulness => &mut d.cheerfulness,
            Axis::Order => &mut d.order,
            Axis::Independence => &mut d.independence,
        }
    }
}

/// One lasting change: which axis, by how much, what caused it, and when.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CoreShift {
    pub axis: Axis,
    pub delta: f32,
    /// The recorded event behind it, if one is.
    pub cause: Option<EventId>,
    pub tick: u64,
    /// The person's whole drift on this axis once this shift was made.
    pub total: f32,
}

/// Move person `i`'s core on `axis` by `delta` (a signed fraction of the 0..1 scale), within the
/// cap, and say so. Nothing happens to someone with no saved core (an old save), or when the
/// axis has no room left in that direction. Returns whether anything changed.
pub fn drift(w: &mut World, i: usize, axis: Axis, delta: f32, cause: Option<EventId>) -> bool {
    let tick = w.meta.tick;
    let a = &mut w.agents[i];
    let before = a
        .core_shifts
        .iter()
        .rev()
        .find(|s| s.axis == axis)
        .map_or(0.0, |s| s.total);
    let want = (before + delta).clamp(-CAP, CAP) - before;
    let Some(d) = a.dispositions.as_mut() else {
        return false;
    };
    // What actually moved, once the 0..1 scale has had its say.
    let slot = axis.slot(d);
    let now = (*slot + want).clamp(0.0, 1.0);
    let moved = now - *slot;
    if moved.abs() < 0.001 {
        return false;
    }
    *slot = now;
    let total = before + moved;
    a.core_shifts.push(CoreShift {
        axis,
        delta: moved,
        cause,
        tick,
        total,
    });
    while a.core_shifts.len() > KEPT {
        let drop = (0..a.core_shifts.len()).find(|&k| {
            a.core_shifts[k + 1..]
                .iter()
                .any(|s| s.axis == a.core_shifts[k].axis)
        });
        match drop {
            Some(k) => {
                a.core_shifts.remove(k);
            }
            None => break,
        }
    }
    let agent = a.id;
    w.events.push(
        tick,
        Some(w.agents[i].pos),
        Severity::Notable,
        EventKind::Changed {
            agent,
            axis: format!("{axis:?}").to_lowercase(),
            rose: moved > 0.0,
            cause,
        },
    );
    true
}
