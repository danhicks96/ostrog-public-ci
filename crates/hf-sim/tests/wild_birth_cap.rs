//! #1696: one breeding pass cannot queue more wild births than the species cap has slots for.

use hf_sim::agents::Species;
use hf_sim::systems::animals;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn one_pass_cannot_birth_past_the_cap() {
    let cap = animals::wild_cap(Species::Hare).unwrap();
    for seed in 0..40u64 {
        let mut w = World::generate(900 + seed, GenParams::small());
        w.agents.retain(|a| a.species == Species::Person);
        w.meta.tick = 400 * TICKS_PER_DAY + TICKS_PER_HOUR * 4;
        let (home, tick) = (w.meta.founding_site, w.meta.tick);
        for _ in 0..cap - 1 {
            let id = w.spawn_agent(Species::Hare, home);
            let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
            a.born = tick as i64 - (2 * TICKS_PER_YEAR) as i64;
            a.fed = tick;
        }
        animals::step(&mut w);
        let n = w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Hare)
            .count();
        assert!(n <= cap, "seed {seed}: {n} hares after one pass, cap {cap}");
    }
}
