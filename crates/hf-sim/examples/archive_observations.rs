//! Unattended openings. Inspect aggregate state between days without changing individual knowledge.
use hf_sim::{
    crossing::Premise, policy::DecisionPolicy, setup::WorldSetup, time::TICKS_PER_DAY, World,
};

fn main() {
    let days: u64 = std::env::args().nth(1).map_or(3, |n| n.parse().unwrap());
    println!("seed,day,local_copies,readers,attempts,techniques_learned,opened_seals,points_earned,points_spent");
    for seed in [7, 11, 19] {
        let mut setup = WorldSetup::new(seed);
        setup.lifepaths = true;
        setup.ancient_years = 5000;
        setup.premise = Premise::MissingSeven;
        let mut w = World::from_setup(&setup);
        w.policy = DecisionPolicy::enhanced();
        for day in 1..=days {
            w.run(TICKS_PER_DAY);
            let h = &w.meta.lives.as_ref().unwrap().archives;
            let attempts: u64 = h
                .readings
                .values()
                .flat_map(|r| r.values())
                .map(|n| u64::from(*n))
                .sum();
            let learned: usize = h.sources.values().map(|m| m.len()).sum();
            let opened = h.works.iter().filter(|b| b.released.is_some()).count();
            let (earned, spent) = w
                .agents
                .iter()
                .filter_map(|a| a.skills.growth.as_ref())
                .fold((0u64, 0u64), |(e, s), g| {
                    (e + u64::from(g.earned), s + u64::from(g.earned - g.points))
                });
            println!(
                "{seed},{day},{},{},{attempts},{learned},{opened},{earned},{spent}",
                h.copies.len(),
                h.readings.len()
            );
        }
    }
}
