//! #1844 repro: a leaver with no way out turns back well after the day the rule names, because
//! only route checks made while they are idle count towards it. Fails on c70c522706ce.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
    }
}

/// Flat ground at level 1 (people stand at 2) and `n` people at (30, 30), none of them in a
/// community and all leaving.
fn leavers(seed: u64, n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 9;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for &i in &idx {
        let a = &mut w.agents[i];
        a.community = None;
        a.leaving = true;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.comfort = 1.0;
        a.needs.warmth = 1.0;
    }
    w.ensure_nav();
    (w, idx)
}

#[test]
fn a_blocked_leaver_is_on_record_within_a_day() {
    let (mut w, idx) = leavers(4102, 1);
    for y in 26..=34 {
        for x in 26..=34 {
            if x == 26 || x == 34 || y == 26 || y == 34 {
                for z in 2..=3 {
                    w.grid.set(TilePos::new(x, y, z), water_tile());
                }
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    let id = w.agents[idx[0]].id;
    let start = w.meta.tick;
    let mut told = None;
    while told.is_none() && w.meta.tick < start + TICKS_PER_DAY * 4 {
        w.step();
        if w.last_events.iter().any(|e| {
            matches!(&e.kind, EventKind::Chose { agent, because, .. }
                if *agent == id && because == "found no way out")
        }) {
            told = Some(w.meta.tick - start);
        }
    }
    let told = told.expect("they never turned back");
    assert!(
        told <= TICKS_PER_DAY + 200,
        "first record {told} ticks after setting out, a day is {TICKS_PER_DAY}"
    );
}
