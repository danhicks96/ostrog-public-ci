//! Paired, single-decision experiment. See docs/FIELDWORK.md for the controls.
use hf_sim::{
    agents::Species,
    experience::appraisal,
    ids::TilePos,
    mind::feelings::FeelingKind,
    policy::DecisionPolicy,
    systems::{decide, perceive},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    world::gen::GenParams,
    World,
};

const HERE: TilePos = TilePos::new(30, 30, 2);

fn choice(mut w: World, distance: i32, fear: bool) -> String {
    if fear {
        w.agents[0]
            .feelings
            .feel(FeelingKind::Fear, None, 0.9, w.meta.tick, None);
    }
    if distance > 0 {
        w.sounds.push(perceive::Sound::scream(
            HERE.offset(distance, 0, 0),
            None,
            None,
        ));
        perceive::hear(&mut w);
    }
    decide::step(&mut w);
    let a = &w.agents[0];
    a.intent.active.map_or_else(
        || a.activity.name().to_owned(),
        |t| format!("{:?}", t.target.purpose),
    )
}

fn main() {
    println!("seed,person,warmth,curiosity,caution,appraisal,silence,near,far,local_silence,local_near,local_afraid,warmer,more_curious,more_cautious");
    for seed in 1..=30 {
        let mut w = World::generate(seed, GenParams::small());
        w.policy = DecisionPolicy::enhanced();
        w.flatten(2, 2, 60, 60, 1);
        w.meta.autoplan = false;
        w.meta.founding_site = HERE;
        w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
        w.plants.clear();
        w.items.clear();
        w.agents.clear();
        w.rebuild_caches();
        w.ensure_nav();
        for _ in 0..12 {
            w.agents.clear();
            let id = w.spawn_agent(Species::Person, HERE);
            let a = &mut w.agents[0];
            a.born = w.meta.tick as i64 - 30 * TICKS_PER_YEAR as i64;
            a.needs.hunger = 1.;
            a.needs.warmth = 1.;
            a.needs.rest = 1.;
            a.needs.thirst = 1.;
            a.needs.social = 1.;
            let d = a.dispositions.unwrap();
            let reaction = appraisal(a, true).0;
            let mut local = w.clone();
            local.meta.tick -= 49 * u64::from(perceive::STRIPE);
            for y in (18..=42).step_by(4) {
                for x in (18..=42).step_by(4) {
                    local.agents[0].pos = TilePos::new(x, y, 2);
                    local.meta.tick += u64::from(perceive::STRIPE);
                    perceive::step(&mut local);
                }
            }
            local.agents[0].pos = HERE;
            assert_eq!(w.tick(), local.tick());
            // Transfer the visit history alone. Do not import sightings,
            // any changes to the clock, or other effects of looking.
            let mut history = serde_json::to_value(&local.agents[0].experience).unwrap();
            assert!(history.as_object_mut().unwrap().remove("trail").is_some());
            assert_eq!(
                history,
                serde_json::to_value(&w.agents[0].experience).unwrap()
            );
            let mut familiar = w.clone();
            familiar.agents[0].experience = local.agents[0].experience.clone();
            let mut warmer = familiar.clone();
            warmer.agents[0].dispositions.as_mut().unwrap().warmth = (d.warmth + 0.2).min(1.);
            let mut curious = familiar.clone();
            curious.agents[0].dispositions.as_mut().unwrap().curiosity =
                (d.curiosity + 0.2).min(1.);
            let mut cautious = familiar.clone();
            cautious.agents[0].dispositions.as_mut().unwrap().caution = (d.caution + 0.2).min(1.);
            println!(
                "{seed},{},{:.4},{:.4},{:.4},{reaction:?},{},{},{},{},{},{},{},{},{}",
                id.0,
                d.warmth,
                d.curiosity,
                d.caution,
                choice(w.clone(), 0, false),
                choice(w.clone(), 4, false),
                choice(w.clone(), 12, false),
                choice(familiar.clone(), 0, false),
                choice(familiar.clone(), 4, false),
                choice(familiar, 4, true),
                choice(warmer, 4, false),
                choice(curious, 4, false),
                choice(cautious, 4, false)
            );
        }
    }
}
