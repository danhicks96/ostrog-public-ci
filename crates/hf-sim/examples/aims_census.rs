//! What people are reaching for (OST-326): steps an opening as `ostrog soak --opening` does and,
//! once a day, prints the share of grown people holding a want, wants by kind, the median days a
//! want has been held, and how many `AimTaken` lines named a cause. At the end it prints the
//! wants formed over the run by kind, and how wants ended. Read-only: it changes nothing in the world.
//! Run: cargo run --release -p hf-sim --example aims_census -- <seed> <days> [steady|relentless|whimsical]

use hf_sim::engine::Engine;
use hf_sim::events::EventKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;
use std::collections::BTreeMap;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
    let days: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(20);
    let mut setup = hf_sim::setup::WorldSetup::new(seed);
    match args.get(3).map(|s| s.as_str()) {
        Some("steady") => setup.engine = Engine::Steady,
        Some("relentless") => setup.engine = Engine::Relentless,
        Some("whimsical") => setup.engine = Engine::Whimsical,
        _ => {}
    }
    let mut w = World::from_setup(&setup);
    let (mut taken, mut with_cause) = (0u32, 0u32);
    let mut formed: BTreeMap<&'static str, u32> = BTreeMap::new();
    for day in 1..=days {
        for _ in 0..TICKS_PER_DAY {
            w.step();
            for e in &w.last_events {
                if let EventKind::AimTaken { agent, because, .. } = &e.kind {
                    taken += 1;
                    if !because.is_empty() {
                        with_cause += 1;
                    }
                    // The want this line records: the holder's want taken at that tick.
                    let kind = w
                        .agents
                        .iter()
                        .find(|a| a.id == *agent)
                        .and_then(|a| a.aims.wants.iter().find(|x| x.since == e.tick))
                        .map_or("unknown", |x| x.kind.name());
                    *formed.entry(kind).or_default() += 1;
                }
            }
        }
        let c = hf_sim::aims::census(&w);
        println!(
            "day {day}: {}/{} adults hold a want; by kind {:?}; median days held {}; \
             {with_cause}/{taken} taken with a cause",
            c.holding,
            c.adults,
            c.by_kind,
            c.median_days()
        );
    }
    let c = hf_sim::aims::census(&w);
    println!("formed by kind {formed:?}; ended by state {:?}", c.ended);
}
