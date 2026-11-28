//! #20 (OST-103): who decided what got built? Steps an opening world and, for each piece finished
//! (the `Built` events, and the house stages that name a builder), records the proposal it came
//! from if any, its proposer, and the hands that did the work. Prints the shares: decided by a
//! person, decided by nobody (the planner's own post), and the decider also building it.
//! usage: builders_census [first_seed last_seed days]   (default: 1 4 60)
//! A piece counts as a person's when a project's posted designation sat on its tile or a home
//! project's site is within `view::builders::SITE_REACH` tiles of it. Reads only.
use std::collections::BTreeMap;

use hf_sim::events::EventKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::view::builders::{decided_by, marks, Mark};
use hf_sim::Session;

fn main() -> anyhow::Result<()> {
    let a: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|x| x.parse().ok())
        .collect();
    let (first, last, days) = match a.as_slice() {
        [f, l, d] => (*f, *l, *d),
        _ => (1, 4, 60),
    };
    for seed in first..=last {
        let setup = hf_sim::setup::WorldSetup::new(seed);
        let world = hf_sim::world_state::World::from_setup(&setup);
        let mut s = Session::new(world, hf_sim::chronicle::Chronicle::working()?);
        s.write_pending()?;
        // Every mark seen so far: a designation is gone by the time its piece is built.
        let mut seen: Vec<Mark> = Vec::new();
        let (mut built, mut by_person, mut by_self, mut homes) = (0u64, 0u64, 0u64, 0u64);
        let mut proposers: BTreeMap<u32, u64> = BTreeMap::new();
        for _ in 0..days * TICKS_PER_DAY {
            for m in marks(&s.world) {
                if !seen.contains(&m) {
                    seen.push(m);
                }
            }
            s.step()?;
            for e in &s.world.last_events {
                let at = match &e.kind {
                    EventKind::Built { at, .. } => *at,
                    _ => continue,
                };
                let who = match &e.kind {
                    EventKind::Built { agent, .. } => *agent,
                    _ => continue,
                };
                built += 1;
                if let Some(m) = decided_by(&seen, at) {
                    by_person += 1;
                    *proposers.entry(m.project).or_insert(0) += 1;
                    if m.site {
                        homes += 1;
                    }
                    if m.by == who {
                        by_self += 1;
                    }
                }
            }
        }
        let pct = |n: u64| {
            if built == 0 {
                0.0
            } else {
                100.0 * n as f64 / built as f64
            }
        };
        println!(
            "seed {seed} {days}d: pieces {built}, decided by a person {by_person} ({:.0}%; {homes} at a home site), decided by nobody {} ({:.0}%), decider also built {by_self} ({:.0}%), proposals that built something {}",
            pct(by_person),
            built - by_person,
            pct(built - by_person),
            pct(by_self),
            proposers.len()
        );
    }
    Ok(())
}
