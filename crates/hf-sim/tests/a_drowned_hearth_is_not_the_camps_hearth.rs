//! FROZE-3b: on seed 5 the camp lay under a flood and its one hearth was drowned, yet it still
//! counted as the camp's hearth, so no second fire was ever planned and people froze on dry
//! ground beside a camp with no fire. A hearth the flood has drowned or stands in the way of is
//! not a hearth the camp has tonight: it plans another on dry ground, and the old one counts
//! again when the water is gone.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);

/// One camp of eight on flat ground over granite, no hearth and nothing lying anywhere, with
/// four rough stone at hand so the stone count is not what is being read.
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
    w.rebuild_caches();
    w.ensure_nav();
    (w, cid)
}

fn lay(w: &mut World, kind: ItemKind, n: u32) {
    w.create_item(
        kind,
        n,
        ItemPlace::Ground(HOME.offset(3, 3, 0)),
        0.6,
        "test",
    );
}

/// A lit hearth at `at`, shut in by rock on all eight sides when `sealed`.
fn hearth(w: &mut World, at: TilePos, sealed: bool) {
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
    w.place_structure(StructureKind::Hearth, at, Material::STONE_BLOCK, true);
    w.rebuild_caches();
    w.ensure_nav();
}

/// One hourly pass of the planner.
fn pass(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
}

fn flood_round(w: &mut World, at: TilePos) {
    for dx in -3..=3 {
        for dy in -3..=3 {
            w.waters.full.insert(at.offset(dx, dy, 0));
        }
    }
}

fn hearth_order_spots(w: &World, who: CommunityId) -> Vec<TilePos> {
    w.designations
        .iter()
        .filter(|d| {
            !d.done
                && d.community == Some(who)
                && matches!(
                    d.kind,
                    DesignationKind::BuildStructure(StructureKind::Hearth, _)
                )
        })
        .map(|d| d.pos)
        .collect()
}

#[test]
fn a_drowned_hearth_is_not_the_camps_hearth_and_another_is_planned_on_dry_ground() {
    let (mut w, cid) = camp(3003);
    lay(&mut w, ItemKind::RoughStone, 4);
    hearth(&mut w, HOME.offset(2, 0, 0), false);
    flood_round(&mut w, HOME.offset(2, 0, 0));
    pass(&mut w);
    let spots = hearth_order_spots(&w, cid);
    assert_eq!(spots.len(), 1, "no second hearth was ordered: {spots:?}");
    assert!(
        !hf_sim::systems::hazards::in_floods_way(&w, spots[0]),
        "the new hearth was set in the flood's way: {spots:?}"
    );
}

#[test]
fn the_same_hearth_with_no_flood_is_the_camps_own() {
    let (mut w, cid) = camp(3003);
    lay(&mut w, ItemKind::RoughStone, 4);
    hearth(&mut w, HOME.offset(2, 0, 0), false);
    pass(&mut w);
    assert!(hearth_order_spots(&w, cid).is_empty());
}

/// Flood water by every place they could build: deep water in one tile of sixteen, so there is
/// ground to build on, all of it by the flood.
fn flood_all_round(w: &mut World) {
    for dx in (-28..=28).step_by(4) {
        for dy in (-28..=28).step_by(4) {
            w.waters.full.insert(HOME.offset(dx, dy, 0));
        }
    }
}

/// Another hearth by the flood would not count either: they wait for the water to go, and do not
/// set one after another until the stone runs out.
#[test]
fn a_camp_with_no_dry_ground_does_not_order_hearth_after_hearth() {
    let (mut w, cid) = camp(3003);
    lay(&mut w, ItemKind::RoughStone, 4);
    hearth(&mut w, HOME.offset(2, 0, 0), false);
    flood_all_round(&mut w);
    pass(&mut w);
    let spots = hearth_order_spots(&w, cid);
    assert!(spots.is_empty(), "set by the flood again: {spots:?}");
}

/// The same ground and flood with no hearth at all: they still build where they can.
#[test]
fn a_camp_with_no_hearth_builds_by_the_flood_when_nowhere_is_dry() {
    let (mut w, cid) = camp(3003);
    lay(&mut w, ItemKind::RoughStone, 4);
    flood_all_round(&mut w);
    pass(&mut w);
    assert_eq!(hearth_order_spots(&w, cid).len(), 1);
}
