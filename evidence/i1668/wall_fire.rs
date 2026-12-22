//! #1668. Physical pickup, delivery and full world ticks to grass burnout.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind as K, ItemPlace},
    mind::Activity,
    systems::{settlement, weather::Sky, work},
    work::{DesignationKind, Plan, Step},
    world::{gen::GenParams, Material as M, Shape, Tile},
    World,
};
fn run(w: &mut World, steps: Vec<Step>) {
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: w.designations[0].id,
            steps,
            cursor: 0,
            label: "wall".into(),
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
    let mut bad = 0;
    for (kind, material, wall, count) in [
        (K::Plank, M::OAK, M::WOOD, 2),
        (K::StoneBlock, M::GRANITE, M::STONE_BLOCK, 1),
    ] {
        let mut source = base.clone();
        let order = settlement::make(&mut source, DesignationKind::BuildWall(wall), p, 5);
        let site = order.id;
        source.designations.push(order);
        let item = source.create_item_of(kind, material, count, ItemPlace::Ground(p), 0.8, "test");
        run(
            &mut source,
            vec![
                Step::PickUp { item, count },
                Step::DropAt {
                    to: p,
                    kind,
                    for_site: Some(site),
                },
            ],
        );
        assert_eq!(source.designations[0].requirements[0].delivered, count);
        assert!(source.items.is_empty());
        source.agents.clear();
        source.rebuild_caches();
        for lit in [false, true] {
            let mut w = source.clone();
            assert!(!hf_sim::building::roofed(&w, p) && w.structures.is_empty());
            if lit {
                assert!(w.ignite(p, "grass"));
            }
            for _ in 0..340 {
                w.step();
            }
            assert!(w.fires.is_empty());
            assert_eq!(w.scorched.contains_key(&p.offset(0, 0, -1)), lit);
            let d = &w.designations[0];
            let r = &d.requirements[0];
            let mut cancel = w.clone();
            let dropped = cancel.designations.pop().unwrap();
            cancel.give_back(vec![dropped]);
            let refunded: u32 = cancel
                .items
                .iter()
                .filter(|i| {
                    i.kind == kind
                        && i.material == material
                        && i.quality == 0.8
                        && i.place == ItemPlace::Ground(p)
                })
                .map(|i| i.count)
                .sum();
            let mut build = w.clone();
            if r.delivered == count {
                build.spawn_agent(Species::Person, p.offset(-1, 0, 0));
                build.rebuild_caches();
                build.ensure_nav();
                run(
                    &mut build,
                    vec![Step::Work {
                        designation: site,
                        station: None,
                    }],
                );
            }
            let finished = build.grid.get(p).shape == Shape::Wall;
            println!("{kind:?} fire={lit} delivered={} quality={} work={} refunded={refunded} wall={finished}",r.delivered,r.quality,d.work_left);
            if lit && kind == K::Plank {
                if refunded > 0 || finished || r.delivered > 0 {
                    bad += 1;
                }
            } else {
                assert_eq!(refunded, count);
                assert!(finished);
            }
        }
    }
    let mut w = base.clone();
    w.agents.clear();
    w.rebuild_caches();
    assert!(w.ignite(p, "grass"));
    while w.fires[0].left > 40 {
        w.step();
    }
    w.create_item_of(K::Plank, M::OAK, 2, ItemPlace::Ground(p), 0.8, "loose");
    while !w.fires.is_empty() {
        w.step();
    }
    println!("loose left {}", w.items.len());
    assert!(w.items.is_empty());
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
