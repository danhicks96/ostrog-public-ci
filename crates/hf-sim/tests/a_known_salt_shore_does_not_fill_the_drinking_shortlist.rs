//! #1928: someone standing at a long salt shore they know to be salt is still offered the fresh
//! water beyond it. The nearest 48 places are kept after what they believe salt is left out, not
//! before, so a shore of 48 or more salt stands cannot fill the list and leave them with none.

use hf_sim::floods;
use hf_sim::ids::TilePos;
use hf_sim::mind::Known;
use hf_sim::water;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const SEED: u64 = 1928;
/// The row of the salt shore, the row of the stands beside it, and where the person is.
const SHORE_Y: i32 = 20;
const HERE: TilePos = TilePos { x: 31, y: 24, z: 2 };
/// Fresh water well beyond every salt tile, which lie at most 29 tiles away.
const POND: TilePos = TilePos { x: 31, y: 56, z: 2 };

fn water_tile(w: &mut World, at: TilePos) {
    w.grid.set(
        at,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
}

/// Flat dry ground with no water but a straight salt shore of `n` tiles along `SHORE_Y` (each
/// with its own stand on the row below it) and one fresh pond far to the south. One person,
/// who knows nothing yet. Returns the world, the person's index and the salt tiles.
fn shore(n: i32) -> (World, usize, Vec<TilePos>) {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.founding_site = HERE;
    w.meta.autoplan = false;
    w.weather.temperature_c = 15.0;
    for y in 0..64 {
        for x in 0..64 {
            for z in -8..6 {
                let p = TilePos::new(x, y, z);
                if w.grid.get(p).is_water() {
                    w.grid.set(p, Tile::solid(Material::SOIL));
                }
            }
        }
    }
    let salt: Vec<TilePos> = (0..n).map(|k| TilePos::new(2 + k, SHORE_Y, 2)).collect();
    for p in &salt {
        water_tile(&mut w, *p);
    }
    water_tile(&mut w, POND);
    w.rebuild_caches();
    floods::survey(&mut w);
    w.waters.flood_of.clear();
    w.waters.left.clear();
    w.ensure_nav();
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].pos = HERE;
    w.agents[i].knowledge.map.clear();
    (w, i, salt)
}

fn note_salt(w: &mut World, i: usize, at: TilePos) {
    let tick = w.tick();
    w.agents[i]
        .knowledge
        .note(Known::Water(at), at, tick, floods::TAG_WATER_SALT);
}

/// Where they would go to drink, as the water they believe fresh nearest by.
fn choice(w: &World, i: usize) -> Option<water::Spot> {
    water::nearest_knowing(w, i, HERE, 60, &w.agents[i].knowledge, false)
}

fn at_the_pond(s: &water::Spot) -> bool {
    s.stand.y >= 55 && (s.source.x - POND.x).abs() <= 1 && (s.source.y - POND.y).abs() <= 1
}

fn at_the_salt_shore(s: &water::Spot) -> bool {
    s.source.y == SHORE_Y
}

#[test]
fn the_fresh_pond_beyond_a_long_known_salt_shore_is_still_offered() {
    let (mut w, i, salt) = shore(59);
    // The one shore tile they have tasted: the rest of that body is salt to them.
    note_salt(&mut w, i, salt[30]);
    let s = choice(&w, i).expect("the pond is in reach");
    assert!(at_the_pond(&s), "chose {s:?}");
}

#[test]
fn a_shore_remembered_salt_tile_by_tile_is_left_out_too() {
    let (mut w, i, salt) = shore(59);
    for p in &salt {
        note_salt(&mut w, i, *p);
    }
    let s = choice(&w, i).expect("the pond is in reach");
    assert!(at_the_pond(&s), "chose {s:?}");
}

#[test]
fn forty_seven_salt_stands_leave_the_pond_the_forty_eighth_place() {
    let (mut w, i, salt) = shore(47);
    note_salt(&mut w, i, salt[0]);
    let s = choice(&w, i).expect("the pond is the 48th place");
    assert!(at_the_pond(&s), "chose {s:?}");
}

#[test]
fn forty_eight_salt_stands_would_have_filled_the_list() {
    let (mut w, i, salt) = shore(48);
    note_salt(&mut w, i, salt[0]);
    let s = choice(&w, i).expect("the pond is in reach");
    assert!(at_the_pond(&s), "chose {s:?}");
}

#[test]
fn salt_they_know_nothing_of_is_the_nearest_water() {
    let (w, i, _) = shore(59);
    let s = choice(&w, i).expect("water in reach");
    assert!(at_the_salt_shore(&s), "chose {s:?}");
}

#[test]
fn the_choice_without_beliefs_is_still_the_straight_line_nearest() {
    let (mut w, i, salt) = shore(59);
    note_salt(&mut w, i, salt[0]);
    let s = water::nearest(&w, HERE, 60).expect("water in reach");
    assert!(at_the_salt_shore(&s), "chose {s:?}");
}

#[test]
fn a_nearer_pond_is_still_chosen_over_salt_they_know_of() {
    let (mut w, i, salt) = shore(59);
    note_salt(&mut w, i, salt[0]);
    let near = TilePos::new(31, 29, 2);
    water_tile(&mut w, near);
    w.rebuild_caches();
    floods::survey(&mut w);
    w.waters.flood_of.clear();
    w.waters.left.clear();
    w.ensure_nav();
    let s = choice(&w, i).expect("water in reach");
    assert_eq!(s.source, near, "chose {s:?}");
}

#[test]
fn with_every_water_known_salt_nothing_is_offered() {
    let (mut w, i, salt) = shore(59);
    for p in &salt {
        note_salt(&mut w, i, *p);
    }
    note_salt(&mut w, i, POND);
    assert!(choice(&w, i).is_none());
}

#[test]
fn a_short_foul_shore_is_still_passed_over_for_the_fresh_pond() {
    let (mut w, i, salt) = shore(40);
    let tick = w.tick();
    w.agents[i]
        .knowledge
        .note(Known::Water(salt[0]), salt[0], tick, floods::TAG_WATER_FOUL);
    let s = choice(&w, i).expect("the pond is in reach");
    assert!(at_the_pond(&s), "chose {s:?}");
}
