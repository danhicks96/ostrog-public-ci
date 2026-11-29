//! What people are reaching for: wants per adult, by kind, and how long they last.
//! Run: cargo run --release -p hf-sim --example aims_census -- <seed> <days>

use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;
use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let days: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let mut w = World::generate(seed, GenParams::small());
    w.found_party(10);
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
    }
    let adults: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.of_age(w.meta.tick))
        .collect();
    let holding = adults.iter().filter(|a| !a.aims.wants.is_empty()).count();
    let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
    let mut ended: BTreeMap<String, usize> = BTreeMap::new();
    for a in &adults {
        for aim in &a.aims.wants {
            *by_kind.entry(aim.kind.name()).or_default() += 1;
        }
        for aim in &a.aims.done {
            *ended.entry(format!("{:?}", aim.state)).or_default() += 1;
        }
    }
    println!(
        "day {days}: {holding}/{} adults hold a want; by kind {by_kind:?}; ended {ended:?}",
        adults.len()
    );
}
