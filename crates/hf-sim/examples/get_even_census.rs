//! The census behind OST-559 (#568): over opening runs, the quarrel rate between pairs where
//! one holds an active `GetEven` against the other, against the rate between all pairs. A
//! finished talk ends as `Talked` (friendly) or `Quarrelled`; the rate is the share of
//! finished talks that sour. It also counts how many `GetEven` wants formed over the run, so
//! a zero GetEven rate can be told apart from a grudge that never formed. Read-only: it
//! changes nothing in the world.
//!
//! Run: cargo run --release -p hf-sim --example get_even_census [days] [seeds, e.g. 1,2,3,4]

use hf_sim::aims::AimKind;
use hf_sim::events::EventKind as E;
use hf_sim::ids::AgentId;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;
use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(300);
    let seeds: Vec<u64> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 3, 4]);
    for seed in seeds {
        let mut w = World::opening_world(seed);
        // [all talks, all quarrels, GetEven talks, GetEven quarrels, GetEven wants formed].
        let mut n = [0u64; 5];
        let holds = |w: &World, a: AgentId, b: AgentId| {
            w.agents
                .iter()
                .find(|x| x.id == a)
                .is_some_and(|x| x.aims.holds(AimKind::GetEven(b)))
        };
        for day in 0..days {
            for _ in 0..TICKS_PER_DAY {
                w.step();
                for e in &w.last_events {
                    // A grudge taken: `aims::describe` names it "to get even with ...".
                    if let E::AimTaken { what, .. } = &e.kind {
                        if what.starts_with("to get even") {
                            n[4] += 1;
                        }
                    }
                    let (a, b) = match &e.kind {
                        E::Talked { a, b, .. } => (a, b),
                        E::Quarrelled { a, b } => (a, b),
                        _ => continue,
                    };
                    let quarrel = matches!(e.kind, E::Quarrelled { .. });
                    n[if quarrel { 1 } else { 0 }] += 1;
                    if holds(&w, *a, *b) || holds(&w, *b, *a) {
                        n[if quarrel { 3 } else { 2 }] += 1;
                    }
                }
            }
            // Progress to stderr, flushed, so a long run can be watched and its output is not
            // lost to buffering.
            eprintln!(
                "GET_EVEN progress seed {seed} day {}/{}: talks {} quarrels {} (GetEven talks {} quarrels {}, wants formed {})",
                day + 1,
                days,
                n[0],
                n[1],
                n[2],
                n[3],
                n[4]
            );
            std::io::stderr().flush().unwrap();
        }
        let rate = |q: u64, t: u64| {
            let finished = q + t;
            if finished > 0 {
                q as f64 / finished as f64
            } else {
                f64::NAN
            }
        };
        let all = rate(n[1], n[0]);
        let even = rate(n[3], n[2]);
        println!(
            "GET_EVEN seed {seed} days {days}: talks {} (GetEven {}), quarrels {} (GetEven {}), \
             wants formed {}; rate all {:.4} GetEven {:.4} ratio {}",
            n[0],
            n[2],
            n[1],
            n[3],
            n[4],
            all,
            even,
            if all > 0.0 && even.is_finite() {
                format!("{:.2}", even / all)
            } else {
                "n/a".into()
            }
        );
        std::io::stdout().flush().unwrap();
    }
}
