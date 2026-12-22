//! #1645. After actual delivery compare a committed plan to a fresh planner call.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind as K, ItemPlace},
    mind::Activity,
    systems::{settlement, weather::Sky, work},
    work::{DesignationKind, Plan, Step},
    world::{gen::GenParams, Material as M, Tile},
    World,
};
use hf_sim::{
    events::EventKind,
    structures::StructureKind as S,
    systems::hazards,
    work::{planner::plan_for, recipes},
};
fn run(w: &mut World, steps: Vec<Step>) {
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: w.designations[0].id,
            steps,
            cursor: 0,
            label: "delivery".into(),
        },
    };
    for _ in 0..2500 {
        w.meta.tick += 1;
        if work::run(w, 0) {
            return;
        }
    }
    panic!();
}
fn main() {
    let p = TilePos::new(30, 30, 2);
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.founding_site = p;
    base.meta.autoplan = false;
    base.meta.tick = 9601;
    base.weather.sky = Sky::Clear;
    base.weather.temperature_c = 30.;
    base.force_weather = Some(base.weather);
    for dx in -1..=1 {
        for dy in -1..=1 {
            if (dx, dy) != (0, 0) {
                base.grid.set(p.offset(dx, dy, -1), Tile::solid(M::SOIL));
            }
        }
    }
    base.spawn_agent(Species::Person, p);
    base.rebuild_caches();
    base.ensure_nav();

    base.place_structure(S::Workbench, p, M::OAK, true);
    let order = settlement::make(&mut base, DesignationKind::Craft(recipes::LEATHER), p, 5);
    let site = order.id;
    base.designations.push(order);
    let item = base.create_item_of(K::Hide, M::DEER_HIDE, 1, ItemPlace::Ground(p), 0.8, "test");
    run(
        &mut base,
        vec![
            Step::PickUp { item, count: 1 },
            Step::DropAt {
                to: p,
                kind: K::Hide,
                for_site: Some(site),
            },
        ],
    );
    assert_eq!(base.designations[0].requirements[0].delivered, 1);
    base.agents[0].pos = p.offset(-1, 0, 0);
    base.meta.tick = 9600;
    base.rebuild_caches();
    base.ensure_nav();
    let who = base.agents[0].id;
    let mut plan = plan_for(&base, who, &base.designations[0]).unwrap().plan;
    plan.cursor = plan
        .steps
        .iter()
        .position(|s| {
            matches!(
                s,
                Step::Work {
                    station: Some(_),
                    ..
                }
            )
        })
        .unwrap();
    base.agents[0].activity = Activity::Working { plan };
    let mut bad = 0;
    for arm in ["intact", "removed", "burned"] {
        let mut w = base.clone();
        if arm == "removed" {
            w.structures.clear();
        }
        let mut gone = None;
        let mut end = 0;
        for dt in 1..=2400 {
            w.meta.tick += 1;
            if arm == "burned" && dt == 100 {
                assert!(w.ignite(p, "test"));
            }
            hazards::step(&mut w);
            if gone.is_none() && w.structures.is_empty() {
                gone = Some((dt, w.designations[0].work_left));
                assert!(plan_for(&w, who, &w.designations[0]).is_none());
                let mut repaired = w.clone();
                repaired.place_structure(S::Workbench, p, M::OAK, true);
                assert!(plan_for(&repaired, who, &repaired.designations[0]).is_some());
            }
            end = dt;
            if work::run(&mut w, 0) {
                break;
            }
        }
        let leather: Vec<_> = w
            .items
            .iter()
            .filter(|i| i.kind == K::Leather)
            .map(|i| (i.count, i.quality))
            .collect();
        let events = w
            .events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Crafted { .. }))
            .count();
        let left = w.designations[0].work_left;
        println!("{arm} gone(tick,left)={gone:?} end={end} left={left} leather={leather:?} crafted={events}");
        assert_eq!(gone.is_some(), arm != "intact");
        if let Some((_, at_loss)) = gone {
            if left != at_loss || !leather.is_empty() || events != 0 || w.designations[0].done {
                bad += 1;
            }
        } else {
            assert_eq!((leather.len(), events, left), (1, 1, 0));
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "continued after bench loss");
    }
}
