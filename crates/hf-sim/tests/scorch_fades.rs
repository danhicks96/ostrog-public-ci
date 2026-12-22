//! #1681: the ash a fire leaves lies ten days and then the ground grows over it, by its own age:
//! not only when a later fire finds the map past some size, and not by a later fire clearing the
//! marks of others. A fresh burn is read as before.

use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// A bare soil meadow with one tile of grass at (30, 30), on a dry summer noon, forty days into the year.
fn meadow() -> World {
    let mut w = World::generate(1681, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for y in 2..62 {
        for x in 2..62 {
            let material = if (x, y) == (30, 30) {
                Material::GRASS
            } else {
                Material::SOIL
            };
            w.grid.set(
                TilePos::new(x, y, 1),
                Tile {
                    material,
                    shape: Shape::Wall,
                    flags: TileFlags::NONE,
                },
            );
        }
    }
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 40 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let mut dry = w.weather;
    dry.sky = hf_sim::systems::weather::Sky::Clear;
    dry.temperature_c = 24.0;
    w.weather = dry;
    w.force_weather = Some(dry);
    w
}

/// Burn the one tile through ignition and the fire step, as play does, until it is out.
fn burn(w: &mut World, at: TilePos) {
    assert!(w.ignite(at, "in a test"), "it takes fire");
    for _ in 0..TICKS_PER_HOUR * 3 {
        w.step();
        if w.fires.is_empty() {
            return;
        }
    }
    panic!("the fire never went out");
}

/// The hazards step at the first hourly point of the day `days` after `since`.
fn hazards_after(w: &mut World, since: u64, days: u64) {
    let day = (since + days * TICKS_PER_DAY) / TICKS_PER_DAY;
    w.meta.tick = day * TICKS_PER_DAY + 6 * TICKS_PER_HOUR + 300;
    hf_sim::systems::hazards::step(w);
}

fn burned() -> (World, TilePos, u64) {
    let mut w = meadow();
    burn(&mut w, TilePos::new(30, 30, 2));
    assert_eq!(w.scorched.len(), 1, "one tile burned: {:?}", w.scorched);
    let (&key, &t) = w.scorched.iter().next().unwrap();
    (w, key, t)
}

#[test]
fn a_fresh_burn_is_scorched_and_its_neighbour_is_not() {
    let (w, key, _) = burned();
    assert_eq!(key, TilePos::new(30, 30, 1));
    assert!(!w.scorched.contains_key(&TilePos::new(31, 30, 1)));
    assert!(!w.scorched.contains_key(&TilePos::new(29, 30, 1)));
}

#[test]
fn the_ash_is_still_there_nine_days_on_with_its_first_timestamp() {
    let (mut w, key, t) = burned();
    hazards_after(&mut w, t, 9);
    assert_eq!(w.scorched.get(&key), Some(&t));
}

#[test]
fn the_ash_is_gone_eleven_days_on_a_year_and_ten_years() {
    for days in [11, 365, 3650] {
        let (mut w, _, t) = burned();
        hazards_after(&mut w, t, days);
        assert!(w.scorched.is_empty(), "still scorched after {days} days");
    }
}

#[test]
fn old_ash_goes_by_its_age_with_no_later_fire_and_a_small_map() {
    let mut w = meadow();
    let tick = w.meta.tick;
    for k in 0..50 {
        w.scorched.insert(TilePos::new(10 + k, 10, 1), tick);
    }
    assert_eq!(w.scorched.len(), 50);
    hazards_after(&mut w, tick, 12);
    assert!(w.scorched.is_empty(), "{} marks left", w.scorched.len());
}

#[test]
fn a_later_fire_does_not_clear_the_younger_marks_of_others() {
    // A map past four thousand marks, the marks five days old; then a fresh burn.
    let mut w = meadow();
    let tick = w.meta.tick;
    let then = tick - 5 * TICKS_PER_DAY;
    for k in 0..4200 {
        w.scorched
            .insert(TilePos::new(2 + k % 60, 2 + k / 60, 0), then);
    }
    burn(&mut w, TilePos::new(30, 30, 2));
    assert_eq!(w.scorched.len(), 4201, "the burn took marks with it");
    assert!(w.scorched.contains_key(&TilePos::new(30, 30, 1)));
}

#[test]
fn nor_does_it_keep_the_older_ones() {
    // The same map with marks twelve days old: the next hazards step clears them, whether or
    // not a fire came, and the fresh burn stays.
    let mut w = meadow();
    let tick = w.meta.tick;
    let then = tick - 12 * TICKS_PER_DAY;
    for k in 0..4200 {
        w.scorched
            .insert(TilePos::new(2 + k % 60, 2 + k / 60, 0), then);
    }
    burn(&mut w, TilePos::new(30, 30, 2));
    let at = w.meta.tick;
    w.meta.tick = at - at % TICKS_PER_HOUR + TICKS_PER_HOUR + 300;
    hf_sim::systems::hazards::step(&mut w);
    assert_eq!(
        w.scorched.keys().copied().collect::<Vec<_>>(),
        vec![TilePos::new(30, 30, 1)]
    );
}
