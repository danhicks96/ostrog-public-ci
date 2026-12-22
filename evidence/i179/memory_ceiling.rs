//! #179: isolate the historical long-memory sum on the current mood stripe.
//! Main 6f5a3e21902e676174a1ea53ba4458b88644d93e, seeds 5–8.
//! A deliberately full routine memory store, not an estimate of its frequency.
//! All terms except long memory are identical within each comparison.
//!
//! cargo build --locked -p hf-sim
//! rustc --edition=2021 -O evidence/i179/memory_ceiling.rs -L dependency=target/debug/deps --extern hf_sim=target/debug/libhf_sim.rlib -o /tmp/memory_ceiling
//! RAYON_NUM_THREADS=1 /tmp/memory_ceiling
use hf_sim::{
    agents::Species,
    engine::Engine,
    mind::memory::{MemKind, Memory, Subject, LONG_CAP},
    setup::WorldSetup,
    systems::needs,
    World,
};

fn main() {
    println!("seed,hunger,meals,reinforcements,mood,old_sum_mood,current_long,old_long");
    for seed in 5..=8 {
        let mut setup = WorldSetup::new(seed);
        setup.engine = match seed {
            6 => Engine::Relentless,
            7 => Engine::Whimsical,
            _ => Engine::Steady,
        };
        let mut w = World::from_setup(&setup);
        let i = w
            .agents
            .iter()
            .position(|a| a.alive && a.species == Species::Person && a.community.is_some())
            .unwrap();
        let stripe = u64::from(needs::STRIPE);
        w.meta.tick = (w.tick() / stripe + 1) * stripe + i as u64 % stripe;
        let t = w.tick();
        let a = &mut w.agents[i];
        a.dispositions = None;
        a.memories = Default::default();
        a.thoughts = Default::default();
        let n = &mut a.needs;
        n.thirst = 0.75;
        n.warmth = 0.75;
        n.rest = 0.75;
        n.social = 0.75;
        n.comfort = 0.75;
        for hunger in [0.75, 0.05] {
            for (count, reinforced) in [(0, 0), (LONG_CAP, 0), (LONG_CAP, 200)] {
                let mut arm = w.clone();
                arm.agents[i].needs.hunger = hunger;
                arm.agents[i].memories.long = vec![
                    Memory {
                        kind: MemKind::Meal,
                        subject: Subject::None,
                        valence: 0.9,
                        strength: 1.,
                        formed: t,
                        reinforced,
                        last: t,
                        origins: vec![]
                    };
                    count
                ];
                needs::step(&mut arm);
                let a = &arm.agents[i];
                let mut terms = needs::mood_terms(a, t);
                assert_eq!(a.mood, terms.iter().sum::<f32>().clamp(-1., 1.));
                let current_long = terms[2];
                let old_long = a
                    .memories
                    .long
                    .iter()
                    .map(|m| m.strength * m.valence)
                    .sum::<f32>()
                    / 8.;
                terms[2] = old_long;
                let old_sum_mood = terms.iter().sum::<f32>().clamp(-1., 1.);
                println!("{seed},{hunger},{count},{reinforced},{:.6},{old_sum_mood:.6},{current_long:.6},{old_long:.6}",a.mood);
                assert_eq!(old_sum_mood >= 0.995, count == LONG_CAP);
                assert!(a.mood < 0.9);
                if hunger < 0.1 {
                    assert!(a.mood < 0.0);
                }
                if reinforced == 200 {
                    assert!(current_long < 0.2);
                }
            }
        }
    }
}
