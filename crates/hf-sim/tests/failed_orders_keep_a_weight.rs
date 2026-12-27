//! #1920: an order with ten to twelve failed tries was kept by the hourly cleanup and called
//! takeable by the block panel, but `decide` weighed it at nothing (and below nothing at eleven
//! and twelve) and passed it over as "weighs nothing now", for as long as the failures took to
//! wear off by the hour; an order that kept failing could never reach the thirteen at which it
//! is set aside. The weight now stops falling at the ninth try and is exactly what it was up to
//! it; the limit is one constant read by all three.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::systems::decide;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{Designation, DesignationId, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const SEED: u64 = 1920;

/// One able, fed, rested worker in a meadow at mid-morning, and one tree to fell beside them
/// with a Chop order on it that has failed `failures` times.
fn bench(failures: u32) -> (World, usize, DesignationId, usize) {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8 + 30 * TICKS_PER_DAY;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let worker = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == worker).unwrap();
    assert_eq!(w.agents[i].species, Species::Person);
    w.designations.clear();
    w.items.clear();
    let a = &mut w.agents[i];
    a.needs.hunger = 0.95;
    a.needs.rest = 0.9;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.dispositions.as_mut().unwrap().industry = 1.0;
    w.ensure_nav();
    let at = TilePos::new(31, 30, 2);
    w.plants.push(Plant::new(at, PlantKind::Tree, 1.0, 7));
    let id = w.alloc_designation_id();
    w.designations.push(Designation {
        id,
        kind: DesignationKind::Chop,
        pos: at,
        requirements: Vec::new(),
        work_left: 100,
        work_total: 100,
        max_workers: 1,
        priority: 9,
        created: w.tick(),
        failures,
        done: false,
        community: None,
        owner: None,
    });
    (w, i, id, 0)
}

fn takes_it(w: &World, i: usize, id: DesignationId) -> bool {
    decide::takeable(w, i).contains(&id)
}

fn starts_it(w: &mut World, i: usize, id: DesignationId) -> bool {
    decide::step(w);
    matches!(&w.agents[i].activity, Activity::Working { plan } if plan.designation == id)
}

/// Control: the order is takeable and taken through the ninth failed try, as it always was.
#[test]
fn an_order_with_nine_failed_tries_or_fewer_is_taken() {
    for failures in [0, 1, 5, 8, 9] {
        let (mut w, i, id, _) = bench(failures);
        assert!(takes_it(&w, i, id), "{failures} failed tries: takeable");
        assert!(starts_it(&mut w, i, id), "{failures} failed tries: taken");
    }
}

/// The fault: with ten, eleven and twelve failed tries the cleanup keeps the order and the
/// block panel says someone could take it, yet nobody could.
#[test]
fn an_order_with_ten_to_twelve_failed_tries_is_still_takeable_and_taken() {
    for failures in [10, 11, 12] {
        let (mut w, i, id, _) = bench(failures);
        assert!(takes_it(&w, i, id), "{failures} failed tries: takeable");
        assert!(starts_it(&mut w, i, id), "{failures} failed tries: taken");
    }
}

/// Control: past twelve the order is set aside, for `decide` and the block panel alike.
#[test]
fn an_order_with_thirteen_failed_tries_is_set_aside() {
    let (mut w, i, id, ix) = bench(13);
    assert!(!takes_it(&w, i, id));
    assert!(!starts_it(&mut w, i, id));
    assert_eq!(
        hf_sim::view::waiting::reason(&w, &w.designations[ix]),
        "set aside after 13 failed tries"
    );
}

/// The panel and the work loop agree on every count: where the panel calls the order takeable
/// it is, and where it calls it set aside it is not.
#[test]
fn the_block_panel_and_the_work_loop_agree_at_every_count() {
    for failures in 0..=13 {
        let (w, i, id, ix) = bench(failures);
        let line = hf_sim::view::waiting::reason(&w, &w.designations[ix]);
        let set_aside = line.starts_with("set aside");
        let could = line.contains("could take it");
        assert_eq!(
            set_aside,
            failures > hf_sim::work::SET_ASIDE_AFTER,
            "{line}"
        );
        assert_eq!(takes_it(&w, i, id), !set_aside, "{failures}: {line}");
        if could {
            assert!(takes_it(&w, i, id), "{failures}: {line}");
        }
    }
}

/// The weight itself: never nothing or less before the order is set aside, never rising with
/// more failures, and exactly what it was (a tenth less for each try) up to the ninth.
#[test]
fn the_weight_never_reaches_nothing_before_the_order_is_set_aside() {
    let mut last = f32::MAX;
    for failures in 0..=hf_sim::work::SET_ASIDE_AFTER {
        let weight = hf_sim::work::failure_weight(failures);
        assert!(weight > 0.0, "{failures}: {weight}");
        assert!(weight <= last, "{failures}: {weight} after {last}");
        last = weight;
    }
    for failures in 0..=9u32 {
        assert_eq!(
            hf_sim::work::failure_weight(failures),
            1.0 - failures as f32 * 0.1,
            "{failures}"
        );
    }
}

/// The limit is the one the hourly cleanup uses: an order with twelve failed tries is kept and
/// one with thirteen is let go.
#[test]
fn the_hourly_cleanup_keeps_twelve_and_lets_thirteen_go() {
    for (failures, kept) in [(12, true), (13, false)] {
        let (mut w, _, id, _) = bench(failures);
        // An hour that is not one of the fourth, when the failures wear off by one.
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR / 4 * 4 + 1) * TICKS_PER_HOUR;
        w.meta.autoplan = true;
        hf_sim::systems::settlement::step(&mut w);
        assert_eq!(
            w.designations.iter().any(|d| d.id == id),
            kept,
            "{failures} failed tries"
        );
    }
}
