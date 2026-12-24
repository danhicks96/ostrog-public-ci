//! OST-538: a person's own night answers to what they have lived through. Sitting up inside
//! their own night (on watch, working, tending someone) moves it later; falling into bed worn
//! out long before it opens moves it earlier; with neither, it settles back. Deterministic, no
//! rng, and it lives in the person.

use serde::{Deserialize, Serialize};

use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

/// The most the night may move either way, in hours.
pub const LIMIT_H: f32 = 1.5;
/// How far one night moves it.
pub const STEP_H: f32 = 0.25;
/// How far a quiet night settles it back toward its own hour.
pub const SETTLE_H: f32 = 0.1;
/// Hours awake inside their own night that count as sitting up.
pub const LATE_HOURS: u8 = 2;
/// The hour of the day the last night is weighed (everyone is up by then).
pub const WEIGH_HOUR: u64 = 12;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NightDrift {
    /// Hours the night has moved: later when positive. Added to the starting rhythm's offset.
    pub drift_h: f32,
    /// Hours since the last weighing that they were awake inside their own night.
    pub up_late: u8,
    /// They lay down worn out, well before their night opened.
    pub early: bool,
    /// They have already gone to bed this night: hours awake after getting up are an early
    /// rising, not sitting up late.
    #[serde(default)]
    pub slept: bool,
}

impl NightDrift {
    pub fn is_default(&self) -> bool {
        *self == NightDrift::default()
    }

    /// Weigh the night just past: move the drift, and start the next count.
    /// `base_h` is the starting rhythm's offset: the sum is capped where it is used (`time.rs`
    /// clamps it to -2..1.5 h), so no drift builds up where it would show nothing.
    pub fn weigh(&mut self, base_h: f32) {
        if self.up_late >= LATE_HOURS {
            self.drift_h += STEP_H;
        } else if self.early {
            self.drift_h -= STEP_H;
        } else {
            let d = self.drift_h.abs().min(SETTLE_H);
            self.drift_h -= d * self.drift_h.signum();
        }
        self.drift_h = self.drift_h.clamp(-LIMIT_H, LIMIT_H);
        let (lo, hi) = (-2.0 - base_h, 1.5 - base_h);
        if lo <= hi {
            self.drift_h = self.drift_h.clamp(lo, hi);
        }
        self.up_late = 0;
        self.early = false;
        self.slept = false;
    }
}

/// Hourly: count who is up inside their own night and who went to bed worn out too soon; at
/// midday, weigh the night.
pub fn hourly(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 450 {
        return;
    }
    let hour = (tick % TICKS_PER_DAY) / TICKS_PER_HOUR;
    let weigh = hour == WEIGH_HOUR;
    for a in w.agents.iter_mut().filter(|a| {
        a.alive && a.species == crate::agents::Species::Person && !a.species_def().nocturnal()
    }) {
        if weigh {
            let base = a.rhythm.map_or(0.0, |r| r.offset_h);
            a.night.weigh(base);
            continue;
        }
        let asleep = matches!(a.activity, crate::mind::Activity::Sleeping { .. });
        let in_night = a.rest_time_at(tick);
        if in_night && asleep {
            a.night.slept = true;
        }
        // Sitting up late is being awake before first going to bed, or on duty after (working).
        let on_duty = matches!(a.activity, crate::mind::Activity::Working { .. });
        if in_night && !asleep && (!a.night.slept || on_duty) {
            a.night.up_late = a.night.up_late.saturating_add(1);
        }
        if asleep
            && !in_night
            && !a.rest_time_at(tick + TICKS_PER_HOUR)
            && (a.activity_ticks as u64) <= TICKS_PER_HOUR
            && a.needs.rest < 0.2
        {
            a.night.early = true;
        }
    }
}
