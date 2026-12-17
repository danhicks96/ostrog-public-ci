//! OST-153. Keep daily simulation health and cumulative resident measures separate.
use hf_sim::view::alive::{AliveReport, AliveTally, Target, ALIVE_TARGETS};
use std::io::{self, Write};

pub fn checkpoint(day: u64, days: u64) -> bool {
    day == days || day.is_multiple_of(30)
}

/// The report has the same ordered keys even for an empty tally.
pub fn write_report(out: &mut impl Write, day: u64, report: &AliveReport) -> io::Result<()> {
    if day <= 30 {
        write!(out, "day")?;
        for (key, _) in &report.rows {
            write!(out, ",{key}")?;
        }
        writeln!(out)?;
    }
    write!(out, "{day}")?;
    for (_, value) in &report.rows {
        write!(out, ",{value}")?;
    }
    writeln!(out)?;
    out.flush()
}

pub fn line(tally: &AliveTally, key: &str, value: f64) -> String {
    let prefix = format!("ALIVE {key} {value}");
    let Some((_, target)) = ALIVE_TARGETS.iter().find(|(k, _)| *k == key) else {
        return prefix;
    };
    let (limit, met) = match *target {
        Target::AtMost(n) => (n, value <= n),
        Target::AtLeast(n) => (n, value >= n),
    };
    let verdict = if !tally.has_target_sample(key) {
        "unsampled"
    } else if met {
        "ok"
    } else {
        "below"
    };
    format!("{prefix} target {limit} {verdict}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monthly_rows_include_the_last_day_once() {
        let report = AliveReport {
            rows: vec![("work_share", 0.25)],
        };
        for (days, rows) in [
            (2, vec![2]),
            (30, vec![30]),
            (31, vec![30, 31]),
            (60, vec![30, 60]),
        ] {
            let mut buf = Vec::new();
            for day in 1..=days {
                if checkpoint(day, days) {
                    write_report(&mut buf, day, &report).unwrap();
                }
            }
            let mut expected = String::from("day,work_share\n");
            for day in rows {
                expected.push_str(&format!("{day},0.25\n"));
            }
            assert_eq!(String::from_utf8(buf).unwrap(), expected);
        }
    }

    #[test]
    fn published_limits_are_inclusive_in_both_directions() {
        let mut tally = AliveTally::default();
        let world = crate::soak_world(1, 6, false, None, false, hf_sim::engine::Engine::Steady);
        tally.observe_hour(&world);
        assert_eq!(
            line(&tally, "mood_hi", 0.15),
            "ALIVE mood_hi 0.15 target 0.15 ok"
        );
        assert!(line(&tally, "mood_hi", 0.151).ends_with(" below"));
        assert_eq!(
            line(&tally, "work_share", 0.15),
            "ALIVE work_share 0.15 target 0.15 ok"
        );
        assert!(line(&tally, "work_share", 0.149).ends_with(" below"));
    }

    #[test]
    fn no_samples_do_not_earn_a_verdict() {
        let tally = AliveTally::default();
        let report = tally.report();
        for (key, _) in ALIVE_TARGETS {
            let value = report.get(key).unwrap();
            assert!(line(&tally, key, value).ends_with(" unsampled"), "{key}");
        }
        assert_eq!(line(&tally, "ice_fish", 0.0), "ALIVE ice_fish 0");
    }
}
