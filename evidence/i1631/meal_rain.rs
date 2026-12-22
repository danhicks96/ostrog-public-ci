//! #1631. Equal elevation and temperature. Vary only overhead rock, placement and surface rain.
use hf_sim::{
    agents::Species,
    building::roofed,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    systems::{spoil, weather::Sky},
    time::TICKS_PER_HOUR as H,
    world::{gen::GenParams, Material, Shape, Tile},
    World,
};
fn main() {
    let mut b = World::generate(3162, GenParams::small());
    b.flatten(0, 0, 64, 64, 1);
    b.plants.clear();
    b.meta.founding_site = TilePos::new(12, 12, 2);
    b.flatten(24, 24, 12, 12, 0);
    let p = TilePos::new(30, 30, 1);
    let who = b.spawn_agent(Species::Person, p);
    let mut bad = 0;
    for site in ["surface", "cellar", "cave", "shaft"] {
        let mut base = b.clone();
        if site != "surface" {
            for x in -3i32..=3 {
                for y in -3i32..=3 {
                    for dz in 0..=3 {
                        if (x.abs() == 3
                            || y.abs() == 3
                            || dz >= if site == "cellar" { 1 } else { 2 })
                            && !(site == "shaft" && x == 0 && y == 0)
                        {
                            base.grid
                                .set(p.offset(x, y, dz), Tile::solid(Material::GRANITE));
                        }
                    }
                }
            }
        }
        base.rebuild_caches();
        base.ensure_nav();
        let sealed = matches!(site, "cellar" | "cave");
        let rock = (p.z + 1..=base.grid.z_max)
            .any(|z| base.grid.get(TilePos::new(p.x, p.y, z)).shape == Shape::Wall);
        assert_eq!(rock, sealed);
        assert_eq!(roofed(&base, p), site == "cellar");
        for carried in [false, true] {
            let mut readings = vec![];
            for sky in [Sky::Clear, Sky::Rain] {
                let mut w = base.clone();
                w.weather.sky = sky;
                w.weather.temperature_c = 15.;
                assert_eq!(w.temp_at(p), 15.0);
                let place = if carried {
                    ItemPlace::Carried(who)
                } else {
                    ItemPlace::Ground(p)
                };
                let meal = w.create_item(ItemKind::Meal, 4, place, 0.5, "test");
                for h in 0..48 {
                    w.meta.tick = h * H + 37;
                    spoil::step(&mut w);
                }
                let it = w.items.iter().find(|i| i.id == meal).unwrap();
                assert_eq!(it.count, 4);
                assert_eq!(it.place, place);
                readings.push(it.rot);
            }
            let [dry, wet] = [readings[0], readings[1]];
            println!("{site} carried={carried} dry={dry:.3} wet={wet:.3}");
            assert!(dry > 0.);
            if sealed {
                bad += usize::from((dry - wet).abs() > 1e-5);
            } else {
                assert!((wet - 1.5 * dry).abs() < 1e-5);
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "rain below solid rock");
    }
}
