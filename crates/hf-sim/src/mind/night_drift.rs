//! OST-538: a person's own night answers to the hours they keep. Being up late before they first
//! go to bed, for whatever reason (a watch, work, somebody sick, company), moves it later. Having
//! slept and being up before their night is over, for good, moves it earlier. One night barely
//! shows; kept up, it settles in over a week, and goes back once the reason is gone.
//!
//! Dropping into bed early because they are worn out moves nothing: that is tiredness, and once
//! rested they are up at their usual hour again. Nobody is drawn toward what the others do.
//! Deterministic, no rng, and it lives in the person.

use serde::{Deserialize, Serialize};

use crate::mind::Activity;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

/// The most the night may move either way, in hours.
pub const LIMIT_H: f32 = 1.5;
/// The most one night moves it.
pub const STEP_H: f32 = 0.25;
/// How far an hour kept outside their usual sleep moves it.
pub const PER_HOUR: f32 = 0.1;
/// How far a usual night settles it back toward their own hour.
pub const SETTLE_H: f32 = 0.1;
/// The hour of the day the last night is weighed (everyone is up by then).
pub const WEIGH_HOUR: u64 = 12;
// scaffold: feel constants for how fast a person's usual hours move and settle back (LIMIT_H, STEP_H, PER_HOUR, SETTLE_H), for the maintainer to set.

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct NightDrift {
    /// Hours the night has moved: later when positive. Added to the starting rhythm's offset.
    pub drift_h: f32,
    /// Hours of their own night they were awake before first going to bed.
    pub up_late: u8,
    /// Hours of their own night they were up at the end of it, having slept.
    #[serde(default)]
    pub up_early: u8,
    /// They have gone to bed this night.
    #[serde(default)]
    pub slept: bool,
    /// They were already well asleep when their night opened. Hours up at the end of such a night
    /// are what is left of a long sleep, not early rising.
    #[serde(default)]
    pub crashed: bool,
}

impl NightDrift {
    pub fn is_default(&self) -> bool {
        *self == NightDrift::default()
    }

    /// Weigh the night just past: move the drift, and start the next count.
    /// `base_h` is the starting rhythm's offset: the sum is capped where it is used (`time.rs`
    /// clamps it to -2..1.5 h), so no drift builds up where it would show nothing.
    pub fn weigh(&mut self, base_h: f32) {
        let early = if self.crashed { 0 } else { self.up_early };
        let kept = f32::from(self.up_late) - f32::from(early);
        if kept == 0.0 {
            let d = self.drift_h.abs().min(SETTLE_H);
            self.drift_h -= d * self.drift_h.signum();
        } else {
            self.drift_h += (PER_HOUR * kept).clamp(-STEP_H, STEP_H);
        }
        self.drift_h = self.drift_h.clamp(-LIMIT_H, LIMIT_H);
        let (lo, hi) = (-2.0 - base_h, 1.5 - base_h);
        if lo <= hi {
            self.drift_h = self.drift_h.clamp(lo, hi);
        }
        *self = NightDrift {
            drift_h: self.drift_h,
            ..NightDrift::default()
        };
    }

    /// One hour of the night or the morning after it.
    fn hour(&mut self, in_night: bool, asleep: bool, asleep_for: u64) {
        match (in_night, asleep) {
            (true, true) => {
                if !self.slept {
                    self.slept = true;
                    self.crashed = asleep_for > TICKS_PER_HOUR;
                }
                // Up for a while and back to bed: a broken night, not an early start.
                self.up_early = 0;
            }
            (true, false) if self.slept => self.up_early = self.up_early.saturating_add(1),
            (true, false) => self.up_late = self.up_late.saturating_add(1),
            // Called up before dawn and asleep again in the morning: they slept in, so those hours
            // were late ones.
            (false, true) => {
                self.up_late = self.up_late.saturating_add(self.up_early);
                self.up_early = 0;
            }
            (false, false) => {}
        }
    }
}

/// Hourly: note who is up inside their own night; at midday, weigh the night.
pub fn hourly(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 450 {
        return;
    }
    let weigh = (tick % TICKS_PER_DAY) / TICKS_PER_HOUR == WEIGH_HOUR;
    for a in w.agents.iter_mut().filter(|a| {
        a.alive && a.species == crate::agents::Species::Person && !a.species_def().nocturnal()
    }) {
        if weigh {
            let base = a.rhythm.map_or(0.0, |r| r.offset_h);
            a.night.weigh(base);
            continue;
        }
        let asleep = matches!(a.activity, Activity::Sleeping { .. });
        let in_night = a.rest_time_at(tick);
        a.night.hour(in_night, asleep, u64::from(a.activity_ticks));
    }
}
