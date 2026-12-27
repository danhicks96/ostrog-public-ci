//! Prints the world digest after a fixed run on seeds 1 to 8, to compare a branch with main.
use hf_sim::{digest, world::gen::GenParams, World};

fn main() {
    for seed in 1..=8u64 {
        let mut w = World::generate(seed, GenParams::small());
        w.found_party(4);
        for _ in 0..hf_sim::time::TICKS_PER_DAY * 25 {
            w.step();
        }
        println!("seed {seed} {}", digest::digest(&w));
    }
}
