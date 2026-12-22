//! #1635. Force surface weather while holding both fire tiles fixed, plus a separate snow-cover check.
use hf_sim::{
    building::roofed,
    cover::snow_lies,
    ids::TilePos,
    systems::{hazards, weather::Sky},
    time::TICKS_PER_DAY as D,
    world::{gen::GenParams, Material as M, Shape, Tile},
    World,
};
fn main() {
    let mut b = World::generate(7, GenParams::small());
    b.flatten(0, 0, 64, 64, 1);
    b.plants.clear();
    b.meta.founding_site = TilePos::new(12, 12, 2);
    b.weather.temperature_c = 10.;
    let mut failures = 0;
    let mut spread_count = 0;
    for start in (0..=6000u64).step_by(1200) {
        let mut results = vec![];
        for z in [2, -4] {
            let p = TilePos::new(30, 30, z);
            let q = p.offset(1, 0, 0);
            for (sky, douse) in [(Sky::Clear, false), (Sky::Rain, false), (Sky::Clear, true)] {
                let mut w = b.clone();
                w.weather.sky = sky;
                w.meta.tick = start;
                if z < 0 {
                    for x in -2..=2 {
                        for y in -2..=2 {
                            w.grid.set(p.offset(x, y, 0), Tile::AIR);
                        }
                    }
                }
                for t in [p, q] {
                    w.grid.set(t, Tile::solid(M::WOOD));
                    assert_eq!(roofed(&w, t), z < 0);
                    assert_eq!(hazards::fuel_at(&w, t), 1000);
                }
                w.rebuild_caches();
                w.weather = b.weather;
                w.weather.sky = sky;
                assert!(w.ignite(p, "test"));
                if douse {
                    assert!(w.extinguish(p));
                }
                let mut spread = None;
                for dt in (40..=2000).step_by(40) {
                    w.meta.tick = start + dt;
                    hazards::step(&mut w);
                    if w.fires.iter().any(|f| f.pos == q) && spread.is_none() {
                        spread = Some(dt);
                    }
                }
                let out = w
                    .scorched
                    .get(&p.offset(0, 0, -1))
                    .copied()
                    .map(|t| t - start);
                let wall = w.grid.get(p).shape == Shape::Wall;
                println!("start={start} z={z} {sky:?} douse={douse} out={out:?} spread={spread:?} intact={wall}");
                assert_eq!(wall, douse);
                assert_eq!(out.is_none(), douse);
                results.push((out, spread));
            }
        }
        assert!(results[1].1.is_none() && results[0].0 > results[1].0);
        assert_eq!(results[2], (None, None));
        assert_eq!(results[5], (None, None));
        failures += usize::from(results[4] != results[3]);
        spread_count += usize::from(results[0].1.is_some());
    }
    assert!(spread_count > 0);
    let mut b = World::generate(
        7423,
        GenParams {
            z_min: -18,
            ..GenParams::small()
        },
    );
    b.flatten(0, 0, 64, 64, 1);
    b.plants.clear();
    b.meta.founding_site = TilePos::new(12, 12, 2);
    b.weather.temperature_c = 0.;
    b.weather.sky = Sky::Clear;
    let p = TilePos::new(30, 30, -14);
    let mut bad = 0;
    for day in [6, 16] {
        for h in [1, 2] {
            let mut w = b.clone();
            w.meta.tick = day * D;
            w.grid.set(p.offset(0, 0, -1), Tile::solid(M::MOSS));
            for dz in 0..h {
                w.grid.set(p.offset(0, 0, dz), Tile::AIR);
            }
            w.rebuild_caches();
            w.weather = b.weather;
            let snow = snow_lies(&w, p.offset(0, 0, -1));
            let fuel = hazards::fuel_at(&w, p);
            println!(
                "day={day} height={h} temp={} snow={snow} fuel={fuel}",
                w.temp_at(p)
            );
            assert_eq!(w.temp_at(p), 22.5);
            bad += usize::from(snow || fuel != 300);
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!((failures, bad), (0, 0), "sealed precipitation leak");
    }
}
