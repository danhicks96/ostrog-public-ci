//! OST-130: the "first days" graces count from the latest party to settle the valley, not from
//! the first portal, so a party arriving long after the first still gets its quiet first days.

use hf_sim::events::EventKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

/// An opened world four days in, with one inhabited place beyond the valley gone hungry.
fn hungry_world(seed: u64) -> World {
    let mut w = World::opening_world(seed);
    w.meta.autoplan = true;
    w.meta.engine = hf_sim::engine::Engine::Relentless;
    for _ in 0..4 * TICKS_PER_DAY {
        w.step();
    }
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("an inhabited place beyond the valley");
    s.food = -(s.people as f32) * 4.0;
    s.hungry_days = 3;
    w
}

fn band_sets_out_within(w: &mut World, days: u64) -> bool {
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        if w.last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::BandSetOut { .. }))
        {
            return true;
        }
    }
    false
}

#[test]
fn grace_counts_from_the_latest_party() {
    // The first party has been here four days: a hungry place sends people within six.
    let mut w = hungry_world(3);
    assert_eq!(w.since_party(), w.since_arrival(), "no later party yet");
    assert!(band_sets_out_within(&mut w, 6), "the control sends a band");

    // A new party has just arrived: nobody out there knows of the valley for four days.
    let mut w = hungry_world(3);
    let year = w.calendar().year;
    w.meta.arrived = w.meta.tick;
    assert_eq!(w.since_party(), 0);
    assert!(
        w.since_arrival() >= 4 * TICKS_PER_DAY,
        "the first portal is older"
    );
    assert!(
        !band_sets_out_within(&mut w, 3),
        "no band within the new party's first days"
    );
    assert_eq!(
        w.calendar().year,
        year,
        "years still count from the first portal"
    );
}

#[test]
fn an_empty_valley_starts_its_fallow_clock() {
    // OST-129: when the last community dies out, the next midnight starts a fallow clock of
    // forty to sixty days under Steady, with one line in the feed.
    let mut w = World::opening_world(11);
    assert!(w.fallow.is_none());
    for a in w.agents.iter_mut() {
        a.alive = false;
    }
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 3) * TICKS_PER_DAY;
    hf_sim::systems::moving::endings(&mut w);
    assert!(w.communities.iter().all(|c| c.ended.is_some()));
    w.events.drain();
    hf_sim::resettle::step(&mut w);
    let f = w.fallow.clone().expect("the clock has started");
    let days = (f.due - f.since) / TICKS_PER_DAY;
    assert!((40..=60).contains(&days), "{days} days");
    assert_eq!(f.since, w.meta.tick);
    let told = w
        .events
        .drain()
        .into_iter()
        .filter(|e| matches!(e.kind, EventKind::ValleyFallow { .. }))
        .count();
    assert_eq!(told, 1);
    // It is started once, not again each midnight.
    w.meta.tick += TICKS_PER_DAY;
    hf_sim::resettle::step(&mut w);
    assert_eq!(w.fallow.as_ref().unwrap().since, f.since);
    assert!(w.events.drain().is_empty());
}

#[test]
fn a_valley_with_people_keeps_no_fallow_clock() {
    let mut w = World::opening_world(11);
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 3) * TICKS_PER_DAY;
    hf_sim::resettle::step(&mut w);
    assert!(w.fallow.is_none());
}
