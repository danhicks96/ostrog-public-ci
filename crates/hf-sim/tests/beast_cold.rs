//! #1608: a beast left out in severe cold loses warmth and is frostbitten; one in mild weather
//! or underground is not. The cold pass skipped every non-person, so a kept goat, a deer, a
//! bear, a duck, a crow and a hare stood at -41.5 C for two weeks and took nothing.

use hf_sim::agents::Species;
use hf_sim::body::WoundKind;
use hf_sim::ids::TilePos;
use hf_sim::systems::hazards;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const BEASTS: [Species; 6] = [
    Species::Goat,
    Species::Deer,
    Species::Bear,
    Species::Duck,
    Species::Crow,
    Species::Hare,
];

/// A flat meadow with one beast of each kind in the open and one more of each below ground, in
/// air at `air_c`; `hours` of the hourly cold pass. Returns (open, buried) agents by kind.
fn exposed(air_c: f32, hours: u64) -> Vec<(Species, f32, bool, bool, bool)> {
    let mut w = World::generate(2851, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.retain(|a| a.species == Species::Person);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 40 * 24 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let mut ids = Vec::new();
    for (k, s) in BEASTS.iter().enumerate() {
        let open = w.spawn_agent(*s, TilePos::new(10 + 3 * k as i32, 20, 2));
        let buried = w.spawn_agent(*s, TilePos::new(10 + 3 * k as i32, 40, 0));
        ids.push((*s, open, buried));
    }
    let mut weather = w.weather;
    weather.temperature_c = air_c;
    w.force_weather = Some(weather);
    for _ in 0..hours {
        w.weather.temperature_c = air_c;
        w.meta.tick += TICKS_PER_HOUR;
        hazards::cold_step(&mut w);
    }
    ids.iter()
        .map(|(s, open, buried)| {
            let a = w.agents.iter().find(|a| a.id == *open).unwrap();
            let b = w.agents.iter().find(|a| a.id == *buried).unwrap();
            let bitten = |x: &hf_sim::agents::Agent| {
                x.body
                    .wounds
                    .iter()
                    .any(|wd| wd.kind == WoundKind::Frostbite)
            };
            (
                *s,
                a.needs.warmth,
                bitten(a),
                b.needs.warmth >= 1.0,
                bitten(b),
            )
        })
        .collect()
}

#[test]
fn beasts_in_severe_cold_lose_warmth_and_are_frostbitten() {
    for (s, warmth, bitten, buried_warm, buried_bitten) in exposed(-41.5, 48) {
        assert!(warmth < 1.0, "{s:?} lost no warmth at -41.5");
        assert!(bitten, "{s:?} had no frostbite after two days at -41.5");
        assert!(
            buried_warm && !buried_bitten,
            "{s:?} underground was chilled"
        );
    }
}

#[test]
fn beasts_in_mild_weather_are_untouched() {
    for (s, warmth, bitten, ..) in exposed(13.5, 336) {
        assert_eq!(warmth, 1.0, "{s:?} chilled at 13.5");
        assert!(!bitten, "{s:?} frostbitten at 13.5");
    }
}

#[test]
fn an_ordinary_winter_cold_does_not_touch_them() {
    for (s, warmth, bitten, ..) in exposed(-8.0, 336) {
        assert_eq!(warmth, 1.0, "{s:?} chilled at -8");
        assert!(!bitten);
    }
}
