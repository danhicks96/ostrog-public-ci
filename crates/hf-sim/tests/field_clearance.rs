//! The planner may ask for clear ground. Only hands clear it.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    mind::Activity,
    plants::{Plant, PlantKind},
    systems::{movement, settlement, work},
    work::{planner, DesignationKind},
    world::gen::GenParams,
    World,
};
fn yard() -> (World, TilePos) {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let at = home.offset(8, 5, 0);
    let who = w.spawn_agent(Species::Person, home);
    let cid = w.found_community(home);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(who);
    w.communities[0].field_tiles.push(at);
    w.plants.push(Plant::new(at, PlantKind::BerryBush, 0.3, 2));
    w.meta.tick = 9600;
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.ensure_nav();
    settlement::step(&mut w);
    assert!(
        w.plants.iter().any(|p| p.alive && p.pos == at),
        "posting work removed the shrub"
    );
    (w, at)
}

#[test]
fn shrubs_wait_for_hands_before_sowing() {
    for replacement in [None, Some(PlantKind::Grain), Some(PlantKind::Tree)] {
        let (mut w, at) = yard();
        let who = w.agents[0].id;
        let d = w.designations.iter().find(|d| d.pos == at).unwrap();
        assert_eq!(d.kind, DesignationKind::Uproot);
        let order = d.id;
        let work_left = d.work_left;
        let job = planner::plan_for(&w, who, d).unwrap();
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.meta.tick + 4800));
        w.agents[0].activity = Activity::Working { plan: job.plan };
        if let Some(kind) = replacement {
            w.plants.iter_mut().find(|p| p.pos == at).unwrap().kind = kind;
        }
        for _ in 0..4800 {
            if !matches!(w.agents[0].activity, Activity::Working { .. }) {
                break;
            }
            work::run(&mut w, 0);
            movement::step(&mut w);
            w.meta.tick += 1;
        }
        assert!(w.reservations.held_by(who).is_empty());
        let closed = w.designations.iter().find(|d| d.id == order).unwrap();
        assert!(closed.done);
        if replacement.is_some() {
            assert_eq!(closed.work_left, work_left, "no work on a replacement");
        }
        assert_eq!(
            w.plants
                .iter()
                .find(|p| p.pos == at && p.alive)
                .map(|p| p.kind),
            replacement
        );
        w.meta.tick = w.meta.tick.div_ceil(1200) * 1200;
        settlement::step(&mut w);
        assert_eq!(
            w.designations
                .iter()
                .any(|d| d.pos == at && d.kind == DesignationKind::Sow),
            replacement.is_none()
        );
    }
}

/// Same party and supplies. Only the shrub differs. Let the normal pipeline
/// discover the seed, post work, choose workers and finish both trips.
#[test]
fn settlers_take_up_clearing_and_sowing_on_their_own() {
    use hf_sim::{items::ItemKind, time::TICKS_PER_HOUR, work::ResKey};
    for blocked in [false, true] {
        let mut w = World::generate(433, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        w.policy = hf_sim::policy::DecisionPolicy::enhanced();
        let home = TilePos::new(30, 30, 2);
        w.meta.founding_site = home;
        w.meta.autoplan = true;
        w.meta.tick = 8 * TICKS_PER_HOUR - 1;
        let cid = w.found_community(home);
        let party = w.arrive_party(6, home, Some(cid));
        w.drop_item(ItemKind::Meal, 18, home);
        w.drop_item(ItemKind::GrainSheaf, 12, home);
        let at = home.offset(8, 3, 0);
        w.communities[0].field_tiles.push(at);
        if blocked {
            w.plants.push(Plant::new(at, PlantKind::Shrub, 0.5, 0));
        }
        w.rebuild_caches();
        w.ensure_nav();

        let mut clearing = false;
        let mut cleared = false;
        let mut sowing = false;
        let mut planted = false;
        for _ in 0..4 * TICKS_PER_HOUR {
            let paid = w.ledger.by_cause.get("-sown").copied().unwrap_or(0);
            w.step();
            let plant = w.plants.iter().find(|p| p.alive && p.pos == at);
            if blocked && !cleared && plant.is_none() {
                assert!(clearing, "shrub vanished before a worker took the job");
                assert!(w
                    .designations
                    .iter()
                    .any(|d| d.pos == at && d.kind == DesignationKind::Uproot && d.done));
                cleared = true;
            }
            if plant.is_some_and(|p| p.kind.is_crop()) {
                assert!(sowing);
                assert!(w.ledger.by_cause["-sown"] > paid);
                planted = true;
                break;
            }
            for d in w.designations.iter().filter(|d| d.pos == at && !d.done) {
                let worker = w.agents.iter().find(|a| party.contains(&a.id) &&
                    matches!(&a.activity, Activity::Working { plan } if plan.designation == d.id));
                match d.kind {
                    DesignationKind::Uproot => {
                        assert!(blocked && !cleared);
                        if let Some(a) = worker {
                            assert_eq!(w.reservations.holder(ResKey::Plant(at)), Some(a.id));
                            clearing = true;
                        }
                    }
                    DesignationKind::Sow => {
                        assert_eq!(blocked, cleared);
                        sowing |= worker.is_some();
                    }
                    _ => {}
                }
            }
        }
        assert!(planted, "no crop on the watched tile, blocked={blocked}");
    }
}
