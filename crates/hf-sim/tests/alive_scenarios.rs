//! OST-162: the shared scene for the alive tests samples a party every hour.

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
