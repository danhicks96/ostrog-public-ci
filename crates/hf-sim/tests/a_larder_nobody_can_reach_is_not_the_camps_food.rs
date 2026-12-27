//! #2096: the food ledger counted what lay inside the camp's distance circle, a circle with no
//! reach term, so a larder shut in a rock room a few tiles from home was priced as food in
//! hand. The days of eating read plenty, the planner sent nobody hunting or fishing, and a camp
//! could go hungry beside a store nobody could open. Ground food counts when someone from home,
//! or any living member where they stand, could walk to it. Hearths, beds and materials, which
//! share the circle, are not changed here.

use hf_sim::agents::Species;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::StructureKind;
use hf_sim::systems::settlement::food_days;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);
/// Eight tiles from home: inside the forty-five the ledger counts a camp's things over.
const FAR: TilePos = TilePos::new(38, 30, 2);

/// One camp of eight on flat ground over granite, nothing lying anywhere, and twelve hares about
/// so that a hunt can be ordered when food runs short.
fn camp(seed: u64) -> (World, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.grid.soil.clear();
    w.plants.clear();
    w.items.clear();
    for y in 0..64 {
        for x in 0..64 {
            for z in -8..=0 {
                w.grid
                    .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
            }
        }
    }
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.meta.autoplan = true;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.items.clear();
    w.structures.retain(|s| s.kind != StructureKind::Hearth);
    w.designations.clear();
    for i in 0..12 {
        w.spawn_agent(Species::Hare, HOME.offset(12 + i % 4, -6 + i / 4, 0));
    }
    w.rebuild_caches();
    w.ensure_nav();
    (w, cid)
}

/// `n` meals on the ground at `at`, shut in by rock on all eight sides when `sealed`.
fn larder(w: &mut World, at: TilePos, n: u32, sealed: bool) {
    if sealed {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx, dy) != (0, 0) {
                    w.grid
                        .set(at.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    w.create_item(ItemKind::Meal, n, ItemPlace::Ground(at), 0.6, "test");
    w.rebuild_caches();
    w.ensure_nav();
}

/// One hourly pass of the planner.
fn pass(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
}

fn hunts(w: &World, who: CommunityId) -> usize {
    w.designations
        .iter()
        .filter(|d| {
            !d.done && d.community == Some(who) && matches!(d.kind, DesignationKind::Hunt(_))
        })
        .count()
}

/// The fault: 240 meals lie in a rock room eight tiles from home. Nobody can walk to them, so
/// the camp holds what it held without them.
#[test]
fn a_larder_shut_in_rock_is_not_days_of_eating() {
    let (mut w, cid) = camp(2096);
    let bare = food_days(&w, cid);
    larder(&mut w, FAR, 240, true);
    let with = food_days(&w, cid);
    assert!(
        (with - bare).abs() < 1e-4,
        "days of eating {bare} bare, {with} with a larder shut in rock"
    );
}

/// The fault where it hurts: the planner reads the sealed larder as plenty and sends nobody
/// after game.
#[test]
fn a_larder_shut_in_rock_does_not_stop_a_hunt() {
    let (mut w, cid) = camp(2096);
    larder(&mut w, FAR, 240, true);
    pass(&mut w);
    assert_eq!(hunts(&w, cid), 1, "no hunt was ordered");
}

/// Control: the same larder with its ring open is the camp's food, in the days of eating...
#[test]
fn a_larder_in_the_open_is_days_of_eating() {
    let (mut w, cid) = camp(2096);
    let bare = food_days(&w, cid);
    larder(&mut w, FAR, 240, false);
    let with = food_days(&w, cid);
    assert!(
        with > bare + 1.0,
        "days of eating {bare} bare, {with} with it"
    );
}

/// ...and in the planner, which orders no hunt while the store is full.
#[test]
fn a_larder_in_the_open_stops_the_hunt() {
    let (mut w, cid) = camp(2096);
    larder(&mut w, FAR, 240, false);
    pass(&mut w);
    assert_eq!(hunts(&w, cid), 0);
}

/// Control: with no food anywhere a hunt is ordered, as before, so the staging can post one.
#[test]
fn a_camp_with_no_food_orders_a_hunt() {
    let (mut w, cid) = camp(2096);
    pass(&mut w);
    assert_eq!(hunts(&w, cid), 1);
}

/// Control: a living member standing in the room can walk to what lies there, as a hauler would
/// start from where they are, so the larder counts.
#[test]
fn a_larder_a_member_stands_beside_is_days_of_eating() {
    let (mut w, cid) = camp(2096);
    let bare = food_days(&w, cid);
    larder(&mut w, FAR, 240, true);
    let member = w
        .agents
        .iter()
        .position(|a| a.community == Some(cid) && a.alive)
        .unwrap();
    w.agents[member].pos = FAR;
    w.rebuild_caches();
    w.ensure_nav();
    let with = food_days(&w, cid);
    assert!(
        with > bare + 1.0,
        "days of eating {bare} bare, {with} with a member inside"
    );
}

/// Control: a stack lying on a tile no navigation region covers (here a tile of rock) cannot be
/// told apart from a sealed room by comparing regions, so it counts as it always did.
#[test]
fn a_stack_on_a_tile_no_region_covers_still_counts() {
    let (mut w, cid) = camp(2096);
    let bare = food_days(&w, cid);
    w.grid.set(FAR, Tile::solid(Material::GRANITE));
    larder(&mut w, FAR, 240, false);
    let with = food_days(&w, cid);
    assert!(
        with > bare + 1.0,
        "days of eating {bare} bare, {with} with it"
    );
}
