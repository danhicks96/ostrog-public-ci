//! OST-133: why someone leaving the valley stands still. Steps an opening; every 200 ticks (the
//! cadence of `society::leavers`), for each living person who is leaving with no community and
//! no path, prints their tile, the edge tile the straight-line rule picks, and whether that tile
//! is walkable, reachable by the nav regions, or already remembered as a failed path. Counts
//! each cause so the first stalls (a) unreachable target, (b) remembered failure, (c) other can
//! be told apart from the run.
//! Run: cargo run --release -p hf-sim --example leaver_probe -- <seed> <days> [relentless|steady|whimsical]
use std::collections::BTreeMap;

use hf_sim::agents::Species;
use hf_sim::engine::Engine;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(6);
    let days: u64 = args.get(2).and_then(|a| a.parse().ok()).unwrap_or(110);
    let engine = match args.get(3).map(|s| s.as_str()) {
        Some("steady") => Engine::Steady,
        Some("whimsical") => Engine::Whimsical,
        _ => Engine::Relentless,
    };
    let mut setup = hf_sim::setup::WorldSetup::new(seed);
    setup.engine = engine;
    let mut w = World::from_setup(&setup);
    let mut causes: BTreeMap<&'static str, u32> = BTreeMap::new();
    let mut first_shown = 0;
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        let tick = w.meta.tick;
        if tick % 200 != 0 {
            continue;
        }
        w.ensure_nav();
        let (wd, ht) = (w.grid.width, w.grid.height);
        for a in &w.agents {
            if !a.alive || a.species != Species::Person || !a.leaving || a.community.is_some() {
                continue;
            }
            if !a.path.is_empty() || a.is_moving() {
                continue;
            }
            let p = a.pos;
            let target = [
                TilePos::new(p.x, 1, p.z),
                TilePos::new(1, p.y, p.z),
                TilePos::new(p.x, ht - 2, p.z),
                TilePos::new(wd - 2, p.y, p.z),
            ]
            .into_iter()
            .map(|t| w.grid.surface(t.x, t.y))
            .min_by_key(|t| t.dist(p))
            .unwrap();
            let walk = w.grid.walkable(target);
            let reach = w.nav.as_ref().is_some_and(|n| n.reach(p, target));
            let failed = w
                .astar
                .as_ref()
                .is_some_and(|s| s.failed_path(p, target));
            let cause = if !walk {
                "a: target tile not walkable"
            } else if !reach {
                "a: target walkable but not joined to the leaver"
            } else if failed {
                "b: remembered failed path"
            } else {
                "c: reachable, no path taken"
            };
            *causes.entry(cause).or_default() += 1;
            if first_shown < 40 {
                first_shown += 1;
                println!(
                    "d{} h{:02} {} at {:?} (ground z {}) -> {:?} walk {} reach {} failed {} | {}",
                    tick / TICKS_PER_DAY,
                    (tick % TICKS_PER_DAY) / TICKS_PER_HOUR,
                    a.name,
                    p,
                    w.grid.surface(p.x, p.y).z,
                    target,
                    walk,
                    reach,
                    failed,
                    cause
                );
            }
        }
    }
    println!("\nstalled-leaver checks by cause (seed {seed}, {days} days):");
    for (k, v) in &causes {
        println!("  {v:6}  {k}");
    }
}
