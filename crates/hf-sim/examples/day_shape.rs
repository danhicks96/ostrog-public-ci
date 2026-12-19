//! #926: what the hours spent "loitering" (23.8% of them, seeds 5-8) actually were, and when in
//! the day work happens. Steps and prints only; the tally itself is `view::day_shape::DayShape`.
//! For each failed start or walk (#436), report the hours blocked, waiting for work,
//! loitering or idle, and the share of all loitering due to failures.
//!
//! Run: cargo run --release -p hf-sim --example day_shape [days] [seed]
//!
//! Append `orders` to sample work supply without the per-tick decision log.
//! Divide each count by adult_hours for orders per idle adult per daylight
//! hour (06:00 through 21:00). A zero denominator means no observations.

#[path = "day_shape/orders.rs"]
mod orders;

use std::fs;
use std::io::{BufRead, Seek, SeekFrom};

use hf_sim::debuglog;
use hf_sim::ids::AgentId;
use hf_sim::view::day_shape::DayShape;
use hf_sim::World;

#[path = "day_shape/talks.rs"]
mod talks;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(200);
    let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);

    // Append talks after days and seed to follow approaches tick by tick.
    // Sample the partner at tick end when a conversation fails.
    if args.get(3).is_some_and(|mode| mode == "talks") {
        let mut w = World::opening_world(seed);
        let mut census = talks::Census::default();
        for _ in 0..days * hf_sim::time::TICKS_PER_DAY {
            w.step();
            census.observe(&w);
        }
        print!("{}", census.report());
        println!(
            "seed {seed} days {days} digest {}",
            hf_sim::digest::digest(&w)
        );
        return;
    }

    let mut w = World::opening_world(seed);
    if args.get(3).is_some_and(|mode| mode == "orders") {
        let mut orders = orders::Census::default();
        for _ in 0..days * hf_sim::time::TICKS_PER_DAY {
            w.step();
            orders.observe(&w);
        }
        orders.print();
        println!(
            "seed {seed} days {days} digest {}",
            hf_sim::digest::digest(&w)
        );
        return;
    }

    let log_path = std::env::temp_dir().join(format!("day_shape_{seed}.jsonl"));
    debuglog::configure(log_path.clone(), vec![], "day_shape".into());

    let mut day_shape = DayShape::new();
    let mut read_at: u64 = 0;
    let ticks = days * hf_sim::time::TICKS_PER_DAY;
    for _ in 0..ticks {
        w.step();
        debuglog::flush();
        read_at = read_rows(&log_path, read_at, &mut day_shape);
        day_shape.observe_tick(&w);
    }
    debuglog::disable();
    let _ = fs::remove_file(&log_path);
    let _ = fs::remove_file(log_path.with_extension("jsonl.1"));

    let report = day_shape.report();
    for hour in 0..24 {
        let mut row = report.hours[hour].clone();
        row.sort_by(|a, b| b.1.total_cmp(&a.1));
        let total = report.total(hour);
        println!("hour {hour:02}: total {total:.1} h");
        for (label, hours) in row {
            println!("  {label}: {hours:.2} h");
        }
    }

    let per_day = |h: f64| h / days.max(1) as f64;
    let people = per_day((0..24).map(|h| report.total(h)).sum::<f64>()) / 24.0;
    let loitering = report.all_day("loitering");
    println!("after a failure (person-hours a day; {people:.1} people on average):");
    let mut reasons: Vec<&str> = report
        .after_failure
        .iter()
        .map(|(r, _, _)| r.as_str())
        .collect();
    reasons.dedup();
    let (mut lo_sum, mut total) = (0.0, 0.0);
    for reason in reasons {
        let lo = report.after_failure(reason, "loitering");
        let idle = report.after_failure(reason, "idle");
        let wait = report.after_failure(reason, "waiting");
        let blocked = report.after_failure(reason, "blocked");
        let cost = lo + idle + wait + blocked;
        lo_sum += lo;
        total += cost;
        println!(
            "  {reason}: {:.2} loitering + {:.2} idle + {:.2} waiting + {:.2} blocked = {:.2}",
            per_day(lo),
            per_day(idle),
            per_day(wait),
            per_day(blocked),
            per_day(cost)
        );
    }
    println!(
        "failures cost {:.1} person-hours a day ({:.2} a person), {:.1}% of loitering ({:.1} of {:.1})",
        per_day(total),
        per_day(total) / people.max(1e-9),
        100.0 * lo_sum / loitering.max(1e-9),
        per_day(lo_sum),
        per_day(loitering)
    );
}

/// Read every line appended to the log since byte `from`, in order: each `decide` line into
/// `day_shape.observe_decision`, each `plan_failed` and `abandoned` line (bar a plan dropped
/// for a need, "interrupted by ...", which is not a failure) into `observe_failure` by its
/// reason. Returns the new read offset.
fn read_rows(path: &std::path::Path, from: u64, day_shape: &mut DayShape) -> u64 {
    if fs::metadata(path).map_or(0, |m| m.len()) < from {
        // The log passed `debuglog::MAX_BYTES` since the last read and was moved to `<path>.1`:
        // finish that one, then read the new file from its start.
        read_lines(&path.with_extension("jsonl.1"), from, day_shape);
        return read_lines(path, 0, day_shape);
    }
    read_lines(path, from, day_shape)
}

/// `read_rows` for one file: its lines from byte `from` to its end, which is returned.
fn read_lines(path: &std::path::Path, from: u64, day_shape: &mut DayShape) -> u64 {
    let Ok(mut f) = fs::File::open(path) else {
        return from;
    };
    let Ok(len) = f.metadata().map(|m| m.len()) else {
        return from;
    };
    if len <= from {
        return from;
    }
    let _ = f.seek(SeekFrom::Start(from));
    let reader = std::io::BufReader::new(&f);
    for line in reader.lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&line) else {
            continue;
        };
        let Some(agent) = v.get("agent").and_then(|a| a.as_u64()) else {
            continue;
        };
        let agent = AgentId(agent as u32);
        let text = |k: &str| v.get(k).and_then(|c| c.as_str());
        match (text("t"), text("chose"), text("reason")) {
            (Some("decide"), Some(chose), _) => day_shape.observe_decision(agent, chose),
            (Some("plan_failed" | "abandoned"), _, Some(reason))
                if !reason.starts_with("interrupted by") =>
            {
                day_shape.observe_failure(agent, reason)
            }
            _ => {}
        }
    }
    len
}
