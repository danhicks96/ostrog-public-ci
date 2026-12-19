//! For verdict and feud scenarios. Start at the call to gather and give
//! anyone outside the circle time to walk before the first sitting.
use hf_sim::systems::{act, movement};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::{justice, World};

pub fn evening(w: &mut World, day: u64) {
    w.meta.tick = day * TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
    justice::step(w);
    for _ in 0..TICKS_PER_HOUR / 2 {
        w.meta.tick += 1;
        act::step(w);
        movement::step(w);
        justice::step(w);
    }
}
