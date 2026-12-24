//! #1783: a finished first house and six people are no reason to dig a cellar. The stairs are
//! begun when the stores hold food enough to be kept below ground; with none stored, nothing is
//! dug.

use hf_sim::ids::TilePos;
use hf_sim::systems::settlement::CELLAR_FOOD_STACKS;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const ORIGIN: TilePos = TilePos::new(20, 22, 2);
/// Where the house's stair goes down (its layout's stair tile).
const STAIR: (i32, i32) = (22, 23);

fn colony() -> World {
    let mut w = World::generate(112, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.build_house(ORIGIN.x, ORIGIN.y, 7, 6, 1, Material::WOOD, Material::WOOD);
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .house_sites
        .push(ORIGIN);
    for i in 0..30 {
        w.drop_item(
            hf_sim::items::ItemKind::Log,
            3,
            TilePos::new(34 + i % 6, 34 + i / 6, 2),
        );
    }
    w
}

fn food_stacks(w: &World) -> usize {
    w.items.iter().filter(|it| it.kind.is_food()).count()
}

/// Whether stairs are ordered down from the house's stair tile within a day. Other orders for
/// stairs (a quarry's shaft, a well's) are elsewhere.
fn digs_a_cellar(w: &mut World) -> bool {
    for _ in 0..TICKS_PER_DAY {
        w.step();
        if w.designations.iter().any(|d| {
            d.kind == DesignationKind::DigStairs && d.pos.x == STAIR.0 && d.pos.y == STAIR.1
        }) {
            return true;
        }
    }
    false
}

#[test]
fn six_people_and_a_house_with_nothing_to_store_dig_no_cellar() {
    let mut w = colony();
    w.items.retain(|it| !it.kind.is_food());
    assert_eq!(food_stacks(&w), 0);
    assert!(!digs_a_cellar(&mut w));
}

#[test]
fn a_store_of_food_still_starts_the_cellar() {
    let mut w = colony();
    for i in 0..6 {
        w.drop_item(
            hf_sim::items::ItemKind::Berries,
            3,
            TilePos::new(28 + i, 33, 2),
        );
    }
    assert!(
        food_stacks(&w) >= CELLAR_FOOD_STACKS,
        "the stores hold enough: {}",
        food_stacks(&w)
    );
    assert!(digs_a_cellar(&mut w));
}
