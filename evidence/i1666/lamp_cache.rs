//! #1666. A real lamp job then burnout on full ticks, keeping a distant source.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind as K, ItemPlace},
    mind::{Activity, Known},
    structures::StructureKind::Lamp,
    systems::{fuel, movement, perceive::sight_radius, settlement, weather::Sky, work},
    time::TICKS_PER_HOUR as H,
    underground::{firelight_at, rebuild_lights},
    work::{planner, DesignationKind},
    world::{gen::GenParams, Material as M, Tile},
    World,
};
fn main() {
    let mut base = World::generate(1, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    base.meta.tick = 8 * H - 1;
    base.weather.sky = Sky::Clear;
    base.force_weather = Some(base.weather);
    let p = TilePos::new(30, 30, 0);
    let far = p.offset(15, 0, 0);
    let home = p.offset(-3, 0, 0);
    for x in -6..=17 {
        for y in -3..=3 {
            for z in -1..=1 {
                base.grid.set(
                    p.offset(x, y, z),
                    if z == 0 {
                        Tile::AIR
                    } else {
                        Tile::solid(M::GRANITE)
                    },
                );
            }
        }
    }
    base.place_structure(Lamp, far, M::WOOD, true);
    base.lamp_ticks.insert(base.structures[0].id, 6 * H);
    base.rebuild_caches();
    base.ensure_nav();
    base.step();
    base.step();
    assert_eq!(firelight_at(&base, far), 1.);
    assert_eq!(firelight_at(&base, p), 0.);
    let mut w = base.clone();
    w.place_structure(Lamp, p, M::WOOD, false);
    let id = w.structures.last().unwrap().id;
    let who = w.spawn_agent(Species::Person, home);
    let stick = w.create_item(K::Firewood, 1, ItemPlace::Ground(home), 0.6, "test");
    w.agents[0]
        .knowledge
        .note(Known::Item(stick), home, w.meta.tick, K::Firewood as u16);
    let d = settlement::make(&mut w, DesignationKind::FuelLamp(id), p, 6);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    let job = planner::plan_for(&w, who, &w.designations[0]).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 2000));
    w.agents[0].activity = Activity::Working { plan: job.plan };
    for _ in 0..400 {
        if work::run(&mut w, 0) {
            break;
        }
        movement::step(&mut w);
        w.meta.tick += 1;
        fuel::step(&mut w);
    }
    let mut observer = w.agents[0].clone();
    observer.pos = p;
    let read = |w: &World| (firelight_at(w, p), sight_radius(w, &observer, w.meta.tick));
    println!(
        "visit t={} before={:?} after={:?}",
        w.meta.tick,
        read(&base),
        read(&w)
    );
    assert_eq!(firelight_at(&w, p), 1.);
    w.agents.clear();
    w.designations.clear();
    w.rebuild_caches();
    let mut stale = 0;
    for arm in [
        "none",
        "active",
        "expired",
        "burned",
        "direct_add",
        "direct_remove",
    ] {
        let mut s = if matches!(arm, "none" | "direct_add") {
            base.clone()
        } else {
            w.clone()
        };
        s.meta.tick = w.meta.tick;
        match arm {
            "burned" => assert!(s.ignite(p, "test")),
            "expired" => {
                s.lamp_ticks.insert(id, 1);
            }
            "direct_add" => {
                s.place_structure(Lamp, p, M::WOOD, true);
                s.lamp_ticks.insert(s.structures.last().unwrap().id, 6 * H);
            }
            "direct_remove" => s.structures.retain(|a| a.id != id),
            _ => (),
        }
        let mut first = None;
        let mut ticks = 0;
        while s.meta.tick < 9 * H {
            s.step();
            assert_eq!(firelight_at(&s, far), 1.);
            if !s.fires.is_empty() {
                continue;
            }
            let lit = s
                .structures
                .iter()
                .any(|a| a.pos == p && a.active_on(&s.grid));
            if first.is_none() {
                first = Some((s.meta.tick, read(&s), lit));
            }
            if (firelight_at(&s, p) > 0.) != lit {
                ticks += 1;
            }
        }
        println!("{arm} first={first:?} mismatch={ticks} hour={:?}", read(&s));
        if arm == "burned" {
            assert!(s.scorched.contains_key(&p.offset(0, 0, -1)));
            stale = ticks;
        }
        if matches!(arm, "none" | "active" | "expired") {
            assert_eq!(ticks, 0);
        }
        let mut check = s.clone();
        rebuild_lights(&mut check);
        assert_eq!(read(&s), read(&check));
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(stale, 0);
    }
}
