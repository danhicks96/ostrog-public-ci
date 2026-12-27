//! #2063: what an upper floor's fall teaches (`learn::observe`, the `UpperFloorFell` hook). The
//! lesson went to the first living agent in the list within ten tiles (a level counts four),
//! whoever it was: asleep, sealed in stone, two floors off, or a duck, while those who saw the
//! floor come down learned nothing. Now it goes to the people the fall struck, whatever they
//! could see, and to the awake grown people on its level who saw it from within eight tiles, as
//! the lesson of a fall through the ice is chosen (D365).
//!
//! The event is pushed by hand and read by `learn::observe`, the call the step makes.

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::{Activity, ObservationKind, OutcomeKind};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn wall() -> Tile {
    Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    }
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// The tile the floor fell at: ground level at the middle of the meadow.
fn fall_at(w: &World) -> TilePos {
    w.grid.surface(30, 30)
}

/// A meadow with `n` founders, all idle, awake and far from the fall; the tests move the ones
/// they use. Returns the world and their indices in vector order.
fn meadow(n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(2063, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let at: Vec<usize> = ids.iter().map(|id| idx(&w, *id)).collect();
    for (k, &i) in at.iter().enumerate() {
        let p = w.grid.surface(50, 8 + 3 * k as i32);
        place(&mut w, i, p);
        w.agents[i].activity = Activity::Idle;
        w.agents[i].learning.observations.clear();
        w.agents[i].learning.lessons.clear();
    }
    (w, at)
}

fn place(w: &mut World, i: usize, p: TilePos) {
    w.agents[i].pos = p;
    w.agents[i].from = p;
    w.agents[i].path.clear();
}

/// `dx` tiles east of the fall, on its level.
fn east(w: &World, dx: i32) -> TilePos {
    fall_at(w).offset(dx, 0, 0)
}

/// Stone two tiles thick round `p`, on its level, so that nothing can be seen out of it.
fn seal(w: &mut World, p: TilePos) {
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            if dx.abs().max(dy.abs()) >= 2 {
                w.grid.set(p.offset(dx, dy, 0), wall());
                w.grid.set(p.offset(dx, dy, 1), wall());
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

fn sleep(w: &mut World, i: usize) {
    let until = w.meta.tick + TICKS_PER_HOUR * 6;
    w.agents[i].activity = Activity::Sleeping { bed: None, until };
}

/// The fall, as the step would hand it to the learning system.
fn fall(w: &mut World, hurt: &[AgentId]) {
    w.ensure_nav();
    let at = fall_at(w);
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        Some(at),
        Severity::Major,
        EventKind::UpperFloorFell {
            at,
            tiles: 9,
            hurt: hurt.to_vec(),
            because: "when its lower support gave way".into(),
        },
    );
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::systems::learn::observe(w);
}

/// (observations, lessons) of a structural weakness that the person now holds.
fn took(w: &World, i: usize) -> (usize, usize) {
    let l = &w.agents[i].learning;
    (
        l.observations
            .iter()
            .filter(|o| o.kind == ObservationKind::StructuralWeakness)
            .count(),
        l.lessons
            .iter()
            .filter(|x| x.cue == ObservationKind::StructuralWeakness)
            .count(),
    )
}

/// The outcome of the structural-weakness lesson the person holds, if they hold one.
fn outcome(w: &World, i: usize) -> Option<OutcomeKind> {
    w.agents[i]
        .learning
        .lessons
        .iter()
        .find(|x| x.cue == ObservationKind::StructuralWeakness)
        .map(|x| x.outcome)
}

#[test]
fn a_sleeper_sealed_in_stone_who_is_first_in_the_list_learns_nothing_and_the_one_who_saw_it_does() {
    let (mut w, p) = meadow(2);
    let sealed = east(&w, 5);
    place(&mut w, p[0], sealed);
    seal(&mut w, sealed);
    sleep(&mut w, p[0]);
    let open = east(&w, -6);
    place(&mut w, p[1], open);
    fall(&mut w, &[]);
    assert_eq!(took(&w, p[0]), (0, 0), "asleep behind stone");
    assert_eq!(took(&w, p[1]), (1, 1), "awake, in the open");
}

#[test]
fn a_fall_that_hurt_someone_teaches_those_who_saw_it_harm_and_leaves_the_sleeper_alone() {
    let (mut w, p) = meadow(2);
    let sealed = east(&w, 5);
    place(&mut w, p[0], sealed);
    seal(&mut w, sealed);
    sleep(&mut w, p[0]);
    let open = east(&w, -6);
    place(&mut w, p[1], open);
    let hurt = w.agents[p[1]].id;
    fall(&mut w, &[hurt]);
    assert_eq!(took(&w, p[0]), (0, 0), "the sleeper was not the one hurt");
    assert_eq!(took(&w, p[1]), (1, 1));
    assert_eq!(outcome(&w, p[1]), Some(OutcomeKind::Harm));
}

#[test]
fn a_fall_that_hurt_no_one_teaches_those_who_saw_it_no_harm() {
    let (mut w, p) = meadow(1);
    let open = east(&w, 4);
    place(&mut w, p[0], open);
    fall(&mut w, &[]);
    assert_eq!(took(&w, p[0]), (1, 1));
    assert_eq!(outcome(&w, p[0]), Some(OutcomeKind::NoChange));
}

#[test]
fn a_beast_alone_beside_the_fall_learns_nothing() {
    // The duck is the only creature within ten tiles, so the old pick fell on it.
    let (mut w, p) = meadow(1);
    let near = east(&w, 3);
    let duck = w.spawn_agent(hf_sim::agents::Species::Duck, near);
    let d = idx(&w, duck);
    fall(&mut w, &[]);
    assert_eq!(took(&w, d), (0, 0), "a duck");
    assert_eq!(took(&w, p[0]), (0, 0), "far off");
}

#[test]
fn a_beast_the_fall_struck_learns_nothing() {
    let (mut w, p) = meadow(1);
    let near = east(&w, 3);
    let duck = w.spawn_agent(hf_sim::agents::Species::Duck, near);
    let d = idx(&w, duck);
    let open = east(&w, -6);
    place(&mut w, p[0], open);
    fall(&mut w, &[duck]);
    assert_eq!(took(&w, d), (0, 0), "a duck, though struck");
    assert_eq!(took(&w, p[0]), (1, 1));
}

#[test]
fn someone_two_levels_off_who_was_not_hurt_learns_nothing() {
    let (mut w, p) = meadow(1);
    let off = fall_at(&w).offset(0, 0, 2);
    place(&mut w, p[0], off);
    fall(&mut w, &[]);
    assert_eq!(took(&w, p[0]), (0, 0));
}

#[test]
fn someone_the_fall_struck_learns_it_whatever_they_could_see() {
    let (mut w, p) = meadow(3);
    // The first in the list is awake in the open; the struck one is asleep, sealed in, and
    // second.
    let open = east(&w, 4);
    place(&mut w, p[0], open);
    let sealed = east(&w, -5);
    place(&mut w, p[1], sealed);
    seal(&mut w, sealed);
    sleep(&mut w, p[1]);
    let hurt = w.agents[p[1]].id;
    fall(&mut w, &[hurt]);
    assert_eq!(took(&w, p[1]), (1, 1), "the one it struck");
    assert_eq!(outcome(&w, p[1]), Some(OutcomeKind::Harm));
    assert_eq!(took(&w, p[0]), (1, 1), "the one who saw it");
    assert_eq!(took(&w, p[2]), (0, 0), "far off");
}

#[test]
fn every_person_who_saw_it_learns_not_only_the_first_in_the_list() {
    let (mut w, p) = meadow(3);
    for (k, dx) in [(0usize, 4i32), (1, -5), (2, 6)] {
        let at = east(&w, dx);
        place(&mut w, p[k], at);
    }
    fall(&mut w, &[]);
    for &i in &p {
        assert_eq!(took(&w, i), (1, 1));
    }
}

#[test]
fn a_person_beyond_sight_range_learns_nothing_even_in_the_open() {
    let (mut w, p) = meadow(2);
    // Nine tiles off was inside the old ten-tile reach; the reach is now the eight of a witness.
    let (nine, fourteen) = (east(&w, 9), east(&w, 14));
    place(&mut w, p[0], nine);
    place(&mut w, p[1], fourteen);
    fall(&mut w, &[]);
    assert_eq!(took(&w, p[0]), (0, 0), "nine tiles");
    assert_eq!(took(&w, p[1]), (0, 0), "fourteen tiles");
}

#[test]
fn a_child_who_saw_it_is_left_out_as_at_a_fall_through_the_ice() {
    let (mut w, p) = meadow(2);
    let (a, b) = (east(&w, 4), east(&w, -4));
    place(&mut w, p[0], a);
    place(&mut w, p[1], b);
    w.agents[p[0]].born = w.meta.tick as i64;
    fall(&mut w, &[]);
    assert!(w.agents[p[0]].is_child(w.meta.tick), "staging: a newborn");
    assert_eq!(took(&w, p[0]), (0, 0), "a child");
    assert_eq!(took(&w, p[1]), (1, 1));
}

#[test]
fn a_child_the_fall_struck_learns_it() {
    let (mut w, p) = meadow(1);
    let near = east(&w, 3);
    place(&mut w, p[0], near);
    w.agents[p[0]].born = w.meta.tick as i64;
    let hurt = w.agents[p[0]].id;
    fall(&mut w, &[hurt]);
    assert!(w.agents[p[0]].is_child(w.meta.tick), "staging: a newborn");
    assert_eq!(took(&w, p[0]), (1, 1), "struck, so it learns");
    assert_eq!(outcome(&w, p[0]), Some(OutcomeKind::Harm));
}
