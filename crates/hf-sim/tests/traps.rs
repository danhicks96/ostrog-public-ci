//! #316: snares take small game at dawn, and catch a stranger by the leg.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn meadow() -> (World, usize) {
    let mut w = World::generate(3161, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    (w, i)
}

#[test]
fn a_snare_takes_a_hare_at_dawn() {
    let (mut w, i) = meadow();
    let at = w.grid.surface(45, 45);
    hf_sim::traps::set(&mut w, i, at);
    let hare = w.spawn_agent(hf_sim::agents::Species::Hare, w.grid.surface(46, 45));
    let mut took = false;
    for d in 1..20u64 {
        w.meta.tick = d * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 333;
        let h = w.agents.iter().position(|a| a.id == hare).unwrap();
        if !w.agents[h].alive {
            break;
        }
        w.agents[h].pos = w.grid.surface(46, 45);
        hf_sim::traps::step(&mut w);
        took |= w
            .events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::Snared { agent } if agent == hare));
    }
    assert!(took, "the snare took it");
    assert!(w.traps.is_empty(), "and is spent");
}

#[test]
fn a_stranger_walking_onto_a_snare_is_caught_by_the_leg() {
    let (mut w, i) = meadow();
    let at = w.grid.surface(40, 40);
    hf_sim::traps::set(&mut w, i, at);
    let s = w.spawn_agent(hf_sim::agents::Species::Person, at);
    let si = w.agents.iter().position(|a| a.id == s).unwrap();
    w.agents[si].band = Some(1);
    w.meta.tick = TICKS_PER_DAY + 9 * TICKS_PER_HOUR + 333;
    hf_sim::traps::step(&mut w);
    assert!(!w.agents[si].body.wounds.is_empty());
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Snared { agent } if agent == s)));
}

// #1702: the defensive snare is ordered from this settlement's own raid, toward the band that
// made it, and from nothing else.

fn band(w: &World, id: u32, site: &str, camp: TilePos) -> hf_sim::threat::Band {
    hf_sim::threat::Band {
        id,
        site: w.overworld.sites[0].id,
        site_name: site.into(),
        members: Vec::new(),
        size: 3,
        camp,
        state: hf_sim::threat::BandState::Camped(w.meta.tick),
        formed: w.meta.tick,
        want: 18,
        taken: 7,
        lost: 0,
        sighted: true,
        welcomed: false,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        rations: Vec::new(),
        envoys: Vec::new(),
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: Vec::new(),
        heard: Vec::new(),
        host: false,
        captives: Vec::new(),
    }
}

fn raid_of(w: &mut World, community: usize, site: &str, at: u64) {
    w.communities[community].hardships.push((
        at,
        format!("strangers from {site} took from the store"),
        hf_sim::ids::EventId(1),
    ));
}

fn staged_for_snares() -> (World, TilePos) {
    let (mut w, _) = meadow();
    w.meta.tick = 20 * TICKS_PER_DAY;
    w.ensure_nav();
    let home = w.communities[0].home;
    (w, home)
}

#[test]
fn a_snare_order_toward_the_raiders_needs_this_settlements_own_raid() {
    let (mut w, home) = staged_for_snares();
    let now = w.meta.tick;
    let theirs = w.found_community(TilePos::new(54, 54, home.z));
    let k = w.communities.iter().position(|c| c.id == theirs).unwrap();
    w.bands
        .push(band(&w, 1, "Tollmoor", TilePos::new(50, 30, home.z)));
    // Nobody has raided: no order.
    assert_eq!(hf_sim::traps::spot(&w, home, false), None);
    // A neighbour's raid is the neighbour's trouble.
    raid_of(&mut w, k, "Tollmoor", now - TICKS_PER_DAY);
    assert_eq!(hf_sim::traps::spot(&w, home, false), None);
    // Our own raid is ours: the snare goes on the camp side of home.
    raid_of(&mut w, 0, "Tollmoor", now - TICKS_PER_DAY);
    assert_eq!(
        hf_sim::traps::spot(&w, home, false),
        Some(w.grid.surface(home.x + 6, home.y))
    );
}

#[test]
fn the_raiders_are_the_ones_snared_for_whichever_way_the_bands_are_listed() {
    for guest_first in [true, false] {
        let (mut w, home) = staged_for_snares();
        let now = w.meta.tick;
        raid_of(&mut w, 0, "Tollmoor", now - TICKS_PER_DAY);
        let raider = band(&w, 1, "Tollmoor", TilePos::new(50, 30, home.z));
        let mut guest = band(&w, 2, "Hollin", TilePos::new(10, 30, home.z));
        guest.welcomed = true;
        guest.state = hf_sim::threat::BandState::Leaving;
        if guest_first {
            w.bands.push(guest);
            w.bands.push(raider);
        } else {
            w.bands.push(raider);
            w.bands.push(guest);
        }
        assert_eq!(
            hf_sim::traps::spot(&w, home, false),
            Some(w.grid.surface(home.x + 6, home.y)),
            "guest_first = {guest_first}"
        );
    }
}

#[test]
fn no_order_is_made_for_a_band_that_is_unknown_welcomed_leaving_or_gone() {
    let (mut w, home) = staged_for_snares();
    let now = w.meta.tick;
    raid_of(&mut w, 0, "Tollmoor", now - TICKS_PER_DAY);
    let mut b = band(&w, 1, "Tollmoor", TilePos::new(50, 30, home.z));
    // The control: sighted, hostile, camped: an order.
    w.bands.push(b.clone());
    assert!(hf_sim::traps::spot(&w, home, false).is_some());
    // Not seen by anyone here.
    w.bands.clear();
    b.sighted = false;
    w.bands.push(b.clone());
    assert_eq!(hf_sim::traps::spot(&w, home, false), None);
    // Welcomed to eat.
    w.bands.clear();
    b.sighted = true;
    b.welcomed = true;
    w.bands.push(b.clone());
    assert_eq!(hf_sim::traps::spot(&w, home, false), None);
    // On its way home.
    w.bands.clear();
    b.welcomed = false;
    b.state = hf_sim::threat::BandState::Leaving;
    w.bands.push(b.clone());
    assert_eq!(hf_sim::traps::spot(&w, home, false), None);
    // The band is gone from the valley.
    w.bands.clear();
    assert_eq!(hf_sim::traps::spot(&w, home, false), None);
    // An old raid, with the raiders still camped: ten days is the limit.
    b.state = hf_sim::threat::BandState::Camped(now);
    w.bands.push(b);
    w.communities[0].hardships.clear();
    raid_of(&mut w, 0, "Tollmoor", now - 11 * TICKS_PER_DAY);
    assert_eq!(hf_sim::traps::spot(&w, home, false), None);
}
