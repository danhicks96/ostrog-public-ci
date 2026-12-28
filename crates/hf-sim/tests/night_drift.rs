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

/// A hard week: in bed at 19:00, worn out, three hours before their night opens, and up again
/// before it is over. That is tiredness. Rested, they are up at their usual hour.
#[test]
fn a_hard_week_of_dropping_into_bed_early_does_not_move_the_night() {
    let (mut w, tired, twin) = two();
    for d in 0..7 {
        let i = ix(&w, tired);
        w.agents[i].needs.rest = 0.05;
        w.agents[i].activity = asleep();
        for h in 19..30u64 {
            w.agents[i].activity_ticks = ((h - 19) * TICKS_PER_HOUR) as _;
            if h >= 28 {
                w.agents[i].activity = Activity::Idle;
            }
            at(&mut w, d + h / 24, h % 24);
        }
        at(&mut w, d + 1, 12);
    }
    assert_eq!(w.agents[ix(&w, tired)].night.drift_h, 0.0);
    let tick = 8 * TICKS_PER_DAY + 21 * TICKS_PER_HOUR + 600;
    for who in [tired, twin] {
        assert!(
            !w.agents[ix(&w, who)].rest_time_at(tick),
            "still an evening"
        );
    }
}

/// The other way: to bed at their hour and up two hours before the night is over, day after day.
#[test]
fn getting_up_before_dawn_day_after_day_moves_the_night_earlier() {
    let (mut w, early, late) = two();
    for d in 0..7 {
        for h in 22..30u64 {
            let (e, l) = (ix(&w, early), ix(&w, late));
            w.agents[e].activity = if h >= 28 { Activity::Idle } else { asleep() };
            w.agents[l].activity = if h < 24 { Activity::Idle } else { asleep() };
            at(&mut w, d + h / 24, h % 24);
        }
        for who in [early, late] {
            let i = ix(&w, who);
            w.agents[i].activity = Activity::Idle;
        }
        at(&mut w, d + 1, 12);
    }
    let of = |w: &World, id| w.agents[ix(w, id)].night.drift_h;
    // Two alike to begin with, whose lives have set their nights apart. Neither passes the two
    // hours they keep: as the night moves, fewer of those hours fall outside it.
    assert!(of(&w, early) < -0.7, "{}", of(&w, early));
    assert!(of(&w, late) > 0.7, "{}", of(&w, late));
}

/// Called up in the small hours and back in bed for the morning: they slept late, not rose early.
#[test]
fn a_watch_before_dawn_slept_off_in_the_morning_is_a_late_night() {
    let (mut w, who, _) = two();
    let i = ix(&w, who);
    for h in 22..34u64 {
        w.agents[i].activity = if (26..30).contains(&h) {
            Activity::Idle
        } else {
            asleep()
        };
        at(&mut w, h / 24, h % 24);
    }
    at(&mut w, 1, 12);
    assert!(w.agents[i].night.drift_h > 0.0);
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

/// The tests above call the hourly step themselves. This one lets the game run it.
#[test]
fn the_running_game_keeps_account_of_the_night() {
    let (mut w, who, _) = two();
    w.meta.tick = TICKS_PER_DAY + 22 * TICKS_PER_HOUR + 440;
    let i = ix(&w, who);
    w.agents[i].needs.rest = 1.0;
    let mut kept = false;
    for _ in 0..3 * TICKS_PER_HOUR {
        // Kept up: wide awake, an hour and more into their night.
        let i = ix(&w, who);
        w.agents[i].activity = Activity::Loitering { ticks_left: 50 };
        w.step();
        kept |= !w.agents[ix(&w, who)].night.is_default();
    }
    assert!(kept, "nobody counted the hours they were up");
}
