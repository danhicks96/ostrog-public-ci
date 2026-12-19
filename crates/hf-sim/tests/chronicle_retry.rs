//! Disposable regression fixture: a transient chronicle write error must not drop the
//! events of the tick that was being recorded. Compare with a clean control world.

use hf_sim::chronicle::Chronicle;
use hf_sim::events::Severity;
use hf_sim::world::gen::GenParams;
use hf_sim::{Session, World};

const TICKS: u64 = 40_000;

fn ids(c: &Chronicle) -> Vec<u32> {
    let mut statement = c
        .conn
        .prepare("SELECT event_id FROM real_history ORDER BY event_id")
        .expect("chronicle query");
    let rows = statement
        .query_map([], |row| row.get::<_, u32>(0))
        .expect("chronicle rows");
    rows.collect::<Result<Vec<_>, _>>().expect("event ids")
}

fn fresh(seed: u64) -> Session {
    let mut s = Session::new(
        World::generate(seed, GenParams::small()),
        Chronicle::in_memory().expect("in-memory chronicle"),
    );
    s.write_pending().expect("write the arrival events");
    s
}

/// Find a seed and tick that really adds ordinary history rows, so the fixture cannot pass
/// by failing a tick that had nothing to record.
fn fixture_tick() -> (u64, u64) {
    for seed in 1..=12 {
        let mut s = fresh(seed);
        let mut before = ids(&s.chronicle);
        while s.world.tick() < TICKS {
            s.step().expect("control step");
            let after = ids(&s.chronicle);
            if after.len() > before.len() {
                return (seed, s.world.tick());
            }
            before = after;
        }
    }
    panic!("no seed produced an ordinary event within {TICKS} ticks");
}

#[test]
fn one_failed_write_then_recovery_keeps_every_event() {
    let (seed, fail_at) = fixture_tick();
    eprintln!("fixture: seed {seed}, failing tick {fail_at}");
    assert!(
        fail_at < TICKS,
        "the failure must be before the end of the run"
    );

    let mut control = fresh(seed);
    while control.world.tick() < TICKS {
        control.step().expect("control step");
    }
    let expected = ids(&control.chronicle);
    assert!(!expected.is_empty(), "control must have recorded events");

    let mut retried = fresh(seed);
    // `fail_at` is the tick whose flush adds rows; it is recorded by the step that reaches it.
    while retried.world.tick() + 1 < fail_at {
        retried.step().expect("step before the injected failure");
    }
    // A transient write error: the next tick's events cannot be committed.
    retried
        .chronicle
        .conn
        .execute_batch("PRAGMA query_only = ON")
        .expect("set query_only");
    let error = retried
        .step()
        .expect_err("the write must fail while query_only is on");
    eprintln!("injected failure: {error}");
    retried
        .chronicle
        .conn
        .execute_batch("PRAGMA query_only = OFF")
        .expect("clear query_only");
    // Recover the way a caller does: retry the step, then finish the run.
    retried.step().expect("retry after the transient error");
    while retried.world.tick() < TICKS {
        retried.step().expect("step after recovery");
    }

    let actual = ids(&retried.chronicle);
    let missing: Vec<u32> = expected
        .iter()
        .copied()
        .filter(|id| !actual.contains(id))
        .collect();
    let duplicated: Vec<u32> = actual
        .iter()
        .copied()
        .filter(|id| actual.iter().filter(|other| *other == id).count() > 1)
        .collect();
    eprintln!(
        "control {} event ids, retried {}; missing {missing:?}, duplicated {duplicated:?}",
        expected.len(),
        actual.len()
    );
    assert!(
        missing.is_empty(),
        "transient error dropped event ids: {missing:?}"
    );
    assert!(
        duplicated.is_empty(),
        "retry duplicated event ids: {duplicated:?}"
    );
    assert_eq!(actual, expected, "persisted history must match the control");

    // The retry must not re-simulate the failed tick or change the world.
    assert_eq!(
        retried.world.tick(),
        control.world.tick(),
        "sim timing changed"
    );
    assert_eq!(
        hf_sim::digest::digest(&retried.world),
        hf_sim::digest::digest(&control.world),
        "retry changed the world"
    );

    // The recovered world still saves and loads identically (no schema/state change).
    let work = tempfile::Builder::new()
        .prefix("hf-chronicle-retry-")
        .tempdir()
        .expect("scratch save dir");
    let path = work.path().join("save.hfsave");
    hf_sim::save::write(&retried.world, &mut retried.chronicle, &path).expect("write save");
    let (loaded, _chronicle) = hf_sim::save::read(&path).expect("read save");
    assert_eq!(
        hf_sim::digest::digest(&loaded),
        hf_sim::digest::digest(&control.world),
        "save round trip changed the world"
    );
}

/// A small world with a party, past the arrival: enough going on for ticks whose only events
/// are trace.
fn settled(seed: u64) -> Session {
    let mut world = World::generate(seed, GenParams::small());
    world.found_party(3);
    let mut s = Session::new(world, Chronicle::in_memory().expect("in-memory chronicle"));
    s.write_pending().expect("write the arrival events");
    s
}

/// Whether the tick just stepped ended in trace events alone, which never enter the chronicle:
/// its newest event id is then above every stored row.
fn ended_in_trace_only(s: &Session) -> bool {
    let events = &s.world.last_events;
    let newest_stored = s.chronicle.max_event_id().expect("newest stored id");
    !events.is_empty()
        && events.iter().all(|e| e.severity == Severity::Trace)
        && events
            .last()
            .is_some_and(|e| newest_stored.is_none_or(|stored| e.id.0 > stored))
}

/// Step a settled world until a tick ends in trace events alone.
fn at_a_trace_only_tick() -> Session {
    for seed in 1..=12 {
        let mut s = settled(seed);
        while s.world.tick() < TICKS {
            s.step().expect("step");
            if ended_in_trace_only(&s) {
                return s;
            }
        }
    }
    panic!("no seed ended a tick in trace events alone within {TICKS} ticks");
}

/// A save taken after a tick whose events were all trace must resume on the same tick as the
/// run it came from. The chronicle holds no trace rows, so the resumed session used to read
/// the newest trace event as unwritten and spend its first step on the write instead of
/// advancing the world, one tick behind for good.
#[test]
fn a_session_resumed_after_a_trace_only_tick_keeps_pace_with_the_original() {
    let mut original = at_a_trace_only_tick();
    eprintln!("saved at tick {}", original.world.tick());

    let work = tempfile::Builder::new()
        .prefix("hf-resume-trace-")
        .tempdir()
        .expect("scratch save dir");
    let path = work.path().join("save.hfsave");
    hf_sim::save::write(&original.world, &mut original.chronicle, &path).expect("write save");
    let (world, chronicle) = hf_sim::save::read(&path).expect("read save");
    let mut resumed = Session::new(world, chronicle);

    for _ in 0..10 {
        original.step().expect("original step");
        resumed.step().expect("resumed step");
    }
    assert_eq!(
        resumed.world.tick(),
        original.world.tick(),
        "the resumed session lost a step"
    );
    assert_eq!(
        hf_sim::digest::digest(&resumed.world),
        hf_sim::digest::digest(&original.world),
        "resuming changed the run"
    );
    assert_eq!(
        ids(&resumed.chronicle),
        ids(&original.chronicle),
        "resuming changed the recorded history"
    );
}
