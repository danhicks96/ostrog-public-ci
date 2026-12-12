//! Observe two days of actual decisions for three reproducible openings.
use hf_sim::{
    crossing::Premise, policy::DecisionPolicy, setup::WorldSetup, time::TICKS_PER_DAY, World,
};
fn main() {
    for seed in [7, 42, 105] {
        let mut s = WorldSetup::new(seed);
        s.history_years = 0;
        s.realm_years = 0;
        s.lifepaths = true;
        s.premise = Premise::MissingSeven;
        let mut w = World::from_setup(&s);
        w.policy = DecisionPolicy::enhanced();
        for _ in 0..TICKS_PER_DAY * 2 {
            w.step();
        }
        println!("Seed {seed} after two days");
        for a in &w.agents {
            if let Some(c) = w.meta.lives.as_ref().unwrap().careers.get(&a.id) {
                println!("{} {:?}   {}", a.name, c.work, c.describe());
            }
        }
    }
}
