//! OST-206: does temperament show in mood? Once a day at noon, from day `from` to day `days` of an
//! opening soak (counted from its first tick), every living person of a community with a core profile (D67) is read: core
//! cheerfulness and stored mood. People are split into terciles by their core cheerfulness (cut
//! at the thirds of the distinct people read), and the median of each tercile's daily moods is
//! printed with the gap between the top and the bottom. Read-only: it only looks at the world.
//!
//! Run: cargo run --release -p hf-sim --example temperament_census <seed> [days] [from]
use hf_sim::agents::Species;
use hf_sim::ids::AgentId;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;
use std::collections::BTreeMap;

fn median(mut v: Vec<f32>) -> f32 {
    if v.is_empty() {
        return f32::NAN;
    }
    v.sort_by(f32::total_cmp);
    v[v.len() / 2]
}

fn main() {
    let a: Vec<u64> = std::env::args()
        .skip(1)
        .map(|s| {
            s.parse()
                .expect("usage: temperament_census <seed> [days] [from]")
        })
        .collect();
    let seed = a.first().copied().unwrap_or(1);
    let days = a.get(1).copied().unwrap_or(600);
    let from = a.get(2).copied().unwrap_or(60);
    let mut w = World::opening_world(seed);
    let mut cheer: BTreeMap<AgentId, f32> = BTreeMap::new();
    let mut reads: Vec<(AgentId, f32)> = Vec::new();
    let noon = 12 * TICKS_PER_HOUR;
    let start = w.meta.tick;
    while w.meta.tick < start + days * TICKS_PER_DAY {
        w.step();
        let t = w.meta.tick;
        if t % TICKS_PER_DAY != noon || (t - start) / TICKS_PER_DAY < from {
            continue;
        }
        for p in &w.agents {
            let (true, Species::Person, Some(_), Some(d)) =
                (p.alive, p.species, p.community, p.dispositions)
            else {
                continue;
            };
            cheer.insert(p.id, d.cheerfulness);
            reads.push((p.id, p.mood));
        }
    }
    let mut sorted: Vec<f32> = cheer.values().copied().collect();
    sorted.sort_by(f32::total_cmp);
    if sorted.len() < 3 {
        println!(
            "seed {seed}: {} people read, too few for terciles",
            sorted.len()
        );
        return;
    }
    let (lo_cut, hi_cut) = (sorted[sorted.len() / 3], sorted[2 * sorted.len() / 3]);
    let mut moods: [Vec<f32>; 3] = Default::default();
    for (id, m) in reads {
        let c = cheer[&id];
        let k = if c < lo_cut {
            0
        } else if c < hi_cut {
            1
        } else {
            2
        };
        moods[k].push(m);
    }
    let n: Vec<usize> = moods.iter().map(Vec::len).collect();
    let med: Vec<f32> = moods.into_iter().map(median).collect();
    println!(
        "seed {seed}, days {from}-{days}: {} people, cuts {lo_cut:.3} {hi_cut:.3}; \
         median mood bottom {:+.3} (n {}), middle {:+.3} (n {}), top {:+.3} (n {}); gap {:+.3}",
        sorted.len(),
        med[0],
        n[0],
        med[1],
        n[1],
        med[2],
        n[2],
        med[2] - med[0]
    );
}
