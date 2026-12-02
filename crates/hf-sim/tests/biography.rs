//! #1453: the biography keeps the rows that make a life and drops the routine.

use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::EventId;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn biography_keeps_life_events_drops_routine() {
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();
    let mut n = 0u32;
    let mut ev = |tick: u64, severity: Severity, kind: EventKind| {
        n += 1;
        Event {
            id: EventId(n),
            tick,
            at: None,
            severity,
            kind,
        }
    };
    let mut evs = vec![ev(100, Severity::Notable, EventKind::Paired { a, b })];
    for i in 0..50 {
        evs.push(ev(
            110 + i,
            Severity::Minor,
            EventKind::Talked { a, b, warmth: 0.5 },
        ));
    }
    evs.push(ev(
        200,
        Severity::Notable,
        EventKind::ItemNamed {
            agent: a,
            name: "Dawnmantle".into(),
            what: "cloak".into(),
            because: "fey work".into(),
        },
    ));
    for t in [300, 310] {
        evs.push(ev(
            t,
            Severity::Minor,
            EventKind::RoleTaken {
                agent: a,
                role: "smith".into(),
            },
        ));
    }
    evs.push(ev(
        400,
        Severity::Major,
        EventKind::Died {
            agent: a,
            cause: "old age".into(),
        },
    ));
    c.record(&evs).unwrap();

    let bio = hf_sim::view::biography::biography(&w, &c, a).unwrap();
    let ticks: Vec<u64> = bio.iter().map(|l| l.tick).collect();
    assert_eq!(ticks, vec![100, 200, 300, 400], "{bio:#?}");
    for l in &bio {
        let n: i64 = c
            .conn
            .query_row(
                "SELECT COUNT(*) FROM real_history WHERE id = ?1",
                [l.history_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1, "line {l:?} must be a recorded row");
    }
}

#[test]
fn biography_folds_repeats_with_count_and_span() {
    // OST-137: thirty nightly suspicions over two years are one line naming 30 and the span, and
    // it keeps the first row's history id.
    use hf_sim::time::TICKS_PER_YEAR;
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();
    let evs: Vec<Event> = (0..30u64)
        .map(|n| Event {
            id: EventId(n as u32 + 1),
            tick: 100 + n * (2 * TICKS_PER_YEAR / 30),
            at: None,
            severity: Severity::Notable,
            kind: EventKind::Suspected {
                by: b,
                of: a,
                because: "crying out in sleep".into(),
            },
        })
        .collect();
    c.record(&evs).unwrap();
    let bio = hf_sim::view::biography::biography(&w, &c, a).unwrap();
    assert_eq!(bio.len(), 1, "{bio:?}");
    assert!(bio[0].line.contains("x 30"), "{}", bio[0].line);
    assert!(bio[0].line.contains("over"), "{}", bio[0].line);
    let first = c
        .conn
        .query_row("SELECT MIN(id) FROM real_history", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap();
    assert_eq!(bio[0].history_id, first);
}
