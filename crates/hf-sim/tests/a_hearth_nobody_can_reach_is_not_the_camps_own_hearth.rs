//! #2098: the planner counted the camp's hearths through a distance circle with no reach term, so
//! a hearth sealed in a rock pocket twelve tiles from home read as the camp's own, no hearth was
//! ever ordered while it stood, and a winter froze seven of ten founders beside a fire nobody
//! could walk to. A hearth counts as the camp's own only where someone from home can stand at it
//! (its own tile or a tile beside it). Beds and material counts, which share the circle, are not
//! changed here.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);
/// Eight tiles from home: inside the forty-five the planner counts a camp's things over.
const FAR: TilePos = TilePos::new(38, 30, 2);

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

fn hearth_orders(w: &World, who: CommunityId) -> usize {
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
        .count()
}

fn stone_orders(w: &World, who: CommunityId) -> usize {
    w.designations
        .iter()
        .filter(|d| {
            !d.done
                && d.community == Some(who)
                && matches!(d.kind, DesignationKind::Mine | DesignationKind::DigStairs)
        })
        .count()
}

/// The fault: the camp's only hearth is shut in rock eight tiles away. Nobody from home can stand
/// at it, so the camp has no hearth and the planner orders one.
#[test]
fn a_hearth_shut_in_rock_is_not_the_camps_own() {
    let (mut w, cid) = camp(2098);
    lay(&mut w, ItemKind::RoughStone, 4);
    hearth(&mut w, FAR, true);
    pass(&mut w);
    assert_eq!(hearth_orders(&w, cid), 1, "no hearth was ordered");
}

/// Control: the same hearth with its ring open is the camp's own, and nothing is ordered.
#[test]
fn a_hearth_in_the_open_is_the_camps_own() {
    let (mut w, cid) = camp(2098);
    lay(&mut w, ItemKind::RoughStone, 4);
    hearth(&mut w, FAR, false);
    pass(&mut w);
    assert_eq!(hearth_orders(&w, cid), 0);
}

/// Control: a hearth beside home is counted as before.
#[test]
fn a_hearth_beside_home_is_the_camps_own() {
    let (mut w, cid) = camp(2098);
    lay(&mut w, ItemKind::RoughStone, 4);
    hearth(&mut w, HOME.offset(2, 0, 0), false);
    pass(&mut w);
    assert_eq!(hearth_orders(&w, cid), 0);
}

/// Control: with no hearth anywhere one is ordered, as before.
#[test]
fn a_camp_with_no_hearth_orders_one() {
    let (mut w, cid) = camp(2098);
    lay(&mut w, ItemKind::RoughStone, 4);
    pass(&mut w);
    assert_eq!(hearth_orders(&w, cid), 1);
}

/// A hearth shut in rock leaves the stone for a new one wanted: dressed blocks alone do not fill
/// the new hearth's order, so the planner also posts the cut that gives it rough stone (#2101).
#[test]
fn a_hearth_shut_in_rock_leaves_the_stone_for_a_new_one_wanted() {
    let (mut w, cid) = camp(2098);
    lay(&mut w, ItemKind::StoneBlock, 20);
    hearth(&mut w, FAR, true);
    pass(&mut w);
    assert!(stone_orders(&w, cid) >= 1, "no cut was posted");
}

/// Home's own tile is shut in, as by a house whose door is not yet hung, and the camp has moved
/// from the founding site. Its people outside still use the hearth, so none is ordered: each new
/// one was lost the same way, and a camp built forty-four in five days.
#[test]
fn a_hearth_the_people_can_reach_counts_while_home_is_shut_in() {
    let (mut w, cid) = camp(2098);
    lay(&mut w, ItemKind::RoughStone, 4);
    hearth(&mut w, FAR, false);
    w.meta.founding_site = TilePos::new(15, 15, 2);
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    for dx in -1..=1 {
        for dy in -1..=1 {
            if (dx, dy) != (0, 0) {
                let p = home.offset(dx, dy, 0);
                w.structures.retain(|s| s.pos != p);
                w.grid.set(p, Tile::solid(Material::GRANITE));
            }
        }
    }
    for a in w.agents.iter_mut() {
        a.pos = home.offset(5, 5, 0);
    }
    w.rebuild_caches();
    w.ensure_nav();
    pass(&mut w);
    assert_eq!(hearth_orders(&w, cid), 0, "a second hearth was ordered");
}
