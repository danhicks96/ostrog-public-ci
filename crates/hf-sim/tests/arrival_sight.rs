//! In the classic arrival a lost companion, or their body, is found only by someone who can see
//! them (#1834). The finder used to be anyone of the settlement awake within five tiles (three,
//! for the dead) on the level: through solid stone, or with no eyes. The sighted bystander beside
//! them went without the credit, and the join or the finding went through all the same.

use hf_sim::body::{Part, PartState};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::opening::{self, SurvivorState};
use hf_sim::setup::WorldSetup;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const SEED: u64 = 11;

struct Scene {
    w: World,
    /// The lost companion's index and the pool slot.
    lost: usize,
    slot: usize,
    /// The settlement's founders, in the world's order.
    founders: Vec<usize>,
    at: TilePos,
}

/// A classic arrival, one lost companion alive (or dead) in a flat open yard, and every founder
/// shifted onto another level so that only those placed by a test can find them.
fn scene(alive: bool) -> Scene {
    let mut w = World::from_setup(&{
        let mut s = WorldSetup::new(SEED);
        s.realm_years = 0;
        s.history_years = 0;
        s
    });
    assert!(w.meta.crossing.is_none(), "the classic arrival");
    let (slot, lost) = w
        .survivor_pool
        .iter()
        .enumerate()
        .find_map(|(k, s)| match s.state {
            SurvivorState::Lost {
                agent,
                found: false,
            } => w.agents.iter().position(|a| a.id == agent).map(|i| (k, i)),
            _ => None,
        })
        .expect("a companion still lost");
    let at = w.agents[lost].pos;
    w.flatten(at.x - 9, at.y - 9, 19, 19, at.z - 1);
    if !alive {
        w.agents[lost].alive = false;
        w.agents[lost].death = Some("froze".into());
    }
    w.agents[lost].activity = Activity::Idle;
    let founders: Vec<usize> = (0..w.agents.len())
        .filter(|&i| i != lost && w.agents[i].alive && w.agents[i].community.is_some())
        .collect();
    assert!(founders.len() >= 2, "founders to place");
    for &i in &founders {
        w.agents[i].pos = at.offset(0, 0, 6);
        w.agents[i].activity = Activity::Idle;
    }
    w.rebuild_caches();
    Scene {
        w,
        lost,
        slot,
        founders,
        at,
    }
}

fn place(sc: &mut Scene, who: usize, dx: i32, dy: i32) {
    let p = sc.at.offset(dx, dy, 0);
    assert!(!sc.w.grid.get(p).blocks_sight(), "open at ({dx},{dy})");
    sc.w.agents[who].pos = p;
    sc.w.agents[who].activity = Activity::Idle;
}

fn wall(sc: &mut Scene, dx: i32, dy: i32) {
    let p = sc.at.offset(dx, dy, 0);
    sc.w.grid.set(p, Tile::solid(Material::GRANITE));
}

/// Granite on every tile around the companion, which no line of sight crosses.
fn enclose(sc: &mut Scene) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                wall(sc, dx, dy);
            }
        }
    }
}

fn blind(sc: &mut Scene, who: usize) {
    for e in [Part::EYE_L, Part::EYE_R] {
        sc.w.agents[who].body.parts.insert(e, PartState::Lost);
    }
}

/// One discovery pass. Returns who was credited with the find, if anyone.
fn pass(sc: &mut Scene) -> Option<AgentId> {
    sc.w.rebuild_caches();
    sc.w.meta.tick += 20 - sc.w.meta.tick % 20 + 1;
    opening::reunite(&mut sc.w);
    let found = sc.w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::Discovered { agent, .. } => Some(*agent),
        _ => None,
    });
    // The record and the bookkeeping agree: found exactly when someone is credited.
    let moved = !matches!(
        sc.w.survivor_pool[sc.slot].state,
        SurvivorState::Lost { found: false, .. }
    );
    assert_eq!(found.is_some(), moved, "credit and the pool's state agree");
    if found.is_some() && sc.w.agents[sc.lost].alive {
        assert!(sc.w.agents[sc.lost].community.is_some(), "joined");
    }
    if found.is_none() && sc.w.agents[sc.lost].alive {
        assert!(sc.w.agents[sc.lost].community.is_none(), "not joined");
    }
    found
}

#[test]
fn a_sighted_founder_in_the_open_finds_a_living_companion() {
    let mut sc = scene(true);
    let f = sc.founders[0];
    place(&mut sc, f, 4, 0);
    let id = sc.w.agents[f].id;
    assert_eq!(pass(&mut sc), Some(id));
}

#[test]
fn a_founder_with_no_way_to_see_through_solid_stone_finds_nobody() {
    let mut sc = scene(true);
    let f = sc.founders[0];
    place(&mut sc, f, 4, 0);
    enclose(&mut sc);
    assert_eq!(pass(&mut sc), None, "a living companion through granite");
}

#[test]
fn a_founder_with_no_eyes_finds_nobody_in_the_open() {
    let mut sc = scene(true);
    let f = sc.founders[0];
    place(&mut sc, f, 4, 0);
    blind(&mut sc, f);
    assert_eq!(pass(&mut sc), None, "a living companion with no eyes");
}

#[test]
fn a_body_inside_a_wall_is_not_found_but_in_the_open_it_is() {
    let mut sc = scene(false);
    let f = sc.founders[0];
    place(&mut sc, f, 3, 0);
    enclose(&mut sc);
    assert_eq!(pass(&mut sc), None, "a body through granite at three tiles");
    // Control: the same body with the wall gone is found.
    let mut sc = scene(false);
    let f = sc.founders[0];
    place(&mut sc, f, 3, 0);
    let id = sc.w.agents[f].id;
    assert_eq!(pass(&mut sc), Some(id));
}

#[test]
fn a_walled_off_founder_listed_first_does_not_take_the_credit_from_a_sighted_one() {
    let mut sc = scene(true);
    let (first, second) = (sc.founders[0], sc.founders[1]);
    assert!(first < second);
    place(&mut sc, first, 5, 0);
    place(&mut sc, second, 0, 2);
    // A wall across the first founder's line, none across the second's.
    for dy in -2..=2 {
        wall(&mut sc, 3, dy);
    }
    let near = sc.w.agents[second].id;
    assert_eq!(pass(&mut sc), Some(near));
}

#[test]
fn a_blind_founder_listed_first_does_not_take_the_credit_from_a_sighted_one() {
    let mut sc = scene(true);
    let (first, second) = (sc.founders[0], sc.founders[1]);
    place(&mut sc, first, 4, 0);
    blind(&mut sc, first);
    place(&mut sc, second, 0, 3);
    let near = sc.w.agents[second].id;
    assert_eq!(pass(&mut sc), Some(near));
}

#[test]
fn an_open_doorway_and_one_good_eye_still_find_them() {
    // Controls: a wall with a gap on the line, and one eye lost.
    let mut sc = scene(true);
    let f = sc.founders[0];
    place(&mut sc, f, 5, 0);
    for dy in [-2, -1, 1, 2] {
        wall(&mut sc, 3, dy);
    }
    sc.w.agents[f]
        .body
        .parts
        .insert(Part::EYE_L, PartState::Lost);
    let id = sc.w.agents[f].id;
    assert_eq!(pass(&mut sc), Some(id));
}

#[test]
fn asleep_and_out_of_range_founders_still_find_nobody() {
    // Controls that held before: nobody asleep, and nobody six tiles off from a living companion.
    let mut sc = scene(true);
    let (a, b) = (sc.founders[0], sc.founders[1]);
    place(&mut sc, a, 3, 0);
    sc.w.agents[a].activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    place(&mut sc, b, 6, 0);
    assert_eq!(pass(&mut sc), None);
}
