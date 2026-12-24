//! #1599: a settlement with food to spare sends a band out with rations in hand, taken from its
//! stock; one that cannot spare them sends less, and the stock never goes below what was there.

use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::threat::{GRUDGE_HOST, RATION_DAYS};
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

/// An opening world whose first inhabited place holds food `food_per_head` a head and a grudge,
/// stepped until it sends a host. Returns the world, the site's food just before, and the host.
fn host_from(seed: u64, food_per_head: f32) -> (World, f32, usize) {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let id = {
        let s = w
            .overworld
            .sites
            .iter_mut()
            .find(|s| s.people > 0)
            .expect("an inhabited place");
        s.grudge = GRUDGE_HOST;
        s.food = s.people as f32 * food_per_head;
        s.id
    };
    for _ in 0..12 * TICKS_PER_DAY {
        let before = w.overworld.sites.iter().find(|s| s.id == id).unwrap().food;
        w.step();
        if let Some(k) = w.bands.iter().position(|b| b.host) {
            return (w, before, k);
        }
    }
    panic!("a host");
}

fn carried_meals(w: &World, k: usize) -> u32 {
    let members = &w.bands[k].members;
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Meal)
        .filter(|it| matches!(it.place, ItemPlace::Carried(c) if members.contains(&c)))
        .map(|it| it.count)
        .sum()
}

#[test]
fn a_fed_town_sends_its_host_with_rations_taken_from_its_stock() {
    let (w, _, k) = host_from(3, 30.0);
    let b = &w.bands[k];
    let per_member = (RATION_DAYS * 4.0) as u32;
    assert!(carried_meals(&w, k) >= per_member * b.members.len() as u32 / 2);
    assert_eq!(b.taken, 0, "the rations are not loot");
}

#[test]
fn a_town_never_rations_more_than_it_has() {
    let (w, before, k) = host_from(3, 0.5);
    let days = carried_meals(&w, k) as f32 / 4.0;
    assert!(
        days <= before.max(0.0) + 0.01,
        "{days} person-days sent from a stock of {before}"
    );
}
