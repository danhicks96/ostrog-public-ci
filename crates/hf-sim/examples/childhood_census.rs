//! The census behind OST-870 (childhood is a stage, D101): over opening runs, how many of each
//! act a child does below the stage the decision sets, and how many children were fostered while
//! a parent was only away on a caravan or journey.
//!
//! Run: cargo run --release -p hf-sim --example childhood_census [days] [seeds, e.g. 1,2,3,4]
//!
//! One line per seed. Each act is printed as `below/territory/all`: done below its stage by a
//! territory-born child (the measurement the umbrella names), done below its stage by anyone (an
//! arrival has no birth row, so its age is the one it came with), and done at all. The stages:
//! sitting by the portal stone, a quarrel (either side), telling at the hearth, a told tale and
//! being told of a death need the older childhood stage; leading an observance and taking a role
//! need someone of age. `fostered_away` counts fosterings of a child whose mother or father was
//! alive on the away list with a caravan or journey.
use hf_sim::agents::Childhood;
use hf_sim::events::EventKind as E;
use hf_sim::ids::AgentId;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;
use std::collections::BTreeSet;

const ACTS: [&str; 8] = [
    "stone",
    "quarrel",
    "hearth_teller",
    "tale_teller",
    "told_of_death",
    "observance_leader",
    "role",
    "fostered_away",
];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(200);
    let seeds: Vec<u64> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 3, 4]);
    for seed in seeds {
        let mut w = World::opening_world(seed);
        let mut born: BTreeSet<AgentId> = BTreeSet::new();
        // Per act: [below by territory-born, below by anyone, all].
        let mut n = [[0u64; 3]; ACTS.len()];
        for _ in 0..days * TICKS_PER_DAY {
            w.step();
            let tick = w.meta.tick;
            for e in &w.last_events {
                if let E::Born { agent, .. } = e.kind {
                    born.insert(agent);
                }
                let find = |id: AgentId| w.agents.iter().find(|a| a.id == id);
                let small = |id: AgentId| {
                    find(id).is_some_and(|a| !a.old_enough_for(Childhood::Older, tick))
                };
                let minor = |id: AgentId| find(id).is_some_and(|a| !a.of_age(tick));
                let away = |id: AgentId| {
                    w.overworld.away.iter().any(|x| {
                        x.id == id && x.alive && (x.caravan.is_some() || x.journey.is_some())
                    })
                };
                let (k, who, bad) = match &e.kind {
                    E::ThinStudied { agent, .. } => (0, *agent, small(*agent)),
                    E::Quarrelled { a, b } => {
                        let who = if small(*a) { *a } else { *b };
                        (1, who, small(who))
                    }
                    E::HearthTale { teller, .. } => (2, *teller, small(*teller)),
                    E::TaleTold { teller, .. } => (3, *teller, small(*teller)),
                    E::AccountTold { listener, .. } => (4, *listener, small(*listener)),
                    E::Observance { by, .. } => (5, *by, minor(*by)),
                    E::RoleTaken { agent, .. } => (6, *agent, minor(*agent)),
                    E::Fostered { child, .. } => {
                        let bad = find(*child)
                            .is_some_and(|c| [c.mother, c.father].into_iter().flatten().any(away));
                        (7, *child, bad)
                    }
                    _ => continue,
                };
                n[k][2] += 1;
                if bad {
                    n[k][1] += 1;
                    if born.contains(&who) {
                        n[k][0] += 1;
                    }
                }
            }
        }
        let cols: Vec<String> = ACTS
            .iter()
            .zip(n.iter())
            .map(|(name, c)| format!("{name} {}/{}/{}", c[0], c[1], c[2]))
            .collect();
        println!(
            "seed {seed} days {days} territory_born {}: {}",
            born.len(),
            cols.join(", ")
        );
    }
}
