//! The census behind OST-536 (customs pass person to person at the hearth): for each custom
//! formed in the run, how many of its community hold it on day 100 of its life, as a share of
//! the community's living people then; and how many adoptions were recorded.
//!
//! Run: cargo run --release -p hf-sim --example custom_census [days] [seeds, e.g. 1,2,3,4,5]
use hf_sim::events::EventKind as E;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(700);
    let seeds: Vec<u64> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 3, 4, 5]);
    for seed in seeds {
        let mut w = World::opening_world(seed);
        let (mut formed, mut proposed, mut adopted) = (0u64, 0u64, 0u64);
        let mut shares: Vec<(String, usize, usize)> = Vec::new();
        for _ in 0..days * TICKS_PER_DAY {
            w.step();
            for e in &w.last_events {
                match e.kind {
                    E::CustomFormed {
                        proposer: Some(_), ..
                    } => {
                        formed += 1;
                        proposed += 1;
                    }
                    E::CustomFormed { .. } => formed += 1,
                    E::CustomAdopted { .. } => adopted += 1,
                    _ => {}
                }
            }
            let now = w.meta.tick;
            for c in &w.customs {
                if now.saturating_sub(c.formed) != 100 * TICKS_PER_DAY || c.lapsed {
                    continue;
                }
                let people: Vec<_> = w
                    .agents
                    .iter()
                    .filter(|a| a.alive && a.community == Some(c.community))
                    .map(|a| a.id)
                    .collect();
                let held = people.iter().filter(|p| c.adopted_by.contains(p)).count();
                shares.push((c.label(), held, people.len()));
            }
        }
        let mean = if shares.is_empty() {
            0.0
        } else {
            shares
                .iter()
                .map(|s| s.1 as f64 / s.2.max(1) as f64)
                .sum::<f64>()
                / shares.len() as f64
        };
        println!(
            "CUSTOMS seed {seed} days {days}: formed {formed} ({proposed} proposed), adopted {adopted}, at day 100 \
             {} customs, mean share held {mean:.2}: {:?}",
            shares.len(),
            shares
                .iter()
                .map(|s| format!("{} {}/{}", s.0, s.1, s.2))
                .collect::<Vec<_>>()
        );
    }
}
