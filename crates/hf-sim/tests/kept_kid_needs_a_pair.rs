//! #1604: a herd's kid is born to a pair that can meet, where they are, on the day it arrives.
//! The daily herd pass counted any two animals kept by a settlement a herd, and put each kid on
//! the first of them, in a sealed cell if that is where it stood, with an age of years.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, CommunityId, TilePos};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const CELL: TilePos = TilePos::new(10, 10, 2);
const FAR: TilePos = TilePos::new(45, 40, 2);
const PAIR: [TilePos; 2] = [TilePos::new(45, 40, 2), TilePos::new(46, 40, 2)];

/// A flat territory with a settlement and nothing else alive but its people. The goats it keeps
/// stand at `at`, in that order; with `sealed`, the first is shut in a one-tile cell of granite.
fn herd(seed: u64, at: &[TilePos], sealed: bool) -> (World, CommunityId, Vec<AgentId>) {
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
    if sealed {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if dx != 0 || dy != 0 {
                    w.grid
                        .set(at[0].offset(dx, dy, 0), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    let ids: Vec<AgentId> = at
        .iter()
        .map(|p| {
            let id = w.spawn_agent(Species::Goat, *p);
            let i = w.agents.iter().position(|a| a.id == id).unwrap();
            w.agents[i].kept = Some(cid);
            id
        })
        .collect();
    w.rebuild_caches();
    w.ensure_nav();
    (w, cid, ids)
}

/// The herd pass on its daily tick, `days` times.
fn run(w: &mut World, days: u64) {
    for d in 1..=days {
        w.meta.tick = d * TICKS_PER_DAY + 11 * TICKS_PER_HOUR + 321;
        hf_sim::livestock::step(w);
    }
}

fn kept(w: &World, cid: CommunityId) -> Vec<usize> {
    (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && w.agents[i].kept == Some(cid))
        .collect()
}

#[test]
fn two_goats_with_no_way_between_them_have_no_kid() {
    for seed in [2851, 2852, 2853] {
        let (mut w, cid, _) = herd(seed, &[CELL, FAR], true);
        run(&mut w, 200);
        assert_eq!(
            kept(&w, cid).len(),
            2,
            "seed {seed}: no kid from a pair that cannot meet"
        );
    }
}

#[test]
fn two_goats_that_can_meet_still_have_kids() {
    for seed in [2851, 2852, 2853] {
        let (mut w, cid, _) = herd(seed, &PAIR, false);
        run(&mut w, 200);
        assert!(kept(&w, cid).len() > 2, "seed {seed}: the control has kids");
    }
}

#[test]
fn a_goat_shut_in_does_not_stop_the_others_or_take_their_kids() {
    for seed in [2851, 2852, 2853] {
        let (mut w, cid, ids) = herd(seed, &[CELL, PAIR[0], PAIR[1]], true);
        run(&mut w, 200);
        let herd = kept(&w, cid);
        assert!(herd.len() > 3, "seed {seed}: the pair outside bears kids");
        for i in herd {
            let a = &w.agents[i];
            if ids.contains(&a.id) {
                continue;
            }
            assert_ne!(a.pos, CELL, "seed {seed}: a kid in the cell");
            assert_eq!(
                a.pos, PAIR[0],
                "seed {seed}: a kid is born where the pair stands"
            );
        }
    }
}

#[test]
fn a_kid_is_born_on_the_day_it_arrives() {
    let (mut w, cid, ids) = herd(2851, &PAIR, false);
    let mut born = None;
    for d in 1..=200u64 {
        w.meta.tick = d * TICKS_PER_DAY + 11 * TICKS_PER_HOUR + 321;
        hf_sim::livestock::step(&mut w);
        if let Some(a) = kept(&w, cid)
            .into_iter()
            .map(|i| &w.agents[i])
            .find(|a| !ids.contains(&a.id))
        {
            born = Some((a.born, w.meta.tick));
            break;
        }
    }
    let (born, tick) = born.expect("a kid within two hundred days");
    assert_eq!(born, tick as i64, "born on the day it was born");
}

#[test]
fn the_same_world_gives_the_same_herd() {
    let at = |seed| {
        let (mut w, cid, _) = herd(seed, &[CELL, PAIR[0], PAIR[1]], true);
        run(&mut w, 120);
        kept(&w, cid)
            .into_iter()
            .map(|i| (w.agents[i].id, w.agents[i].pos, w.agents[i].born))
            .collect::<Vec<_>>()
    };
    assert_eq!(at(2851), at(2851));
}
