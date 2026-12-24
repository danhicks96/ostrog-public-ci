//! #1922: the planner offered a surface tree to fell only within forty tiles of home, however
//! badly a settlement with no wood at all needed one: with the nearest mature tree at forty-one
//! no felling order was ever posted. A settlement with no log and no firewood, and no tree it
//! could fell nearer, now looks as far as sixty tiles for one it can reach, nearest first. With
//! wood in the stores, or a tree within forty, nobody is sent farther, and a tree no one can
//! reach is never ordered. Whether anyone goes is theirs to weigh.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(10, 30, 2);

/// A wide flat meadow with three people at `HOME`, no wood anywhere and no tree yet.
fn meadow(seed: u64) -> World {
    let mut w = World::generate(
        seed,
        GenParams {
            width: 128,
            height: 64,
            ..GenParams::small()
        },
    );
    w.flatten(2, 2, 120, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.found_party(3);
    w.items
        .retain(|it| !matches!(it.kind, ItemKind::Log | ItemKind::Firewood));
    assert_eq!(w.communities.len(), 1);
    assert_eq!(w.communities[0].home, HOME);
    w
}

fn tree(w: &mut World, dx: i32, dy: i32) -> TilePos {
    let at = TilePos::new(HOME.x + dx, HOME.y + dy, HOME.z);
    w.plants.push(Plant::new(at, PlantKind::Tree, 1.0, 7));
    at
}

/// One hourly pass of the planner, then the tiles it has ordered felled.
fn felling(w: &mut World) -> Vec<TilePos> {
    w.rebuild_caches();
    w.ensure_nav();
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
    let mut at: Vec<TilePos> = w
        .designations
        .iter()
        .filter(|d| !d.done && d.kind == DesignationKind::Chop)
        .map(|d| d.pos)
        .collect();
    at.sort_by_key(|p| (p.x, p.y));
    at
}

/// Control: a tree forty tiles out is felled for a settlement with no wood, as it always was.
#[test]
fn a_tree_forty_tiles_out_is_ordered() {
    let mut w = meadow(1922);
    let t = tree(&mut w, 40, 0);
    assert_eq!(felling(&mut w), vec![t]);
}

/// The fault: with no wood, a tree forty-one tiles out was never ordered.
#[test]
fn a_tree_forty_one_tiles_out_is_ordered_when_there_is_no_wood() {
    let mut w = meadow(1922);
    let t = tree(&mut w, 41, 0);
    assert_eq!(felling(&mut w), vec![t]);
}

#[test]
fn a_tree_fifty_five_tiles_out_is_ordered_when_there_is_no_wood() {
    let mut w = meadow(1922);
    let t = tree(&mut w, 55, 0);
    assert_eq!(felling(&mut w), vec![t]);
}

/// The reach is sixty tiles, as for the caverns' fungus trees: a tree at sixty is ordered and
/// one at sixty-one is not.
#[test]
fn the_far_reach_ends_at_sixty_tiles() {
    let mut w = meadow(1922);
    let t = tree(&mut w, 60, 0);
    assert_eq!(felling(&mut w), vec![t]);
    let mut w = meadow(1922);
    tree(&mut w, 61, 0);
    assert!(felling(&mut w).is_empty());
}

/// The nearest of several far trees is ordered first.
#[test]
fn the_nearest_far_tree_comes_first() {
    let mut w = meadow(1922);
    let far = tree(&mut w, 58, 0);
    let near = tree(&mut w, 44, 3);
    let order = felling(&mut w);
    assert!(order.contains(&near) && order.contains(&far), "{order:?}");
    let first = w
        .designations
        .iter()
        .find(|d| d.kind == DesignationKind::Chop)
        .map(|d| d.pos);
    assert_eq!(first, Some(near));
}

/// Control: a log in the stores is wood in stock, and nobody is sent to a far tree.
#[test]
fn a_log_in_the_stores_keeps_the_far_tree_unordered() {
    let mut w = meadow(1922);
    tree(&mut w, 45, 0);
    w.create_item(ItemKind::Log, 1, ItemPlace::Ground(HOME), 0.6, "test");
    assert!(felling(&mut w).is_empty());
}

/// Control: nor is firewood.
#[test]
fn firewood_in_the_stores_keeps_the_far_tree_unordered() {
    let mut w = meadow(1922);
    tree(&mut w, 45, 0);
    w.create_item(ItemKind::Firewood, 2, ItemPlace::Ground(HOME), 0.6, "test");
    assert!(felling(&mut w).is_empty());
}

/// Control: with a tree to fell within forty tiles, only that one is ordered, however many
/// stand beyond it.
#[test]
fn a_nearer_tree_keeps_the_far_ones_unordered() {
    let mut w = meadow(1922);
    let near = tree(&mut w, 20, 0);
    tree(&mut w, 45, 0);
    tree(&mut w, 50, 4);
    assert_eq!(felling(&mut w), vec![near]);
}

/// Control: a nearer tree that already has its order is no reason to send anyone farther.
#[test]
fn a_felling_already_ordered_nearer_keeps_the_far_ones_unordered() {
    let mut w = meadow(1922);
    let near = tree(&mut w, 20, 0);
    tree(&mut w, 45, 0);
    assert_eq!(felling(&mut w), vec![near]);
    // Another hour with that order still open.
    assert_eq!(felling(&mut w), vec![near]);
}

/// A tree walled into a pocket nobody can walk to is never ordered; the same tree in the open
/// is.
#[test]
fn an_unreachable_far_tree_is_never_ordered() {
    let mut open = meadow(1922);
    let t = tree(&mut open, 50, 0);
    assert_eq!(felling(&mut open), vec![t]);

    let mut w = meadow(1922);
    let t = tree(&mut w, 50, 0);
    // A ring of stone two tiles out from the tree, so its four sides are open ground that no
    // one can reach from home.
    for x in -2i32..=2 {
        for y in -2i32..=2 {
            if x.abs().max(y.abs()) == 2 {
                w.grid
                    .set(t.offset(x, y, 0), Tile::solid(Material::STONE_BLOCK));
            }
        }
    }
    assert!(felling(&mut w).is_empty());
}
