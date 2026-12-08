//! The shared scenes for the alive tests: the party sampled every hour (OST-162) and the
//! bereaved partner (OST-499).

#[path = "support/alive.rs"]
mod alive;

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
