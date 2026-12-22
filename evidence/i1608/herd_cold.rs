//! #1608. Fixed occupants, same outside air, real exposure and hardening passes.
use hf_sim::{
    agents::Species as S,
    body::WoundKind,
    ids::TilePos as P,
    structures::StructureKind as K,
    systems::{hazards, weather::Sky},
    thermal,
    time::TICKS_PER_HOUR as H,
    world::{gen::GenParams, Material as M},
    World,
};
fn main() {
    let mut b = World::generate(2851, GenParams::small());
    b.flatten(0, 0, 64, 64, 1);
    b.plants.clear();
    b.meta.founding_site = P::new(14, 14, 2);
    let cid = b.found_community(b.meta.founding_site);
    let p = P::new(30, 30, 2);
    let mut goat = vec![];
    for s in [
        S::Person,
        S::Goat,
        S::Deer,
        S::Bear,
        S::Duck,
        S::Crow,
        S::Hare,
    ] {
        let mut base = b.clone();
        base.spawn_agent(s, p);
        let a = &mut base.agents[0];
        a.needs.warmth = 1.;
        a.clothes_wear = 0.;
        if s == S::Goat {
            a.kept = Some(cid);
        }
        if s == S::Hare {
            a.born = 0;
        }
        for arm in ["open", "roofed, no hearth", "hearth", "mild"] {
            let mut w = base.clone();
            if matches!(arm, "roofed, no hearth" | "hearth") {
                w.build_house(28, 28, 5, 5, 1, M::STONE_BLOCK, M::WOOD);
                w.place_structure(K::Hearth, p.offset(1, 0, 0), M::STONE_BLOCK, true);
                w.structures.last_mut().unwrap().active = arm == "hearth";
            }
            w.rebuild_caches();
            w.ensure_nav();
            w.weather.sky = Sky::Clear;
            w.weather.temperature_c = if arm == "mild" { 15. } else { -40. };
            assert_eq!(
                hazards::warmth_bucket(&w, p),
                if arm == "mild" { "open" } else { arm }
            );
            let mut low = 1f32;
            let mut frost = None;
            let mut death = None;
            for h in 1..=336 {
                w.meta.tick = (h - 1) * H + 300;
                hazards::cold_step(&mut w);
                w.meta.tick = (h - 1) * H + 555;
                thermal::step(&mut w);
                let a = &w.agents[0];
                low = low.min(a.needs.warmth);
                if frost.is_none() && a.body.wounds.iter().any(|x| x.kind == WoundKind::Frostbite) {
                    frost = Some(h);
                }
                if !a.alive {
                    death = Some(h);
                    break;
                }
            }
            let a = &w.agents[0];
            println!("{s:?} {arm} air={} comfort={:?} min={low} frost={frost:?} died={death:?} wounds={}",w.temp_at(p),a.species_def().climate.comfort_c,a.body.wounds.len());
            if s == S::Person && arm == "open" {
                assert!(frost.is_some() && death.is_some());
            }
            if arm == "mild" || arm == "hearth" {
                assert!(a.alive && a.body.wounds.is_empty());
            }
            if s == S::Goat {
                goat.push(low);
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert!(
            goat[0] < goat[2] && goat[0] < goat[3],
            "no kept goat exposure contrast: {goat:?}"
        );
    }
}
