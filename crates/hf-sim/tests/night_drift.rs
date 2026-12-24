//! OST-538: a person's own night answers to what they have lived through.

use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::night_drift::{hourly, LIMIT_H};
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn two() -> (World, AgentId, AgentId) {
    let mut w = World::generate(1804, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    for a in w.agents.iter_mut() {
        a.rhythm = None; // the plain night, 22:00 to 06:00
    }
    (w, ids[0], ids[1])
}

fn ix(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn at(w: &mut World, day: u64, hour: u64) {
    w.meta.tick = day * TICKS_PER_DAY + hour * TICKS_PER_HOUR + 450;
    hourly(w);
}

fn asleep() -> Activity {
    Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    }
}

/// One night: the first sets what they do through the night's hours, the day is weighed at noon.
fn night(w: &mut World, day: u64, who: AgentId, up: bool) {
    let i = ix(w, who);
    for h in [22, 23, 24, 25] {
        w.agents[i].activity = if up { Activity::Idle } else { asleep() };
        at(w, day + h / 24, h % 24);
    }
    at(w, day + 1, 12);
}

#[test]
fn a_week_of_late_work_shifts_the_night_later_and_quiet_nights_ease_it_back() {
    let (mut w, late, twin) = two();
    for d in 0..6 {
        night(&mut w, d, late, true);
        let t = ix(&w, twin);
        w.agents[t].activity = asleep();
    }
    let drift = w.agents[ix(&w, late)].night.drift_h;
    assert!(
        (drift - LIMIT_H).abs() < 1e-5,
        "six nights up reach the limit: {drift}"
    );
    assert_eq!(w.agents[ix(&w, twin)].night.drift_h, 0.0);
    // Their night now opens later than the twin's: 22:30 is bedtime for one, not the other.
    let tick = 7 * TICKS_PER_DAY + 22 * TICKS_PER_HOUR + 600;
    assert!(w.agents[ix(&w, twin)].rest_time_at(tick));
    assert!(!w.agents[ix(&w, late)].rest_time_at(tick));
    // Ten quiet nights bring it back to half an hour or less.
    for d in 7..17 {
        night(&mut w, d, late, false);
    }
    assert!(w.agents[ix(&w, late)].night.drift_h <= 0.5 + 1e-5);
}

#[test]
fn exhaustion_brings_bedtime_earlier() {
    let (mut w, tired, _) = two();
    for d in 0..4 {
        let i = ix(&w, tired);
        w.agents[i].activity = asleep();
        w.agents[i].activity_ticks = 0;
        w.agents[i].needs.rest = 0.1;
        at(&mut w, d, 19);
        at(&mut w, d + 1, 12);
    }
    let drift = w.agents[ix(&w, tired)].night.drift_h;
    assert!((drift + 1.0).abs() < 1e-5, "{drift}");
}

#[test]
fn the_drift_never_passes_the_limit_either_way() {
    let (mut w, who, _) = two();
    for d in 0..40 {
        night(&mut w, d, who, true);
    }
    assert!((w.agents[ix(&w, who)].night.drift_h - LIMIT_H).abs() < 1e-5);
}

#[test]
fn a_night_that_never_moved_is_not_saved() {
    let (w, who, _) = two();
    assert!(w.agents[ix(&w, who)].night.is_default());
}

#[test]
fn rising_early_is_not_sitting_up_late() {
    let (mut w, early, _) = two();
    for d in 0..4 {
        let i = ix(&w, early);
        // Asleep for the first hours of their night, up again for the last ones.
        for (h, up) in [(22u64, false), (23, false), (25, true), (26, true)] {
            w.agents[i].activity = if up { Activity::Idle } else { asleep() };
            at(&mut w, d + h / 24, h % 24);
        }
        at(&mut w, d + 1, 12);
    }
    assert!(
        w.agents[ix(&w, early)].night.drift_h <= 0.0,
        "an early riser's night does not move later: {}",
        w.agents[ix(&w, early)].night.drift_h
    );
}

#[test]
fn drift_never_builds_up_past_what_the_rhythm_can_show() {
    let (mut w, late, _) = two();
    let i = ix(&w, late);
    w.agents[i].rhythm = Some(hf_sim::genetics::Rhythm {
        offset_h: 1.0,
        need_h: 8.0,
        light: 0.5,
    });
    for d in 0..8 {
        night(&mut w, d, late, true);
    }
    let a = &w.agents[ix(&w, late)];
    assert!(
        a.night.drift_h + 1.0 <= 1.5 + 1e-5,
        "starting at +1 h, only half an hour of drift can show: {}",
        a.night.drift_h
    );
}
