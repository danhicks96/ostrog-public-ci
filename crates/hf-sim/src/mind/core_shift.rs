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

/// A beast's attack leaves a person warier, a little.
pub const ATTACK_CAUTION: f32 = 0.02;
/// A bad fright (fear at or above `FRIGHT_AT`) does the same, less.
pub const FRIGHT_CAUTION: f32 = 0.01;
pub const FRIGHT_AT: f32 = 0.85;
/// Being carried off and coming home leaves a person more downcast and warier.
pub const CAPTIVITY_CHEERFULNESS: f32 = -0.03;
pub const CAPTIVITY_CAUTION: f32 = 0.02;
/// Days between two shifts of one axis from an attack, a fright or captivity.
pub const GAP_DAYS: u64 = 5;
/// Every this many days, a change that has stood unrenewed eases back toward where the
/// person started, by `SETTLE_STEP`.
pub const SETTLE_DAYS: u64 = 30;
pub const SETTLE_STEP: f32 = 0.01;

/// What a shift was for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Cause {
    #[default]
    Grief,
    Attacked,
    Fright,
    Captivity,
}

impl Cause {
    fn after(self) -> &'static str {
        match self {
            Cause::Grief => "after a loss",
            Cause::Attacked => "after being set upon by a beast",
            Cause::Fright => "after a bad fright",
            Cause::Captivity => "after being held captive",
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
    /// What it was for (older records are taken to be grief).
    #[serde(default)]
    pub why: Cause,
}

impl CoreShift {
    /// How it reads in a "how they changed" line: "grew warier after a bad fright".
    pub fn how(&self) -> String {
        let (up, down) = self.axis.words();
        let word = if self.delta > 0.0 { up } else { down };
        format!("grew {word} {}", self.why.after())
    }
}

/// Move person `i`'s core on `axis` by `delta` (a signed fraction of the 0..1 scale), within the
/// cap, and say so. Nothing happens to someone with no saved core (an old save), or when the
/// axis has no room left in that direction. Returns whether anything changed.
pub fn drift(w: &mut World, i: usize, axis: Axis, delta: f32, cause: Option<EventId>) -> bool {
    drift_because(w, i, axis, delta, cause, Cause::Grief)
}

pub fn drift_because(
    w: &mut World,
    i: usize,
    axis: Axis,
    delta: f32,
    cause: Option<EventId>,
    why: Cause,
) -> bool {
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
        why,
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

/// Whether `axis` was moved by someone's shock within the last `GAP_DAYS`.
fn rested(w: &World, i: usize, axis: Axis) -> bool {
    let tick = w.meta.tick;
    !w.agents[i].core_shifts.iter().any(|s| {
        s.axis == axis
            && s.why != Cause::Grief
            && tick.saturating_sub(s.tick) < GAP_DAYS * crate::time::TICKS_PER_DAY
    })
}

fn shock(w: &mut World, i: usize, why: Cause, moves: &[(Axis, f32)], cause: Option<EventId>) {
    if !moves.iter().all(|(a, _)| rested(w, i, *a)) {
        return;
    }
    for (axis, d) in moves {
        drift_because(w, i, *axis, *d, cause, why);
    }
}

/// Attacks and homecomings from captivity, read off the tick's events.
pub fn observe(w: &mut World) {
    let evs = w.last_events.clone();
    for e in &evs {
        let (who, why, moves): (_, _, Vec<(Axis, f32)>) = match &e.kind {
            EventKind::Attacked { agent, .. } => (
                *agent,
                Cause::Attacked,
                vec![(Axis::Caution, ATTACK_CAUTION)],
            ),
            EventKind::Returned { agent, .. } => (
                *agent,
                Cause::Captivity,
                vec![
                    (Axis::Cheerfulness, CAPTIVITY_CHEERFULNESS),
                    (Axis::Caution, CAPTIVITY_CAUTION),
                ],
            ),
            _ => continue,
        };
        if let Some(i) = w.agents.iter().position(|a| a.id == who && a.alive) {
            shock(w, i, why, &moves, Some(e.id));
        }
    }
}

/// Hourly: a bad fright leaves its mark; monthly: what has stood unrenewed eases back toward
/// the start. Easing is quiet: no event, and the record's total just falls.
pub fn hourly(w: &mut World) {
    use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 450 {
        return;
    }
    for i in 0..w.agents.len() {
        if !w.agents[i].alive {
            continue;
        }
        if w.agents[i]
            .feelings
            .of(crate::mind::feelings::FeelingKind::Fear)
            >= FRIGHT_AT
        {
            shock(
                w,
                i,
                Cause::Fright,
                &[(Axis::Caution, FRIGHT_CAUTION)],
                None,
            );
        }
    }
    if tick % (SETTLE_DAYS * TICKS_PER_DAY) != 450 {
        return;
    }
    for a in w.agents.iter_mut().filter(|a| a.alive) {
        let Some(d) = a.dispositions.as_mut() else {
            continue;
        };
        for axis in [
            Axis::Sociability,
            Axis::Industry,
            Axis::Curiosity,
            Axis::Caution,
            Axis::Warmth,
            Axis::Cheerfulness,
            Axis::Order,
            Axis::Independence,
        ] {
            let Some(last) = a.core_shifts.iter_mut().rev().find(|s| s.axis == axis) else {
                continue;
            };
            if last.total.abs() < 0.001
                || tick.saturating_sub(last.tick) < SETTLE_DAYS * TICKS_PER_DAY
            {
                continue;
            }
            let step = last.total.abs().min(SETTLE_STEP) * -last.total.signum();
            let slot = axis.slot(d);
            *slot = (*slot + step).clamp(0.0, 1.0);
            last.total += step;
        }
    }
}
