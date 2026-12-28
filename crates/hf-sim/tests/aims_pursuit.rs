//! Going after one's own aims (OST-333 and its slices). First the measure (OST-334): the alive
//! report's day-spread keys, which say how alike everyone's day is, person by person.

use hf_sim::aims::{Aim, AimKind, AimState};
use hf_sim::events::EventKind;
use hf_sim::ids::{ItemId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::view::alive::{day_spread, AliveTally, READABLE};
use hf_sim::work::designation::DesignationId;
use hf_sim::work::Plan;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat site and `n` founders, as `tests/alive_report.rs` builds it.
fn party(n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(5101, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    (w, idx)
}

fn sleeping() -> Activity {
    Activity::Sleeping {
        bed: None,
        until: 0,
    }
}

fn eating() -> Activity {
    Activity::Eating {
        item: ItemId(0),
        ticks_left: 600,
    }
}

fn loitering() -> Activity {
    Activity::Loitering { ticks_left: 600 }
}

fn working() -> Activity {
    Activity::Working {
        plan: Plan {
            designation: DesignationId(0),
            steps: vec![],
            cursor: 0,
            label: "building".into(),
        },
    }
}

/// A want held now and for a long while yet.
fn own_bed() -> Aim {
    Aim {
        kind: AimKind::OwnBed,
        since: 0,
        deadline: u64::MAX,
        state: AimState::Active,
    }
}

/// A stretch of a scripted day: so many hours in one activity.
type Block = (u32, fn() -> Activity);

/// What a person does in hour `h` of a day that runs `blocks` in order.
fn at(blocks: &[Block], h: u32) -> Activity {
    let mut start = 0;
    for (hours, act) in blocks {
        if h < start + hours {
            return act();
        }
        start += hours;
    }
    panic!("hour {h} is past the day");
}

const TOL: f64 = 1e-9;

#[test]
fn day_spread_counts_hours_by_activity() {
    // Two people's scripted day, one look an hour for 24 hours:
    //   a: 8 h asleep, 2 eating, 10 loitering, 4 working, and wants a bed of their own;
    //   b: 8 h asleep, 1 eating, 5 loitering, 10 working, and wants nothing.
    // A third person, who also wants a bed, is out of any community for the first 12 hours, so
    // is sampled only 12: below the 24 the tally asks for, so none of the keys read them.
    let (mut w, p) = party(3);
    let (a, b, late) = (p[0], p[1], p[2]);
    let day_a: [Block; 4] = [(8, sleeping), (2, eating), (10, loitering), (4, working)];
    let day_b: [Block; 4] = [(8, sleeping), (1, eating), (5, loitering), (10, working)];
    w.agents[a].aims.wants.push(own_bed());
    w.agents[late].aims.wants.push(own_bed());
    let colony = w.agents[late].community;
    w.agents[late].community = None;
    w.agents[late].activity = loitering();
    let mut tally = AliveTally::with_min_hours(24);
    for h in 0..24 {
        w.agents[a].activity = at(&day_a, h);
        w.agents[b].activity = at(&day_b, h);
        if h == 12 {
            w.agents[late].community = colony;
        }
        tally.observe_hour(&w);
        w.meta.tick += TICKS_PER_HOUR;
    }
    let hours: Vec<_> = tally.person_hours().into_iter().map(|(_, h)| h).collect();
    assert_eq!(hours.iter().map(|h| h.iter().sum::<u32>()).sum::<u32>(), 60);

    let r = tally.report();
    let get = |k: &str| r.get(k).unwrap_or_else(|| panic!("no key {k}"));
    assert_eq!(get("day_people"), 2.0, "the late one is not read");
    // Shares in points of 24 hours. Loitering: a 10/24 = 41.67, b 5/24 = 20.83.
    let close = |k: &str, want: f64| {
        assert!((get(k) - want).abs() < TOL, "{k} = {} not {want}", get(k));
    };
    close("day_loitering_mean", 1500.0 / 48.0);
    close("day_loitering_min", 500.0 / 24.0);
    close("day_loitering_max", 1000.0 / 24.0);
    // Two people: the 10th and the 90th percentile are both rank floor(q * 1) = 0.
    close("day_loitering_spread", 0.0);
    close("day_sleeping_mean", 800.0 / 24.0);
    close("day_sleeping_min", 800.0 / 24.0);
    close("day_sleeping_max", 800.0 / 24.0);
    close("day_eating_mean", 300.0 / 48.0);
    close("day_eating_min", 100.0 / 24.0);
    close("day_eating_max", 200.0 / 24.0);
    close("day_working_mean", 1400.0 / 48.0);
    close("day_working_min", 400.0 / 24.0);
    close("day_working_max", 1000.0 / 24.0);
    for act in [
        "idle",
        "going",
        "foraging",
        "talking",
        "wandering",
        "drinking",
        "down",
    ] {
        for x in ["mean", "min", "max", "spread"] {
            close(&format!("day_{act}_{x}"), 0.0);
        }
    }
    // a's hours awake and not eating, holding a want: 10 loitering + 4 working. No want lifts
    // any goal yet (OST-337 adds the first), so none of them is spent on one.
    close("want_hours", 14.0);
    close("want_lift_share", 0.0);

    // The helper on its own, with enough people for the percentiles to part: eleven people who
    // spend 0, 1, ..., 10 of 10 hours loitering and the rest asleep, and one sampled 5 hours
    // (below the 10 asked for), loitering throughout. Ranks floor(0.1 * 10) = 1 and
    // floor(0.9 * 10) = 9 hold 10 and 90 points.
    let mut people: Vec<[u32; READABLE.len()]> = (0..=10)
        .map(|i| {
            let mut h = [0; READABLE.len()];
            h[6] = i;
            h[4] = 10 - i;
            h
        })
        .collect();
    let mut short = [0; READABLE.len()];
    short[6] = 5;
    people.push(short);
    let (n, d) = day_spread(&people, 10);
    assert_eq!(n, 11, "the one sampled 5 hours is not read");
    let loiter = d[6];
    assert!((loiter.mean - 50.0).abs() < TOL, "{loiter:?}");
    assert!((loiter.min - 0.0).abs() < TOL, "{loiter:?}");
    assert!((loiter.max - 100.0).abs() < TOL, "{loiter:?}");
    assert!((loiter.spread - 80.0).abs() < TOL, "{loiter:?}");
    assert!((d[4].spread - 80.0).abs() < TOL, "{:?}", d[4]);
    assert_eq!(day_spread(&[], 10).0, 0);
}

#[test]
fn getting_even_makes_a_quarrel_likelier_when_they_talk() {
    // OST-559 (#568): 200 seeded talks between the same pair, both at opinion 0 and mood 0.
    // One holds GetEven at full strength; the Quarrelled count must be at least twice the
    // count without it.
    const TALKS: u64 = 200;
    let quarrels = |grudge: bool| -> usize {
        let (mut w, p) = party(2);
        let (a, b) = (w.agents[p[0]].id, w.agents[p[1]].id);
        let mut count = 0;
        for _round in 0..TALKS {
            // A fresh talk each round: a different tick draws a different social stream, and
            // the pair starts again at opinion 0 and mood 0.
            w.meta.tick += 1;
            for &k in &p {
                w.agents[k].mood = 0.0;
                w.agents[k].aims.wants.clear();
            }
            w.agents[p[0]].relationships.remove(&b);
            w.agents[p[1]].relationships.remove(&a);
            if grudge {
                w.agents[p[0]].aims.wants.push(Aim {
                    kind: AimKind::GetEven(b),
                    since: w.meta.tick,
                    deadline: u64::MAX,
                    state: AimState::Active,
                });
            }
            w.agents[p[0]].pos = w.agents[p[1]].pos;
            w.agents[p[0]].activity = Activity::Talking {
                with: b,
                ticks_left: 1,
            };
            w.agents[p[1]].activity = Activity::Talking {
                with: a,
                ticks_left: 1,
            };
            w.events.pending.clear();
            hf_sim::systems::act::step(&mut w);
            count += w
                .events
                .pending
                .iter()
                .filter(|e| matches!(e.kind, EventKind::Quarrelled { .. }))
                .count();
        }
        count
    };
    let without = quarrels(false);
    let with = quarrels(true);
    assert!(
        without >= 1,
        "no quarrels at all over {TALKS} talks: the measure is vacuous"
    );
    assert!(
        with >= 2 * without,
        "GetEven {with} vs plain {without} over {TALKS} talks"
    );
}
