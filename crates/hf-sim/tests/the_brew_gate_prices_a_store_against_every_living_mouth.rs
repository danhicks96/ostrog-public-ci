//! #2093: a brew is proposed only on a store of ten days' eating for every living mouth.
//!
//! `projects::brew` priced the store against `members()`, the grown (sixteen and over) who can
//! want things, while `settlement::food_days`, the sim's own measure of how long a community's
//! food lasts (#415), prices it against every living enrolled member, children included, because
//! children eat. A community with children could be put to brewing on a store its own measure
//! called short of ten days. Both now count the same living mouths.

use hf_sim::ids::{EventId, TilePos};
use hf_sim::items::{ItemKind as K, ItemPlace};
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::project::ProjectKind;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material as M;
use hf_sim::World;

/// A village of twelve enrolled founders, `children` of them five years old, all of whom hold
/// that drink eases things (so someone is always ready to propose it), with a well at home.
fn village(seed: u64, children: usize) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for i in 0..100 {
        w.plants.push(Plant::new(
            TilePos::new(4 + (i * 7) % 56, 4 + (i * 11) % 56, 2),
            PlantKind::BerryBush,
            1.0,
            i as u32,
        ));
    }
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.build_house(36, 24, 7, 6, 1, M::STONE_BLOCK, M::STONE_BLOCK);
    w.place_structure(
        StructureKind::Well,
        TilePos::new(32, 33, 2),
        M::STONE_BLOCK,
        true,
    );
    w.rebuild_caches();
    w.found_party(12);
    w.meta.autoplan = true;
    w.communities[0].house_sites.push(TilePos::new(36, 24, 2));
    w.ensure_nav();
    let now = w.meta.tick as i64;
    let mut made = 0;
    for a in w.agents.iter_mut().filter(|a| a.community.is_some()) {
        a.beliefs
            .hold(Topic::Drink, 0.8, 0.9, Source::Event(EventId(0)), 0);
        if made < children {
            a.born = now - 5 * TICKS_PER_YEAR as i64;
            made += 1;
        }
    }
    assert_eq!(
        made, children,
        "not enough enrolled founders to make children of"
    );
    w
}

/// Roots and grain at home worth `hours` of eating, in stacks of twenty-five roots (two and a half
/// hours each) and twelve sheaves of grain (two hours each, enough to brew from). The founders'
/// own packs add a little more to `food_days`, which counts what members carry; the plenty gate
/// reads the store at home.
fn store(w: &mut World, hours: f32) {
    let home = w.communities[0].home;
    w.create_item(
        K::GrainSheaf,
        12,
        ItemPlace::Ground(home.offset(1, 1, 0)),
        0.6,
        "test",
    );
    let roots = ((hours - 12.0 * 2.0) / 2.5).round() as u32;
    let (stacks, rest) = (roots / 25, roots % 25);
    for k in 0..stacks {
        w.create_item(
            K::Root,
            25,
            ItemPlace::Ground(home.offset((k % 8) as i32 - 4, 3 + (k / 8) as i32, 0)),
            0.6,
            "test",
        );
    }
    if rest > 0 {
        w.create_item(
            K::Root,
            rest,
            ItemPlace::Ground(home.offset(-4, 3 + (stacks / 8) as i32 + 1, 0)),
            0.6,
            "test",
        );
    }
}

/// The day's proposals, at their hour.
fn propose(w: &mut World) {
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(w);
}

fn brewing(w: &World) -> bool {
    w.projects.iter().any(|p| p.kind == ProjectKind::Brew)
}

fn days(w: &World) -> f32 {
    hf_sim::systems::settlement::food_days(w, w.communities[0].id)
}

#[test]
fn a_store_short_of_ten_days_for_every_mouth_does_not_brew() {
    // Eight grown and four children: ten days for the eight, a little over eight for the twelve.
    let mut w = village(3901, 4);
    store(&mut w, 1800.0);
    assert!(
        days(&w) < 10.0 && days(&w) > 8.0,
        "staged at {} days",
        days(&w)
    );
    propose(&mut w);
    assert!(
        !brewing(&w),
        "a brew was proposed on {} days of food",
        days(&w)
    );
}

#[test]
fn the_same_store_for_twelve_grown_does_not_brew() {
    // Control: no children, the same store; both counts agree and nothing is proposed.
    let mut w = village(3902, 0);
    store(&mut w, 1800.0);
    assert!(days(&w) < 10.0, "staged at {} days", days(&w));
    propose(&mut w);
    assert!(!brewing(&w));
}

#[test]
fn a_store_of_ten_days_for_every_mouth_brews() {
    // Control: eight grown and four children, a fuller store; both counts allow it.
    let mut w = village(3903, 4);
    store(&mut w, 2300.0);
    assert!(days(&w) >= 10.0, "staged at {} days", days(&w));
    propose(&mut w);
    assert!(brewing(&w), "no brew on {} days of food", days(&w));
}

#[test]
fn a_child_who_has_died_is_not_charged() {
    // The count is of the living: with one of the four children dead there are eleven mouths,
    // and a store of eleven times ten days brews though twelve enrolled would be short of it.
    let mut w = village(3904, 4);
    store(&mut w, 2000.0);
    let child = w
        .agents
        .iter()
        .position(|a| a.community.is_some() && !a.of_age(w.meta.tick))
        .expect("a child");
    w.agents[child].alive = false;
    assert!(days(&w) >= 10.0, "staged at {} days", days(&w));
    propose(&mut w);
    assert!(
        brewing(&w),
        "no brew on {} days of food for eleven",
        days(&w)
    );
}

#[test]
fn a_store_short_for_the_living_does_not_brew_even_with_the_dead_left_out() {
    // And the dead are not a reason to brew on less: the same eleven living, a store short of
    // ten days for them.
    let mut w = village(3905, 4);
    store(&mut w, 1650.0);
    let child = w
        .agents
        .iter()
        .position(|a| a.community.is_some() && !a.of_age(w.meta.tick))
        .expect("a child");
    w.agents[child].alive = false;
    assert!(days(&w) < 10.0, "staged at {} days", days(&w));
    propose(&mut w);
    assert!(!brewing(&w));
}
