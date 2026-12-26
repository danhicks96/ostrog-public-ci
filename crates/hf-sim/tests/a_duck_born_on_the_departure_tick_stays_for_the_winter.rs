//! The ducks leave for the winter at 04:00 on autumn day 3 (creatures.rs `seasons`), the same
//! tick the daily breeding pass runs (#2017). The sweep took every living duck, so a duckling
//! bred minutes earlier in that tick, which had spent no time in the valley, left with the flock.
//! A duck born that tick stays and goes with the following autumn's flock.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::AgentId;
use hf_sim::time::{Season, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::World;

/// The first 04:00 at or after `from` that is `season` day `day`.
fn next_at_four(w: &World, from: u64, season: Season, day: u64) -> u64 {
    let mut t = from - from % TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
    if t < from {
        t += TICKS_PER_DAY;
    }
    for _ in 0..(2 * TICKS_PER_YEAR / TICKS_PER_DAY) {
        let cal = hf_sim::time::Calendar::from_tick(t.saturating_sub(w.meta.epoch));
        if cal.season == season && cal.day_of_season == day {
            return t;
        }
        t += TICKS_PER_DAY;
    }
    panic!("no such day");
}

/// A world with no ducks but the ones staged: two adults, one a day old, one born this very tick
/// (when `newborn`), at the departure tick.
fn flock(newborn: bool, adults: usize, day_old: bool) -> (World, u64, Vec<AgentId>, Vec<AgentId>) {
    let mut w = World::opening_world(7);
    w.agents.retain(|a| a.species != Species::Duck);
    w.creatures.migrants.clear();
    let t = next_at_four(&w, w.meta.tick, Season::Autumn, 3);
    w.meta.tick = t;
    let pos = w.agents.iter().find(|a| a.alive).unwrap().pos;
    let mut gone = Vec::new();
    let mut stays = Vec::new();
    let add = |w: &mut World, born: i64| {
        let id = w.spawn_agent(Species::Duck, pos);
        w.agents.iter_mut().find(|a| a.id == id).unwrap().born = born;
        id
    };
    for _ in 0..adults {
        gone.push(add(&mut w, t as i64 - 2 * TICKS_PER_YEAR as i64));
    }
    if day_old {
        gone.push(add(&mut w, t as i64 - TICKS_PER_DAY as i64));
    }
    if newborn {
        stays.push(add(&mut w, t as i64));
    }
    w.events.drain();
    (w, t, gone, stays)
}

fn ducks_left(w: &World) -> Vec<u32> {
    w.events
        .pending
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::DucksLeft { count } => Some(count),
            _ => None,
        })
        .collect()
}

fn here(w: &World, id: AgentId) -> bool {
    w.agents.iter().any(|a| a.id == id && a.alive)
}

fn away(w: &World, id: AgentId) -> bool {
    w.creatures.migrants.iter().any(|a| a.id == id)
}

#[test]
fn a_duck_born_this_tick_stays_while_the_flock_goes() {
    let (mut w, _, gone, stays) = flock(true, 2, true);
    hf_sim::creatures::step(&mut w);
    for id in &stays {
        assert!(here(&w, *id), "the newborn is still in the valley");
        assert!(!away(&w, *id), "and is not in the migrants");
    }
    for id in &gone {
        assert!(
            !here(&w, *id) && away(&w, *id),
            "{id:?} went with the flock"
        );
    }
    assert_eq!(
        ducks_left(&w),
        vec![gone.len() as u32],
        "the count is the flock's"
    );
}

#[test]
fn a_lone_newborn_leaves_nobody_and_no_flock_is_recorded() {
    let (mut w, _, _, stays) = flock(true, 0, false);
    hf_sim::creatures::step(&mut w);
    assert!(here(&w, stays[0]));
    assert!(w.creatures.migrants.is_empty());
    assert!(ducks_left(&w).is_empty(), "no flight with no one in it");
}

#[test]
fn the_flock_leaves_as_ever_when_nobody_was_born_this_tick() {
    let (mut w, _, gone, _) = flock(false, 3, true);
    hf_sim::creatures::step(&mut w);
    assert_eq!(ducks_left(&w), vec![gone.len() as u32]);
    assert!(gone.iter().all(|id| !here(&w, *id) && away(&w, *id)));
    assert_eq!(w.creatures.migrants.len(), gone.len());
}

#[test]
fn a_duck_hatched_within_the_day_stays_too() {
    // Not a thing the breeding pass does (it hatches at 04:00 only), but the rule is the
    // valley's: a bird younger than a day has not lived there.
    let (mut w, t, gone, _) = flock(false, 1, false);
    let id = w.spawn_agent(
        Species::Duck,
        w.agents.iter().find(|a| a.alive).unwrap().pos,
    );
    w.agents.iter_mut().find(|a| a.id == id).unwrap().born = t as i64 - 6 * TICKS_PER_HOUR as i64;
    hf_sim::creatures::step(&mut w);
    assert!(here(&w, id) && !away(&w, id), "six hours old, it stays");
    assert!(away(&w, gone[0]), "the adult goes");
    assert_eq!(ducks_left(&w), vec![1]);
}

#[test]
fn a_duck_a_day_old_goes_with_the_flock() {
    let (mut w, _, gone, _) = flock(false, 0, true);
    hf_sim::creatures::step(&mut w);
    assert!(
        away(&w, gone[0]),
        "born at 04:00 yesterday, it has lived a day in the valley"
    );
    assert_eq!(ducks_left(&w), vec![1]);
}

#[test]
fn the_duckling_that_stayed_goes_with_the_following_autumns_flock() {
    let (mut w, t, gone, stays) = flock(true, 2, false);
    hf_sim::creatures::step(&mut w);
    // The year turns; the next departure is a year on.
    w.events.drain();
    let next = next_at_four(&w, t + TICKS_PER_DAY, Season::Autumn, 3);
    assert_eq!(next, t + TICKS_PER_YEAR, "a year on");
    w.meta.tick = next;
    hf_sim::creatures::step(&mut w);
    assert!(
        away(&w, stays[0]) && !here(&w, stays[0]),
        "it leaves a year on"
    );
    assert_eq!(
        ducks_left(&w),
        vec![1],
        "the adults are already away; one duck goes"
    );
    let _ = gone;
}

#[test]
fn the_ducks_that_went_come_back_in_spring_and_the_one_that_stayed_is_not_doubled() {
    let (mut w, _, gone, stays) = flock(true, 2, false);
    hf_sim::creatures::step(&mut w);
    let spring = next_at_four(&w, w.meta.tick, Season::Spring, 2);
    w.meta.tick = spring;
    w.events.drain();
    hf_sim::creatures::step(&mut w);
    assert!(w.creatures.migrants.is_empty(), "all the migrants are back");
    for id in gone.iter().chain(&stays) {
        assert!(here(&w, *id), "{id:?} is in the valley");
    }
    assert_eq!(
        w.agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Duck)
            .count(),
        3,
        "two adults and the duckling, once each"
    );
}
