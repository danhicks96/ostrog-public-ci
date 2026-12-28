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
    rot_at(&mut w, TilePos::new(25, 22, 2), 0.9, 25);
    fouled(&mut w);
    assert_eq!(water_quality::strength(&w, TilePos::new(24, 22, 2)), 1.0);
}

#[test]
fn a_heap_beside_the_pond_fouls_it() {
    assert_eq!(hours_after(25), Some(FOUL_HOURS));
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

/// A cave at level -3 under dry ground, with a pool of `n` tiles along y 20, and the rot beside
/// its first tile.
fn cave_hours(n: i32, count: u32) -> Option<u16> {
    let mut w = World::generate(2853, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(40, 50, 2);
    for x in 10..=45 {
        w.grid.set(TilePos::new(x, 20, -3), Tile::AIR);
    }
    for x in 11..11 + n {
        w.grid.set(TilePos::new(x, 20, -3), water_tile());
    }
    rot_at(&mut w, TilePos::new(10, 20, -3), 0.9, count);
    fouled(&mut w);
    w.waters.foul.get(&TilePos::new(11, 20, -3)).copied()
}

#[test]
fn a_cave_pool_is_fouled_by_how_much_water_it_holds() {
    assert_eq!(cave_hours(25, 1), None, "one berry in 25 tiles of water");
    assert_eq!(cave_hours(24, 12), Some(FOUL_HOURS / 2));
    assert_eq!(cave_hours(25, 25), Some(FOUL_HOURS));
    assert_eq!(cave_hours(1, 1), Some(FOUL_HOURS), "a puddle of one tile");
}

/// A pool under a pond is its own water, not the pond's.
#[test]
fn a_cave_pool_under_a_pond_is_not_the_pond() {
    let mut w = pond(2854);
    let pool = TilePos::new(22, 22, -3);
    w.grid.set(pool, water_tile());
    let shore = pool.offset(1, 0, 0);
    w.grid.set(shore, Tile::AIR);
    rot_at(&mut w, shore, 0.9, 1);
    fouled(&mut w);
    assert_eq!(w.waters.foul.get(&pool), Some(&FOUL_HOURS));
}

/// The same person drinks at the same tile on four hundred days, well each time: how many of the
/// drinks bring the flux, with the tile holding so many hours of fouling.
fn sickened(hours: u16) -> usize {
    let mut w = pond(2855);
    w.weather.temperature_c = 10.0;
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let p = TilePos::new(24, 22, 2);
    w.agents[i].pos = p.offset(1, 0, 0);
    w.rebuild_caches();
    floods::survey(&mut w);
    w.waters.foul.insert(p, hours);
    (0..400)
        .filter(|day| {
            w.meta.tick = day * hf_sim::time::TICKS_PER_DAY + 9 * TICKS_PER_HOUR;
            w.agents[i].body.illness = None;
            w.agents[i].immune.clear();
            assert!(hf_sim::water::drink(&mut w, i));
            w.agents[i].body.illness.is_some()
        })
        .count()
}

#[test]
fn lightly_fouled_water_sickens_fewer() {
    let (whole, half, little) = (
        sickened(FOUL_HOURS),
        sickened(FOUL_HOURS / 2),
        sickened(FOUL_HOURS / 12),
    );
    assert!(whole > half && half > little, "{whole} {half} {little}");
    assert!(whole >= 4 * little, "{whole} {half} {little}");
}

fn noticing(count: u32) -> usize {
    let mut w = pond(2852);
    rot_at(&mut w, TilePos::new(25, 22, 2), 0.9, count);
    fouled(&mut w);
    let p = TilePos::new(24, 22, 2);
    (0..200)
        .filter(|n| water_quality::noticed(&w, hf_sim::ids::AgentId(*n), p))
        .count()
}

#[test]
fn a_heap_is_noticed_by_everyone() {
    assert_eq!(noticing(25), 200);
}

#[test]
fn a_few_berries_are_noticed_by_hardly_anyone() {
    let n = noticing(3);
    assert!(n < 60, "{n} of 200");
}

#[test]
fn something_in_between_is_noticed_by_some() {
    let n = noticing(12);
    assert!(n > noticing(3) && n < 200, "{n}");
}

#[test]
fn water_nothing_fouled_is_noticed_by_nobody() {
    let w = pond(2852);
    assert!(!water_quality::noticed(
        &w,
        hf_sim::ids::AgentId(0),
        TilePos::new(24, 22, 2)
    ));
}
