//! An echo by the portal stone is credited only to someone who could see it (#1832).
//!
//! The echo stands at dusk, and whoever sees it learns how the dead one died. The pick of the
//! witness used to ask only that they were awake, on the level and within twelve tiles, so a
//! settler behind solid stone, or with both eyes gone, took the credit, spent the evening's echo
//! and left a sighted bystander without it.

use hf_sim::agents::Species;
use hf_sim::body::{Part, PartState};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::rng::{purpose, stream};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::{Material, Tile};
use hf_sim::World;
use rand::Rng;

/// The first dusk (19:00) after day 20 on which the echo's chance comes up for `seed`.
fn echo_tick(seed: u64) -> u64 {
    (20..120)
        .map(|d| d * TICKS_PER_DAY + 19 * TICKS_PER_HOUR)
        .find(|&t| stream(seed, &[purpose::THIN, 0xEC40, t]).gen_bool(0.5))
        .expect("a dusk on which the echo draw succeeds")
}

struct Scene {
    w: World,
    stone: TilePos,
    /// The territory's dead one, whose echo it will be.
    dead: AgentId,
    /// Living settlers free to be placed, in the order the world lists them.
    people: Vec<usize>,
}

/// The opening world with the stone awake and open; every living settler sent far from it, a
/// flat open yard around the stone, and one of the territory's own dead alone far away.
fn scene(seed: u64) -> Scene {
    let mut w = World::opening_world(seed);
    let stone = hf_sim::thin::stone(&w).expect("the stone stands where they came through");
    // Every lost survivor counts as found, so only the territory's own dead can be echoed.
    for sl in w.survivor_pool.iter_mut() {
        if let hf_sim::opening::SurvivorState::Lost { agent, .. } = sl.state {
            sl.state = hf_sim::opening::SurvivorState::Lost { agent, found: true };
        }
    }
    w.flatten(stone.x - 16, stone.y - 8, 33, 17, stone.z - 1);
    w.thin.woke = Some(w.meta.tick);
    w.thin.strength = 1.0;
    w.thin.chosen = Some((w.agents[0].id, false));
    let living: Vec<usize> = (0..w.agents.len())
        .filter(|&i| {
            w.agents[i].alive
                && w.agents[i].species == Species::Person
                && w.agents[i].community.is_some()
        })
        .collect();
    assert!(living.len() >= 3, "the opening three, to place");
    // The rest of the territory, far from the stone and from the one who dies.
    for (k, &i) in living.iter().enumerate() {
        w.agents[i].pos = TilePos::new(stone.x, stone.y + 30 + k as i32, stone.z);
        w.agents[i].activity = Activity::Idle;
    }
    let d = living[0];
    let dead = w.agents[d].id;
    w.agents[d].pos = TilePos::new(stone.x - 40, stone.y, stone.z);
    hf_sim::systems::life::die(&mut w, dead, "froze".into());
    assert!(w.agents[d].died_alone, "none of their own were near");
    let people: Vec<usize> = living[1..].to_vec();
    w.rebuild_caches();
    w.ensure_nav();
    Scene {
        w,
        stone,
        dead,
        people,
    }
}

/// Put settler `i` at `dx` tiles east (negative: west) of the stone, awake.
fn place(sc: &mut Scene, i: usize, dx: i32) {
    let p = TilePos::new(sc.stone.x + dx, sc.stone.y, sc.stone.z);
    assert!(
        !sc.w.grid.get(p).blocks_sight(),
        "the fixture tile at dx={dx} is open"
    );
    sc.w.agents[i].pos = p;
    sc.w.agents[i].activity = Activity::Idle;
}

fn wall(sc: &mut Scene, dx: i32, dy: i32) {
    let p = TilePos::new(sc.stone.x + dx, sc.stone.y + dy, sc.stone.z);
    sc.w.grid.set(p, Tile::solid(Material::GRANITE));
}

fn blind(sc: &mut Scene, i: usize, eyes: &[Part]) {
    for e in eyes {
        sc.w.agents[i].body.parts.insert(*e, PartState::Lost);
    }
}

/// The dusk step on `seed`'s echo day. Returns who was credited, if anyone.
fn dusk(sc: &mut Scene, seed: u64) -> Option<AgentId> {
    sc.w.meta.tick = echo_tick(seed);
    sc.w.rebuild_caches();
    hf_sim::thin::step(&mut sc.w);
    let credited = sc.w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::EchoSeen { agent, .. } => Some(*agent),
        _ => None,
    });
    // The record and the bookkeeping agree with each other.
    assert_eq!(
        credited.is_some(),
        sc.w.thin.echoed.contains(&sc.dead),
        "the dead one is marked echoed exactly when someone is credited"
    );
    assert_eq!(credited.is_some(), sc.w.thin.last_echo != 0);
    assert_eq!(credited.is_some(), !sc.w.thin.seen.is_empty());
    credited
}

const SEED: u64 = 7413;

#[test]
fn a_sighted_settler_in_the_open_sees_the_echo() {
    // The control: open ground, eight tiles off, eyes that work.
    let mut sc = scene(SEED);
    let a = sc.people[0];
    place(&mut sc, a, -8);
    let id = sc.w.agents[a].id;
    assert_eq!(dusk(&mut sc, SEED), Some(id));
}

#[test]
fn someone_sealed_behind_stone_is_not_credited_and_the_echo_is_kept() {
    let mut sc = scene(SEED);
    let a = sc.people[0];
    place(&mut sc, a, -8);
    for dy in -3..=3 {
        wall(&mut sc, -5, dy);
    }
    assert_eq!(dusk(&mut sc, SEED), None, "credited through solid stone");
    assert_eq!(sc.w.thin.last_echo, 0, "the evening's echo was spent");
    assert!(!sc.w.thin.echoed.contains(&sc.dead));
}

#[test]
fn someone_with_no_eyes_is_not_credited_in_the_open() {
    let mut sc = scene(SEED);
    let a = sc.people[0];
    place(&mut sc, a, -8);
    blind(&mut sc, a, &[Part::EYE_L, Part::EYE_R]);
    assert_eq!(dusk(&mut sc, SEED), None, "credited with no eyes");
}

#[test]
fn a_walled_off_settler_listed_first_does_not_take_the_credit_from_a_bystander() {
    let mut sc = scene(SEED);
    let (first, second) = (sc.people[0], sc.people[1]);
    assert!(first < second, "the walled settler is listed first");
    place(&mut sc, first, -10);
    for dy in -3..=3 {
        wall(&mut sc, -5, dy);
    }
    place(&mut sc, second, 2);
    let near = sc.w.agents[second].id;
    assert_eq!(dusk(&mut sc, SEED), Some(near));
}

#[test]
fn a_blind_settler_listed_first_does_not_take_the_credit_from_a_bystander() {
    let mut sc = scene(SEED);
    let (first, second) = (sc.people[0], sc.people[1]);
    place(&mut sc, first, -10);
    blind(&mut sc, first, &[Part::EYE_L, Part::EYE_R]);
    place(&mut sc, second, 2);
    let near = sc.w.agents[second].id;
    assert_eq!(dusk(&mut sc, SEED), Some(near));
}

#[test]
fn a_doorway_in_the_wall_and_one_good_eye_still_see() {
    // Controls: a wall with a gap on the line of sight, and one eye lost (three-quarters sight).
    let mut sc = scene(SEED);
    let a = sc.people[0];
    place(&mut sc, a, -8);
    for dy in [-3, -2, -1, 1, 2, 3] {
        wall(&mut sc, -5, dy);
    }
    blind(&mut sc, a, &[Part::EYE_L]);
    let id = sc.w.agents[a].id;
    assert_eq!(dusk(&mut sc, SEED), Some(id));
}

#[test]
fn asleep_and_out_of_range_settlers_still_do_not_see_it() {
    // Controls that held before: nobody asleep, nobody beyond twelve tiles.
    let mut sc = scene(SEED);
    let (a, b) = (sc.people[0], sc.people[1]);
    place(&mut sc, a, -6);
    sc.w.agents[a].activity = Activity::Sleeping {
        until: sc.w.meta.tick + 8 * TICKS_PER_HOUR,
        bed: None,
    };
    assert!(sc.w.agents[a].activity.is_asleep());
    let far = TilePos::new(sc.stone.x + 14, sc.stone.y, sc.stone.z);
    assert!(!sc.w.grid.get(far).blocks_sight());
    sc.w.agents[b].pos = far;
    sc.w.agents[b].activity = Activity::Idle;
    assert_eq!(dusk(&mut sc, SEED), None);
}
