//! #2068: a grazer that runs from a person runs to ground it can stand on and reach.
//!
//! The flee branch rolled one landing eight to thirteen tiles straight away from the nearest
//! person and offered only that tile to the walk. When that tile was deep water, or cut off from
//! the animal, the walk failed, the animal set no course, and the same geometry met it at every
//! later visit: a deer with a person four tiles off and a lake across its whole flee side stood
//! beside the person and never moved.
//!
//! The rolled landing is still tried first (so the open-ground flee is as it was). When it cannot
//! be walked to, the animal goes off as the beasts that retreat from fire do (`away`): straight
//! away, else aslant, else to the side, at the farthest distance it can walk to and nearer if
//! that is water, as long as it ends further from the person than it stands.
//!
//! Every test drives the live `animals::step` through many fresh decision visits: the animal
//! starts each one idle where it stands, with the person beside it, and the goal it set is read
//! back.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::systems::animals::STRIPE;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// A flat empty meadow, no people, no animals, no plants, at dawn on day 0.
fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 5;
    w.rebuild_caches();
    w
}

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

/// Deep water over the ground, x from `x0` to `x1` and y from `y0` to `y1`.
fn lake(w: &mut World, x0: i32, x1: i32, y0: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            w.grid.set(
                TilePos::new(x, y, 1),
                Tile {
                    material: Material::WATER,
                    shape: Shape::Open,
                    flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
                },
            );
        }
    }
}

/// Granite on the eight sides of `p`, two high: nothing can walk off it.
fn pocket(w: &mut World, p: TilePos) {
    for z in 2..=3 {
        for dx in -1i32..=1 {
            for dy in -1i32..=1 {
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

/// Makes the new ground count: the world's caches and its walking map.
fn settle(w: &mut World) {
    w.rebuild_caches();
    w.ensure_nav();
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// `n` fresh decision visits of the animal `id`: each starts it idle where it began, with no walk
/// in hand, and notes the tile it set out for, `None` if it set no course.
fn visits(w: &mut World, id: AgentId, n: u64) -> Vec<Option<TilePos>> {
    let i = idx(w, id);
    let home = w.agents[i].pos;
    let stripe = (i % STRIPE as usize) as u64;
    (0..n)
        .map(|k| {
            // Clear of the daily tick, which would move other beasts.
            w.meta.tick = stripe + STRIPE * (3001 + k);
            let a = &mut w.agents[i];
            a.pos = home;
            a.path.clear();
            a.activity = Activity::Idle;
            a.activity_ticks = 0;
            a.needs.hunger = 1.0;
            hf_sim::systems::animals::step(w);
            match w.agents[idx(w, id)].activity {
                Activity::Wandering { to } => Some(to),
                _ => None,
            }
        })
        .collect()
}

/// A person at (30, 26) and a grazer of `species` at (30, 30), four tiles south of them: the way
/// straight away from the person is south.
fn stage(w: &mut World, species: Species) -> AgentId {
    w.spawn_agent(Species::Person, at(30, 26));
    w.spawn_agent(species, at(30, 30))
}

#[test]
fn a_lake_across_the_flee_side_has_no_landing_there() {
    // The fixture: every tile straight south of the deer from eight to thirteen tiles off is deep
    // water and cannot be stood on, and the ground beside the lake can.
    let mut w = meadow(2068);
    lake(&mut w, 22, 38, 33, 55);
    settle(&mut w);
    for dy in 8..14 {
        let p = w.grid.surface(30, 30 + dy);
        assert!(!w.grid.walkable(p), "{p:?} is water");
    }
    assert!(w.grid.walkable(w.grid.surface(17, 43)), "land beside it");
}

#[test]
fn a_deer_flees_aslant_when_the_straight_away_side_is_a_lake() {
    // The issue's case: the whole flee side is deep water; the deer used to set no course.
    let mut w = meadow(2068);
    let deer = stage(&mut w, Species::Deer);
    lake(&mut w, 22, 38, 33, 55);
    settle(&mut w);
    let person = at(30, 26);
    let goals = visits(&mut w, deer, 60);
    assert!(
        goals.iter().all(|g| g.is_some()),
        "it set a course at every visit: {goals:?}"
    );
    for g in goals.iter().flatten() {
        assert!(w.grid.walkable(*g), "{g:?} can be stood on");
        assert!(
            g.dist(person) > at(30, 30).dist(person),
            "{g:?} is further from the person than the deer stands"
        );
    }
}

#[test]
fn a_hare_flees_aslant_when_the_straight_away_side_is_a_lake() {
    // The same branch serves every grazer, not the deer alone.
    let mut w = meadow(2068);
    let hare = stage(&mut w, Species::Hare);
    lake(&mut w, 22, 38, 33, 55);
    settle(&mut w);
    let goals = visits(&mut w, hare, 60);
    assert!(
        goals.iter().all(|g| g.is_some()),
        "it set a course at every visit: {goals:?}"
    );
}

#[test]
fn a_deer_flees_as_far_as_the_ground_goes_when_water_lies_beyond() {
    // Dry ground for four tiles south of the deer and then a lake: the rolled landing (eight or
    // more tiles off) is in the lake, and the deer runs the dry stretch south rather than stand.
    let mut w = meadow(2068);
    let deer = stage(&mut w, Species::Deer);
    lake(&mut w, 16, 44, 38, 58);
    settle(&mut w);
    let goals = visits(&mut w, deer, 60);
    assert!(
        goals.iter().all(|g| g.is_some()),
        "it set a course at every visit: {goals:?}"
    );
    for g in goals.iter().flatten() {
        assert!(
            g.y > 30 && g.y <= 37,
            "{g:?} is on the dry ground south of it"
        );
    }
}

#[test]
fn a_deer_on_open_ground_runs_straight_away_as_before() {
    // Control: nothing in the way, so the rolled landing is used, eight to thirteen tiles south.
    let mut w = meadow(2068);
    let deer = stage(&mut w, Species::Deer);
    settle(&mut w);
    let goals = visits(&mut w, deer, 60);
    assert!(
        goals.iter().all(|g| g.is_some()),
        "it set a course at every visit: {goals:?}"
    );
    for g in goals.iter().flatten() {
        assert_eq!(g.x, 30, "straight south: {g:?}");
        assert!(
            (38..=43).contains(&g.y),
            "eight to thirteen tiles off: {g:?}"
        );
    }
}

#[test]
fn a_deer_shut_in_stone_sets_no_course() {
    // Control: a deer with no way out sets no course, now as before: the fallback offers only
    // tiles it can walk to.
    let mut w = meadow(2068);
    let deer = stage(&mut w, Species::Deer);
    pocket(&mut w, at(30, 30));
    settle(&mut w);
    let goals = visits(&mut w, deer, 60);
    assert!(goals.iter().all(|g| g.is_none()), "{goals:?}");
}
