//! W852-J: a pick for the store is left on the ground only where haulers will come for it
//! (the picker's own community has a finished stockpile within its reach); otherwise it is
//! carried. Guards of `haulers_reach`, and of the pick itself with the walk to the bush left out.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::Activity;
use hf_sim::plants::{Plant, PlantKind};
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

/// Someone well fed picks a bush bare for the store; where the berries are afterwards.
fn picked(stockpile: bool) -> (ItemPlace, hf_sim::ids::AgentId) {
    let (mut w, i) = camp(stockpile);
    w.meta.autoplan = false;
    w.meta.tick = 30 * hf_sim::time::TICKS_PER_DAY + 10 * hf_sim::time::TICKS_PER_HOUR;
    w.items.clear(); // the founders' own berries
    w.ensure_nav();
    let bush = w.agents[i].pos.offset(1, 0, 0);
    w.plants
        .push(Plant::new(bush, PlantKind::BerryBush, 1.0, 1));
    let a = &mut w.agents[i];
    a.from = a.pos;
    a.needs.hunger = 0.95;
    a.activity = Activity::Foraging {
        plant: bush,
        ticks_left: 1,
    };
    let who = a.id;
    w.step();
    let berries: Vec<_> = w
        .items
        .iter()
        .filter(|it| it.kind == ItemKind::Berries)
        .collect();
    assert_eq!(berries.len(), 1, "one pick: {berries:?}");
    (berries[0].place, who)
}

#[test]
fn a_pick_no_hauler_will_come_for_stays_in_hand() {
    let (place, who) = picked(false);
    assert_eq!(place, ItemPlace::Carried(who));
}

#[test]
fn a_pick_haulers_will_come_for_is_set_down() {
    assert!(matches!(picked(true).0, ItemPlace::Ground(_)));
}
