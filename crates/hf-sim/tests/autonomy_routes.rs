//! A failed supply trip and a familiar field are personal memories.
use hf_sim::agents::Species;
use hf_sim::experience;
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::mind::{Activity, Known, Skill};
use hf_sim::policy::DecisionPolicy;
use hf_sim::systems::{act, settlement};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::work::{planner, DesignationKind as Job, Step};
use hf_sim::world::{gen::GenParams, Material, TileFlags};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);

fn camp() -> World {
    let mut w = World::generate(71, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_YEAR + 10 * TICKS_PER_HOUR;
    w.plants.clear();
    w.rebuild_caches();
    for _ in 0..2 {
        w.spawn_agent(Species::Person, HOME);
    }
    w.ensure_nav();
    w.policy = DecisionPolicy::enhanced();
    w
}

fn stack(w: &mut World, pos: TilePos) {
    w.drop_item(ItemKind::Plank, 2, pos);
    let id = w.items.last().unwrap().id;
    for a in &mut w.agents {
        a.knowledge
            .note(Known::Item(id), pos, w.meta.tick, ItemKind::Plank as u16);
    }
}

fn supplier(w: &World, i: usize) -> Option<TilePos> {
    let p = planner::plan_for(w, w.agents[i].id, &w.designations[0])?;
    match p.plan.current()? {
        Step::GoTo { to, .. } => Some(*to),
        _ => None,
    }
}

#[test]
fn a_failed_walk_redirects_other_jobs_for_one_traveller_until_retry() {
    let mut w = camp();
    let near = HOME.offset(2, 0, 0);
    let far = HOME.offset(0, 7, 0);
    stack(&mut w, near);
    stack(&mut w, far);
    let wall = settlement::make(&mut w, Job::BuildWall(Material::WOOD), HOME, 5);
    w.designations.push(wall);
    assert_eq!(supplier(&w, 0), Some(near));
    experience::blocked(&mut w, 0, near);
    assert_eq!(supplier(&w, 0), Some(far));
    assert_eq!(supplier(&w, 1), Some(near));
    w.policy = DecisionPolicy::previous();
    assert_eq!(supplier(&w, 0), Some(near));
    w.policy = DecisionPolicy::enhanced();
    w.meta.tick += TICKS_PER_HOUR;
    assert_eq!(supplier(&w, 0), Some(near));
    experience::blocked(&mut w, 0, near);
    w.meta.tick += 2 * TICKS_PER_HOUR;
    assert_eq!(supplier(&w, 0), Some(far));
    w.agents[0].knowledge = Default::default();
    assert_eq!(supplier(&w, 0), None);
}

#[test]
fn a_submerged_stack_is_unusable_until_the_water_recedes() {
    let mut w = camp();
    let p = HOME.offset(2, 0, 0);
    stack(&mut w, p);
    let wall = settlement::make(&mut w, Job::BuildWall(Material::WOOD), HOME, 5);
    w.designations.push(wall);
    let dry = w.grid.get(p);
    let mut wet = dry;
    wet.flags = TileFlags(TileFlags::WATER | TileFlags::FULL);
    w.grid.set(p, wet);
    w.ensure_nav();
    assert!(w.nav.as_ref().unwrap().reach(HOME, p));
    assert_eq!(supplier(&w, 0), None);
    w.grid.set(p, dry);
    w.ensure_nav();
    assert_eq!(supplier(&w, 0), Some(p));
}

#[test]
fn repeated_days_of_real_work_build_local_familiarity_that_fades() {
    let mut w = camp();
    let field = HOME.offset(0, 1, 0);
    for (n, days) in [0, 0, 1].into_iter().enumerate() {
        w.meta.tick += days * TICKS_PER_DAY;
        let p = HOME.offset(n as i32, 0, 0);
        let mut d = settlement::make(&mut w, Job::Sow, p, 6);
        d.work_left = 1;
        w.agents[0].pos = p;
        // The farming memory comes from completing a paid sowing trip.
        let hf_sim::plants::Gives::Crop(kind, material) =
            hf_sim::systems::plants::crop_for(&w, p).lore().gives
        else {
            panic!("no crop at {p:?}");
        };
        let lot = w.create_item_of(
            kind,
            material,
            1,
            hf_sim::items::ItemPlace::Ground(p),
            0.6,
            "seed",
        );
        let who = w.agents[0].id;
        w.agents[0]
            .knowledge
            .note(Known::Item(lot), p, w.meta.tick, kind as u16);
        let job = planner::plan_for(&w, who, &d).unwrap();
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.meta.tick + 200));
        w.designations.push(d);
        w.agents[0].activity = Activity::Working { plan: job.plan };
        for _ in 0..200 {
            act::step(&mut w);
            hf_sim::systems::movement::step(&mut w);
            w.meta.tick += 1;
            if !matches!(w.agents[0].activity, Activity::Working { .. }) {
                break;
            }
        }
        assert!(w.reservations.held_by(who).is_empty());
        assert!(!w.items.iter().any(|it| it.id == lot));
        assert!(w.plants.iter().any(|plant| plant.pos == p));
        if n < 2 {
            assert_eq!(experience::familiarity(&w, 0, field, Skill::Farming), 0.);
        }
    }
    let learned = experience::familiarity(&w, 0, field, Skill::Farming);
    assert!(learned > 0.);
    assert_eq!(experience::familiarity(&w, 1, field, Skill::Farming), 0.);
    assert_eq!(experience::familiarity(&w, 0, field, Skill::Mining), 0.);
    assert_eq!(
        experience::familiarity(&w, 0, field.offset(0, 5, 0), Skill::Farming),
        0.
    );
    let saved = serde_json::to_vec(&w.agents[0].experience).unwrap();
    w.agents[0].experience = serde_json::from_slice(&saved).unwrap();
    assert!(experience::explain(&w, 0)
        .iter()
        .any(|s| s.contains("2 separate days")));
    w.meta.tick += TICKS_PER_YEAR;
    let after = experience::familiarity(&w, 0, field, Skill::Farming);
    assert!(after > 0. && after < learned);
    w.meta.tick += TICKS_PER_YEAR;
    assert_eq!(experience::familiarity(&w, 0, field, Skill::Farming), 0.);
}

#[test]
fn a_moving_animal_can_be_lost_and_rediscovered() {
    let mut w = camp();
    let id = w.spawn_agent(Species::Goat, HOME.offset(20, 0, 0));
    let d = settlement::make(&mut w, Job::Tame(id), HOME, 6);
    let who = w.agents[0].id;
    let dest = |w: &World| {
        planner::plan_for(w, who, &d).and_then(|p| match p.plan.current()? {
            Step::GoTo { to, .. } => Some(*to),
            _ => None,
        })
    };
    assert_eq!(dest(&w), None);
    let seen = HOME.offset(-18, 0, 0);
    w.agents[0]
        .knowledge
        .note(Known::Agent(id), seen, w.meta.tick, Species::Goat as u16);
    assert_eq!(dest(&w), Some(seen));
    w.agents.last_mut().unwrap().pos = HOME.offset(0, 21, 0);
    assert_eq!(dest(&w), Some(seen));
    w.meta.tick += TICKS_PER_HOUR;
    assert_eq!(dest(&w), None);
    w.agents.last_mut().unwrap().pos = HOME.offset(1, 0, 0);
    assert_eq!(dest(&w), Some(HOME.offset(1, 0, 0)));
    w.agents.last_mut().unwrap().pos = HOME.offset(0, 21, 0);
    w.agents[0]
        .knowledge
        .note(Known::Agent(id), HOME, w.meta.tick, Species::Goat as u16);
    assert_eq!(dest(&w), None);
}

#[test]
fn a_lease_on_the_first_stack_does_not_hide_the_second() {
    use hf_sim::{structures::StructureKind, work::ResKey};
    let mut w = camp();
    let at = HOME.offset(3, 0, 0);
    stack(&mut w, at);
    let first = w.items.last().unwrap().id;
    w.drop_item(ItemKind::Meal, 1, at);
    let second = w.items.last().unwrap().id;
    let d = settlement::make(&mut w, Job::Haul, at, 6);
    let actor = w.agents[0].id;
    assert!(w
        .reservations
        .acquire_all(w.agents[1].id, &[ResKey::Item(first)], w.meta.tick + 100));
    assert!(planner::plan_for(&w, actor, &d).is_none());
    w.place_structure(StructureKind::Stockpile, HOME, Material::AIR, false);
    let p = planner::plan_for(&w, actor, &d).unwrap();
    assert!(p.keys.contains(&ResKey::Item(second)));
    assert!(!p.keys.contains(&ResKey::Item(first)));
}

#[test]
fn a_shared_tile_does_not_lease_the_wrong_workshop() {
    use hf_sim::{
        structures::StructureKind,
        work::{recipes, ResKey},
    };
    let mut w = camp();
    w.place_structure(StructureKind::Stockpile, HOME, Material::AIR, false);
    let other = w.structures.last().unwrap().id;
    w.place_structure(
        recipes::recipe(recipes::PLANK).station,
        HOME,
        Material::WOOD,
        true,
    );
    let correct = w.structures.last().unwrap().id;
    let mut d = settlement::make(&mut w, Job::Craft(recipes::PLANK), HOME, 6);
    d.requirements.clear();
    let p = planner::plan_for(&w, w.agents[0].id, &d).unwrap();
    assert!(p.keys.contains(&ResKey::Station(correct)));
    assert!(!p.keys.contains(&ResKey::Station(other)));
}
