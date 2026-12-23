//! #1625: a roof beneath a finished upper floor is not out in the snow. The floor over it takes
//! the weather, so the lower roof gains no snow load, and its occupant is not hurt by a collapse
//! the snow never caused; the exposed roof above, and a roof with nothing over it, fall as before.

use hf_sim::agents::Species;
use hf_sim::building::Roof;
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::systems::weather::Sky;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const LOWER: TilePos = TilePos { x: 20, y: 20, z: 2 };
const UPPER: TilePos = TilePos { x: 20, y: 20, z: 3 };

fn roof(quality: f32, snow: f32) -> Roof {
    Roof {
        material: Material::WOOD,
        quality,
        built: 0,
        snow,
    }
}

/// A flat meadow with a wall beside the tile, a lower roof of `lower` quality over a person, and,
/// if `floor`, a supported finished floor above it with a roof of `upper` quality on top.
fn house(seed: u64, lower: f32, floor: Option<f32>) -> (World, hf_sim::ids::AgentId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.retain(|a| a.species == Species::Person);
    w.grid
        .set(LOWER.offset(1, 0, 0), Tile::solid(Material::WOOD));
    w.roofs.insert(LOWER, roof(lower, 0.0));
    if let Some(upper) = floor {
        w.grid
            .set(LOWER.offset(1, 0, 1), Tile::solid(Material::WOOD));
        w.grid.set(
            UPPER,
            Tile {
                material: Material::WOOD,
                shape: Shape::Floor,
                flags: TileFlags::NONE,
            },
        );
        w.roofs.insert(UPPER, roof(upper, 0.0));
        assert!(hf_sim::building::floor_supported(&w, UPPER));
    }
    w.rebuild_caches();
    let who = w.spawn_agent(Species::Person, LOWER);
    (w, who)
}

/// Hourly steps of the building system in the given weather; every roof fall: (where, why, hurt).
fn hours(w: &mut World, n: u64, sky: Sky) -> Vec<(TilePos, String, Vec<hf_sim::ids::AgentId>)> {
    w.weather.sky = sky;
    w.weather.temperature_c = -5.0;
    let base = 3 * TICKS_PER_DAY + 9 * TICKS_PER_HOUR + 41;
    let mut out = Vec::new();
    for h in 0..n {
        w.meta.tick = base + h * TICKS_PER_HOUR;
        w.events.pending.clear();
        hf_sim::building::step(w);
        for e in &w.events.pending {
            if let EventKind::RoofFell {
                at, because, hurt, ..
            } = &e.kind
            {
                out.push((*at, because.clone(), hurt.clone()));
            }
        }
    }
    out
}

fn wounds(w: &World, who: hf_sim::ids::AgentId) -> usize {
    w.agents
        .iter()
        .find(|a| a.id == who)
        .unwrap()
        .body
        .wounds
        .len()
}

const SEEDS: [u64; 2] = [62501, 62502];

#[test]
fn a_roof_under_a_finished_floor_takes_no_snow_and_does_not_fall() {
    for seed in SEEDS {
        let (mut w, who) = house(seed, 0.1, Some(1.0));
        let falls = hours(&mut w, 30, Sky::Snow);
        assert!(falls.is_empty(), "seed {seed}: {falls:?}");
        assert_eq!(w.roofs[&LOWER].snow, 0.0, "seed {seed}");
        assert!(
            w.roofs[&UPPER].snow > 20.0,
            "seed {seed}: the exposed roof carries it"
        );
        assert_eq!(wounds(&w, who), 0, "seed {seed}: nobody was hurt");
        assert!(hf_sim::building::roofed(&w, LOWER), "seed {seed}");
    }
}

#[test]
fn a_roof_with_nothing_over_it_still_gives_way_under_the_same_snow() {
    for seed in SEEDS {
        let (mut w, who) = house(seed, 0.1, None);
        let falls = hours(&mut w, 30, Sky::Snow);
        assert_eq!(falls.len(), 1, "seed {seed}: {falls:?}");
        assert_eq!(falls[0].0, LOWER, "seed {seed}");
        assert!(falls[0].1.contains("snow"), "seed {seed}: {:?}", falls[0].1);
        assert!(
            falls[0].2.contains(&who),
            "seed {seed}: the occupant is hurt"
        );
        assert!(!hf_sim::building::roofed(&w, LOWER), "seed {seed}");
    }
}

#[test]
fn the_exposed_roof_over_a_floor_still_gives_way_and_the_lower_one_stays() {
    for seed in SEEDS {
        let (mut w, who) = house(seed, 1.0, Some(0.1));
        let falls = hours(&mut w, 30, Sky::Snow);
        assert_eq!(falls.len(), 1, "seed {seed}: {falls:?}");
        assert_eq!(falls[0].0, UPPER, "seed {seed}");
        assert!(falls[0].1.contains("snow"), "seed {seed}: {:?}", falls[0].1);
        assert!(
            w.roofs.contains_key(&LOWER),
            "seed {seed}: the lower roof stands"
        );
        assert_eq!(wounds(&w, who), 0, "seed {seed}: the one below is not hurt");
    }
}

#[test]
fn a_floor_built_over_a_snowy_roof_clears_its_load() {
    // Snow already lying on a roof when a floor goes over it, or in a world saved before the
    // floor took the weather, is no load: the first hour does not bring the roof down on the
    // person below. Without a floor the same load does.
    for seed in SEEDS {
        let (mut w, who) = house(seed, 0.1, Some(1.0));
        w.roofs.get_mut(&LOWER).unwrap().snow = 1000.0;
        let falls = hours(&mut w, 1, Sky::Clear);
        assert!(falls.is_empty(), "seed {seed}: {falls:?}");
        assert_eq!(w.roofs[&LOWER].snow, 0.0, "seed {seed}");
        assert_eq!(wounds(&w, who), 0, "seed {seed}");

        let (mut w, _) = house(seed, 0.1, None);
        w.roofs.get_mut(&LOWER).unwrap().snow = 1000.0;
        let falls = hours(&mut w, 1, Sky::Clear);
        assert_eq!(falls.len(), 1, "seed {seed}: {falls:?}");
    }
}

#[test]
fn a_covered_roof_in_clear_weather_stands_and_the_exposed_one_melts_as_before() {
    for seed in SEEDS {
        let (mut w, _) = house(seed, 0.1, Some(1.0));
        w.roofs.get_mut(&UPPER).unwrap().snow = 10.0;
        let falls = hours(&mut w, 8, Sky::Clear);
        assert!(falls.is_empty(), "seed {seed}: {falls:?}");
        assert_eq!(w.roofs[&LOWER].snow, 0.0, "seed {seed}");
        assert!(
            w.roofs[&UPPER].snow < 10.0 && w.roofs[&UPPER].snow >= 0.0,
            "seed {seed}: the exposed roof settles as it did"
        );
    }
}
