//! #1658. Two flood cycles and matching dry runs with actual deliveries.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind as K, ItemPlace},
    mind::Activity,
    systems::{settlement, weather::Sky, work},
    work::{DesignationKind, Plan, Step},
    world::{gen::GenParams, Material as M, Shape, Tile, TileFlags},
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
use hf_sim::{events::EventKind, floods, time::TICKS_PER_HOUR as H};
fn main() {
    let p = TilePos::new(30, 28, 2);
    let mut source = World::generate(3934, GenParams::small());
    source.flatten(0, 0, 64, 64, 1);
    source.plants.clear();
    source.meta.autoplan = false;
    source.meta.founding_site = TilePos::new(40, 45, 2);
    source.meta.tick = 8 * H;
    for y in 30..=31 {
        for x in 2..=61 {
            source.grid.set(
                TilePos::new(x, y, 2),
                Tile {
                    shape: Shape::Floor,
                    material: M::WATER,
                    flags: TileFlags(TileFlags::WATER),
                },
            );
        }
    }
    for y in 32..=38 {
        for x in 20..=40 {
            source.grid.set(TilePos::new(x, y, 1), Tile::AIR);
            source.grid.set(TilePos::new(x, y, 0), Tile::solid(M::SOIL));
        }
    }
    source.spawn_agent(Species::Person, p);
    source.rebuild_caches();
    source.ensure_nav();
    floods::survey(&mut source);
    let (kind, material, wall, count) = (K::Plank, M::OAK, M::WOOD, 2);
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
    let mut bad = 0;
    for wet in [false, true] {
        let mut w = source.clone();
        for cycle in 1..=2 {
            assert!(!w.grid.get(p).is_water() && !hf_sim::building::roofed(&w, p));
            let loose = w.create_item_of(kind, material, count, ItemPlace::Ground(p), 0.8, "loose");
            let mut swept = 0;
            let mut deep = 0;
            for (hours, storm) in [(14, wet), (72, false)] {
                let mut weather = w.weather;
                weather.temperature_c = 20.;
                weather.sky = if storm { Sky::Storm } else { Sky::Clear };
                weather.drizzle = false;
                w.force_weather = Some(weather);
                for _ in 0..hours * H {
                    w.step();
                    if w.grid.over_head(p) {
                        deep += 1;
                    }
                    for e in &w.last_events {
                        if let EventKind::CarriedOff { things, .. } = e.kind {
                            swept += things;
                        }
                    }
                }
            }
            assert_eq!(deep > 0, wet);
            assert!(!w.grid.get(p).is_water());
            assert_eq!(w.items.iter().any(|i| i.id == loose), !wet);
            assert_eq!(swept, if wet { 2 } else { 0 });
            // Clear loose controls so the refund count cannot include them.
            if !wet {
                assert!(w.consume_item(loose, 2, "control"));
            }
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
            println!("wet={wet} cycle={cycle} deep_ticks={deep} swept={swept} delivered={} quality={} left={} refund={refunded} built={finished} work_ticks={}",r.delivered,r.quality,d.work_left,build.meta.tick-w.meta.tick);
            if wet {
                if refunded > 0 || finished || r.delivered > 0 {
                    bad += 1;
                }
            } else {
                assert!(refunded == 2 && finished);
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
