//! #1966: a community's stored water goes with its last barrel. Control: with another sound
//! barrel by home the store is kept.
use hf_sim::ids::{StructureId, TilePos};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);

fn barrel_at(n: u32, pos: TilePos) -> Structure {
    Structure {
        id: StructureId(n),
        kind: StructureKind::Barrel,
        pos,
        material: Material::WOOD,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    }
}

fn stocked(barrels: u32) -> (World, hf_sim::ids::CommunityId) {
    let mut w = World::generate(1966, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    let cid = w.found_community(HOME);
    for n in 0..barrels {
        w.structures
            .push(barrel_at(900 + n, HOME.offset(1 + n as i32, 0, 0)));
    }
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .water = 54;
    w.rebuild_caches();
    (w, cid)
}

/// The hourly pass that keeps a store only while a barrel stands (`water::keep_store`).
fn keep(w: &mut World) {
    let hour = hf_sim::time::TICKS_PER_HOUR;
    while w.meta.tick % hour != 41 {
        w.meta.tick += 1;
    }
    hf_sim::water::keep_store(w);
    w.meta.tick += 1;
}

fn store(w: &World, cid: hf_sim::ids::CommunityId) -> u32 {
    w.communities.iter().find(|c| c.id == cid).unwrap().water
}

#[test]
fn the_last_barrels_loss_takes_the_stored_water_with_it() {
    let (mut w, cid) = stocked(1);
    keep(&mut w);
    assert_eq!(store(&w, cid), 54, "a barrel stands: the store is kept");
    w.structures.retain(|s| s.kind != StructureKind::Barrel);
    w.events.drain();
    keep(&mut w);
    assert_eq!(store(&w, cid), 0);
    let spilled: Vec<u32> = w
        .events
        .drain()
        .into_iter()
        .filter_map(|e| match e.kind {
            hf_sim::events::EventKind::WaterSpilled { amount, .. } => Some(amount),
            _ => None,
        })
        .collect();
    assert_eq!(
        spilled,
        vec![54],
        "the lost water is recorded as spilled, once"
    );
    keep(&mut w);
    assert!(
        w.events
            .drain()
            .iter()
            .all(|e| e.kind_name() != "water_spilled"),
        "an empty store spills nothing more"
    );
    // A barrel built later starts empty.
    w.structures.push(barrel_at(950, HOME.offset(1, 0, 0)));
    keep(&mut w);
    assert_eq!(store(&w, cid), 0);
}

#[test]
fn control_one_of_two_barrels_lost_keeps_the_store() {
    let (mut w, cid) = stocked(2);
    w.structures.retain(|s| s.id != StructureId(900));
    keep(&mut w);
    assert_eq!(store(&w, cid), 54);
}

#[test]
fn a_count_with_no_barrel_in_an_old_save_leaves_one_line() {
    let (mut w, cid) = stocked(0);
    w.events.drain();
    keep(&mut w);
    assert_eq!(store(&w, cid), 0);
    let lines = w
        .events
        .drain()
        .iter()
        .filter(|e| e.kind_name() == "water_spilled")
        .count();
    assert_eq!(lines, 1);
}

/// #1972: a camp that moves leaves its barrel and the water in it behind; the next hourly check
/// finds no barrel by the new home and empties the store, and a barrel built after starts empty.
/// (A barrel finished at the new home within the hour of the move, before that check, still
/// takes the count with it: rare, and why #1972 is only part closed.)
#[test]
fn a_camp_that_moves_does_not_carry_its_stored_water_to_a_new_barrel() {
    let (mut w, cid) = stocked(1);
    let new_home = HOME.offset(30, 0, 0);
    w.communities.iter_mut().find(|c| c.id == cid).unwrap().home = new_home;
    keep(&mut w);
    assert_eq!(store(&w, cid), 0, "the old barrel's water stays with it");
    w.structures.push(barrel_at(960, new_home.offset(1, 0, 0)));
    keep(&mut w);
    assert_eq!(store(&w, cid), 0, "a new barrel starts empty");
}
