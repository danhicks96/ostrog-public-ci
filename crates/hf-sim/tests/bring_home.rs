//! W852-J: someone who picked food for the store and still holds it takes it to the store,
//! weighed with their other chores. Guards of what is offered and what it weighs.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::structures::StructureKind;
use hf_sim::systems::bring::{offer, weight};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::Step;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

fn camp(stockpile: bool) -> (World, usize) {
    let mut w = World::generate(4830, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.clear(); // the founders' own supplies, berries among them
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].pos = TilePos::new(30, 20, 2);
    if stockpile {
        let at = TilePos::new(22, 20, 2);
        w.place_structure(StructureKind::Stockpile, at, Material::AIR, false);
        let tick = w.meta.tick;
        let mut sid = None;
        for s in w.structures.iter_mut().filter(|s| s.pos == at) {
            s.progress = 1.0;
            sid = Some(s.id);
        }
        w.agents[i]
            .knowledge
            .note(Known::Structure(sid.unwrap()), at, tick, 0);
    }
    w.rebuild_caches();
    w.ensure_nav();
    (w, i)
}

fn hold(w: &mut World, i: usize, kind: ItemKind, n: u32) -> hf_sim::ids::ItemId {
    let who = w.agents[i].id;
    w.create_item(kind, n, ItemPlace::Carried(who), 0.5, "test")
}

#[test]
fn a_held_pick_is_offered_with_the_store() {
    let (mut w, i) = camp(true);
    let id = hold(&mut w, i, ItemKind::Berries, 3);
    let got = offer(&w, &w.agents[i]);
    assert_eq!(got.map(|g| g.0), Some(id));
}

#[test]
fn nothing_is_offered_with_nothing_in_hand() {
    let (w, i) = camp(true);
    assert!(offer(&w, &w.agents[i]).is_none());
}

#[test]
fn nothing_is_offered_without_a_finished_store() {
    let (mut w, i) = camp(false);
    hold(&mut w, i, ItemKind::Berries, 3);
    assert!(offer(&w, &w.agents[i]).is_none());
}

#[test]
fn food_gone_off_is_not_taken_to_the_store() {
    let (mut w, i) = camp(true);
    let id = hold(&mut w, i, ItemKind::Berries, 3);
    w.items.iter_mut().find(|it| it.id == id).unwrap().rot = 0.7;
    assert!(offer(&w, &w.agents[i]).is_none());
}

#[test]
fn what_goes_off_weighs_more() {
    let (mut w, i) = camp(true);
    let id = hold(&mut w, i, ItemKind::Berries, 3);
    let fresh = weight(&w, &w.agents[i], id);
    w.items.iter_mut().find(|it| it.id == id).unwrap().rot = 0.5;
    assert!(weight(&w, &w.agents[i], id) > fresh);
}

const STORE: TilePos = TilePos { x: 22, y: 20, z: 2 };

/// Somebody fed, rested and orderly with nothing else to do, `back` ticks before eleven in the
/// morning, when the planner next runs.
fn at_leisure(w: &mut World, i: usize, back: u64) {
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 11 - back;
    let a = &mut w.agents[i];
    a.from = a.pos;
    a.activity = Activity::Idle;
    a.needs.hunger = 0.9;
    a.needs.rest = 0.9;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.needs.thirst = 1.0;
    a.traits.list.clear();
    a.dispositions = Some(Dispositions {
        order: 1.0,
        industry: 1.0,
        ..Dispositions::default()
    });
}

fn berries_at(w: &World, p: TilePos) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Berries && it.place == ItemPlace::Ground(p))
        .map(|it| it.count)
        .sum()
}

/// Played: a fed, rested, orderly person holding a pick, nothing else to do, with a store in
/// their knowledge. Within three hours it lies on the store's tile.
#[test]
fn a_held_pick_reaches_the_store() {
    let (mut w, i) = camp(true);
    w.meta.autoplan = false;
    at_leisure(&mut w, i, TICKS_PER_HOUR);
    let full = w.agents[i].load(ItemKind::Berries);
    hold(&mut w, i, ItemKind::Berries, full);
    let at_store = (0..TICKS_PER_HOUR * 3).any(|_| {
        w.step();
        berries_at(&w, STORE) == full
    });
    assert!(at_store, "the pick did not reach the store");
}

/// On the way to the store when the hour strikes and the planner lets go of hauls with nothing at
/// their source: the trip goes on.
#[test]
fn the_planner_leaves_a_trip_to_the_store_alone() {
    let (mut w, i) = camp(true);
    w.agents[i].pos = TilePos::new(50, 20, 2);
    at_leisure(&mut w, i, 0);
    let full = w.agents[i].load(ItemKind::Berries);
    let id = hold(&mut w, i, ItemKind::Berries, full);
    w.ensure_nav();
    w.meta.tick -= 40;
    let mut on_the_way = false;
    while w.meta.tick < TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 11 + 5 {
        w.step();
        on_the_way |= heading_there(&w, i, id);
    }
    assert!(on_the_way, "they never set out");
    assert!(
        heading_there(&w, i, id) || berries_at(&w, STORE) == full,
        "the hour called them off: {:?}",
        w.agents[i].activity
    );
}

fn heading_there(w: &World, i: usize, id: hf_sim::ids::ItemId) -> bool {
    matches!(&w.agents[i].activity, Activity::Working { plan }
        if matches!(plan.steps.first(), Some(Step::PickUp { item, .. }) if *item == id))
}

/// Two bushes picked are one armful: worth more of a walk than either, and put down together.
#[test]
fn two_picks_go_to_the_store_together() {
    let (mut w, i) = camp(true);
    w.meta.autoplan = false;
    at_leisure(&mut w, i, TICKS_PER_HOUR);
    let half = w.agents[i].load(ItemKind::Berries) / 2;
    let first = hold(&mut w, i, ItemKind::Berries, half);
    let one = weight(&w, &w.agents[i], first);
    hold(&mut w, i, ItemKind::Berries, half);
    assert!(weight(&w, &w.agents[i], first) > one);
    assert_eq!(offer(&w, &w.agents[i]), Some((first, STORE)));
    let together = (0..TICKS_PER_HOUR * 3).any(|_| {
        w.step();
        berries_at(&w, STORE) == 2 * half
    });
    assert!(together, "{} of {}", berries_at(&w, STORE), 2 * half);
}

/// With two kinds in hand, the one they hold most of goes first.
#[test]
fn of_two_kinds_the_bigger_load_goes_first() {
    let (mut w, i) = camp(true);
    hold(&mut w, i, ItemKind::Root, 2);
    let berries = hold(&mut w, i, ItemKind::Berries, 9);
    assert_eq!(offer(&w, &w.agents[i]).map(|o| o.0), Some(berries));
}

#[test]
fn a_full_hand_weighs_more_than_one_berry() {
    let (mut w, i) = camp(true);
    let snack = hold(&mut w, i, ItemKind::Berries, 1);
    let light = weight(&w, &w.agents[i], snack);
    w.items.iter_mut().find(|it| it.id == snack).unwrap().count = 12;
    assert!(weight(&w, &w.agents[i], snack) > light);
}
