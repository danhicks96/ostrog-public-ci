//! #2021: a wild grazer chose its forage by distance alone and offered only that one plant to its
//! walk. When no route led to it (a wall ring, deep water, a sealed pocket) nothing else was
//! tried; a hungry grazer chose the same plant at every turn, never took the random walk, and
//! starved beside browse it could have reached. It now chooses among the browse it can walk to
//! (as `ecology::reachable_browse` judges it for the incomers, #1712), nearest first.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

/// A flat empty meadow, no people, no animals, no plants, at dawn on day 0 (spring).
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

/// A land pen walled in granite three high, from (20, 20) to (44, 44), split down x = 32 by a wall
/// that leaves one tile open at the north end (y = 21): the only way from the west cell to the
/// east one.
fn pen(w: &mut World) {
    for z in 2..=4 {
        for i in 20..=44 {
            for (x, y) in [(i, 20), (i, 44), (20, i), (44, i)] {
                w.grid
                    .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
            }
        }
        for y in 22..=43 {
            w.grid
                .set(TilePos::new(32, y, z), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

fn shrub(w: &mut World, p: TilePos) {
    w.plants
        .push(Plant::new(p, PlantKind::Shrub, 1.0, (p.x * 7 + p.y) as u32));
}

/// A grown deer at `p`, hungry (0.45) with a fresh belly clock.
fn hungry_deer(w: &mut World, p: TilePos) -> AgentId {
    let id = w.spawn_agent(Species::Deer, p);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 3) as i64;
    w.agents[i].needs.hunger = 0.45;
    hf_sim::ecology::fed(w, i);
    id
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// What a run of days showed of one deer.
struct Seen {
    /// The tile, if any, whose shrub was bitten first (its growth fell below 1.0).
    first_bitten: Option<TilePos>,
    /// The deer's highest hunger.
    fullest: f32,
    /// Whether it ever stood anywhere but where it began.
    moved: bool,
    alive: bool,
}

/// Step for up to `days` days, holding every shrub at full growth after each tick except the ones
/// in `leave` (so seasonal drift cannot take a shrub out of the forage filter), pinning the
/// deer's standing count (the stretch walk, #397, is a separate rule), and stopping once it has
/// been seen full.
fn watch(w: &mut World, deer: AgentId, days: u64, until_fed: bool) -> Seen {
    let start = w.agents[idx(w, deer)].pos;
    let mut seen = Seen {
        first_bitten: None,
        fullest: 0.0,
        moved: false,
        alive: true,
    };
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        let i = idx(w, deer);
        w.agents[i].activity_ticks = 0;
        seen.alive = w.agents[i].alive;
        if !seen.alive {
            break;
        }
        seen.fullest = seen.fullest.max(w.agents[i].needs.hunger);
        seen.moved |= w.agents[i].pos != start;
        for p in w.plants.iter_mut() {
            if p.growth < 1.0 && seen.first_bitten.is_none() {
                seen.first_bitten = Some(p.pos);
            }
            p.growth = 1.0;
        }
        if until_fed && seen.fullest >= 0.8 {
            break;
        }
    }
    seen
}

#[test]
fn the_pen_is_the_one_in_the_issue() {
    // The fixture: the west cell is cut off from the ground outside it, and joined to the east cell
    // through the one gap.
    let mut w = meadow(2021);
    pen(&mut w);
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(at(26, 32), at(18, 32)), "outside the ring");
    assert!(nav.reach(at(26, 32), at(38, 32)), "through the gap");
    assert!(nav.reach(at(26, 32), at(26, 26)), "within its own cell");
}

#[test]
fn a_hungry_deer_walks_past_forage_it_cannot_reach_to_forage_it_can() {
    // The issue's case: a browsed shrub eight tiles west across the wall (nearer, and unreachable)
    // and one twelve tiles east in the other cell (reachable through the gap).
    let mut w = meadow(2021);
    pen(&mut w);
    shrub(&mut w, at(18, 32));
    shrub(&mut w, at(38, 32));
    let deer = hungry_deer(&mut w, at(26, 32));
    let seen = watch(&mut w, deer, 4, true);
    assert!(seen.alive, "it did not starve");
    assert!(seen.moved, "it set out");
    assert_eq!(seen.first_bitten, Some(at(38, 32)));
    assert!(seen.fullest >= 0.8, "it fed: {}", seen.fullest);
}

#[test]
fn with_only_forage_it_cannot_reach_it_does_not_stand_on_it() {
    // Nothing it can walk to: it takes the walk further afield that a grazer with nothing near
    // takes (#422), and so leaves where it stood, where it chose the same plant at every turn.
    let mut w = meadow(2021);
    pen(&mut w);
    shrub(&mut w, at(18, 32));
    let deer = hungry_deer(&mut w, at(26, 32));
    let seen = watch(&mut w, deer, 2, false);
    assert!(seen.moved, "it stood where it began");
    assert_eq!(seen.first_bitten, None, "and bit nothing across the wall");
}

#[test]
fn of_the_forage_it_can_reach_it_takes_the_nearest_first() {
    // In its own cell: a shrub outside the ring five tiles off (nearest of all, unreachable), one
    // inside six tiles off and another ten tiles off. The first bitten is the six-tile one.
    let mut w = meadow(2021);
    pen(&mut w);
    shrub(&mut w, at(18, 32));
    shrub(&mut w, at(23, 38));
    shrub(&mut w, at(23, 42));
    let deer = hungry_deer(&mut w, at(23, 32));
    let seen = watch(&mut w, deer, 3, true);
    assert_eq!(seen.first_bitten, Some(at(23, 38)));
    assert!(seen.alive);
}

#[test]
fn on_open_ground_the_nearest_is_still_taken() {
    // Control: no walls, so everything is reachable and the choice is by distance as before.
    let mut w = meadow(2021);
    shrub(&mut w, at(30, 34));
    shrub(&mut w, at(30, 38));
    let deer = hungry_deer(&mut w, at(30, 30));
    let seen = watch(&mut w, deer, 3, true);
    assert_eq!(seen.first_bitten, Some(at(30, 34)));
    assert!(seen.fullest >= 0.8);
}

#[test]
fn without_the_unreachable_shrub_it_crosses_the_gap_and_feeds() {
    // Control, the issue's: the same pen with only the reachable shrub.
    let mut w = meadow(2021);
    pen(&mut w);
    shrub(&mut w, at(38, 32));
    let deer = hungry_deer(&mut w, at(26, 32));
    let seen = watch(&mut w, deer, 4, true);
    assert!(seen.alive);
    assert_eq!(seen.first_bitten, Some(at(38, 32)));
    assert!(seen.fullest >= 0.8);
}

#[test]
fn a_hare_too_takes_forage_it_can_reach() {
    // The same choice serves the other grazers (the filter is above the species): a hare in the pen
    // with an unreachable shrub nearer than a reachable one.
    let mut w = meadow(2021);
    pen(&mut w);
    shrub(&mut w, at(18, 32));
    shrub(&mut w, at(23, 38));
    let hare = w.spawn_agent(Species::Hare, at(23, 32));
    let i = idx(&w, hare);
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 2) as i64;
    w.agents[i].needs.hunger = 0.45;
    hf_sim::ecology::fed(&mut w, i);
    let seen = watch(&mut w, hare, 3, true);
    assert!(seen.alive);
    assert_eq!(seen.first_bitten, Some(at(23, 38)));
}
