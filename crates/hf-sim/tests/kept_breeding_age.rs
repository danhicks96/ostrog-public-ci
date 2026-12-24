//! #1924: a goat born into a kept herd is no half of a breeding pair in its first year, as a wild
//! one is not. The herd's daily pass picked any two goats that could meet, and since a herd's kids
//! arrive at age 0 a newborn counted the day it was born.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, CommunityId, TilePos};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const A: TilePos = TilePos::new(45, 40, 2);
const B: TilePos = TilePos::new(46, 40, 2);
const C: TilePos = TilePos::new(47, 40, 2);

/// A flat territory with a settlement and nothing else alive but its people. It keeps one goat at
/// each tile of `at`, born `born_years_ago[i]` years before the pass runs (0 is a newborn).
fn herd(seed: u64, at: &[TilePos], born_years_ago: &[i64]) -> (World, CommunityId, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.plants.clear();
    w.rebuild_caches();
    w.found_party(2);
    w.meta.autoplan = false;
    for a in w.agents.iter_mut().filter(|a| a.species != Species::Person) {
        a.alive = false;
    }
    let cid = w.communities[0].id;
    let ids = at
        .iter()
        .zip(born_years_ago)
        .map(|(p, years)| {
            let id = w.spawn_agent(Species::Goat, *p);
            let i = w.agents.iter().position(|a| a.id == id).unwrap();
            w.agents[i].kept = Some(cid);
            w.agents[i].born = -(*years * TICKS_PER_YEAR as i64);
            id
        })
        .collect();
    w.rebuild_caches();
    w.ensure_nav();
    (w, cid, ids)
}

/// The herd pass on its daily tick for each of the given days. A year is twenty days: a goat born at
/// tick 0 turns one on day 20, so the newborn's first year is days 0 to 19.
fn run(w: &mut World, days: std::ops::RangeInclusive<u64>) {
    for d in days {
        w.meta.tick = d * TICKS_PER_DAY + 11 * TICKS_PER_HOUR + 321;
        hf_sim::livestock::step(w);
    }
}

fn kept(w: &World, cid: CommunityId) -> Vec<usize> {
    (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && w.agents[i].kept == Some(cid))
        .collect()
}

const SEEDS: [u64; 12] = [
    2851, 2852, 2853, 2854, 2855, 2856, 2857, 2858, 2859, 2860, 2861, 2862,
];

#[test]
fn a_grown_goat_and_a_newborn_have_no_kid_in_the_newborns_first_year() {
    // The pass is one chance in twenty a day: on the old rule a kid came within these days in
    // most seeds (61 of 100 in the issue's census).
    for seed in SEEDS {
        let (mut w, cid, _) = herd(seed, &[A, B], &[2, 0]);
        run(&mut w, 2..=19);
        assert_eq!(
            kept(&w, cid).len(),
            2,
            "seed {seed}: a newborn is not a mate"
        );
    }
}

#[test]
fn two_newborns_have_no_kid() {
    for seed in SEEDS {
        let (mut w, cid, _) = herd(seed, &[A, B], &[0, 0]);
        run(&mut w, 2..=19);
        assert_eq!(kept(&w, cid).len(), 2, "seed {seed}");
    }
}

#[test]
fn two_grown_goats_still_have_kids() {
    let mut bred = 0;
    for seed in SEEDS {
        let (mut w, cid, _) = herd(seed, &[A, B], &[2, 3]);
        run(&mut w, 2..=200);
        if kept(&w, cid).len() > 2 {
            bred += 1;
        }
    }
    assert!(
        bred >= SEEDS.len() - 1,
        "grown goats breed: {bred} of {}",
        SEEDS.len()
    );
}

#[test]
fn a_goat_that_has_turned_one_is_half_of_a_pair() {
    let mut bred = 0;
    for seed in SEEDS {
        let (mut w, cid, _) = herd(seed, &[A, B], &[1, 1]);
        run(&mut w, 2..=200);
        if kept(&w, cid).len() > 2 {
            bred += 1;
        }
    }
    assert!(
        bred >= SEEDS.len() - 1,
        "a year old breeds: {bred} of {}",
        SEEDS.len()
    );
}

#[test]
fn a_newborn_in_the_herd_does_not_stop_two_grown_goats_or_take_their_kids() {
    let mut bred = 0;
    for seed in SEEDS {
        let (mut w, cid, ids) = herd(seed, &[A, B, C], &[0, 2, 3]);
        run(&mut w, 2..=19);
        let kids: Vec<TilePos> = kept(&w, cid)
            .into_iter()
            .map(|i| &w.agents[i])
            .filter(|a| !ids.contains(&a.id))
            .map(|a| a.pos)
            .collect();
        for at in &kids {
            assert_eq!(
                *at, B,
                "seed {seed}: a kid is born where the grown pair is, not at the newborn"
            );
        }
        bred += !kids.is_empty() as usize;
    }
    assert!(
        bred >= 4,
        "the grown pair bears kids with a newborn beside them: {bred} of {}",
        SEEDS.len()
    );
}

#[test]
fn the_newborn_is_half_of_a_pair_once_its_first_year_is_over() {
    // After day 20 the same newborn is a year old, and a herd of it and one grown goat breeds.
    let mut bred = 0;
    for seed in SEEDS {
        let (mut w, cid, _) = herd(seed, &[A, B], &[2, 0]);
        run(&mut w, 20..=200);
        if kept(&w, cid).len() > 2 {
            bred += 1;
        }
    }
    assert!(bred >= SEEDS.len() - 1, "{bred} of {}", SEEDS.len());
}
