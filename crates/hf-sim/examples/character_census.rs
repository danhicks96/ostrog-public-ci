//! OST-230: how far people's characters have moved, once a year (20 days). Read-only.
//!
//! Run: cargo run --release -p hf-sim --example character_census -- <seed> <days>
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::view::character::census;
use hf_sim::World;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(1);
    let days: u64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(60);
    let mut w = World::from_setup(&hf_sim::setup::WorldSetup::new(seed));
    for d in 1..=days {
        for _ in 0..TICKS_PER_DAY {
            w.step();
        }
        if d % 20 == 0 {
            println!("seed {seed} year {}: {}", d / 20, census(&w).line());
        }
    }
}
