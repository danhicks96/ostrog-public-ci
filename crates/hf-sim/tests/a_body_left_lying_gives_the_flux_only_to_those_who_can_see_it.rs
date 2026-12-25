//! #2001: the flux caught from a body left lying took no account of walls or floors. The cough
//! and the fever in the same daily pass are caught only from someone on the same level with no
//! wall between (#1454); the flux read distance alone (six tiles, four charged a level), so a
//! body in a sealed cellar or the room under a floor sickened people who could neither see it nor
//! reach it.
//!
//! Each case lays one body whose rite is a day overdue and keeps it lying, keeps one healthy
//! person fed, and drives the health pass once a day. The flux is a five per cent roll a day, so
//! a person who can see the body takes it within a few months; the cases run a hundred and fifty
//! days and ask whether it came.

use hf_sim::body::IllnessKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::perception::line_of_sight;
use hf_sim::systems::health;
use hf_sim::systems::rites::RiteDue;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const SEED: u64 = 2001;
const DAYS: u64 = 150;
const BODY: TilePos = TilePos::new(30, 30, 2);

fn wall() -> Tile {
    Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    }
}

fn floor() -> Tile {
    Tile {
        material: Material::WOOD,
        shape: Shape::Floor,
        flags: TileFlags::NONE,
    }
}

/// Flat ground, two people founded, the second dead at `BODY` with its rite a day overdue.
/// Returns the world, the index of the living one, and the index of the dead.
fn fixture() -> (World, usize, usize) {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = BODY;
    // Mid-summer of a settled year: no winter cough, no ill wind.
    w.meta.tick = TICKS_PER_YEAR * 40 + TICKS_PER_DAY * 100 + TICKS_PER_HOUR * 5 + 600;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let at = |w: &World, id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let (live, dead) = (at(&w, ids[0]), at(&w, ids[1]));
    let tick = w.meta.tick;
    for i in [live, dead] {
        w.agents[i].born = tick as i64 - 25 * TICKS_PER_YEAR as i64;
        w.agents[i].path.clear();
        w.agents[i].children.clear();
        w.agents[i].partner = None;
    }
    w.agents[dead].alive = false;
    w.agents[dead].pos = BODY;
    let community = w.communities[0].id;
    let due = RiteDue {
        dead: w.agents[dead].id,
        community,
        since: tick - TICKS_PER_DAY * 2,
        death: hf_sim::ids::EventId(0),
        doer: None,
        away: false,
    };
    w.rites_due.push(due);
    (w, live, dead)
}

/// Put the living one at `at`, then run the daily health pass for `DAYS` days, feeding them each
/// morning and keeping the body lying. True when they took the flux.
fn takes_the_flux(mut w: World, live: usize, at: TilePos) -> bool {
    w.agents[live].pos = at;
    let first = w.meta.tick;
    for day in 0..DAYS {
        w.meta.tick = first + day * TICKS_PER_DAY;
        let a = &mut w.agents[live];
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        health::step(&mut w);
        assert_eq!(w.rites_due.len(), 1, "the body is still lying");
        if w.agents[live].body.illness.map(|i| i.kind) == Some(IllnessKind::Flux) {
            return true;
        }
        assert!(
            w.agents[live].body.illness.is_none(),
            "no other sickness came by in the fixture: {:?}",
            w.agents[live].body.illness
        );
    }
    false
}

#[test]
fn a_body_in_plain_sight_close_by_gives_the_flux() {
    let (w, live, _) = fixture();
    let at = BODY.offset(3, 0, 0);
    assert!(line_of_sight(&w.grid, at, BODY), "a clear line to the body");
    assert!(takes_the_flux(w, live, at), "the flux came");
}

#[test]
fn a_body_on_the_same_tile_gives_the_flux() {
    let (w, live, _) = fixture();
    assert!(takes_the_flux(w, live, BODY), "the flux came");
}

#[test]
fn a_wall_beside_the_line_but_not_on_it_still_lets_the_flux_through() {
    let (mut w, live, _) = fixture();
    let at = BODY.offset(5, 0, 0);
    for x in 1..=5 {
        w.grid.set(BODY.offset(x, 2, 0), wall());
    }
    assert!(line_of_sight(&w.grid, at, BODY), "the wall is off the line");
    assert!(takes_the_flux(w, live, at), "the flux came");
}

#[test]
fn a_person_sealed_in_stone_with_the_body_five_tiles_off_does_not_take_the_flux() {
    // The report's case: a stone box round the person, the body five tiles away.
    let (mut w, live, _) = fixture();
    let at = BODY.offset(0, 5, 0);
    for dx in -1..=1 {
        for dy in -1..=1 {
            if (dx, dy) != (0, 0) {
                w.grid.set(at.offset(dx, dy, 0), wall());
            }
        }
    }
    assert!(!line_of_sight(&w.grid, at, BODY), "no line to the body");
    assert!(at.dist(BODY) <= 6, "within the old reach of the flux");
    assert!(!takes_the_flux(w, live, at), "the walls kept it out");
}

#[test]
fn a_single_wall_across_the_line_keeps_the_flux_out() {
    let (mut w, live, _) = fixture();
    let at = BODY.offset(4, 0, 0);
    w.grid.set(BODY.offset(2, 0, 0), wall());
    assert!(!line_of_sight(&w.grid, at, BODY), "the wall is on the line");
    assert!(!takes_the_flux(w, live, at), "the wall kept it out");
}

#[test]
fn a_body_on_the_floor_below_gives_the_flux_to_nobody_above() {
    // One level up and two tiles over: four for the level and two for the tiles is six, within
    // the old reach, with a floor between.
    let (mut w, live, _) = fixture();
    let at = TilePos::new(BODY.x + 2, BODY.y, BODY.z + 1);
    w.grid.set(at, floor());
    assert_eq!(at.dist(BODY), 6, "six tiles by the old count");
    assert!(!line_of_sight(&w.grid, at, BODY), "no line through a floor");
    assert!(!takes_the_flux(w, live, at), "the floor kept it out");
}

#[test]
fn a_body_on_the_floor_above_gives_the_flux_to_nobody_below() {
    let (mut w, live, dead) = fixture();
    let above = TilePos::new(BODY.x, BODY.y, BODY.z + 1);
    w.grid.set(above, floor());
    w.agents[dead].pos = above;
    let at = TilePos::new(BODY.x + 2, BODY.y, BODY.z);
    assert_eq!(at.dist(above), 6, "six tiles by the old count");
    assert!(!takes_the_flux(w, live, at), "the floor kept it out");
}

#[test]
fn a_body_seven_tiles_off_in_the_open_gives_the_flux_to_nobody() {
    // The reach of the flux is unchanged: six tiles, and no further.
    let (w, live, _) = fixture();
    let at = BODY.offset(7, 0, 0);
    assert!(line_of_sight(&w.grid, at, BODY), "a clear line to the body");
    assert!(!takes_the_flux(w, live, at), "too far for the flux");
}

#[test]
fn a_body_in_plain_sight_at_six_tiles_gives_the_flux() {
    let (w, live, _) = fixture();
    let at = BODY.offset(6, 0, 0);
    assert!(
        takes_the_flux(w, live, at),
        "the flux came at the edge of its reach"
    );
}

#[test]
fn a_body_twenty_eight_tiles_off_gives_the_flux_to_nobody() {
    let (w, live, _) = fixture();
    let at = BODY.offset(-28, 0, 0);
    assert!(!takes_the_flux(w, live, at), "too far for the flux");
}
