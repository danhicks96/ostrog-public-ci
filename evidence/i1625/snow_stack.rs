//! #1625. Finish the upper floor over an existing roof. Compare live and snapshot-restored geometry.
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
use hf_sim::{
    building::{self, Roof},
    events::EventKind,
    save,
};
fn run(w: &mut World, steps: Vec<Step>) {
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: w.designations[0].id,
            steps,
            cursor: 0,
            label: "floor".into(),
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
    let mut base = World::generate(48302, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.founding_site = p;
    base.meta.autoplan = false;
    base.meta.tick = 9601;

    let u = p.offset(0, 0, 1);
    base.grid.set(p.offset(1, 0, 0), Tile::solid(M::WOOD));
    let roof = Roof {
        material: M::WOOD,
        quality: 0.1,
        snow: 0.,
        built: 1,
    };
    base.roofs.insert(p, roof);
    let person = base.spawn_agent(Species::Person, p);
    base.rebuild_caches();
    base.ensure_nav();
    let mut bad = 0;
    for arm in [
        "exposed",
        "covered",
        "clear",
        "restored",
        "floor-only-shelter",
    ] {
        let mut w = base.clone();
        if arm != "exposed" {
            w.grid.set(u.offset(1, 0, 0), Tile::solid(M::WOOD));
            w.grid.set(u.offset(-1, 0, 0), Tile::floor(M::WOOD));
            w.grid.set(p.offset(-1, 0, 0), Tile::solid(M::WOOD));
            w.agents[0].pos = u.offset(-1, 0, 0);
            let d = settlement::make(&mut w, DesignationKind::BuildFloor(M::WOOD), u, 5);
            let site = d.id;
            w.designations.push(d);
            let item = w.create_item_of(
                K::Plank,
                M::OAK,
                1,
                ItemPlace::Ground(w.agents[0].pos),
                0.8,
                "test",
            );
            run(
                &mut w,
                vec![
                    Step::PickUp { item, count: 1 },
                    Step::DropAt {
                        to: u,
                        kind: K::Plank,
                        for_site: Some(site),
                    },
                    Step::Work {
                        designation: site,
                        station: None,
                    },
                ],
            );
            assert_eq!(w.grid.get(u).shape, Shape::Floor);
            assert!(w.roofs.contains_key(&p) && building::floor_supported(&w, u));
            w.agents[0].pos = p;
            w.agents[0].activity = Activity::Idle;
            if arm == "floor-only-shelter" {
                w.roofs.remove(&p);
            } else {
                w.roofs.insert(
                    u,
                    Roof {
                        quality: 1.,
                        ..roof
                    },
                );
            }
        }
        w.rebuild_caches();
        w.ensure_nav();
        w.weather.sky = if arm == "clear" {
            Sky::Clear
        } else {
            Sky::Snow
        };
        w.weather.temperature_c = -5.;
        w.events.drain();
        let mut fell = None;
        for hour in 1..=24 {
            w.meta.tick = (10 + hour) * hf_sim::time::TICKS_PER_HOUR + 41;
            building::step(&mut w);
            for e in &w.events.pending {
                if let EventKind::RoofFell {
                    at, hurt, because, ..
                } = &e.kind
                {
                    assert_eq!(*at, p);
                    assert_eq!(hurt, &[person]);
                    assert!(because.contains("snow"));
                    fell = Some(hour);
                }
            }
            w.events.drain();
            if hour == 10 {
                println!(
                    "{arm} h10 lower={:?} upper={:?}",
                    w.roofs.get(&p).map(|r| r.snow),
                    w.roofs.get(&u).map(|r| r.snow)
                );
                if arm == "restored" {
                    let bytes = save::encode(&save::snapshot::Snapshot::capture(&w)).unwrap();
                    w = save::decode(&bytes).unwrap().restore();
                    w.weather.sky = Sky::Snow;
                    w.weather.temperature_c = -5.;
                }
            }
        }
        let wounds = w.agents[0].body.wounds.len();
        let sheltered = building::roofed(&w, p);
        println!(
            "{arm} fell={fell:?} wounds={wounds} sheltered={sheltered} upper={:?}",
            w.roofs.get(&u).map(|r| r.snow)
        );
        if arm != "exposed" {
            assert_eq!(w.grid.get(u).shape, Shape::Floor);
        }
        match arm {
            "exposed" => assert_eq!((fell, wounds, sheltered), (Some(23), 1, false)),
            "clear" => assert_eq!((fell, wounds, sheltered), (None, 0, true)),
            _ => {
                if arm != "floor-only-shelter" {
                    assert_eq!(w.roofs[&u].snow, 24.);
                }
                if fell.is_some()
                    || wounds != 0
                    || !sheltered
                    || w.roofs.get(&p).is_some_and(|r| r.snow != 0.)
                {
                    bad += 1;
                }
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "covered snow or missing shelter");
    }
}
