//! #261. Keep the existing tuning intact while measuring the carry boundary.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    mind::{feelings::FeelingKind as F, ThoughtKind as T},
    systems::feel,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::gen::GenParams,
    World,
};
fn main() {
    let meal = T::AteWell.shape().0;
    let mut short = 0;
    let mut missed = 0;
    for seed in 1..=4 {
        let mut w = World::generate(seed, GenParams::small());
        w.flatten(0, 0, 64, 64, 1);
        w.meta.autoplan = false;
        w.plants.clear();
        let p = TilePos::new(30, 30, 2);
        w.meta.founding_site = p;
        let cid = w.found_community(p);
        let t = 12 * H + 20;
        w.meta.tick = t - 1;
        for j in 0..9 {
            let id = w.spawn_agent(Species::Person, p.offset(j % 3, j / 3, 0));
            w.communities[0].members.push(id);
            let a = w.agents.last_mut().unwrap();
            a.community = Some(cid);
            a.needs.hunger = 1.;
            a.needs.thirst = 1.;
        }
        let friend = w.agents[0].id;
        for a in &mut w.agents[1..] {
            a.relationships.entry(friend).or_default().opinion = 0.8;
        }
        w.agents[0].needs.thirst = 0.;
        w.agents[0].needs.parched_ticks = (D as f32 * hf_sim::mind::needs::PARCHED_DAYS) as u32;
        w.rebuild_caches();
        w.ensure_nav();
        if seed == 1 {
            for (kind, thought) in [
                (F::Grief, T::Grieving),
                (F::Fear, T::Afraid),
                (F::Anger, T::Angry),
                (F::Joy, T::Glad),
                (F::Awe, T::Awed),
                (F::Shame, T::Ashamed),
            ] {
                let mut weights = vec![];
                for desired in [0.249, 0.251, 0.499, 0.501, 0.8] {
                    let mut u = w.clone();
                    u.agents[0].needs.thirst = 1.;
                    u.agents[0].needs.parched_ticks = 0;
                    u.agents[1].feelings.feel(
                        kind,
                        Some(friend),
                        desired / (1. - kind.fade()),
                        t,
                        None,
                    );
                    u.meta.tick = 12 * H + 449;
                    u.step();
                    let a = &u.agents[1];
                    let s = a.feelings.of(kind);
                    assert!((desired - s).abs() < 0.0001);
                    let value = a.thoughts.sum_of(thought, u.tick());
                    weights.push(value);
                    assert_eq!(value != 0., s >= 0.5);
                    if value != 0. {
                        assert_eq!(a.thoughts.about_of(thought), Some(friend));
                    } else if s >= 0.25 {
                        missed += 1;
                    }
                }
                println!("{kind:?} {weights:?}");
            }
        }
        w.step();
        assert!(!w.agents[0].alive);
        let strengths = w.agents[1..]
            .iter()
            .map(|a| {
                assert!(a.accounts.iter().any(|r| r.of == Some(friend)));
                a.feelings.toward(F::Grief, friend)
            })
            .collect::<Vec<_>>();
        let mut heavy = [0; 8];
        let mut refreshed = [0; 8];
        for h in 0..24 {
            w.meta.tick = (12 + h) * H + 450;
            feel::step(&mut w);
            for (k, a) in w.agents[1..].iter().enumerate() {
                let g = a.thoughts.sum_of(T::Grieving, w.tick());
                if g.abs() > meal {
                    heavy[k] += 1;
                }
                if a.thoughts
                    .list
                    .iter()
                    .any(|r| r.kind == T::Grieving && r.since == w.tick())
                {
                    refreshed[k] += 1;
                    assert_eq!(a.thoughts.about_of(T::Grieving), Some(friend));
                }
            }
        }
        short += heavy.iter().filter(|n| **n < 24).count();
        println!("seed {seed} strength {strengths:?} refreshed {refreshed:?} heavier {heavy:?}");
    }
    println!("short {short}/32, absent in proposed range {missed}/12");
    if std::env::var_os("PROPOSAL").is_some() {
        assert_eq!(missed, 0);
    }
}
