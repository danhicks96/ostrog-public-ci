//! #2020: a hare or a fox taken by a snare dies like any other small game: a `Died` event with
//! its cause, which is what the carrion marker and the chronicle read. It was the one kill that
//! set the animal dead, paid out two raw meat and pushed only `Snared`, so no marker was left
//! (no crows, no carcass greening) and the chronicle never held the death.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// The existing snare test's meadow: a founder to set the snare, nobody else about.
fn meadow() -> (World, usize) {
    let mut w = World::generate(3161, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    (w, i)
}

/// A snare at (45, 45) and one animal of `species` pinned at (46, 45). Returns the world, the
/// trap's tile and the animal.
fn snare_and_game(species: Species) -> (World, TilePos, AgentId) {
    let (mut w, i) = meadow();
    let at = w.grid.surface(45, 45);
    hf_sim::traps::set(&mut w, i, at);
    let animal = w.spawn_agent(species, w.grid.surface(46, 45));
    (w, at, animal)
}

/// Run dawns, holding the animal where it is, until the snare takes it. The events stay pending,
/// as they are between the snare's step and the flush that ends a tick. Panics if it never does.
fn run_until_taken(w: &mut World, animal: AgentId) {
    for d in 1..60u64 {
        w.meta.tick = d * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 333;
        let h = w.agents.iter().position(|a| a.id == animal).unwrap();
        if !w.agents[h].alive {
            return;
        }
        w.agents[h].pos = w.grid.surface(46, 45);
        hf_sim::traps::step(w);
    }
    let h = w.agents.iter().position(|a| a.id == animal).unwrap();
    assert!(!w.agents[h].alive, "the snare took it");
}

fn deaths_of(w: &World, animal: AgentId) -> Vec<(Option<TilePos>, String)> {
    w.events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Died { agent, cause } if *agent == animal => Some((e.at, cause.clone())),
            _ => None,
        })
        .collect()
}

fn snared_events(w: &World, animal: AgentId) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Snared { agent } if agent == animal))
        .count()
}

/// The tick's events are flushed and the creatures read them, as in the pipeline.
fn flush_and_read(w: &mut World) {
    hf_sim::systems::flush::step(w);
    hf_sim::creatures::step(w);
}

fn pos_of(w: &World, animal: AgentId) -> TilePos {
    w.agents.iter().find(|a| a.id == animal).unwrap().pos
}

#[test]
fn a_snared_hare_has_a_death_record_with_its_cause() {
    let (mut w, _at, hare) = snare_and_game(Species::Hare);
    run_until_taken(&mut w, hare);
    let deaths = deaths_of(&w, hare);
    assert_eq!(deaths.len(), 1, "one death record: {deaths:?}");
    assert_eq!(deaths[0].1, "snared");
}

#[test]
fn the_record_is_at_the_snare_where_the_meat_lies() {
    let (mut w, at, hare) = snare_and_game(Species::Hare);
    run_until_taken(&mut w, hare);
    let deaths = deaths_of(&w, hare);
    assert_eq!(deaths[0].0, Some(at));
    assert_eq!(pos_of(&w, hare), at);
}

#[test]
fn a_snared_hare_leaves_one_carrion_marker_at_the_snare() {
    let (mut w, at, hare) = snare_and_game(Species::Hare);
    run_until_taken(&mut w, hare);
    assert!(
        w.creatures.carrion.is_empty(),
        "nothing before the tick's events are read"
    );
    flush_and_read(&mut w);
    assert_eq!(w.creatures.carrion.len(), 1, "{:?}", w.creatures.carrion);
    assert_eq!(w.creatures.carrion[0].0, at);
}

#[test]
fn a_snared_fox_is_recorded_and_leaves_a_marker_too() {
    let (mut w, _at, fox) = snare_and_game(Species::Fox);
    run_until_taken(&mut w, fox);
    let deaths = deaths_of(&w, fox);
    assert_eq!(deaths.len(), 1, "{deaths:?}");
    assert_eq!(deaths[0].1, "snared");
    flush_and_read(&mut w);
    assert_eq!(w.creatures.carrion.len(), 1);
}

#[test]
fn the_trapper_s_side_of_it_is_still_told_once() {
    let (mut w, _at, hare) = snare_and_game(Species::Hare);
    run_until_taken(&mut w, hare);
    assert_eq!(snared_events(&w, hare), 1);
}

#[test]
fn the_meat_and_the_dead_animal_are_as_they_were() {
    // Control, independent of the record: the hare is dead with its cause, two raw meat lie at the
    // snare and the snare is spent.
    let (mut w, at, hare) = snare_and_game(Species::Hare);
    run_until_taken(&mut w, hare);
    let h = w.agents.iter().find(|a| a.id == hare).unwrap();
    assert!(!h.alive);
    assert_eq!(h.death.as_deref(), Some("snared"));
    let meat: u32 = w
        .items
        .iter()
        .filter(|it| it.kind == ItemKind::RawMeat && it.place == ItemPlace::Ground(at))
        .map(|it| it.count)
        .sum();
    assert_eq!(meat, 2);
    assert!(w.traps.is_empty(), "and is spent");
}

#[test]
fn the_death_is_recorded_once_however_many_dawns_follow() {
    let (mut w, _at, hare) = snare_and_game(Species::Hare);
    run_until_taken(&mut w, hare);
    for d in 70..75u64 {
        w.meta.tick = d * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 333;
        hf_sim::traps::step(&mut w);
    }
    assert_eq!(deaths_of(&w, hare).len(), 1);
    assert_eq!(snared_events(&w, hare), 1);
}

#[test]
fn a_snare_with_no_game_near_records_no_death() {
    // Control: nothing within three tiles, so no kill and no record, and the snare stays set.
    let (mut w, i) = meadow();
    let at = w.grid.surface(45, 45);
    hf_sim::traps::set(&mut w, i, at);
    let far = w.spawn_agent(Species::Hare, w.grid.surface(52, 45));
    // Nine dawns: a snare is spent after ten days, which is not what is being asked here.
    for d in 1..10u64 {
        w.meta.tick = d * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 333;
        let h = w.agents.iter().position(|a| a.id == far).unwrap();
        w.agents[h].pos = w.grid.surface(52, 45);
        hf_sim::traps::step(&mut w);
    }
    assert!(w.agents.iter().find(|a| a.id == far).unwrap().alive);
    assert!(deaths_of(&w, far).is_empty());
    assert_eq!(w.traps.len(), 1);
    flush_and_read(&mut w);
    assert!(w.creatures.carrion.is_empty());
}

#[test]
fn a_stranger_caught_by_the_leg_is_hurt_not_recorded_as_dead() {
    // Control: the other branch of the snare, a person caught by the leg, is told as `Snared` and
    // leaves no death record and no marker.
    let (mut w, i) = meadow();
    let at = w.grid.surface(40, 40);
    hf_sim::traps::set(&mut w, i, at);
    let s = w.spawn_agent(Species::Person, at);
    let si = w.agents.iter().position(|a| a.id == s).unwrap();
    w.agents[si].band = Some(1);
    w.meta.tick = TICKS_PER_DAY + 9 * TICKS_PER_HOUR + 333;
    hf_sim::traps::step(&mut w);
    assert_eq!(snared_events(&w, s), 1);
    assert!(deaths_of(&w, s).is_empty());
    assert!(w.agents[si].alive);
    flush_and_read(&mut w);
    assert!(w.creatures.carrion.is_empty());
}

#[test]
fn a_hare_killed_through_the_death_record_leaves_one_marker() {
    // Control in the same meadow, independent of the snare: the path every other kill takes.
    let (mut w, _i) = meadow();
    let hare = w.spawn_agent(Species::Hare, w.grid.surface(46, 45));
    hf_sim::systems::life::die(&mut w, hare, "taken by wolves".into());
    flush_and_read(&mut w);
    assert_eq!(w.creatures.carrion.len(), 1);
    assert_eq!(w.creatures.carrion[0].0, pos_of(&w, hare));
}
