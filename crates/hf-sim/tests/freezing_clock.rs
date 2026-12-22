//! #1628: how long someone has been frozen is their own clock, which full warmth stops, not the age
//! of a frostbite wound. A person who froze, warmed through and went out again is not killed by the
//! old wound the moment they are cold; one who stays frozen still dies after the same hours.
use hf_sim::agents::Agent;
use hf_sim::body::WoundKind;
use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const OUT: TilePos = TilePos::new(52, 52, 2);

/// One unclothed person alone on an open meadow, fully warm. The weather is set by `air`.
fn meadow() -> (World, usize) {
    let mut w = World::generate(3461, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.meta.autoplan = false;
    w.structures.clear();
    w.roofs.clear();
    w.fires.clear();
    w.bands.clear();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let a = &mut w.agents[i];
    a.pos = OUT;
    a.from = OUT;
    a.clothes_wear = 0.0;
    a.needs.warmth = 1.0;
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.sky = hf_sim::systems::weather::Sky::Clear;
    w.weather = wx;
    (w, i)
}

fn air(w: &mut World, c: f32) {
    let here = w.temp_at(OUT);
    w.weather.temperature_c += c - here;
    assert!((w.temp_at(OUT) - c).abs() < 0.01);
}

fn hour(w: &mut World) {
    w.meta.tick += TICKS_PER_HOUR;
    hf_sim::systems::hazards::cold_step(w);
}

fn me(w: &World, i: usize) -> &Agent {
    &w.agents[i]
}

fn frostbitten(w: &World, i: usize) -> bool {
    me(w, i)
        .body
        .wounds
        .iter()
        .any(|wd| wd.kind == WoundKind::Frostbite)
}

/// Hours out in the cold until the person has frostbite and no warmth left.
fn freeze(w: &mut World, i: usize) -> u64 {
    air(w, -20.0);
    let mut hours = 0;
    while !(frostbitten(w, i) && me(w, i).needs.warmth <= 0.0) {
        hour(w);
        hours += 1;
        assert!(me(w, i).alive && hours < 200, "froze too soon or never");
    }
    hours
}

/// Hours of staying frozen before they die, counted from the check they are first at zero.
fn hours_until_dead(w: &mut World, i: usize) -> u64 {
    air(w, -20.0);
    let mut hours = 0;
    while me(w, i).alive {
        hour(w);
        hours += 1;
        assert!(hours < 100, "never died");
    }
    hours
}

/// Back to a warm day for long enough to be fully warm.
fn warm_through(w: &mut World, i: usize) {
    air(w, 18.0);
    for _ in 0..8 {
        hour(w);
    }
    assert_eq!(me(w, i).needs.warmth, 1.0);
    assert!(me(w, i).alive);
}

#[test]
fn staying_frozen_still_kills_after_the_same_hours() {
    let (mut w, i) = meadow();
    freeze(&mut w, i);
    let wait = hours_until_dead(&mut w, i);
    assert!((7..=9).contains(&wait), "died after {wait} hours");
    assert!(!me(&w, i).alive);
}

#[test]
fn a_person_who_warmed_through_is_not_killed_by_the_old_wound_the_moment_they_are_cold() {
    let (mut w, i) = meadow();
    freeze(&mut w, i);
    warm_through(&mut w, i);
    // The wound is old and nearly healed, but still there.
    for wd in w.agents[i].body.wounds.iter_mut() {
        if wd.kind == WoundKind::Frostbite {
            wd.severity = 0.06;
        }
    }
    assert!(frostbitten(&w, i));
    // Out again: the first check at zero warmth does not kill them.
    air(&mut w, -20.0);
    let mut hours = 0;
    while me(&w, i).needs.warmth > 0.0 {
        hour(&mut w);
        hours += 1;
        assert!(hours < 100);
    }
    assert!(me(&w, i).alive, "killed at the first check at zero warmth");
}

#[test]
fn but_they_die_after_the_hours_they_stay_frozen_this_time() {
    let (mut w, i) = meadow();
    freeze(&mut w, i);
    warm_through(&mut w, i);
    for wd in w.agents[i].body.wounds.iter_mut() {
        if wd.kind == WoundKind::Frostbite {
            wd.severity = 0.06;
        }
    }
    air(&mut w, -20.0);
    while me(&w, i).needs.warmth > 0.0 {
        hour(&mut w);
    }
    let wait = hours_until_dead(&mut w, i);
    assert!((7..=9).contains(&wait), "died after {wait} hours");
}

#[test]
fn the_wound_is_left_alone_when_the_clock_stops() {
    let (mut w, i) = meadow();
    freeze(&mut w, i);
    let since = |w: &World| {
        me(w, i)
            .body
            .wounds
            .iter()
            .filter(|wd| wd.kind == WoundKind::Frostbite)
            .map(|wd| wd.since)
            .min()
    };
    let before = since(&w);
    assert!(before.is_some());
    warm_through(&mut w, i);
    assert_eq!(since(&w), before, "the injury was reset to reset the clock");
}

#[test]
fn after_the_wound_has_healed_a_new_freeze_is_the_same_as_the_first() {
    let (mut w, i) = meadow();
    freeze(&mut w, i);
    warm_through(&mut w, i);
    w.agents[i].body.wounds.clear();
    air(&mut w, -20.0);
    while me(&w, i).needs.warmth > 0.0 {
        hour(&mut w);
    }
    assert!(me(&w, i).alive);
    let wait = hours_until_dead(&mut w, i);
    assert!((7..=9).contains(&wait), "died after {wait} hours");
}

#[test]
fn a_warm_shelter_keeps_the_clock_at_nothing() {
    let (mut w, i) = meadow();
    air(&mut w, 18.0);
    for _ in 0..40 {
        hour(&mut w);
    }
    assert!(me(&w, i).alive);
    assert_eq!(me(&w, i).frozen_ticks, 0);
    assert!(!frostbitten(&w, i));
}

#[test]
fn warming_part_way_does_not_stop_the_clock() {
    let (mut w, i) = meadow();
    freeze(&mut w, i);
    // A few hours frozen, then a little warmth, then the cold again.
    for _ in 0..3 {
        hour(&mut w);
    }
    let before = me(&w, i).frozen_ticks;
    assert!(before > 0);
    w.agents[i].needs.warmth = 0.6;
    air(&mut w, 18.0);
    hour(&mut w);
    assert!(me(&w, i).needs.warmth < 1.0);
    assert_eq!(me(&w, i).frozen_ticks, before);
}
