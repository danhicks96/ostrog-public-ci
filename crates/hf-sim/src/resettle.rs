//! How long an emptied valley has lain empty (OST-129). When every community of the valley has
//! ended, a clock starts: `since` is the day it was seen, and `due` is when a new party may be
//! drawn to it, a span the deity's temper sets. Later slices of the story key off this.

use crate::engine::Engine;
use crate::events::{EventKind, Severity};
use crate::rng::{purpose, stream};
use crate::time::TICKS_PER_DAY;
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fallow {
    pub since: u64,
    pub due: u64,
}

/// Days an empty valley lies fallow: steady, 40-60; relentless, 60-100; whimsical, 20-120.
pub fn span_days(engine: Engine, seed: u64, since: u64) -> u64 {
    let (lo, hi) = match engine {
        Engine::Steady => (40, 60),
        Engine::Relentless => (60, 100),
        Engine::Whimsical => (20, 120),
    };
    stream(seed, &[purpose::RESETTLE, since]).gen_range(lo..=hi)
}

/// Daily at midnight: once every community has ended (and one existed), start the clock.
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if !tick.is_multiple_of(TICKS_PER_DAY) {
        return;
    }
    let people = w.communities.iter().any(|c| c.ended.is_none());
    if w.fallow.is_some() {
        // A valley someone has settled again no longer lies fallow (#48): the clock of the
        // emptying they came after is spent, so the next emptying starts its own.
        if people {
            w.fallow = None;
        }
        return;
    }
    if w.communities.is_empty() || people {
        return;
    }
    let days = span_days(w.meta.engine, w.meta.seed, tick);
    w.fallow = Some(Fallow {
        since: tick,
        due: tick + days * TICKS_PER_DAY,
    });
    w.events.push(
        tick,
        None,
        Severity::Notable,
        EventKind::ValleyFallow { since: tick },
    );
}
