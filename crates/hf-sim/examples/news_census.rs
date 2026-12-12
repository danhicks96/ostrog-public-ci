//! The census behind OST-228 (#316): how long after a death its partner, there on the map, comes
//! to hold an account of it. Each person's death with a living partner is followed from its
//! `Died` row: the partner on the map then (not away on the road), whether they saw it, and the
//! first hour they hold an account of that row. At the end, per seed: the deaths followed, the
//! partners who saw it, the delays of those who did not (median, and how many never heard by
//! the end of the run), and the `BrokeTheNews` lines.
//!
//! Run: cargo run --release -p hf-sim --example news_census [days] [seeds, e.g. 1,2,3,4]
use hf_sim::agents::Parted;
use hf_sim::events::EventKind as E;
use hf_sim::ids::{AgentId, EventId};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;

/// One death followed: its row, when, the partner, and the hour they first held it.
struct Followed {
    row: EventId,
    at: u64,
    partner: AgentId,
    saw: bool,
    heard: Option<u64>,
}

fn holds(w: &World, who: AgentId, row: EventId) -> Option<bool> {
    w.agents
        .iter()
        .find(|a| a.id == who && a.alive)
        .map(|a| a.accounts.iter().any(|x| x.death == row && x.of.is_some()))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(120);
    let seeds: Vec<u64> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 3, 4]);
    for seed in seeds {
        let mut w = World::opening_world(seed);
        let mut followed: Vec<Followed> = Vec::new();
        let (mut away, mut lines) = (0u32, 0u32);
        for _ in 0..days * TICKS_PER_DAY {
            w.step();
            let tick = w.meta.tick;
            for e in &w.last_events {
                match &e.kind {
                    E::Died { agent, .. } => {
                        // Their partner: a death frees the partner's own field, so the one
                        // who lost them to it.
                        let partner = w.agents.iter().find(|a| {
                            a.alive
                                && a.former
                                    .iter()
                                    .any(|(p, _, how)| p == agent && *how == Parted::Died)
                        });
                        match partner {
                            Some(p) => followed.push(Followed {
                                row: e.id,
                                at: e.tick,
                                partner: p.id,
                                saw: p.accounts.iter().any(|x| {
                                    x.death == e.id && x.how == hf_sim::accounts::How::Saw
                                }),
                                heard: None,
                            }),
                            None => {
                                if w.overworld.away.iter().any(|a| {
                                    a.former
                                        .iter()
                                        .any(|(p, _, how)| p == agent && *how == Parted::Died)
                                }) {
                                    away += 1;
                                }
                            }
                        }
                    }
                    E::BrokeTheNews { .. } => lines += 1,
                    _ => {}
                }
            }
            if tick.is_multiple_of(TICKS_PER_HOUR) {
                for f in followed.iter_mut().filter(|f| f.heard.is_none() && !f.saw) {
                    if holds(&w, f.partner, f.row) == Some(true) {
                        f.heard = Some(tick - f.at);
                    }
                }
            }
        }
        // Per death, and the median over every death with its partner on the map: one who saw
        // it knew at once, one who never heard counts as never.
        let mut all: Vec<f64> = Vec::new();
        for f in &followed {
            let h = if f.saw {
                Some(0.0)
            } else {
                f.heard.map(|t| t as f64 / TICKS_PER_HOUR as f64)
            };
            println!(
                "DEATH seed {seed} day {} row {:?} partner {:?}: {}",
                f.at / TICKS_PER_DAY,
                f.row,
                f.partner,
                match (f.saw, h) {
                    (true, _) => "partner saw it".to_string(),
                    (_, Some(h)) => format!("heard after {h:.2} h"),
                    _ => "never heard by the end".to_string(),
                }
            );
            all.push(h.unwrap_or(f64::INFINITY));
        }
        all.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "MEDIAN seed {seed}: {:?} h over {} deaths (never heard counts as never)",
            all.get(all.len().wrapping_sub(1) / 2)
                .filter(|_| !all.is_empty()),
            all.len()
        );
        let mut delays: Vec<u64> = followed.iter().filter_map(|f| f.heard).collect();
        delays.sort_unstable();
        let saw = followed.iter().filter(|f| f.saw).count();
        let never = followed
            .iter()
            .filter(|f| !f.saw && f.heard.is_none())
            .count();
        let hours = |t: u64| t as f64 / TICKS_PER_HOUR as f64;
        let median = (!delays.is_empty()).then(|| hours(delays[(delays.len() - 1) / 2]));
        println!(
            "NEWS seed {seed} days {days}: deaths with a partner on the map {}, partner saw it {saw}, \
             told {} (delays in hours {:?}, median {:?}), never heard {never}; partner away {away}; \
             broke-the-news lines {lines}",
            followed.len(),
            delays.len(),
            delays.iter().map(|t| hours(*t)).collect::<Vec<_>>(),
            median,
        );
    }
}
