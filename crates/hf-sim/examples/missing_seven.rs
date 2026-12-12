//! Compare unattended openings, including the classic control. Hidden ground truth
//! is counted for the experiment only. The in-game journal uses private accounts.
use hf_sim::crossing::Premise;
use hf_sim::opening::SurvivorState;
use hf_sim::policy::DecisionPolicy;
use hf_sim::setup::WorldSetup;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

fn main() {
    let days: u64 = std::env::args().nth(1).map_or(3, |n| n.parse().unwrap());
    println!(
        "seed,policy,opening,day,legs_by_founder,accounts_by_founder,discovered,founders_alive"
    );
    for seed in [7, 11, 19] {
        for enhanced in [false, true] {
            for premise in [Premise::Classic, Premise::MissingSeven] {
                let mut setup = WorldSetup::new(seed);
                setup.realm_years = 0;
                setup.history_years = 0;
                setup.premise = premise;
                let mut w = World::from_setup(&setup);
                if enhanced {
                    w.policy = DecisionPolicy::enhanced();
                }
                for day in 1..=days {
                    w.run(TICKS_PER_DAY);
                    let founders = &w.agents[..3];
                    let column =
                        |get: fn(&hf_sim::crossing::Crossing, hf_sim::ids::AgentId) -> u64| {
                            w.meta.crossing.as_ref().map_or_else(String::new, |c| {
                                founders
                                    .iter()
                                    .map(|a| get(c, a.id).to_string())
                                    .collect::<Vec<_>>()
                                    .join("/")
                            })
                        };
                    let left = w
                        .survivor_pool
                        .iter()
                        .filter(|s| matches!(s.state, SurvivorState::Lost { found: false, .. }))
                        .count();
                    println!(
                        "{seed},{},{premise:?},{day},{},{},{},{}",
                        w.policy.version,
                        column(|c, id| c.legs(id)),
                        column(|c, id| c.known(id) as u64),
                        7 - left,
                        founders.iter().filter(|a| a.alive).count()
                    );
                }
                if let Some(c) = &w.meta.crossing {
                    eprintln!("Seed {seed} policy {}\n{}", w.policy.version, c.journal(&w));
                }
            }
        }
    }
}
