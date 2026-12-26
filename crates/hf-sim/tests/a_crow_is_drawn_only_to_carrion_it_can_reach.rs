//! #2028: a crow is drawn to carrion it can walk to, nearest first.
//!
//! `creatures::carrion_near` took the nearest fresh carrion within forty tiles on the crow's
//! level and nothing else. Carrion sealed in stone, or in any place no walk leads to, drew the
//! crow at every visit, which then could not get there: the visit was spent on it, so while the
//! sealed pile stood nearer than a pile in the open the crow never went for the open one, and
//! stood where it was.
//!
//! The pick now asks that the crow can walk to the carrion (the same walking-map test the fox's
//! hare, the hart's tree and the grazers' forage use, #2030, #2031, #2021). Every test drives the
//! live `animals::step` through many fresh decision visits: the crow starts each one idle where
//! it stands, as the rule sees it, and the goal it set is read back.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::systems::animals::STRIPE;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

/// A flat empty meadow, no people, no animals, no plants, at dawn on day 0.
fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.creatures.carrion.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 5;
    w.rebuild_caches();
    w
}

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

/// Closes the tile `p` in granite on every side and above: a ring three high round it and a
/// stone ceiling over it, so no walk leads in or out.
fn seal(w: &mut World, p: TilePos) {
    for z in 2..=4 {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx, dy) != (0, 0) || z >= 3 {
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

/// A grown crow at `p`. Spawned before anything else it is agent 0, and so visited on the tick
/// whose stripe is 0.
fn crow(w: &mut World, p: TilePos) -> AgentId {
    let id = w.spawn_agent(Species::Crow, p);
    let i = idx(w, id);
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 3) as i64;
    id
}

/// Fresh carrion lying at `p`, good for far longer than the visits last.
fn carrion(w: &mut World, p: TilePos) {
    w.creatures.carrion.push((p, 1 << 40, false));
}

/// `n` fresh decision visits of the crow `id`: each starts it idle where it began, with no walk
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
            hf_sim::systems::animals::step(w);
            match w.agents[idx(w, id)].activity {
                Activity::Wandering { to } => Some(to),
                _ => None,
            }
        })
        .collect()
}

/// Is `goal` within a tile of `pile`: the crow's goal is the carrion's tile jittered by one.
fn near(goal: Option<TilePos>, pile: TilePos) -> bool {
    goal.is_some_and(|g| g.z == pile.z && (g.x - pile.x).abs() <= 1 && (g.y - pile.y).abs() <= 1)
}

#[test]
fn the_sealed_cell_is_cut_off_from_the_ground_round_it() {
    // The fixture: a tile sealed in granite cannot be walked to, one in the open can.
    let mut w = meadow(2028);
    seal(&mut w, at(35, 30));
    settle(&mut w);
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(at(30, 30), at(35, 30)), "sealed");
    assert!(nav.reach(at(30, 30), at(30, 42)), "open");
}

#[test]
fn a_crow_goes_for_the_carrion_it_can_reach_not_the_nearer_pile_sealed_away() {
    // The comment's case: a pile sealed in stone five tiles off and a second in the open twelve.
    let mut w = meadow(2028);
    let id = crow(&mut w, at(30, 30));
    carrion(&mut w, at(35, 30));
    carrion(&mut w, at(30, 42));
    seal(&mut w, at(35, 30));
    settle(&mut w);
    let goals = visits(&mut w, id, 60);
    assert!(
        goals.iter().all(|g| near(*g, at(30, 42))),
        "every visit went for the open pile: {goals:?}"
    );
}

#[test]
fn a_crow_is_not_drawn_to_carrion_sealed_in_stone() {
    // The draw itself: with only a sealed pile there is nothing to be drawn to. The crow sets
    // no course for it (it roams as a crow with no carrion does).
    let mut w = meadow(2028);
    let id = crow(&mut w, at(30, 30));
    carrion(&mut w, at(35, 30));
    seal(&mut w, at(35, 30));
    settle(&mut w);
    let pick = hf_sim::creatures::carrion_near(&w, at(30, 30), 40);
    assert_eq!(pick, None, "the sealed pile is not offered");
    let goals = visits(&mut w, id, 60);
    assert!(
        goals.iter().any(|g| g.is_some()),
        "the crow roams instead of standing: {goals:?}"
    );
}

#[test]
fn a_crow_takes_the_nearest_of_the_piles_it_can_reach() {
    // A sealed pile at three tiles, open ones at ten and twenty: the ten.
    let mut w = meadow(2028);
    let id = crow(&mut w, at(30, 30));
    carrion(&mut w, at(33, 30));
    carrion(&mut w, at(30, 40));
    carrion(&mut w, at(30, 50));
    seal(&mut w, at(33, 30));
    settle(&mut w);
    assert_eq!(
        hf_sim::creatures::carrion_near(&w, at(30, 30), 40),
        Some(at(30, 40))
    );
    let goals = visits(&mut w, id, 60);
    assert!(
        goals.iter().all(|g| near(*g, at(30, 40))),
        "every visit went for the nearer open pile: {goals:?}"
    );
}

#[test]
fn a_crow_goes_for_carrion_in_the_open() {
    // Control: the one open pile, twelve tiles off, is the goal at every visit.
    let mut w = meadow(2028);
    let id = crow(&mut w, at(30, 30));
    carrion(&mut w, at(30, 42));
    settle(&mut w);
    let goals = visits(&mut w, id, 60);
    assert!(
        goals.iter().all(|g| near(*g, at(30, 42))),
        "every visit went for the pile: {goals:?}"
    );
}

#[test]
fn a_sealed_place_with_a_way_in_still_draws_the_crow() {
    // Control: the same cell with one wall of its ring taken out is walked into, so the pile is
    // drawn to as before. A roof over carrion that can be reached is not what this refuses.
    let mut w = meadow(2028);
    let id = crow(&mut w, at(30, 30));
    carrion(&mut w, at(35, 30));
    seal(&mut w, at(35, 30));
    for z in 2..=4 {
        w.grid.set(TilePos::new(34, 30, z), Tile::AIR);
    }
    settle(&mut w);
    assert!(
        w.nav.as_ref().unwrap().reach(at(30, 30), at(35, 30)),
        "the gap leads in"
    );
    // The goal is the pile's tile jittered by one, and a jitter that lands on a wall of the ring
    // sets no course, so some visits set none; every course that is set is for the pile.
    let goals = visits(&mut w, id, 60);
    assert!(
        goals.iter().flatten().all(|g| near(Some(*g), at(35, 30))),
        "every course set was for the pile: {goals:?}"
    );
    assert!(
        goals.iter().flatten().count() >= 10,
        "the crow went in for it: {goals:?}"
    );
}

#[test]
fn the_forty_tile_range_is_kept() {
    // Control: a pile in the open at forty tiles draws the crow, one at forty-one does not.
    let mut w = meadow(2028);
    let id = crow(&mut w, at(10, 30));
    carrion(&mut w, at(50, 30));
    settle(&mut w);
    assert_eq!(
        hf_sim::creatures::carrion_near(&w, at(10, 30), 40),
        Some(at(50, 30))
    );
    let goals = visits(&mut w, id, 30);
    assert!(goals.iter().all(|g| near(*g, at(50, 30))), "{goals:?}");
    let mut w = meadow(2028);
    crow(&mut w, at(9, 30));
    carrion(&mut w, at(50, 30));
    settle(&mut w);
    assert_eq!(hf_sim::creatures::carrion_near(&w, at(9, 30), 40), None);
}
