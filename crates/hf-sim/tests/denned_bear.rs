//! #1643: a bear lying in its den is not sent to the stores, and one that has denned since it
//! was drawn takes nothing. Bears den at 04:00 from the fourth day of autumn and wake on the
//! first morning that is not cold (creatures.rs); the draw for the day is made at 03:00.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::time::{Season, TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const STOCK: u32 = 200;

/// A flat meadow with a party of two at (30, 30), a stock of meals twelve tiles west of home and
/// a bear standing at it. No other beast is about, and nobody is near the stock.
struct Stores {
    w: World,
    at: TilePos,
    bear: AgentId,
}

fn stores(seed: u64) -> Stores {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.retain(|a| a.species == Species::Person);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(2);
    // The founding brings its wildlife: only the bear is left.
    w.agents.retain(|a| a.species == Species::Person);
    w.rebuild_caches();
    w.meta.autoplan = false;
    w.ensure_nav();
    w.items.retain(|it| !it.kind.is_food());
    let at = w.grid.surface(18, 30);
    w.drop_item(ItemKind::Meal, STOCK, at);
    let bear = w.spawn_agent(Species::Bear, at);
    Stores { w, at, bear }
}

fn meals(w: &World, at: TilePos) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Meal)
        .filter(|it| matches!(it.place, ItemPlace::Ground(q) if q == at))
        .map(|it| it.count)
        .sum()
}

fn is_denned(s: &Stores) -> bool {
    s.w.agents
        .iter()
        .find(|a| a.id == s.bear)
        .is_some_and(|a| a.denned)
}

/// Meals back to the full stock, so that every day's chance of a draw is the same.
fn restock(s: &mut Stores) {
    let have = meals(&s.w, s.at);
    if have < STOCK {
        s.w.drop_item(ItemKind::Meal, STOCK - have, s.at);
    }
}

/// What a day did: the season and whether the bear lay denned at the morning's draw, whether a
/// beast was drawn to the stores, and how many meals were taken from them at the hour after.
struct Day {
    season: Season,
    denned: bool,
    drawn: bool,
    taken: u32,
}

fn live_a_day(s: &mut Stores, day: u64) -> Day {
    let epoch = s.w.meta.epoch;
    restock(s);
    s.w.creatures.drawn.clear();
    s.w.meta.tick = epoch + day * TICKS_PER_DAY + 3 * TICKS_PER_HOUR;
    let season = s.w.calendar().season;
    let denned = is_denned(s);
    s.w.events.pending.clear();
    hf_sim::creatures::step(&mut s.w);
    let drawn =
        s.w.events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::Drawn { .. }));
    let before = meals(&s.w, s.at);
    // The hour after, and the hour of the bear's denning or waking.
    for h in [4, 5] {
        s.w.meta.tick = epoch + day * TICKS_PER_DAY + h * TICKS_PER_HOUR;
        hf_sim::creatures::step(&mut s.w);
    }
    let taken = before.saturating_sub(meals(&s.w, s.at));
    Day {
        season,
        denned,
        drawn,
        taken,
    }
}

/// Thirty years of mornings, with the stock kept full.
fn thirty_years() -> Vec<Day> {
    let mut s = stores(1643);
    (0..30 * 20).map(|d| live_a_day(&mut s, d)).collect()
}

#[test]
fn a_denned_bear_is_never_drawn_to_the_stores() {
    let days = thirty_years();
    let denned: Vec<&Day> = days.iter().filter(|d| d.denned).collect();
    // The staging reaches the days where the old rule (Winter alone) let one through: the
    // morning after it denned in autumn and the first morning after the winter.
    assert!(
        denned.iter().any(|d| d.season != Season::Winter),
        "the run has denned bears outside winter"
    );
    assert!(
        denned.iter().all(|d| !d.drawn),
        "a bear in its den was drawn"
    );
    assert!(
        denned.iter().all(|d| d.taken == 0),
        "a bear in its den took food"
    );
}

#[test]
fn an_awake_bear_is_drawn_and_eats_as_before() {
    let days = thirty_years();
    let awake: Vec<&Day> = days.iter().filter(|d| !d.denned).collect();
    let drawn: Vec<&&Day> = awake.iter().filter(|d| d.drawn).collect();
    assert!(
        drawn.len() >= 20,
        "an awake bear is drawn on some days, got {}",
        drawn.len()
    );
    assert!(
        drawn.iter().all(|d| d.taken == 6),
        "each draw takes the bear's six meals"
    );
    // Spring, summer and the first days of autumn: all three seasons draw it.
    for season in [Season::Spring, Season::Summer, Season::Autumn] {
        assert!(
            drawn.iter().any(|d| d.season == season),
            "no draw in {season:?}"
        );
    }
    // A bear takes nothing on a day it was not drawn.
    assert!(awake.iter().filter(|d| !d.drawn).all(|d| d.taken == 0));
}

#[test]
fn nobody_is_drawn_in_winter() {
    let days = thirty_years();
    assert!(days
        .iter()
        .filter(|d| d.season == Season::Winter)
        .all(|d| !d.drawn && d.taken == 0));
}

/// The first day of the year on which the bear is lying denned, found by living the days.
fn day_it_is_denned(s: &mut Stores) -> u64 {
    (0..20)
        .find(|&d| {
            live_a_day(s, d);
            is_denned(s)
        })
        .expect("the bear dens within a year")
}

#[test]
fn a_draw_that_outlasts_the_denning_takes_nothing_and_is_let_go() {
    let mut s = stores(1643);
    let den = day_it_is_denned(&mut s);
    let epoch = s.w.meta.epoch;
    // An order made while it was awake, still standing: the bear is beside the stock.
    let now = epoch + (den + 1) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    s.w.meta.tick = now;
    restock(&mut s);
    assert!(is_denned(&s), "the bear still lies denned");
    s.w.creatures.drawn = vec![(s.bear, s.at, now + 5 * TICKS_PER_HOUR)];
    s.w.events.pending.clear();
    hf_sim::creatures::step(&mut s.w);
    assert_eq!(meals(&s.w, s.at), STOCK, "it ate nothing");
    assert!(
        !s.w.events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::StoresRaided { .. })),
        "no raid is recorded"
    );
    assert!(s.w.creatures.drawn.is_empty(), "the order is let go");
    let b = s.w.agents.iter().find(|a| a.id == s.bear).unwrap();
    assert!(b.denned && b.path.is_empty(), "it was not set walking");
}

#[test]
fn a_draw_the_bear_is_still_awake_for_takes_the_same_meals() {
    // The control: the same order on the same hour, a bear that has not denned yet.
    let mut s = stores(1643);
    let epoch = s.w.meta.epoch;
    let now = epoch + 2 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    s.w.meta.tick = now;
    assert!(!is_denned(&s));
    s.w.creatures.drawn = vec![(s.bear, s.at, now + 5 * TICKS_PER_HOUR)];
    hf_sim::creatures::step(&mut s.w);
    assert_eq!(meals(&s.w, s.at), STOCK - 6);
}

#[test]
fn a_far_denned_bear_is_not_set_walking_for_an_order() {
    let mut s = stores(1643);
    let den = day_it_is_denned(&mut s);
    let epoch = s.w.meta.epoch;
    let now = epoch + (den + 1) * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    s.w.meta.tick = now;
    // Moved off to the north-east, out of reach of the stock.
    let far = s.w.grid.surface(40, 50);
    let i = s.w.agents.iter().position(|a| a.id == s.bear).unwrap();
    s.w.agents[i].pos = far;
    s.w.creatures.drawn = vec![(s.bear, s.at, now + 5 * TICKS_PER_HOUR)];
    hf_sim::creatures::step(&mut s.w);
    assert!(s.w.agents[i].denned);
    assert!(
        s.w.agents[i].path.is_empty(),
        "a bear in its den walks nowhere"
    );
    assert!(s.w.creatures.drawn.is_empty());
}
