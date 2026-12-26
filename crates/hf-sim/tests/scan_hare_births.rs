//! Scan for a seed where several hares pass the breed roll in one daily pass, so a cap guard
//! test can stage multiple otherwise-eligible births in the same update (#1696).
//!
//! The breed pass runs at 04:00 daily (`tick % TICKS_PER_DAY == TICKS_PER_HOUR * 4`) and rolls
//! per parent from a stream seeded by (world seed, agent id, day). The rolls are deterministic,
//! so a scan over seeds finds one where at least two births queue in a single pass.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    // Just before the 04:00 breeding pass of day 0, so one step crosses it.
    w.meta.tick = TICKS_PER_HOUR * 4 - 10;
    w.rebuild_caches();
    w
}

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// Eight hares, three years old, freshly fed, spread apart, held still.
fn stage_hares(w: &mut World) {
    for k in 0..8 {
        let id = w.spawn_agent(Species::Hare, at(20 + k * 3, 30));
        let i = idx(w, id);
        w.agents[i].born = w.meta.tick as i64 - (TICKS_PER_YEAR * 3) as i64;
        w.agents[i].needs.hunger = 0.95;
        hf_sim::ecology::fed(w, i);
    }
}

fn count_hares(w: &World) -> usize {
    w.agents.iter().filter(|a| a.alive && a.species == Species::Hare).count()
}

#[test]
fn scan_seeds_for_multiple_births() {
    let mut hits: Vec<(u64, usize)> = Vec::new();
    for seed in 1..=400u64 {
        let mut w = meadow(seed);
        stage_hares(&mut w);
        let before = count_hares(&w);
        // Step across the 04:00 pass (and a little past it).
        for _ in 0..20 {
            let _ = w.step();
        }
        let after = count_hares(&w);
        let births = after.saturating_sub(before);
        if births >= 2 {
            hits.push((seed, births));
        }
    }
    println!("SEEDS WITH >=2 BIRTHS: {hits:?}");
    assert!(
        !hits.is_empty(),
        "no seed in 1..=400 produced two or more hare births in one pass"
    );
}
