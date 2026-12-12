//! Succession through observation of real work, including interrupted learning.
use hf_sim::cooperation::offer;
use hf_sim::culture::CustomKind;
use hf_sim::ids::TilePos;
use hf_sim::mind::techniques::{Learned, Technique::Carpentry};
use hf_sim::mind::{Activity, Dispositions, Needs, Skill};
use hf_sim::policy::DecisionPolicy;
use hf_sim::save::{decode, encode, snapshot::Snapshot};
use hf_sim::systems::{crafts, learn, needs, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE, TICKS_PER_YEAR};
use hf_sim::work::{recipes::PLANK, DesignationKind, Plan, Step};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn workshop() -> World {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::enhanced();
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 8 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.agents.retain(|a| ids.contains(&a.id));
    for (i, a) in w.agents.iter_mut().enumerate() {
        a.pos = TilePos::new(30 + i as i32, 30, 2);
        a.born = -(TICKS_PER_YEAR as i64) * 40;
        a.activity = Activity::Idle;
        a.dispositions = Some(Dispositions::default());
        a.relationships.clear();
        a.traits.list.clear();
        a.memories.long.clear();
        a.techniques.list.clear();
        a.needs = Needs::default();
        a.mood = 0.0;
        a.stress = 0.;
    }
    w.agents[0]
        .techniques
        .learn(Carpentry, Learned::Past, 0.8, w.meta.tick);
    for a in &mut w.agents {
        a.people = hf_sim::species::SpeciesId::HUMAN;
        a.age_scale = 1.0;
    }
    w.agents[1].born = -(TICKS_PER_YEAR as i64) * 10;
    w.agents[1].mother = Some(w.agents[0].id);
    w.agents[2].pos = TilePos::new(45, 30, 2);
    w
}

fn start_plank(w: &mut World) {
    let pos = w.agents[0].pos;
    let mut d = settlement::make(w, DesignationKind::Craft(PLANK), pos, 5);
    for r in &mut d.requirements {
        r.delivered = r.needed;
    }
    d.work_left = 1;
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: d.id,
            steps: vec![Step::Work {
                designation: d.id,
                station: None,
            }],
            cursor: 0,
            label: "saw planks".into(),
        },
    };
    w.designations.push(d);
}

#[test]
fn two_real_demonstrations_survive_save_and_the_child_can_teach_years_later() {
    let mut w = workshop();
    let cid = w.agents[1].community.unwrap();
    w.meta.tick += 1; // child on this needs stripe
    start_plank(&mut w);
    let before = w.agents[1].skills.states[Skill::Crafting as usize].xp;
    let unrelated = w.agents[1].skills.level(Skill::Construction);
    needs::step(&mut w);
    assert!(w.agents[1].skills.states[Skill::Crafting as usize].xp > before);
    assert_eq!(w.agents[1].skills.level(Skill::Construction), unrelated);
    work::run(&mut w, 0);
    assert!(!w.agents[1].techniques.knows(Carpentry));
    let mut w = decode(&encode(&Snapshot::capture(&w)).unwrap())
        .unwrap()
        .restore();
    w.meta.tick += TICKS_PER_HOUR;
    start_plank(&mut w);
    work::run(&mut w, 0);
    let known = w.agents[1]
        .techniques
        .list
        .iter()
        .find(|k| k.technique == Carpentry)
        .unwrap();
    assert_eq!(known.learned, Learned::Watched);
    assert!(known.from.contains(&w.agents[0].name));
    assert!(!w.agents[1].of_age(known.since));

    w.agents[0].alive = false;
    assert_eq!(crafts::knowers(&w, cid, Carpentry), vec![1]);
    let pos = w.agents[1].pos;
    let order = settlement::make(&mut w, DesignationKind::Craft(PLANK), pos, 5);
    w.meta.tick += TICKS_PER_DAY;
    assert!(crafts::may_try(&w, &w.agents[2], Carpentry, &order));
    w.meta.tick += 6 * TICKS_PER_YEAR;
    assert!(w.agents[1].of_age(w.meta.tick));
    assert!(!crafts::may_try(&w, &w.agents[2], Carpentry, &order));
    w.agents[2].pos = TilePos::new(32, 30, 2);
    assert!(offer(&mut w, 1, 2, Carpentry, true));
    w.meta.tick += 5 * TICKS_PER_MINUTE;
    learn::witnessed(&mut w, 1, Carpentry);
    assert!(w.agents[2].techniques.knows(Carpentry));
    assert!(w
        .customs
        .iter()
        .any(|c| c.kind == CustomKind::Apprenticeship
            && c.narrative.contains("watching it as a child")
            && c.adopted_by.contains(&w.agents[2].id)));
}

#[test]
fn foster_can_finish_a_lesson_but_kinship_or_repeated_ticks_are_insufficient() {
    let mut w = workshop();
    for _ in 0..8 {
        learn::witnessed(&mut w, 0, Carpentry);
    }
    w.agents[0].alive = false;
    assert!(!w.agents[1].techniques.knows(Carpentry));
    w.agents[2]
        .techniques
        .learn(Carpentry, Learned::Past, 0.5, w.meta.tick);
    w.agents[1].foster = Some(w.agents[2].id);
    w.meta.tick += TICKS_PER_HOUR;
    learn::witnessed(&mut w, 2, Carpentry);
    assert!(!w.agents[1].techniques.knows(Carpentry));
    w.agents[2].pos = TilePos::new(32, 30, 2);
    learn::witnessed(&mut w, 2, Carpentry);
    assert!(w.agents[1].techniques.knows(Carpentry));
}

#[test]
fn observation_depends_on_maturity_attention_and_recent_exposure() {
    let mut w = workshop();
    let born = w.agents[1].born;
    w.agents[1].born = 0;
    for _ in 0..6 {
        learn::witnessed(&mut w, 0, Carpentry);
        w.meta.tick += TICKS_PER_HOUR;
    }
    w.agents[1].born = born;
    w.agents[1].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + TICKS_PER_DAY,
    };
    for _ in 0..6 {
        learn::witnessed(&mut w, 0, Carpentry);
        w.meta.tick += TICKS_PER_HOUR;
    }
    w.agents[1].activity = Activity::Idle;
    learn::witnessed(&mut w, 0, Carpentry);
    w.meta.tick += TICKS_PER_YEAR;
    learn::witnessed(&mut w, 0, Carpentry);
    assert!(!w.agents[1].techniques.knows(Carpentry));
    w.agents[1].mother = None;
    for _ in 0..2 {
        w.meta.tick += TICKS_PER_HOUR;
        learn::witnessed(&mut w, 0, Carpentry);
    }
    assert!(w.agents[1].techniques.knows(Carpentry));
}

#[test]
fn earlier_policies_and_learning_ablation_preserve_the_prior_craft_path() {
    for policy in [
        DecisionPolicy::previous(),
        DecisionPolicy {
            learning: false,
            ..DecisionPolicy::enhanced()
        },
    ] {
        let mut w = workshop();
        w.policy = policy;
        for _ in 0..3 {
            start_plank(&mut w);
            work::run(&mut w, 0);
            w.meta.tick += TICKS_PER_HOUR;
        }
        assert!(!w.agents[1].techniques.knows(Carpentry));
    }
}

#[test]
fn child_can_choose_to_follow_up_only_visible_work_they_have_seen_before() {
    let mut w = workshop();
    w.ensure_nav();
    start_plank(&mut w);
    w.agents[1].pos = TilePos::new(35, 30, 2);
    assert!(learn::observation_spot(&w, 1).is_none());
    w.agents[1].pos = TilePos::new(31, 30, 2);
    work::run(&mut w, 0);
    w.meta.tick += TICKS_PER_HOUR;
    start_plank(&mut w);
    w.agents[1].pos = TilePos::new(35, 30, 2);
    let spot = learn::observation_spot(&w, 1).unwrap();
    assert_eq!(spot.dist(w.agents[0].pos), 1);
    assert!(!w.agents[1].techniques.knows(Carpentry));
    w.agents[1].needs.hunger = 0.1;
    assert!(learn::observation_spot(&w, 1).is_none());
    w.agents[1].needs.hunger = 0.8;
    w.agents[1].pos = TilePos::new(50, 30, 2);
    assert!(learn::observation_spot(&w, 1).is_none());
}
