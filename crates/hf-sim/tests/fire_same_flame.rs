//! W975 isolation (#440 slice 3 follow-up): a second alarm for the SAME flame must not replace
//! a flight still being judged against its destination; other flames still warn. The original
//! bundled guard `hazards::getting_clear_of_a_fire_teaches_safety` is the receipt that the
//! unguarded re-alarm broke the pending flee attempt before its safety lesson could confirm.
//! No forced priorities, no new triggers, no weight changes: the W975 hunk only skips the one
//! flame already being answered, in the existing `fire_alarm` test.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::{Activity, OutcomeKind, ProblemKind, ReactionKind};
use hf_sim::policy::DecisionPolicy;
use hf_sim::systems::{hazards, weather};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = hf_sim::time::TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

/// One person who will flee: no fire-fighting craft, comfortable, idle, on a clear day.
fn fleer(w: &mut World, at: TilePos) -> usize {
    w.meta.autoplan = false;
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.weather.sky = weather::Sky::Clear;
    let id = w.spawn_agent(Species::Person, at);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let tick = w.meta.tick;
    let a = &mut w.agents[i];
    a.techniques = Default::default();
    a.beliefs = Default::default();
    a.needs.hunger = 0.95;
    a.needs.thirst = 0.95;
    a.needs.rest = 0.95;
    a.needs.warmth = 0.95;
    a.needs.social = 0.95;
    a.needs.comfort = 0.95;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    let _ = tick;
    w.ensure_nav();
    i
}

fn ignite_at(w: &mut World, at: TilePos) {
    w.fires.push(hazards::Fire {
        pos: at,
        left: 5000,
        since: w.meta.tick,
    });
    w.rebuild_caches();
    w.ensure_nav();
}

fn fire_problem(w: &World, i: usize, at: TilePos) -> &hf_sim::mind::problems::Problem {
    w.agents[i]
        .problems
        .records
        .iter()
        .find(|p| p.kind == ProblemKind::Fire && p.pos == at)
        .expect("the fire problem")
}

/// Drive the world until the person is going somewhere (their flight), then a few ticks more.
fn until_fleeing(w: &mut World, i: usize) -> TilePos {
    for _ in 0..600 {
        w.step();
        if let Activity::Going { to, .. } = w.agents[i].activity {
            return to;
        }
    }
    panic!("they never fled");
}

#[test]
fn the_same_flame_does_not_replace_the_flight_being_judged() {
    let mut w = meadow(474);
    let fire = TilePos::new(30, 30, 2);
    let i = fleer(&mut w, fire.offset(-3, 0, 0));
    ignite_at(&mut w, fire);
    w.meta.tick -= 1;
    let to = until_fleeing(&mut w, i);
    let attempts_before = fire_problem(&w, i, fire).attempts.len();
    // A span of ticks in which a bare re-alarm would churn the flight: the same flame is in
    // sight the whole time, the hour slot is untouched by W975's skip.
    for _ in 0..90 {
        w.step();
    }
    let problem = fire_problem(&w, i, fire);
    assert_eq!(
        problem.attempts.len(),
        attempts_before,
        "the same flame added no new attempt mid-flight"
    );
    assert!(
        problem
            .attempts
            .iter()
            .filter(|a| a.reaction == ReactionKind::Flee)
            .count()
            == 1,
        "exactly one flee attempt is being judged"
    );
    if let Activity::Going { to: now, .. } = w.agents[i].activity {
        assert_eq!(now, to, "the flight's destination was not replaced");
    }
}

#[test]
fn a_changed_flame_still_warns() {
    let mut w = meadow(475);
    let fire = TilePos::new(30, 30, 2);
    let other = TilePos::new(34, 30, 2);
    let i = fleer(&mut w, fire.offset(-3, 0, 0));
    ignite_at(&mut w, fire);
    w.meta.tick -= 1;
    until_fleeing(&mut w, i);
    // A second flame appears while the first flight is being judged: it must still alarm.
    ignite_at(&mut w, other);
    let mut rethought = false;
    for _ in 0..90 {
        w.step();
        if !matches!(w.agents[i].activity, Activity::Going { .. }) {
            rethought = true;
            break;
        }
    }
    assert!(
        rethought,
        "a different flame in sight still stops them for a rethink"
    );
}

#[test]
fn an_extinct_flame_keeps_no_hold_on_them() {
    let mut w = meadow(476);
    let fire = TilePos::new(30, 30, 2);
    let i = fleer(&mut w, fire.offset(-3, 0, 0));
    ignite_at(&mut w, fire);
    w.meta.tick -= 1;
    until_fleeing(&mut w, i);
    // The flame goes out mid-flight: no fire, no alarm, nothing churns.
    w.fires.retain(|f| f.pos != fire);
    w.rebuild_caches();
    let attempts_before = fire_problem(&w, i, fire).attempts.len();
    for _ in 0..90 {
        w.step();
    }
    assert_eq!(
        fire_problem(&w, i, fire).attempts.len(),
        attempts_before,
        "an extinct flame adds no attempts"
    );
}

#[test]
fn actual_danger_at_the_destination_still_alarms() {
    // The skip covers only the flame whose problem they are already answering. A fire at the
    // very tile they run to is a different flame and stays a live alarm: fleeing INTO fire is
    // not "answering" it.
    let mut w = meadow(477);
    let fire = TilePos::new(30, 30, 2);
    let i = fleer(&mut w, fire.offset(-3, 0, 0));
    ignite_at(&mut w, fire);
    w.meta.tick -= 1;
    let to = until_fleeing(&mut w, i);
    let blocker = TilePos::new(to.x, to.y, to.z);
    ignite_at(&mut w, blocker);
    let mut rethought = false;
    for _ in 0..90 {
        w.step();
        if !matches!(w.agents[i].activity, Activity::Going { to: t, .. } if t == to) {
            rethought = true;
            break;
        }
    }
    assert!(
        rethought,
        "a fire at the flight's own destination still stops them"
    );
    let _ = OutcomeKind::Safety;
}
