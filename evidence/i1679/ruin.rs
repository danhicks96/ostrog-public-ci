//! #1679. One full spoil tick followed by the same hourly pass in isolation.
use hf_sim::{
    ids::TilePos,
    items::{ItemKind as I, ItemPlace},
    structures::StructureKind as K,
    systems::{spoil, weather::Sky},
    time::TICKS_PER_HOUR as H,
    world::{gen::GenParams, Material},
    World,
};
fn main() {
    let mut base = World::generate(7421, GenParams::small());
    base.flatten(2, 2, 60, 60, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(30, 30, 2);
    base.meta.founding_site = p;
    base.rebuild_caches();
    base.ensure_nav();
    base.weather.sky = Sky::Clear;
    base.weather.temperature_c += 18.5 - base.temp_at(p);
    base.force_weather = Some(base.weather);
    base.drop_item(I::RawMeat, 40, p);
    base.meta.tick = 36;
    let mut mismatches = 0;
    for kind in [K::Barrel, K::Chest, K::Crate] {
        let mut curves = vec![];
        for arm in [
            "open",
            "unfinished",
            "sound",
            "ruined",
            "neighbor",
            "ruin+pot",
        ] {
            let mut w = base.clone();
            if arm != "open" {
                w.place_structure(
                    kind,
                    if arm == "neighbor" {
                        p.offset(1, 0, 0)
                    } else {
                        p
                    },
                    Material::WOOD,
                    true,
                );
                let s = w.structures.last_mut().unwrap();
                if arm == "unfinished" {
                    s.progress = 0.99;
                }
                if arm.starts_with("ruin") {
                    s.condition = 0.;
                }
                if arm == "ruin+pot" {
                    w.drop_item(I::Vessel, 1, p);
                }
            }
            let mut curve = vec![];
            for h in 0..600 {
                if h == 0 {
                    w.step();
                } else {
                    w.meta.tick = 37 + h * H;
                    spoil::step(&mut w);
                }
                assert_eq!(w.temp_at(p), 18.5);
                let obs = w
                    .items
                    .iter()
                    .find(|i| {
                        i.kind == I::RawMeat && matches!(i.place,ItemPlace::Ground(q) if q==p)
                    })
                    .map_or((0, 0.), |i| (i.count, i.rot));
                curve.push(obs);
            }
            let first = curve.iter().position(|o| o.0 < 40).unwrap() + 1;
            println!(
                "{kind:?} {arm} first_tick_rot={:.8} first_loss={first} h480={} h600={}",
                curve[0].1, curve[479].0, curve[599].0
            );
            curves.push(curve);
        }
        assert_eq!(curves[0], curves[1]);
        assert_eq!(curves[0], curves[4]);
        assert_ne!(curves[0], curves[2]);
        assert_eq!(curves[2], curves[5]);
        if curves[3] != curves[0] {
            mismatches += 1;
            assert_eq!(curves[2], curves[3]);
        }
    }
    println!("ruined differs from open {mismatches}/3");
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(mismatches, 0);
    }
}
