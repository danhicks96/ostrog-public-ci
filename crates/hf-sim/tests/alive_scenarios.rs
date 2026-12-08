//! The shared scenes for the alive tests: the party sampled every hour (OST-162), the
//! bereaved partner (OST-499), and the `thin_ice` scene, where a witness of a death through the
//! ice is followed back onto the ice (OST-348).

#[path = "support/alive.rs"]
mod alive;

use alive::{drown, fish_morning, morning, thin_ice, ThinIce};
use hf_sim::agents::Parted;
use hf_sim::mind::bereavement::Tie;
use hf_sim::mind::feelings::FeelingKind;
use hf_sim::mind::thoughts::ThoughtKind;
use hf_sim::mind::{MemKind, Subject};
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

/// Today's grief curve, printed (`--no-capture`) as the "before" for a grief fix. The test holds
/// the scene, the survivor's grief and the looks behind the figures to be real. It does not pin
/// the three figures, which any change to behaviour may move.
///
/// The figures do not measure grief alone. The death is at hour 0, as OST-499 sets the scene, so
/// the baseline is read before any mood has been worked out. With the death's three writes of
/// grief turned off (the hardship memory, the kin's bereavement, the mourners' feeling) the scene
/// still read `grief_drop_2d` 0.446, against 0.980 with them. The two runs diverge, so the
/// figures do not subtract. It read `grief_drop_10d` -0.750 against 0.469, and `grief_days` 0.875
/// against 1.75.
///
/// `grief_days` is not a recovery time here. The survivor stays at the -1.0 mood floor, so it is
/// the hour by which the others' moods had sunk to within 0.10 of that.
#[test]
fn a_bereaved_partner_is_measured() {
    let (mut w, survivor, dead, mut t) = alive::bereaved(5101);
    let (s, d) = (w.agents[survivor].id, w.agents[dead].id);
    let start = w.meta.tick;

    // The scene: partners both ways (`die` records the parting on each), +0.9 each way, one of
    // them dead and the other left to a colony that runs itself.
    let (left, lost) = (&w.agents[survivor], &w.agents[dead]);
    assert_eq!(left.former, vec![(d, start, Parted::Died)]);
    assert_eq!(lost.former, vec![(s, start, Parted::Died)]);
    assert_eq!((left.partner, lost.partner), (None, Some(s)));
    assert_eq!((left.opinion_of(d), lost.opinion_of(s)), (0.9, 0.9));
    assert!(left.alive && !lost.alive);
    assert_eq!(lost.death.as_deref(), Some("bled out"));
    assert!(w.meta.autoplan);
    // The death itself is remembered as a hardship.
    assert!(left.memories.short.iter().any(|m| {
        m.kind == MemKind::Hardship && m.subject == Subject::Person(d) && m.valence < 0.0
    }));

    // Within the first hour the survivor carries the loss, as a bereavement, a thought and a
    // feeling.
    alive::run_hours(&mut w, 1, &mut t);
    let left = &w.agents[survivor];
    assert!(left
        .bereaved
        .iter()
        .any(|b| b.who == d && b.tie == Tie::Partner));
    assert!(left
        .thoughts
        .list
        .iter()
        .any(|th| th.kind == ThoughtKind::LostSomeone && th.weight < 0.0));
    assert!(left.feelings.of(FeelingKind::Grief) > 0.0);

    alive::run_hours(&mut w, 20 * 24 - 1, &mut t);

    // One bereavement was followed, from the first hour, and it has the day-10 point.
    let followed = t.grief_points();
    assert_eq!(followed.len(), 1);
    let (who, whom, since) = &followed[0];
    assert_eq!((*who, *whom), (s, d));
    assert_eq!(since.first(), Some(&TICKS_PER_HOUR));
    assert!(since
        .iter()
        .any(|at| (10 * TICKS_PER_DAY..11 * TICKS_PER_DAY).contains(at)));

    let r = t.report();
    assert_eq!(r.get("grief_n"), Some(1.0));
    for key in ["grief_drop_2d", "grief_drop_10d", "grief_days"] {
        let value = r.get(key).unwrap();
        assert!(value.is_finite(), "{key} is {value}");
        println!("{key} = {value}");
    }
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
