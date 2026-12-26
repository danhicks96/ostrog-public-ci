//! #2067: a person who decides to flee a fire is offered the first usable stand from a small set.
//!
//! The fire block of `decide::choose` offered exactly one flee tile, eight tiles straight away
//! from where the person stands, and only if that one tile was walkable and reachable. When it was
//! deep water, or open ground ringed in stone, no flee goal was offered at all and the person
//! stayed beside the fire they feared. The pick now tries the straight-away tile at eight, six and
//! four tiles, then the two tiles eight off to either side of straight away, and offers the first
//! that can be walked to. The tests read the live decision through the why trace.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::policy::DecisionPolicy;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// Where the person stands; the fire is three tiles west of it unless a test moves it.
const ME: TilePos = TilePos::new(30, 30, 2);

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

/// The tile `n` steps from the person in direction `(dx, dy)`, at the surface.
fn stand(w: &World, dx: i32, dy: i32, n: i32) -> TilePos {
    w.grid.surface(ME.x + dx * n, ME.y + dy * n)
}

/// Deep water on `p`: not walkable.
fn deep(w: &mut World, p: TilePos) {
    let mut t = w.grid.get(p);
    t.flags = TileFlags(t.flags.0 | TileFlags::WATER | TileFlags::DEEP);
    w.grid.set(p, t);
}

/// Granite on the eight sides of `p`, two high: the tile itself stays open ground nobody reaches.
fn ring(w: &mut World, p: TilePos) {
    for z in p.z..=p.z + 1 {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx, dy) != (0, 0) {
                    w.grid.set(
                        TilePos::new(p.x + dx, p.y + dy, z),
                        Tile::solid(Material::GRANITE),
                    );
                }
            }
        }
    }
}

/// How a stand is spoilt: by deep water or by a stone ring.
#[derive(Clone, Copy)]
enum Spoil {
    Water,
    Ring,
}

/// A person at `ME`, a lit fire at `ME + fire`, and the listed stands spoilt; returns the
/// stands the flee options of the first decision name, in the order the trace lists them.
fn flee_options(fire: (i32, i32), spoilt: &[(i32, i32, i32, Spoil)]) -> Vec<String> {
    let mut w = meadow(2067);
    w.meta.tick -= 1;
    let id = w.spawn_agent(Species::Person, ME);
    w.meta.autoplan = false;
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    for &(dx, dy, n, how) in spoilt {
        let p = stand(&w, dx, dy, n);
        match how {
            Spoil::Water => deep(&mut w, p),
            Spoil::Ring => ring(&mut w, p),
        }
    }
    let at = ME.offset(fire.0, fire.1, 0);
    w.grid.set(
        at,
        Tile {
            material: Material::WOOD,
            shape: Shape::Floor,
            flags: TileFlags::NONE,
        },
    );
    assert!(w.ignite(at, "test"));
    w.rebuild_caches();
    w.ensure_nav();
    w.trace_why(Some(id));
    w.step();
    let cycle = w.why.as_ref().unwrap().latest().expect("a decision");
    cycle
        .options
        .iter()
        .filter(|o| o.cycle == "flee_fire")
        .map(|o| o.what.clone())
        .collect()
}

fn goes_to(p: TilePos) -> Vec<String> {
    vec![format!("get away from the fire to {p}")]
}

/// The flee tile in direction `(dx, dy)` at `n` steps, built on a fresh meadow.
fn at(dx: i32, dy: i32, n: i32) -> TilePos {
    stand(&meadow(2067), dx, dy, n)
}

#[test]
fn the_fixture_spoils_a_stand_as_it_claims() {
    let mut w = meadow(2067);
    let p = stand(&w, 1, 0, 8);
    assert!(w.grid.walkable(p), "an open stand is walkable");
    deep(&mut w, p);
    assert!(!w.grid.walkable(p), "deep water is not");
    let q = stand(&w, 1, 0, 6);
    ring(&mut w, q);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(w.grid.walkable(q), "a ringed stand is open ground");
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(ME, q), "and cannot be reached");
}

#[test]
fn a_person_flees_eight_tiles_straight_away_when_that_stand_is_open() {
    // Control: the one stand the pick used to offer.
    assert_eq!(flee_options((-3, 0), &[]), goes_to(at(1, 0, 8)));
}

#[test]
fn a_stand_in_deep_water_gives_way_to_the_one_six_tiles_off() {
    assert_eq!(
        flee_options((-3, 0), &[(1, 0, 8, Spoil::Water)]),
        goes_to(at(1, 0, 6))
    );
}

#[test]
fn a_stand_ringed_in_stone_gives_way_to_the_one_six_tiles_off() {
    assert_eq!(
        flee_options((-3, 0), &[(1, 0, 8, Spoil::Ring)]),
        goes_to(at(1, 0, 6))
    );
}

#[test]
fn eight_and_six_spoilt_leaves_the_stand_four_tiles_off() {
    assert_eq!(
        flee_options((-3, 0), &[(1, 0, 8, Spoil::Water), (1, 0, 6, Spoil::Ring)]),
        goes_to(at(1, 0, 4))
    );
}

#[test]
fn every_stand_straight_away_spoilt_leaves_the_diagonal_to_the_left() {
    // Fire to the west: away is east, `(1, 0)`; left of it is south-east `(1, 1)`.
    assert_eq!(
        flee_options(
            (-3, 0),
            &[
                (1, 0, 8, Spoil::Water),
                (1, 0, 6, Spoil::Water),
                (1, 0, 4, Spoil::Ring)
            ]
        ),
        goes_to(at(1, 1, 8))
    );
}

#[test]
fn and_then_the_diagonal_to_the_right() {
    assert_eq!(
        flee_options(
            (-3, 0),
            &[
                (1, 0, 8, Spoil::Water),
                (1, 0, 6, Spoil::Water),
                (1, 0, 4, Spoil::Ring),
                (1, 1, 8, Spoil::Ring)
            ]
        ),
        goes_to(at(1, -1, 8))
    );
}

#[test]
fn a_fire_to_the_north_west_is_fled_to_the_south_east_and_then_to_either_side() {
    // Away is `(1, 1)`; its sides are `(0, 1)` (left) and `(1, 0)` (right).
    assert_eq!(flee_options((-3, -3), &[]), goes_to(at(1, 1, 8)));
    let straight = [
        (1, 1, 8, Spoil::Water),
        (1, 1, 6, Spoil::Water),
        (1, 1, 4, Spoil::Water),
    ];
    assert_eq!(flee_options((-3, -3), &straight), goes_to(at(0, 1, 8)));
    let mut and_left = straight.to_vec();
    and_left.push((0, 1, 8, Spoil::Ring));
    assert_eq!(flee_options((-3, -3), &and_left), goes_to(at(1, 0, 8)));
}

#[test]
fn with_no_usable_stand_among_the_five_no_flight_is_offered() {
    // Control: the pick still offers nothing when nothing can be walked to.
    let none = [
        (1, 0, 8, Spoil::Water),
        (1, 0, 6, Spoil::Water),
        (1, 0, 4, Spoil::Water),
        (1, 1, 8, Spoil::Water),
        (1, -1, 8, Spoil::Water),
    ];
    assert!(flee_options((-3, 0), &none).is_empty());
}
