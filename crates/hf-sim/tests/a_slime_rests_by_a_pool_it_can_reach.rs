//! #2072: a fed cave slime rests by the nearest pool that has a bank it can creep to.
//!
//! The rest branch took the single nearest water tile in six tiles, looked for a dry walkable
//! tile beside that one tile, and crept to it. When the nearest water had no dry neighbour at all
//! (a one-tile pool ringed by rock), or its banks lay where no walk led, the visit ended with
//! nothing else tried, and the slime sat where it was for as long as that pool was its nearest,
//! however near and open another pool's bank was.
//!
//! The bank test now sits inside the pick: of the water within six tiles, the nearest that has a
//! bank the slime can walk to is the one it creeps towards. Every test drives the live
//! `animals::step` through many fresh decision visits: the slime starts each one idle where it
//! stands, fed (so it keeps to the rest branch), and the goal it set is read back.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::systems::animals::STRIPE;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// A flat hall in the rock with no lamp in it, no people, no animals, no plants, at dawn on day
/// 0. A slime does not set out for lit ground (#1665), and all ground under the sky counts as
/// lit, so its pools are staged here, not in a meadow.
fn dark_hall(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 5;
    for x in 16..=44 {
        for y in 16..=44 {
            let p = at(x, y);
            w.grid
                .set(p.offset(0, 0, -1), Tile::solid(Material::GRANITE));
            w.grid.set(p, Tile::AIR);
            w.grid
                .set(p.offset(0, 0, 1), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    hf_sim::underground::rebuild_lights(&mut w);
    assert!(
        hf_sim::underground::firelight_at(&w, at(30, 30)) <= 0.1,
        "the hall is dark"
    );
    w
}

/// A tile of the hall.
fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, -6)
}

/// A one-tile pool at `p`.
fn pool(w: &mut World, p: TilePos) {
    w.grid.set(
        p,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
}

/// Granite on the four sides of `p`, two high: the pool has no bank at all.
fn ring_the_pool(w: &mut World, p: TilePos) {
    for z in p.z..=p.z + 1 {
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            w.grid.set(
                TilePos::new(p.x + dx, p.y + dy, z),
                Tile::solid(Material::GRANITE),
            );
        }
    }
}

/// A granite wall three high all round the square of side five about `p`: the pool and its banks
/// lie inside it, open, and no walk leads in.
fn wall_the_pool_in(w: &mut World, p: TilePos) {
    for z in p.z..=p.z + 2 {
        for dx in -2i32..=2 {
            for dy in -2i32..=2 {
                if dx.abs() == 2 || dy.abs() == 2 {
                    w.grid.set(
                        TilePos::new(p.x + dx, p.y + dy, z),
                        Tile::solid(Material::GRANITE),
                    );
                }
            }
        }
    }
}

/// Makes the new walls count: the world's caches and its walking map.
fn settle(w: &mut World) {
    w.rebuild_caches();
    w.ensure_nav();
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A grown cave slime at `p`. Spawned before anything else it is agent 0, and so visited on the
/// tick whose stripe is 0.
fn slime(w: &mut World, p: TilePos) -> AgentId {
    let id = w.spawn_agent(Species::Slime, p);
    let i = idx(w, id);
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 3) as i64;
    id
}

/// `n` fresh decision visits of the slime `id`: each starts it idle and fed where it began, with
/// no walk in hand, and notes the tile it set out for, `None` if it set no course. (A slime
/// moves on one visit in two, so about half set none whatever they could reach.)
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

/// Is `goal` one of the four tiles beside the pool at `p`.
fn beside(goal: TilePos, p: TilePos) -> bool {
    goal.z == p.z && (goal.x - p.x).abs() + (goal.y - p.y).abs() == 1
}

#[test]
fn the_ringed_pool_has_no_bank_and_the_open_one_has() {
    // The fixture: nothing can stand beside a pool ringed in granite, and a pool in the open has
    // four dry banks.
    let mut w = dark_hall(2072);
    pool(&mut w, at(33, 30));
    ring_the_pool(&mut w, at(33, 30));
    pool(&mut w, at(30, 36));
    settle(&mut w);
    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        assert!(!w.grid.walkable(at(33 + dx, 30 + dy)), "ringed");
        assert!(w.grid.walkable(at(30 + dx, 36 + dy)), "open");
    }
}

#[test]
fn a_slime_rests_by_the_open_pool_not_the_nearer_one_ringed_in_stone() {
    // The issue's case: a pool ringed in stone three tiles off and an open one six off.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(33, 30));
    ring_the_pool(&mut w, at(33, 30));
    pool(&mut w, at(30, 36));
    settle(&mut w);
    let goals = visits(&mut w, id, 80);
    assert!(
        goals.iter().flatten().all(|g| beside(*g, at(30, 36))),
        "every course set was for a bank of the open pool: {goals:?}"
    );
    assert!(
        goals.iter().flatten().count() >= 10,
        "the slime crept for it: {goals:?}"
    );
}

#[test]
fn a_slime_rests_by_the_pool_it_can_reach_not_the_nearer_one_walled_in() {
    // The same shape with the banks open but out of reach: a pool three tiles off inside a wall
    // no walk crosses, and an open one six off.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(34, 30));
    wall_the_pool_in(&mut w, at(34, 30));
    pool(&mut w, at(30, 36));
    settle(&mut w);
    assert!(
        !w.nav.as_ref().unwrap().reach(at(30, 30), at(34, 31)),
        "the bank is cut off"
    );
    let goals = visits(&mut w, id, 80);
    assert!(
        goals.iter().flatten().all(|g| beside(*g, at(30, 36))),
        "every course set was for a bank of the open pool: {goals:?}"
    );
    assert!(
        goals.iter().flatten().count() >= 10,
        "the slime crept for it: {goals:?}"
    );
}

#[test]
fn a_slime_takes_the_nearest_of_the_pools_it_can_reach() {
    // A ringed pool at three tiles, open ones at five and six: the five.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(33, 30));
    ring_the_pool(&mut w, at(33, 30));
    pool(&mut w, at(30, 35));
    pool(&mut w, at(36, 30));
    settle(&mut w);
    let goals = visits(&mut w, id, 80);
    assert!(
        goals.iter().flatten().all(|g| beside(*g, at(30, 35))),
        "every course set was for a bank of the nearer open pool: {goals:?}"
    );
    assert!(
        goals.iter().flatten().count() >= 10,
        "the slime crept for it: {goals:?}"
    );
}

#[test]
fn a_slime_with_only_a_ringed_pool_sets_no_course() {
    // Control: with no pool that has a bank there is nowhere to creep to, now as before.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(33, 30));
    ring_the_pool(&mut w, at(33, 30));
    settle(&mut w);
    let goals = visits(&mut w, id, 80);
    assert!(goals.iter().all(|g| g.is_none()), "{goals:?}");
}

#[test]
fn a_slime_creeps_to_the_one_open_pool() {
    // Control: one pool in the open six tiles off, every course set is for one of its banks.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(30, 36));
    settle(&mut w);
    let goals = visits(&mut w, id, 80);
    assert!(
        goals.iter().flatten().all(|g| beside(*g, at(30, 36))),
        "{goals:?}"
    );
    assert!(goals.iter().flatten().count() >= 10, "{goals:?}");
}

#[test]
fn a_slime_already_beside_water_rests() {
    // Control: a pool at one tile, an open one five off: it stays where it is.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(31, 30));
    pool(&mut w, at(30, 35));
    settle(&mut w);
    let goals = visits(&mut w, id, 80);
    assert!(goals.iter().all(|g| g.is_none()), "{goals:?}");
}

/// A lit lamp at `p`.
fn lamp(w: &mut World, p: TilePos) {
    w.place_structure(StructureKind::Lamp, p, Material::STONE_BLOCK, true);
}

#[test]
fn a_slime_passes_over_the_nearest_pool_when_it_is_lit_and_rests_by_a_dark_one() {
    // A slime does not set out for lit ground (#1665). The nearest pool was chosen first and its
    // light looked at after, so one lamp by it kept the slime from a dark pool two tiles further.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(34, 30));
    pool(&mut w, at(30, 36));
    lamp(&mut w, at(37, 30));
    settle(&mut w);
    hf_sim::underground::rebuild_lights(&mut w);
    let light = |p| hf_sim::underground::firelight_at(&w, p);
    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        assert!(light(at(34 + dx, 30 + dy)) > 0.1, "the near pool is lit");
        assert!(light(at(30 + dx, 36 + dy)) <= 0.1, "the far one is dark");
    }
    assert!(light(at(30, 30)) <= 0.1, "the slime starts in the dark");
    let goals = visits(&mut w, id, 80);
    assert!(
        goals.iter().flatten().all(|g| beside(*g, at(30, 36))),
        "every course set was for a bank of the dark pool: {goals:?}"
    );
    assert!(
        goals.iter().flatten().count() >= 10,
        "the slime crept for it: {goals:?}"
    );
}

#[test]
fn a_slime_with_only_a_lit_pool_sets_no_course() {
    // Control: with no dark pool to go to it still does not cross into the light.
    let mut w = dark_hall(2072);
    let id = slime(&mut w, at(30, 30));
    pool(&mut w, at(34, 30));
    lamp(&mut w, at(37, 30));
    settle(&mut w);
    hf_sim::underground::rebuild_lights(&mut w);
    let goals = visits(&mut w, id, 80);
    assert!(goals.iter().all(|g| g.is_none()), "{goals:?}");
}
