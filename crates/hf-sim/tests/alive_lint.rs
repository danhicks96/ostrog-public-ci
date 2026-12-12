//! OST-493: the alive report over three 30-day openings, one per engine, with every key
//! printed, and the first gates on it: how much of the waking day people spend standing about.
//!
//! The gates are a floor under the activity mix, not a target. Each holds a run to within a
//! margin of what that run measured on main when the gate was written (`ALIVE_GATES`); a change
//! that improves the mix should lower the table in the same change, so the floor follows it.
//!
//! Run with `--nocapture` to see every key and each run's CPU time:
//! `cargo test --release -p hf-sim --test alive_lint -- --nocapture`.

#[path = "support/cpu.rs"]
mod cpu;

use hf_sim::engine::Engine;
use hf_sim::setup::WorldSetup;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::view::alive::{AliveReport, AliveTally};
use hf_sim::World;
use std::time::Duration;

/// Game days per run.
const DAYS: u64 = 30;

/// How far a run may fall from the worst its gate records before the test fails: standing and
/// unreadable shares may rise by `SHARE_SLACK`, the work share may fall by `WORK_SLACK`.
const SHARE_SLACK: f64 = 0.05;
const WORK_SLACK: f64 = 0.02;

/// One run and the worst it measured on main when the gate was written: `standing_share`,
/// `unreadable_share` and `work_share` of the alive report after `DAYS` days.
struct Gate {
    seed: u64,
    engine: Engine,
    standing: f64,
    unreadable: f64,
    work: f64,
}

/// Measured on main at e396ee8 (2026-12-07) by this test's first run: shares rounded away from
/// the gate (standing and unreadable up, work down) to four places.
/// Seed 1's standing was measured again on main at 1e69fc7 (2026-12-08), where changes since had
/// raised it from 0.4820.
const ALIVE_GATES: &[Gate] = &[
    Gate {
        seed: 1,
        engine: Engine::Steady,
        standing: 0.5070,
        unreadable: 0.6092,
        work: 0.0754,
    },
    Gate {
        seed: 2,
        engine: Engine::Relentless,
        standing: 0.5086,
        unreadable: 0.6347,
        work: 0.0612,
    },
    Gate {
        seed: 3,
        engine: Engine::Whimsical,
        standing: 0.4884,
        unreadable: 0.6271,
        work: 0.0816,
    },
];

/// The alive report of an opening (`World::from_setup`, as `ostrog soak --opening` builds it)
/// run for `days` days under `engine`: every step's events to `observe_events`, a sample of the
/// people at each hour to `observe_hour`, and one look at the ties at the end.
fn alive_run(seed: u64, engine: Engine, days: u64) -> AliveReport {
    let mut setup = WorldSetup::new(seed);
    setup.engine = engine;
    let mut w = World::from_setup(&setup);
    let mut tally = AliveTally::default();
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        tally.observe_events(&w, &w.last_events);
        if w.meta.tick.is_multiple_of(TICKS_PER_HOUR) {
            tally.observe_hour(&w);
        }
    }
    tally.observe_ties(&w);
    tally.report()
}

/// `f` for each item, on threads of their own, results in the items' order (copied from
/// `tests/pacing.rs`). A panic in any run fails the test. At most `hf_sim::par::threads()` run at
/// once (`HF_SIM_THREADS`).
fn each<I: Sync, T: Send>(items: &[I], f: impl Fn(&I) -> T + Sync) -> Vec<T> {
    let f = &f;
    let mut out = Vec::with_capacity(items.len());
    for batch in items.chunks(hf_sim::par::threads().max(1)) {
        out.extend(std::thread::scope(|sc| {
            let handles: Vec<_> = batch.iter().map(|s| sc.spawn(move || f(s))).collect();
            handles
                .into_iter()
                .map(|h| h.join().unwrap())
                .collect::<Vec<_>>()
        }));
    }
    out
}

#[test]
fn the_colony_is_not_mostly_standing_about() {
    // Each run on a one-thread pool of its own, so its CPU clock counts all of its work.
    let runs: Vec<(AliveReport, Duration)> = each(ALIVE_GATES, |g| {
        cpu::on_this_thread(|| {
            let t = cpu::CpuTimer::start();
            let r = alive_run(g.seed, g.engine, DAYS);
            let what = format!("alive_lint seed {} {:?} {DAYS} days", g.seed, g.engine);
            (r, t.report(&what))
        })
    });
    let mut failures = Vec::new();
    for (g, (report, cpu)) in ALIVE_GATES.iter().zip(&runs) {
        let run = format!("seed {} {:?}", g.seed, g.engine);
        for (key, value) in &report.rows {
            eprintln!("ALIVE_LINT {run}: {key} {value}");
        }
        eprintln!("ALIVE_LINT {run}: cpu_seconds {:.1}", cpu.as_secs_f64());
        let get = |key: &str| report.get(key).expect("the alive report has the key");
        let (standing, unreadable, work) = (
            get("standing_share"),
            get("unreadable_share"),
            get("work_share"),
        );
        if standing > g.standing + SHARE_SLACK {
            failures.push(format!(
                "{run}: standing_share {standing:.4} is over {:.4} + {SHARE_SLACK}",
                g.standing
            ));
        }
        if unreadable > g.unreadable + SHARE_SLACK {
            failures.push(format!(
                "{run}: unreadable_share {unreadable:.4} is over {:.4} + {SHARE_SLACK}",
                g.unreadable
            ));
        }
        if work < g.work - WORK_SLACK {
            failures.push(format!(
                "{run}: work_share {work:.4} is under {:.4} - {WORK_SLACK}",
                g.work
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn the_report_does_not_depend_on_threads() {
    // OST-159: before a gate reads the alive report under a busy CI, show that the report is
    // the same whatever the sim's thread count: an opening run on a one-thread pool and again on
    // a four-thread pool (`par` uses the pool it is called in) gives the same keys and the same
    // values to the bit.
    let one = cpu::on_this_thread(|| alive_run(1, Engine::Steady, 5));
    let spread = hf_sim::par::SPREAD.load(std::sync::atomic::Ordering::Relaxed);
    let four = rayon::ThreadPoolBuilder::new()
        .num_threads(4)
        .build()
        .expect("a four-thread pool")
        .install(|| alive_run(1, Engine::Steady, 5));
    assert!(
        hf_sim::par::SPREAD.load(std::sync::atomic::Ordering::Relaxed) > spread,
        "the four-thread run never went through the parallel parts"
    );
    let keys = |r: &AliveReport| r.rows.iter().map(|(k, _)| *k).collect::<Vec<_>>();
    assert_eq!(keys(&one), keys(&four), "the report's keys differ");
    let differ: Vec<String> = one
        .rows
        .iter()
        .zip(&four.rows)
        .filter(|((_, a), (_, b))| a.to_bits() != b.to_bits())
        .map(|((k, a), (_, b))| format!("{k}: {a} at one thread, {b} at four"))
        .collect();
    assert!(differ.is_empty(), "{}", differ.join("\n"));
}
