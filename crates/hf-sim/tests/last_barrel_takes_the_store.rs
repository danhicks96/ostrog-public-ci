//! #1966: a household's stored water is kept in a barrel by home. The count is one number, not a
//! tally per barrel, so when the last sound barrel is gone (burned, fallen, crushed, buried or
//! ruined) the count goes to nothing with it, and a barrel built afterwards serves only what has
//! been carried to it. With another sound barrel standing, the count is kept as it was.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const SEED: u64 = 1966;
const STORED: u32 = 30;

/// Flat dry ground with no water in reach (only a barrel can serve a drink), three people, and a
/// finished sound barrel two tiles from home with `STORED` drinks in the household's store.
fn camp() -> (World, CommunityId, TilePos, TilePos) {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 9;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    let at = home.offset(2, 2, 0);
    put_barrel(&mut w, at, 1.0, 1.0);
    store_mut(&mut w, cid, STORED);
    w.ensure_nav();
    (w, cid, home, at)
}

fn put_barrel(w: &mut World, at: TilePos, progress: f32, condition: f32) {
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind: StructureKind::Barrel,
        pos: at,
        material: Material::WOOD,
        progress,
        active: false,
        condition,
        owner: None,
        quality: 0.5,
    });
    w.rebuild_caches();
}

fn store(w: &World, cid: CommunityId) -> u32 {
    w.communities.iter().find(|c| c.id == cid).unwrap().water
}

fn store_mut(w: &mut World, cid: CommunityId, n: u32) {
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .water = n;
}

/// One hourly reading of the stores, as the pipeline gives it.
fn read_stores(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 41;
    hf_sim::water::keep_store(w);
}

/// Whether the first of the household, standing beside `at` with a thirst, drinks.
fn drinks_beside(w: &mut World, at: TilePos) -> bool {
    let i = w
        .agents
        .iter()
        .position(|a| a.species == hf_sim::agents::Species::Person)
        .unwrap();
    w.agents[i].pos = at.offset(1, 0, 0);
    w.agents[i].needs.thirst = 0.1;
    hf_sim::water::drink(w, i)
}

/// The store goes with the last barrel when the barrel is taken away as every removal site
/// takes a structure (`retain` by id).
#[test]
fn the_store_goes_with_the_last_barrel() {
    let (mut w, cid, _, at) = camp();
    read_stores(&mut w);
    assert_eq!(store(&w, cid), STORED, "kept while the barrel stands");
    w.structures.retain(|s| s.pos != at);
    w.rebuild_caches();
    read_stores(&mut w);
    assert_eq!(store(&w, cid), 0, "the water went with the barrel");
}

/// The same through a real removal: the barrel burns down in the hazards' own fire steps, in
/// clear weather and with nobody to douse it.
#[test]
fn a_barrel_burned_down_takes_its_store() {
    let (mut w, cid, _, at) = camp();
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.temperature_c = 15.0;
    wx.sky = hf_sim::systems::weather::Sky::Clear;
    w.force_weather = Some(wx);
    w.weather = wx;
    assert!(w.ignite(at, "test"), "a wooden barrel burns");
    let mut gone = false;
    for _ in 0..400 {
        w.meta.tick = (w.meta.tick / hf_sim::systems::hazards::FIRE_STEP + 1)
            * hf_sim::systems::hazards::FIRE_STEP;
        hf_sim::systems::hazards::step(&mut w);
        if !w
            .structures
            .iter()
            .any(|s| s.kind == StructureKind::Barrel && s.pos == at)
        {
            gone = true;
            break;
        }
    }
    assert!(gone, "the barrel burned away");
    assert_eq!(store(&w, cid), STORED, "not read yet");
    read_stores(&mut w);
    assert_eq!(store(&w, cid), 0, "the water burned with it");
}

/// The pipeline reads the stores itself, each hour, with nothing else asked of it.
#[test]
fn the_pipeline_reads_the_stores_each_hour() {
    let (mut w, cid, _, at) = camp();
    w.structures.retain(|s| s.pos != at);
    w.rebuild_caches();
    for _ in 0..2 * TICKS_PER_HOUR {
        w.step();
    }
    assert_eq!(store(&w, cid), 0);
}

/// A barrel put up where the old one stood serves no water that nobody carried to it.
#[test]
fn a_new_barrel_serves_no_water_nobody_carried() {
    let (mut w, cid, home, at) = camp();
    w.structures.retain(|s| s.pos != at);
    w.rebuild_caches();
    read_stores(&mut w);
    assert_eq!(store(&w, cid), 0);
    put_barrel(&mut w, at, 1.0, 1.0);
    read_stores(&mut w);
    assert!(hf_sim::water::barrel(&w, home).is_some(), "a sound barrel");
    assert!(!drinks_beside(&mut w, at), "nothing in it to drink");
    assert_eq!(store(&w, cid), 0, "and nothing to debit");
}

/// While the replacement is still going up there is no barrel, and what was stored is not kept
/// for the day it is finished.
#[test]
fn an_unfinished_barrel_keeps_no_store() {
    let (mut w, cid, home, at) = camp();
    w.structures.retain(|s| s.pos != at);
    put_barrel(&mut w, at.offset(1, 0, 0), 0.5, 1.0);
    read_stores(&mut w);
    assert!(hf_sim::water::barrel(&w, home).is_none());
    assert_eq!(store(&w, cid), 0);
}

/// A barrel with no condition left is not a barrel: it serves nothing and keeps nothing.
#[test]
fn a_ruined_barrel_keeps_no_store() {
    let (mut w, cid, home, at) = camp();
    w.structures
        .iter_mut()
        .find(|s| s.pos == at)
        .unwrap()
        .condition = 0.0;
    assert!(hf_sim::water::barrel(&w, home).is_none(), "ruined");
    assert!(!drinks_beside(&mut w, at), "not drunk from");
    read_stores(&mut w);
    assert_eq!(store(&w, cid), 0);
}

/// Control: a worn barrel with some condition left is sound and keeps what is stored.
#[test]
fn a_worn_barrel_keeps_its_store() {
    let (mut w, cid, home, at) = camp();
    w.structures
        .iter_mut()
        .find(|s| s.pos == at)
        .unwrap()
        .condition = 0.05;
    for _ in 0..24 {
        read_stores(&mut w);
    }
    assert!(hf_sim::water::barrel(&w, home).is_some());
    assert_eq!(store(&w, cid), STORED);
    assert!(drinks_beside(&mut w, at), "drunk from");
    assert_eq!(store(&w, cid), STORED - 1);
}

/// Control: losing one of two sound barrels by home leaves the store as it was, and the one
/// left serves it.
#[test]
fn one_of_two_barrels_lost_keeps_the_store() {
    let (mut w, cid, home, at) = camp();
    let second = home.offset(-2, 2, 0);
    put_barrel(&mut w, second, 1.0, 1.0);
    read_stores(&mut w);
    assert_eq!(store(&w, cid), STORED);
    w.structures.retain(|s| s.pos != at);
    w.rebuild_caches();
    read_stores(&mut w);
    assert_eq!(hf_sim::water::barrel(&w, home), Some(second));
    assert_eq!(store(&w, cid), STORED, "the water is in the barrel left");
    assert!(drinks_beside(&mut w, second));
    assert_eq!(store(&w, cid), STORED - 1);
}

/// Control: with its barrel standing a household's store is kept hour after hour and drunk a
/// drink at a time; a household with nothing stored is left alone.
#[test]
fn a_standing_barrel_keeps_its_store_and_is_drunk_from() {
    let (mut w, cid, _, at) = camp();
    for _ in 0..48 {
        read_stores(&mut w);
    }
    assert_eq!(store(&w, cid), STORED);
    assert!(drinks_beside(&mut w, at));
    assert_eq!(store(&w, cid), STORED - 1);
    store_mut(&mut w, cid, 0);
    read_stores(&mut w);
    assert_eq!(store(&w, cid), 0);
}

/// A second household's store, with its own barrel, is not touched by the first one's loss; and
/// one with a count but no barrel at all is read as empty.
#[test]
fn each_household_is_read_by_its_own_barrel() {
    let (mut w, cid, _, at) = camp();
    let other_home = TilePos::new(10, 10, 2);
    let other = w.found_community(other_home);
    put_barrel(&mut w, other_home.offset(2, 2, 0), 1.0, 1.0);
    store_mut(&mut w, other, 20);
    w.structures.retain(|s| s.pos != at);
    w.rebuild_caches();
    read_stores(&mut w);
    assert_eq!(store(&w, cid), 0, "the first lost its barrel");
    assert_eq!(store(&w, other), 20, "the second still has its own");
    let third = w.found_community(TilePos::new(50, 50, 2));
    store_mut(&mut w, third, 12);
    read_stores(&mut w);
    assert_eq!(store(&w, third), 0, "a count with no barrel is empty");
    assert_eq!(store(&w, other), 20);
}

/// The reading is only of what is stored: the count saved and read back is the count kept, and
/// the next reading agrees.
#[test]
fn the_count_survives_a_save() {
    let (mut w, cid, _, at) = camp();
    read_stores(&mut w);
    let saved = serde_json::to_string(&w.communities).unwrap();
    w.communities = serde_json::from_str(&saved).unwrap();
    read_stores(&mut w);
    assert_eq!(store(&w, cid), STORED);
    w.structures.retain(|s| s.pos != at);
    w.rebuild_caches();
    read_stores(&mut w);
    let saved = serde_json::to_string(&w.communities).unwrap();
    w.communities = serde_json::from_str(&saved).unwrap();
    read_stores(&mut w);
    assert_eq!(store(&w, cid), 0);
}
