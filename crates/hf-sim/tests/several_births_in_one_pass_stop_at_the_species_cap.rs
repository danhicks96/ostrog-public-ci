//! #1696: the breeding pass took the species count once, then every eligible parent compared
//! against that same stale number as births were queued, so an apparent cap need not hold when
//! several births succeed in one update. The count now moves with each queued birth, so the pass
//! fills the remaining slots and no more, in the same deterministic order.
//!
//! Staged at the hare cap's edge: twenty-three hares against the cap of twenty-four leave exactly
//! one slot. The breed roll is per parent from a stream seeded by the world seed, the agent id and
//! the day, so whether two births queue in one pass is seed-dependent; seed 249 was scanned to put
//! ten parents over the roll in a single 04:00 pass. Without the fix all ten queue and the valley
//! ends the pass at thirty-three hares, nine over the cap; with it the pass fills the one slot and
//! stops at twenty-four.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::time::{TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat empty meadow, no people, no animals, no plants, just before the 04:00 breeding pass.
fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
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

/// `n` hares, three years old (within the breedable span, under the four-year cap), freshly fed so
/// none is starving and each is fit to bear, spread apart and held still.
fn stage_hares(w: &mut World, n: usize) {
    for k in 0..n {
        let id = w.spawn_agent(Species::Hare, at(10 + (k as i32) * 2, 30));
        let i = idx(w, id);
        w.agents[i].born = w.meta.tick as i64 - (TICKS_PER_YEAR * 3) as i64;
        w.agents[i].needs.hunger = 0.95;
        hf_sim::ecology::fed(w, i);
    }
}

fn count_hares(w: &World) -> usize {
    w.agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Hare)
        .count()
}

#[test]
fn several_births_in_one_pass_stop_at_the_species_cap() {
    // Twenty-three hares against the cap of twenty-four: one slot. Seed 249 puts ten parents over
    // the breed roll in the single 04:00 pass this steps across.
    let mut w = meadow(249);
    stage_hares(&mut w, 23);
    assert_eq!(
        count_hares(&w),
        23,
        "the fixture should start at the cap's edge"
    );
    for _ in 0..20 {
        w.step();
    }
    // The pass fills the one remaining slot and stops. Without the count moving with each queued
    // birth, all ten parents over the roll queue and the valley ends at thirty-three, nine over.
    let after = count_hares(&w);
    assert_eq!(
        after, 24,
        "the breeding pass did not stop at the species cap: {after} hares after one pass from 23 \
         against a cap of 24 (the stale count let every parent that passed the roll birth at once)"
    );
}
