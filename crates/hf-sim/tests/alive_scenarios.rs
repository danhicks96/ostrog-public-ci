//! The shared scenes for the alive tests: the party sampled every hour (OST-162) and the
//! bereaved partner (OST-499).

#[path = "support/alive.rs"]
mod alive;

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

/// Today's grief curve, printed (`--no-capture`) as the "before" for a grief fix. The three grief
/// figures are measurements, so they are only held to be finite.
#[test]
fn a_bereaved_partner_is_measured() {
    let (mut w, survivor, dead) = alive::bereaved(5101);
    assert!(w.agents[survivor].alive);
    assert!(!w.agents[dead].alive);
    let mut t = AliveTally::default();
    // The baseline look, before the first step carries the death to the tally.
    t.observe_hour(&w);
    alive::run_hours(&mut w, 20 * 24, &mut t);
    let r = t.report();
    assert_eq!(r.get("grief_n"), Some(1.0));
    for key in ["grief_drop_2d", "grief_drop_10d", "grief_days"] {
        let value = r.get(key).unwrap();
        assert!(value.is_finite(), "{key} is {value}");
        println!("{key} = {value}");
    }
}
