//! OST-162: the shared scene for the alive tests samples a party every hour.
//! OST-348: on the shared `thin_ice` scene, a witness of a death through the ice is followed back
//! onto the ice.

#[path = "support/alive.rs"]
mod alive;

use alive::{drown, fish_morning, morning, thin_ice, ThinIce};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::view::alive::AliveTally;

#[test]
fn a_party_is_sampled_every_hour() {
    let (mut w, idx) = alive::party(6, 5101);
    assert_eq!(idx.len(), 6);
    let mut t = AliveTally::default();
    alive::run_hours(&mut w, 24, &mut t);
    assert_eq!(
        t.mood_samples(),
        6 * 24,
        "6 people over 24 hours is 144 mood samples"
    );
}

/// OST-348: a death through the ice counts the people who saw it (in sight within 12 tiles, not
/// the neighbour as close behind a wall), each witness's mornings on the ice in the 20 days
/// before and the 20 days after, and every fish caught through the ice, whoever caught it.
#[test]
fn a_witness_returning_to_the_ice_is_counted() {
    let ThinIce {
        mut w,
        fisher,
        witness,
        hidden,
        water,
    } = thin_ice(5348);
    let mut t = AliveTally::default();
    let mut ice_fish = 0u64;
    let mut on_ice = |w: &mut hf_sim::World, t: &mut AliveTally, i: usize, tick: u64| {
        let caught = fish_morning(w, t, i, water, tick);
        ice_fish += u64::from(caught.unwrap_or(0));
        caught.is_some()
    };
    // The 20 days before the death on day 40 are days 20..=40: day 15 is too early, days 25
    // and 33 count. The neighbour behind the wall fishes the ice too, but sees nothing.
    for day in [15, 25, 33] {
        assert!(on_ice(&mut w, &mut t, witness, morning(day, 0)));
    }
    assert!(on_ice(&mut w, &mut t, hidden, morning(35, 0)));

    let died = drown(&mut w, &mut t, fisher, water, morning(40, 0));
    assert_eq!(died / TICKS_PER_DAY, 40, "the ice gave way on day 40");

    // The 20 days after are days 40..=60: the witness is back on the ice on days 42 (twice, one
    // morning), 47 and 55; on day 50 the pond has thawed, so that morning is not on the ice;
    // day 65 is past the window. The hidden neighbour's day 45 is not a witness's.
    for (day, extra) in [(42, 0), (42, TICKS_PER_HOUR), (47, 0), (55, 0)] {
        assert!(on_ice(&mut w, &mut t, witness, morning(day, extra)));
    }
    w.weather.temperature_c = 8.0;
    assert!(!on_ice(&mut w, &mut t, witness, morning(50, 0)));
    w.weather.temperature_c = -10.0;
    assert!(on_ice(&mut w, &mut t, hidden, morning(45, 0)));
    assert!(on_ice(&mut w, &mut t, witness, morning(65, 0)));

    let r = t.report();
    assert_eq!(
        r.get("ice_witnesses"),
        Some(1.0),
        "the neighbour in sight saw it; the one behind the wall did not"
    );
    assert_eq!(
        r.get("ice_witness_return"),
        Some(3.0),
        "the witness's mornings on the ice after: days 42, 47 and 55"
    );
    assert_eq!(
        r.get("ice_witness_before"),
        Some(2.0),
        "the witness's mornings on the ice before: days 25 and 33"
    );
    assert!(ice_fish > 0, "the scene caught fish through the ice");
    assert_eq!(
        r.get("ice_fish"),
        Some(ice_fish as f64),
        "every fish caught through the ice, the thaw's catch left out"
    );
    assert_eq!(r.get("ice_deaths"), Some(1.0), "one death through the ice");
}
