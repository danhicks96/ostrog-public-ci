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

fn store(w: &World, cid: hf_sim::ids::CommunityId) -> u32 {
    w.communities.iter().find(|c| c.id == cid).unwrap().water
}

#[test]
fn the_last_barrels_loss_takes_the_stored_water_with_it() {
    let (mut w, cid) = stocked(1);
    hf_sim::water::plan_store(&mut w, cid, HOME);
    assert_eq!(store(&w, cid), 54, "a barrel stands: the store is kept");
    w.structures.retain(|s| s.kind != StructureKind::Barrel);
    hf_sim::water::plan_store(&mut w, cid, HOME);
    assert_eq!(store(&w, cid), 0);
    // A barrel built later starts empty.
    w.structures.push(barrel_at(950, HOME.offset(1, 0, 0)));
    hf_sim::water::plan_store(&mut w, cid, HOME);
    assert_eq!(store(&w, cid), 0);
}

#[test]
fn control_one_of_two_barrels_lost_keeps_the_store() {
    let (mut w, cid) = stocked(2);
    w.structures.retain(|s| s.id != StructureId(900));
    hf_sim::water::plan_store(&mut w, cid, HOME);
    assert_eq!(store(&w, cid), 54);
}

/// #1972: a camp that moves leaves its barrel and the water in it behind; a barrel built at the
/// new home starts empty, with nothing carried.
#[test]
fn a_camp_that_moves_does_not_carry_its_stored_water_to_a_new_barrel() {
    let (mut w, cid) = stocked(1);
    let new_home = HOME.offset(30, 0, 0);
    w.communities.iter_mut().find(|c| c.id == cid).unwrap().home = new_home;
    hf_sim::water::plan_store(&mut w, cid, new_home);
    assert_eq!(store(&w, cid), 0, "the old barrel's water stays with it");
    w.structures.push(barrel_at(960, new_home.offset(1, 0, 0)));
    hf_sim::water::plan_store(&mut w, cid, new_home);
    assert_eq!(store(&w, cid), 0, "a new barrel starts empty");
}
