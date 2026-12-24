//! #1710: a shrub springs up beside a felled tree's stump only on ground a seed can root in.
//! Bare rock, a laid stone floor and ground with a lot of logs on it are not open soil; grass,
//! sand and the like still are. Every arm is the same field of stumps, each with its four
//! neighbours made of the arm's ground, so the only thing that differs is what the shrub would
//! stand on.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile};
use hf_sim::World;

const NEIGHBOURS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// A flat empty field with no people, animals or plants, on ground level 1 (so the surface is 2).
fn field(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.items.clear();
    w.structures.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w
}

/// Where the stumps stand: a grid far enough apart that none crowds another.
fn stump_sites() -> Vec<TilePos> {
    let mut v = Vec::new();
    for j in 0..8 {
        for i in 0..8 {
            v.push(TilePos::new(10 + i * 6, 10 + j * 6, 2));
        }
    }
    v
}

/// A field of stumps whose four neighbours are made over by `prepare`.
fn stumped(seed: u64, prepare: impl Fn(&mut World, TilePos)) -> World {
    let mut w = field(seed);
    for (k, s) in stump_sites().into_iter().enumerate() {
        w.plants
            .push(Plant::new(s, PlantKind::Stump, 1.0, k as u32));
        for (dx, dy) in NEIGHBOURS {
            prepare(&mut w, s.offset(dx, dy, 0));
        }
    }
    w.rebuild_caches();
    w
}

/// The ground under the neighbour is `m`, bare (solid, as rock or a laid floor is).
fn ground_of(m: Material) -> impl Fn(&mut World, TilePos) {
    move |w, q| {
        w.grid.set(q.offset(0, 0, -1), Tile::solid(m));
    }
}

/// Run the territory's days through the spring and summer, one ecology step each, and count the
/// shrubs that sprang up. Each must stand beside a stump.
fn sprouts(w: &mut World) -> Vec<TilePos> {
    let stumps = stump_sites();
    for day in 0..40u64 {
        w.meta.tick = day * TICKS_PER_DAY + TICKS_PER_HOUR * 4 + 1;
        hf_sim::ecology::step(w);
    }
    let shrubs: Vec<TilePos> = w
        .plants
        .iter()
        .filter(|p| p.alive && p.kind == PlantKind::Shrub)
        .map(|p| p.pos)
        .collect();
    assert!(
        shrubs
            .iter()
            .all(|p| stumps.iter().any(|s| s.z == p.z && s.dist(*p) == 1)),
        "only beside a stump: {shrubs:?}"
    );
    shrubs
}

#[test]
fn shrubs_sprout_on_grass_beside_a_stump() {
    // The control for every case below: the same field with its own grass.
    let mut w = stumped(1710, |_, _| {});
    let n = sprouts(&mut w).len();
    assert!(n >= 5, "shrubs sprang up on open grass: {n}");
}

#[test]
fn shrubs_sprout_on_the_surface_grounds_of_the_territory() {
    // None of the territory's own ground is shut out: each of these takes shrubs.
    for m in [
        Material::SOIL,
        Material::MEADOW,
        Material::MOSS,
        Material::SAND,
        Material::GRAVEL,
        Material::SCREE,
        Material::PACKED_EARTH,
        Material::PEAT,
        Material::FROZEN_SOIL,
    ] {
        let mut w = stumped(1710, ground_of(m));
        let n = sprouts(&mut w).len();
        assert!(n >= 5, "shrubs sprang up on {m:?}: {n}");
    }
}

#[test]
fn no_shrub_sprouts_on_bare_granite() {
    let mut w = stumped(1710, ground_of(Material::GRANITE));
    assert_eq!(sprouts(&mut w), vec![], "nothing roots in bare granite");
}

#[test]
fn no_shrub_sprouts_on_the_other_bare_rocks() {
    for m in [
        Material::LIMESTONE,
        Material::SANDSTONE,
        Material::SLATE,
        Material::BASALT,
        Material::MARBLE,
    ] {
        let mut w = stumped(1710, ground_of(m));
        assert_eq!(sprouts(&mut w), vec![], "nothing roots in {m:?}");
    }
}

#[test]
fn no_shrub_sprouts_on_a_laid_stone_floor() {
    // A ground floor is laid by replacing the ground tile with the block (systems/work.rs).
    let mut w = stumped(1710, ground_of(Material::STONE_BLOCK));
    assert_eq!(sprouts(&mut w), vec![], "nothing roots in stone block");
    // An upper-style floor on the tile itself, over grass.
    let mut w = stumped(1710, |w, q| {
        w.grid.set(q, Tile::floor(Material::STONE_BLOCK));
        assert_eq!(w.grid.get(q).shape, Shape::Floor);
    });
    assert_eq!(sprouts(&mut w), vec![], "nothing roots through a floor");
}

#[test]
fn no_shrub_sprouts_under_a_lot_of_logs() {
    let mut w = stumped(1710, |w, q| {
        w.create_item(ItemKind::Log, 4, ItemPlace::Ground(q), 0.5, "test");
    });
    assert_eq!(sprouts(&mut w), vec![], "no shrub under a lot of logs");
    // Control: a lot a few tiles off, not beside any stump, takes nothing from the sprouts.
    let mut w = stumped(1710, |_, _| {});
    w.create_item(
        ItemKind::Log,
        4,
        ItemPlace::Ground(TilePos::new(5, 5, 2)),
        0.5,
        "test",
    );
    assert!(sprouts(&mut w).len() >= 5, "shrubs still sprang up");
}

#[test]
fn a_structure_or_a_plant_still_keeps_a_shrub_off() {
    let mut w = stumped(1710, |w, q| {
        let id = w.alloc_structure_id();
        w.structures.push(Structure {
            id,
            kind: StructureKind::Barrel,
            pos: q,
            material: Material::WOOD,
            progress: 1.0,
            active: false,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        });
    });
    assert_eq!(sprouts(&mut w), vec![], "no shrub under a barrel");

    let mut w = stumped(1710, |w, q| {
        w.plants.push(Plant::new(q, PlantKind::Fern, 0.5, 0));
    });
    let before = w.plants.len();
    let n = sprouts(&mut w).len();
    assert_eq!(n, 0, "no shrub where a plant already grows");
    assert_eq!(w.plants.len(), before, "nothing was added");
}
