//! One starting point for the alive tests (OST-162): a party in a flattened small world and a
//! helper that steps it an hour at a time into an `AliveTally`, so scenes in different test
//! files give numbers that compare.
//!
//! Included with `#[path = "support/alive.rs"] mod alive;` by each test that needs it.
#![allow(dead_code)]

use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::view::alive::AliveTally;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// `n` people founded as one community near (30, 30), standing in a row, idle, with autoplan off,
/// from `seed`'s small world. Returns the world and their indices in `w.agents`.
pub fn party(n: usize, seed: u64) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    // `found_party` founds the community and joins everyone to it, so `observe_hour` samples them.
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for (k, &i) in idx.iter().enumerate() {
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    (w, idx)
}

/// The "partner dies" scene (OST-499): `party(6, seed)` with the first two people made partners
/// both ways, each thinking +0.9 of the other, and the second killed ("bled out") before any tick
/// has run. Autoplan is then on, so the colony gets on with its life. Returns the world, the
/// survivor's index in `w.agents`, the dead partner's, and the tally to feed to `run_hours`.
///
/// The tally has already taken its first look: the death's event is still pending (the first step
/// carries it into `last_events`), and the grief keys read their baseline from a look made before
/// the tally sees it. That look is at hour 0, before any mood has been worked out.
pub fn bereaved(seed: u64) -> (World, usize, usize, AliveTally) {
    let (mut w, idx) = party(6, seed);
    let (survivor, dead) = (idx[0], idx[1]);
    let (survivor_id, dead_id) = (w.agents[survivor].id, w.agents[dead].id);
    let tick = w.meta.tick;
    w.agents[survivor].partner = Some(dead_id);
    w.agents[dead].partner = Some(survivor_id);
    w.agents[survivor].relate(dead_id, 0.9, 0.5, tick);
    w.agents[dead].relate(survivor_id, 0.9, 0.5, tick);
    hf_sim::systems::life::die(&mut w, dead_id, "bled out".into());
    w.meta.autoplan = true;
    let mut tally = AliveTally::default();
    tally.observe_hour(&w);
    (w, survivor, dead, tally)
}

/// Step `w` for `hours` game-hours, feeding `t` the events of every step and a sample of the
/// people at the end of every hour.
pub fn run_hours(w: &mut World, hours: u64, t: &mut AliveTally) {
    for _ in 0..hours {
        for _ in 0..TICKS_PER_HOUR {
            w.step();
            t.observe_events(w, &w.last_events);
        }
        t.observe_hour(w);
    }
}
