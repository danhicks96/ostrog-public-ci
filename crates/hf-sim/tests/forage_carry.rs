//! W852-J: a pick for the store is left on the ground only where haulers will come for it
//! (the picker's own community has a finished stockpile within its reach); otherwise it is
//! carried. Guard of the weighing function `haulers_reach`, as the picking itself is a long
//! walk in a full game.

use hf_sim::ids::TilePos;
use hf_sim::structures::StructureKind;
use hf_sim::systems::act::haulers_reach;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

fn camp(stockpile: bool) -> (World, usize) {
    let mut w = World::generate(4830, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    if stockpile {
        let at = TilePos::new(22, 20, 2);
        w.place_structure(StructureKind::Stockpile, at, Material::AIR, false);
        for s in w.structures.iter_mut().filter(|s| s.pos == at) {
            s.progress = 1.0;
        }
    }
    (w, i)
}

#[test]
fn near_a_finished_store_the_pick_is_left_for_the_haulers() {
    let (w, i) = camp(true);
    assert!(haulers_reach(&w, i, TilePos::new(24, 20, 2)));
}

#[test]
fn a_bush_beyond_the_haulers_reach_is_carried() {
    let (w, i) = camp(true);
    assert!(!haulers_reach(&w, i, TilePos::new(20 + 60, 20, 2)));
}

#[test]
fn with_no_finished_store_the_pick_is_carried() {
    let (w, i) = camp(false);
    assert!(!haulers_reach(&w, i, TilePos::new(24, 20, 2)));
}

#[test]
fn someone_of_no_community_carries_their_pick() {
    let (mut w, i) = camp(true);
    w.agents[i].community = None;
    assert!(!haulers_reach(&w, i, TilePos::new(24, 20, 2)));
}
