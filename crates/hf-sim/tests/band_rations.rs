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

/// #1599: a member sent raiding who carries only the band's own rations has taken nothing: no
/// portions are counted as taken and no raid is recorded until they pick something up.
#[test]
fn a_raider_carrying_only_rations_has_taken_nothing() {
    let (mut w, _, k) = host_from(3, 30.0);
    let camp = w.bands[k].camp;
    let who = w.bands[k].members[0];
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    w.agents[i].pos = camp;
    w.bands[k].state = hf_sim::threat::BandState::Camped(w.meta.tick);
    assert!(carried_meals(&w, k) > 0, "the host set out with rations");
    // Sent after a figure that is not there: they cannot take anything.
    w.bands[k]
        .raiders
        .push((who, hf_sim::ids::ItemId(u32::MAX)));
    w.events.drain();
    let band = w.bands[k].id;
    for _ in 0..200 {
        w.step();
        if !w.bands.iter().any(|b| b.id == band) {
            break;
        }
    }
    if let Some(b) = w.bands.iter().find(|b| b.id == band) {
        assert_eq!(b.taken, 0, "the rations are not counted as taken");
    }
    assert!(
        !w.events
            .drain()
            .iter()
            .any(|e| matches!(e.kind, hf_sim::events::EventKind::Raided { .. })),
        "no raid is recorded for meals the band brought"
    );
}

/// Review of #1981: a band that gives up the siege while a raider is still out, holding the
/// band's own rations, has taken nothing from the stores. The rations in the raider's hands
/// are not counted as stolen when the band turns to leave.
#[test]
fn a_raider_still_out_with_rations_when_the_band_leaves_has_taken_nothing() {
    let (mut w, _, k) = host_from(3, 30.0);
    let camp = w.bands[k].camp;
    let who = w.bands[k].members[0];
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    w.agents[i].pos = camp;
    // Camped long enough to be tired of the siege, with the raider sent out on a figure that
    // is not there.
    let tick = w.meta.tick;
    w.bands[k].state =
        hf_sim::threat::BandState::Camped(tick.saturating_sub(20 * hf_sim::time::TICKS_PER_DAY));
    // A real stack of the town's food to go after, so the raider stays out.
    let target = w
        .items
        .iter()
        .find(|it| it.kind.is_food() && !matches!(it.place, hf_sim::items::ItemPlace::Carried(_)))
        .expect("the town has food")
        .id;
    w.bands[k].raiders.push((who, target));
    assert!(carried_meals(&w, k) > 0, "the host set out with rations");
    let band = w.bands[k].id;
    let mut left = false;
    for _ in 0..200 {
        w.step();
        match w.bands.iter().find(|b| b.id == band) {
            Some(b) => {
                if matches!(b.state, hf_sim::threat::BandState::Leaving) {
                    left = true;
                    assert_eq!(b.taken, 0, "the band's own meals are not counted as stolen");
                    break;
                }
            }
            None => break,
        }
    }
    assert!(left, "the tired band turned to leave");
}
