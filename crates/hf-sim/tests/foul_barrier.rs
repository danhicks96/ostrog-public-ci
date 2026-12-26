//! #1724: rot and the dead foul only water they are open to. A source sealed in stone below a pond
//! fouls nothing on the far side of the rock; a pool in a cave, below dry ground, is fouled by a
//! source that lies beside it. The exposed shore, flush or a bank a level up, is as it was.

use hf_sim::floods;
use hf_sim::ids::TilePos;
use hf_sim::items::{Item, ItemKind, ItemPlace};
use hf_sim::systems::water_quality::{self, FOUL_HOURS};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    }
}

/// Flat ground at level 1 (water stands at 2) with a five-by-five pond at x and y 20 to 24.
fn pond(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(40, 40, 2);
    for y in 20..=24 {
        for x in 20..=24 {
            w.grid.set(TilePos::new(x, y, 2), water_tile());
        }
    }
    w
}

fn rot_at(w: &mut World, p: TilePos, rot: f32) {
    let id = w.alloc_item_id();
    w.items.push(Item {
        id,
        kind: ItemKind::RawMeat,
        count: 500, // a heap: W852-L, rotten food fouls by how much lies by how much water
        place: ItemPlace::Ground(p),
        quality: 0.5,
        material: Material::MEAT,
        story: None,
        rot,
        flood_ticks: 0,
        kept_by: None,
    });
}

/// A day of the system at the hour it runs, and the foul tiles it leaves.
fn fouled(w: &mut World) -> Vec<TilePos> {
    w.rebuild_caches();
    floods::survey(w);
    w.meta.tick = 9 * TICKS_PER_HOUR + 300;
    water_quality::step(w);
    let mut v: Vec<TilePos> = w.waters.foul.keys().copied().collect();
    v.sort();
    v
}

fn pond_edge() -> Vec<TilePos> {
    (21..=23).map(|y| TilePos::new(24, y, 2)).collect()
}

#[test]
fn food_rotting_on_the_shore_fouls_the_water_beside_it() {
    let mut w = pond(2852);
    rot_at(&mut w, TilePos::new(25, 22, 2), 0.9);
    assert_eq!(fouled(&mut w), pond_edge());
    assert!(w.waters.foul.values().all(|h| *h == FOUL_HOURS));
}

#[test]
fn food_on_a_bank_a_level_above_the_water_fouls_it_too() {
    let mut w = pond(2853);
    // The ground east of the pond a level higher: the one-level bank.
    for y in 15..=30 {
        for x in 25..=30 {
            w.grid
                .set(TilePos::new(x, y, 2), Tile::solid(Material::SOIL));
        }
    }
    rot_at(&mut w, TilePos::new(25, 22, 3), 0.9);
    assert_eq!(fouled(&mut w), pond_edge());
}

#[test]
fn food_sealed_in_granite_below_the_pond_fouls_none_of_it() {
    let mut w = pond(2854);
    // A cell at level 1 beside the pond's floor, shut in on every side at its own level and the one
    // below and from straight above; the pond's water stands a level higher beside it.
    let cell = TilePos::new(25, 22, 1);
    for dz in -1..=0 {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let p = cell.offset(dx, dy, dz);
                if p != cell {
                    w.grid.set(p, Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    w.grid
        .set(cell.offset(0, 0, 1), Tile::solid(Material::GRANITE));
    w.grid.set(cell, Tile::AIR);
    rot_at(&mut w, cell, 0.9);
    assert_eq!(fouled(&mut w), vec![], "nothing through the rock");
}

#[test]
fn food_two_levels_below_or_still_fresh_fouls_nothing() {
    let mut w = pond(2855);
    rot_at(&mut w, TilePos::new(25, 22, 0), 0.9);
    rot_at(&mut w, TilePos::new(25, 22, 2), 0.3);
    assert_eq!(fouled(&mut w), vec![]);
}

/// A cave at levels -3 and -2, x and y 30 to 34, shut in rock, with water standing in it at -3
/// along x 33, y 31 to 33.
fn cave(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(40, 40, 2);
    for y in 30..=34 {
        for x in 30..=34 {
            for z in -3..=-2 {
                w.grid.set(TilePos::new(x, y, z), Tile::AIR);
            }
        }
    }
    for y in 31..=33 {
        w.grid.set(TilePos::new(33, y, -3), water_tile());
    }
    w
}

#[test]
fn food_rotting_beside_a_cave_pool_fouls_it() {
    let mut w = cave(2856);
    rot_at(&mut w, TilePos::new(32, 32, -3), 0.9);
    let foul = fouled(&mut w);
    assert_eq!(
        foul,
        (31..=33)
            .map(|y| TilePos::new(33, y, -3))
            .collect::<Vec<_>>()
    );
}

#[test]
fn food_two_tiles_from_a_cave_pool_fouls_none_of_it() {
    let mut w = cave(2857);
    rot_at(&mut w, TilePos::new(31, 32, -3), 0.9);
    assert_eq!(fouled(&mut w), vec![]);
}

#[test]
fn food_below_a_cave_pools_floor_does_not_foul_it() {
    let mut w = cave(2858);
    // The source in a cell under the pool: rock between, as the water's floor.
    for y in 31..=33 {
        w.grid
            .set(TilePos::new(33, y, -4), Tile::solid(Material::GRANITE));
    }
    let cell = TilePos::new(32, 32, -4);
    w.grid.set(cell, Tile::AIR);
    rot_at(&mut w, cell, 0.9);
    assert_eq!(fouled(&mut w), vec![]);
}
