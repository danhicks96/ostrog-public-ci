//! #1605: the daily wildlife pass breeds and counts the wild. A goat a settlement keeps is bred by
//! the herd's own pass (livestock.rs): it neither bears wild, unkept young through the wildlife
//! pass nor takes up the room a wild kind is capped at, and it still ages like any beast. Each
//! case runs the real animal step on its daily tick and counts what it makes, for a few seeds.

use hf_sim::agents::Species;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::systems::animals;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const SEEDS: [u64; 4] = [4100, 4137, 4174, 4211];
const DAYS: u64 = 60;

/// A flat valley with a settlement, nothing else alive but its people, `kept` goats kept by it
/// near home and `wild` unkept ones far off, all grown. Returns the world and the settlement.
fn pasture(seed: u64, kept: usize, wild: usize) -> (World, CommunityId) {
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
    let home = w.communities[0].home;
    let cid = w.communities[0].id;
    for k in 0..kept {
        let id = w.spawn_agent(Species::Goat, w.grid.surface(home.x + 6 + k as i32, home.y));
        let i = w.agents.iter().position(|a| a.id == id).unwrap();
        w.agents[i].kept = Some(cid);
    }
    for k in 0..wild {
        w.spawn_agent(Species::Goat, w.grid.surface(52, 8 + 2 * k as i32));
    }
    (w, cid)
}

/// The daily wildlife pass, `DAYS` times, with the goats fed each day.
fn run(w: &mut World) {
    for d in 1..=DAYS {
        w.meta.tick = d * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
        let tick = w.meta.tick;
        for a in w.agents.iter_mut().filter(|a| a.species == Species::Goat) {
            a.fed = tick;
        }
        animals::step(w);
    }
}

fn goats(w: &World, kept: bool) -> usize {
    w.agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Goat && a.kept.is_some() == kept)
        .count()
}

#[test]
fn a_kept_herd_bears_no_unkept_young_through_the_wildlife_pass() {
    for seed in SEEDS {
        let (mut w, _) = pasture(seed, 3, 0);
        run(&mut w);
        assert_eq!(
            goats(&w, false),
            0,
            "seed {seed}: wild goats from a kept herd"
        );
        assert_eq!(goats(&w, true), 3, "seed {seed}: the herd is as it was");
    }
}

#[test]
fn kept_goats_take_up_none_of_the_wild_cap() {
    // Eight kept goats and a wild pair: the pair still breeds (it did not, the wild cap read the
    // kept ones as wild).
    for seed in SEEDS {
        let (mut w, _) = pasture(seed, 8, 2);
        run(&mut w);
        assert!(
            goats(&w, false) > 2,
            "seed {seed}: the wild pair did not breed ({} wild)",
            goats(&w, false)
        );
        assert_eq!(
            goats(&w, true),
            8,
            "seed {seed}: and no kept goat was added"
        );
    }
}

#[test]
fn a_wild_pair_breeds_as_before_with_no_herd_about() {
    for seed in SEEDS {
        let (mut w, _) = pasture(seed, 0, 2);
        run(&mut w);
        assert!(goats(&w, false) > 2, "seed {seed}: the control breeds");
    }
}

#[test]
fn a_kept_goat_still_dies_of_old_age() {
    // Kept animals stay in the aging pass: one far past its years dies within the sixty days.
    for seed in SEEDS {
        let (mut w, _) = pasture(seed, 1, 0);
        let i = w
            .agents
            .iter()
            .position(|a| a.species == Species::Goat && a.alive)
            .unwrap();
        w.agents[i].born = -((30 * TICKS_PER_YEAR) as i64);
        run(&mut w);
        assert_eq!(goats(&w, true), 0, "seed {seed}: an old kept goat is dead");
    }
}

#[test]
fn the_same_world_gives_the_same_goats() {
    let goats_of = |seed| {
        let (mut w, _) = pasture(seed, 3, 2);
        run(&mut w);
        w.agents
            .iter()
            .filter(|a| a.species == Species::Goat)
            .map(|a| (a.id, a.pos, a.born, a.alive, a.kept))
            .collect::<Vec<_>>()
    };
    for seed in SEEDS {
        assert_eq!(goats_of(seed), goats_of(seed), "seed {seed}");
    }
}
