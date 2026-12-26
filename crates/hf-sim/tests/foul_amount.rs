//! W852-L: rotten food fouls water by how much of it lies there against how much water there
//! is. A few rotten berries by a pond foul nothing; a heap does; a body fouls whole.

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

fn rot_at(w: &mut World, p: TilePos, rot: f32, count: u32) {
    let id = w.alloc_item_id();
    w.items.push(Item {
        id,
        kind: ItemKind::Berries,
        count,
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

fn hours_after(count: u32) -> Option<u16> {
    let mut w = pond(2852);
    rot_at(&mut w, TilePos::new(25, 22, 2), 0.9, count);
    fouled(&mut w);
    w.waters.foul.values().copied().max()
}

#[test]
fn a_few_rotten_berries_by_a_pond_hardly_foul_it() {
    let mut w = pond(2852);
    rot_at(&mut w, TilePos::new(25, 22, 2), 0.9, 3);
    fouled(&mut w);
    let p = TilePos::new(24, 22, 2);
    assert!(water_quality::strength(&w, p) < 0.15);
}

#[test]
fn a_heap_makes_the_water_as_bad_as_it_gets() {
    let mut w = pond(2852);
    rot_at(&mut w, TilePos::new(25, 22, 2), 0.9, 500);
    fouled(&mut w);
    assert_eq!(water_quality::strength(&w, TilePos::new(24, 22, 2)), 1.0);
}

#[test]
fn a_heap_beside_the_pond_fouls_it() {
    assert_eq!(hours_after(500), Some(FOUL_HOURS));
}

#[test]
fn more_of_it_fouls_for_longer() {
    let few = hours_after(8).unwrap_or(0);
    let many = hours_after(20).unwrap_or(0);
    assert!(many > few, "{few} {many}");
    assert!(few < FOUL_HOURS);
}

#[test]
fn heaps_either_side_of_one_water_tile_add() {
    let mut w = pond(2852);
    rot_at(&mut w, TilePos::new(25, 21, 2), 0.9, 8);
    rot_at(&mut w, TilePos::new(25, 23, 2), 0.9, 8);
    fouled(&mut w);
    let both = w.waters.foul.get(&TilePos::new(24, 22, 2)).copied();
    assert!(
        both.is_some_and(|h| h > hours_after(8).unwrap_or(0)),
        "{both:?}"
    );
}
