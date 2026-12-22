//! #1680. Warmth on dry ground at the real hourly cold tick.
use hf_sim::{
    agents::Species,
    building::Roof,
    ids::TilePos,
    structures::StructureKind as K,
    systems::{hazards, weather::Sky},
    time::TICKS_PER_HOUR as H,
    world::{gen::GenParams, Material as M, Tile, TileFlags},
    World,
};
fn main() {
    let mut failures = 0;
    let fire = TilePos::new(30, 30, 2);
    for (room, dist, block) in [
        (true, 2, false),
        (false, 2, false),
        (false, 4, false),
        (false, 2, true),
    ] {
        let p = fire.offset(dist, 0, 0);
        let mut base = World::generate(5604, GenParams::small());
        base.flatten(0, 0, 64, 64, 1);
        base.plants.clear();
        base.meta.founding_site = p;
        base.meta.autoplan = false;
        if room {
            for x in -2i32..=4 {
                for y in -2i32..=2 {
                    let q = fire.offset(x, y, 0);
                    if x == -2 || x == 4 || y.abs() == 2 {
                        base.grid.set(q, Tile::solid(M::STONE_BLOCK));
                        base.built_of.insert(q, M::STONE_BLOCK);
                    } else {
                        base.roofs.insert(
                            q,
                            Roof {
                                material: M::THATCH,
                                quality: 0.6,
                                built: 0,
                                snow: 0.,
                            },
                        );
                    }
                }
            }
        }
        if block {
            base.grid
                .set(fire.offset(1, 0, 0), Tile::solid(M::STONE_BLOCK));
        }
        base.weather.sky = Sky::Clear;
        base.weather.temperature_c += -20. - base.temp_at(p);
        base.force_weather = Some(base.weather);
        let t = 22 * H + 299;
        base.meta.tick = t;
        base.place_structure(K::Hearth, fire, M::STONE_BLOCK, true);
        base.place_structure(K::Lamp, fire, M::WOOD, true);
        base.lamp_ticks.insert(base.structures[1].id, 10 * H);
        base.rebuild_caches();
        base.ensure_nav();
        let dry = base.grid.get(fire);
        let mut wet = dry;
        wet.flags.0 |= TileFlags::WATER | TileFlags::FULL;
        for case in ["dry", "wet", "unlit", "expired", "drained"] {
            let mut w = base.clone();
            if case == "unlit" {
                w.structures[0].active = false;
            }
            let end = t + if case == "expired" { 2 * H } else { 6 * H };
            w.heat_until.insert(w.structures[0].id, end);
            if matches!(case, "wet" | "drained") {
                w.grid.set(fire, wet);
            }
            for _ in 0..4 * H {
                w.step();
            }
            if case == "drained" {
                assert!(w.grid.over_head(fire));
                w.grid.set(fire, dry);
            }
            w.spawn_agent(Species::Person, p);
            let a = w.agents.last_mut().unwrap();
            a.needs.warmth = 0.5;
            a.wet = 0.8;
            a.clothes_wear = 1.;
            a.hardened = 0.;
            let mut fixed = w.clone();
            hazards::cold_step(&mut fixed);
            w.step();
            let a = w.agents.last().unwrap();
            assert_eq!(w.roofs.len(), if room { 15 } else { 0 });
            assert_eq!(w.temp_at(p), -20.);
            assert!(w.fires.is_empty());
            assert_eq!(fixed.agents.last().unwrap().pos, p);
            assert_eq!(
                a.needs.warmth > 0.5,
                fixed.agents.last().unwrap().needs.warmth > 0.5
            );
            assert!(!w.grid.get(p).is_water());
            let bucket = hazards::warmth_bucket(&w, p);
            let active = w.structures[0].active;
            let usable = w.structures[0].active_on(&w.grid);
            let lamp = w.structures[1].active;
            assert_eq!(lamp, !matches!(case, "wet" | "drained"));
            assert_eq!(active, !matches!(case, "expired" | "unlit"));
            assert_eq!(usable, active && case != "wet");
            if case != "wet" {
                assert_eq!(a.needs.warmth > 0.5, active && !block && dist <= 3);
            }
            if room {
                assert_eq!(bucket == "hearth", a.needs.warmth > 0.5);
            }
            println!("room {room} dist {dist} wall {block} {case} active {active} usable {usable} lamp {lamp} bucket {bucket} warmth {:.5} wet {:.2}",a.needs.warmth,a.wet);
            if case == "wet" {
                assert!(w.grid.over_head(fire) && active && !usable && !lamp);
                if a.needs.warmth > 0.5 {
                    failures += 1;
                }
            }
        }
    }
    println!("submerged warmth gains {failures}");
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(failures, 0);
    }
}
