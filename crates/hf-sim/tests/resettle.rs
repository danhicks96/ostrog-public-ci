//! OST-130: the "first days" graces count from the latest party to settle the valley, not from
//! the first portal, so a party arriving long after the first still gets its quiet first days.

use hf_sim::engine::Engine;
use hf_sim::events::EventKind;
use hf_sim::items::ItemKind;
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

#[test]
fn the_world_turns_back_to_the_valley() {
    // OST-131: once a new party settles an emptied valley, the valley-facing systems wake for
    // the new chapter. A wanderer comes over the edge, a hungry neighbour sends a band after
    // the new-party grace (OST-130), and the deity answers something of the valley. The old
    // chapter's long quiet must not answer on the new party's first days: the quiet counts
    // from the latest arrival, not from the old chapter's last major event (deity.rs).
    let mut w = World::opening_world(7);
    w.meta.autoplan = true;
    w.meta.engine = Engine::Whimsical;

    // The valley empties; the fallow clock starts at the next midnight (OST-129).
    for a in w.agents.iter_mut() {
        a.alive = false;
    }
    // Two days pass before the endings pass runs, so even a founding-day community
    // is past its first day (moving.rs requires founded + a day < tick).
    w.meta.tick += 2 * TICKS_PER_DAY;
    hf_sim::systems::moving::endings(&mut w);
    assert!(w.communities.iter().all(|c| c.ended.is_some()));
    // The fallow clock only starts at an exact midnight (resettle.rs).
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY;
    hf_sim::resettle::step(&mut w);
    let f = w.fallow.clone().expect("the fallow has started");

    // Through the fallow, to the midnight after its due day.
    w.meta.tick = (f.due / TICKS_PER_DAY + 1) * TICKS_PER_DAY;

    // A new party settles the emptied valley — staged here the way the arrival path a sibling
    // item builds will: people at the old home, a community founded, the party clock
    // restarted, the fallow spent. Their packs are well stocked, and the dry spell that
    // emptied the valley is still on, so when the deity stirs the world has a valley lever
    // (dry storms, or the cold if the season has turned) beside the neighbour's harvest.
    let home = w
        .communities
        .iter()
        .find(|c| c.ended.is_some())
        .map(|c| c.home)
        .unwrap();
    let cid = w.found_community(home);
    let staged = w.arrive_party(3, home, Some(cid));
    let settled = w.meta.tick;
    w.meta.arrived = settled;
    w.dry_hours = 72;
    w.drop_item(ItemKind::Meal, 60, home);

    // A hungry neighbour: famine deep enough to outlast the season's luck with its stores.
    let mut inhabited = false;
    for s in w.overworld.sites.iter_mut() {
        if s.people > 0 {
            inhabited = true;
            s.food = -(s.people as f32) * 8.0;
            s.hungry_days = 3;
        }
    }
    assert!(inhabited, "the stage needs an inhabited neighbour");
    // The staging pass leaves the old chapter's events (arrivals, the endings) in the
    // store; the loop below should read only the new chapter.
    let _ = w.events.drain();
    w.last_events.clear();

    // Sixty more days.
    let mut stranger_came = false;
    let mut band_after_grace = false;
    let mut deity_of_the_valley = false;
    for _ in 0..60 * TICKS_PER_DAY {
        w.meta.tick += 1;
        hf_sim::systems::run_pipeline(&mut w);
        // The pipeline's flush step drains the event store into last_events each tick.
        let drained = std::mem::take(&mut w.last_events);
        for e in drained {
            match e.kind {
                EventKind::Arrived { agent, .. } | EventKind::Joined { agent, .. }
                    if e.tick >= settled && !staged.contains(&agent) =>
                {
                    stranger_came = true;
                }
                EventKind::BandSetOut { .. } if e.tick >= settled + 4 * TICKS_PER_DAY => {
                    band_after_grace = true;
                }
                EventKind::DeityAnswered { trigger, place, .. } => {
                    assert!(
                        e.tick >= settled + 5 * TICKS_PER_DAY || trigger != "a long quiet",
                        "the old chapter's long quiet answered on the new party's first days"
                    );
                    if place == "the region" {
                        deity_of_the_valley = true;
                    }
                }
                _ => {}
            }
        }
    }

    assert!(
        stranger_came,
        "a wanderer should come over the edge for the new community"
    );
    assert!(
        band_after_grace,
        "a hungry neighbour should send a band once it learns of the valley again"
    );
    assert!(
        deity_of_the_valley,
        "the deity should answer something of the valley in the new chapter"
    );
}

/// An opened world emptied of everyone, the clock started at the next midnight.
fn emptied(seed: u64) -> World {
    let mut w = World::opening_world(seed);
    for a in w.agents.iter_mut() {
        a.alive = false;
    }
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 3) * TICKS_PER_DAY;
    hf_sim::systems::moving::endings(&mut w);
    hf_sim::resettle::step(&mut w);
    assert!(w.fallow.is_some(), "the clock started");
    w
}

fn told(w: &mut World) -> usize {
    w.events
        .drain()
        .into_iter()
        .filter(|e| matches!(e.kind, EventKind::ValleyFallow { .. }))
        .count()
}

#[test]
fn a_second_emptying_starts_its_own_clock_once_people_have_settled_again() {
    // #48: the clock of the first emptying stayed set for ever, so a second emptying was never
    // recorded. Settling again spends it; the next emptying gives exactly one new line.
    let mut w = emptied(11);
    let first = w.fallow.clone().unwrap();
    // Past the due day a new community stands, at the old home.
    w.meta.tick = (first.due / TICKS_PER_DAY + 1) * TICKS_PER_DAY;
    let home = w
        .communities
        .iter()
        .find(|c| c.ended.is_some())
        .map(|c| c.home)
        .unwrap();
    let cid = w.found_community(home);
    w.arrive_party(4, home, Some(cid));
    hf_sim::resettle::step(&mut w);
    assert!(
        w.fallow.is_none(),
        "the old clock was kept over a living community"
    );
    // They die out in their turn.
    w.meta.tick += 20 * TICKS_PER_DAY;
    for a in w.agents.iter_mut() {
        a.alive = false;
    }
    hf_sim::systems::moving::endings(&mut w);
    assert!(w.communities.iter().all(|c| c.ended.is_some()));
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY;
    let _ = told(&mut w);
    hf_sim::resettle::step(&mut w);
    let second = w.fallow.clone().expect("a second clock");
    assert!(second.since > first.since);
    assert_eq!(told(&mut w), 1, "one new line for the second emptying");
}

#[test]
fn an_inhabited_valley_never_starts_a_clock() {
    let mut w = World::opening_world(12);
    for d in 1..=40 {
        w.meta.tick = (w.meta.tick / TICKS_PER_DAY + d) * TICKS_PER_DAY;
        hf_sim::resettle::step(&mut w);
        assert!(w.fallow.is_none());
    }
}

#[test]
fn an_empty_valley_stepped_through_its_due_day_changes_nothing() {
    // Nothing reads `due`: how a second party lands belongs to #1688. The clock stays as it
    // was and no line is made, just before and through the day.
    let mut w = emptied(13);
    let f = w.fallow.clone().unwrap();
    let _ = told(&mut w);
    for off in [-1i64, 0, 1, 2] {
        w.meta.tick = ((f.due / TICKS_PER_DAY) as i64 + off) as u64 * TICKS_PER_DAY;
        hf_sim::resettle::step(&mut w);
        assert_eq!(w.fallow.as_ref(), Some(&f));
    }
    assert_eq!(told(&mut w), 0);
}
