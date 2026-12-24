//! #1631: surface rain does not rot food it cannot fall on. Food under a ceiling of rock higher
//! up its column, and food carried by someone standing there, ages as in dry weather; food in the
//! open, under no ceiling or carried on the surface still rots faster in rain, and a shaft that
//! opens to the sky has no ceiling to be under.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::systems::weather::Sky;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const OPEN: TilePos = TilePos { x: 10, y: 10, z: 2 };
const CAVERN: TilePos = TilePos { x: 20, y: 10, z: 2 };
const CELLAR: TilePos = TilePos { x: 30, y: 10, z: 2 };
const SHAFT: TilePos = TilePos { x: 40, y: 10, z: 2 };
const HOURS: u64 = 24;

fn flat(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.agents.retain(|a| a.species == Species::Person);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    // A tall cavern: rock two levels above the floor. A one-level cellar: rock directly above.
    w.grid
        .set(CAVERN.offset(0, 0, 2), Tile::solid(Material::GRANITE));
    w.grid
        .set(CELLAR.offset(0, 0, 1), Tile::solid(Material::GRANITE));
    // A shaft: rock over every neighbouring column, none over its own.
    for (dx, dy) in [
        (-1, 0),
        (1, 0),
        (0, -1),
        (0, 1),
        (1, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
    ] {
        w.grid
            .set(SHAFT.offset(dx, dy, 2), Tile::solid(Material::GRANITE));
    }
    w.rebuild_caches();
    w
}

/// `HOURS` hourly spoilage steps at 15 degrees in the given sky; the rot of the one stack.
fn rot_after(mut w: World, sky: Sky) -> f32 {
    for _ in 0..HOURS {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 37;
        w.weather.temperature_c = 15.0;
        w.weather.sky = sky;
        hf_sim::systems::spoil::step(&mut w);
    }
    w.items[0].rot
}

fn on_ground(seed: u64, at: TilePos) -> World {
    let mut w = flat(seed);
    w.create_item(ItemKind::Meal, 40, ItemPlace::Ground(at), 0.6, "test");
    w
}

fn carried_at(seed: u64, at: TilePos) -> World {
    let mut w = flat(seed);
    let who = w.spawn_agent(Species::Person, at);
    w.create_item(ItemKind::Meal, 40, ItemPlace::Carried(who), 0.6, "test");
    w
}

const SEEDS: [u64; 2] = [63101, 63102];

#[test]
fn rain_rots_open_ground_food_faster_than_a_dry_day() {
    for seed in SEEDS {
        let dry = rot_after(on_ground(seed, OPEN), Sky::Clear);
        let wet = rot_after(on_ground(seed, OPEN), Sky::Rain);
        assert!(
            dry > 0.0 && wet > dry * 1.4,
            "seed {seed}: dry {dry}, wet {wet}"
        );
    }
}

#[test]
fn food_under_a_tall_cavern_ceiling_rots_the_same_in_rain_as_dry() {
    for seed in SEEDS {
        let open_dry = rot_after(on_ground(seed, OPEN), Sky::Clear);
        let dry = rot_after(on_ground(seed, CAVERN), Sky::Clear);
        let wet = rot_after(on_ground(seed, CAVERN), Sky::Rain);
        assert_eq!(dry, wet, "seed {seed}: the rain does not reach it");
        assert_eq!(dry, open_dry, "seed {seed}: and it ages as it did");
    }
}

#[test]
fn food_carried_under_a_cavern_ceiling_rots_the_same_in_rain_as_dry() {
    for seed in SEEDS {
        let dry = rot_after(carried_at(seed, CAVERN), Sky::Clear);
        let wet = rot_after(carried_at(seed, CAVERN), Sky::Rain);
        assert!(dry > 0.0, "seed {seed}: carried food ages");
        assert_eq!(dry, wet, "seed {seed}");
    }
}

#[test]
fn food_carried_on_the_surface_still_takes_the_rain() {
    for seed in SEEDS {
        let dry = rot_after(carried_at(seed, OPEN), Sky::Clear);
        let wet = rot_after(carried_at(seed, OPEN), Sky::Rain);
        assert!(wet > dry * 1.4, "seed {seed}: dry {dry}, wet {wet}");
        let ground = rot_after(on_ground(seed, OPEN), Sky::Clear);
        assert_eq!(
            dry, ground,
            "seed {seed}: dry carried food ages as on open ground"
        );
    }
}

#[test]
fn a_one_level_cellar_keeps_its_slower_rot_in_both_weathers() {
    for seed in SEEDS {
        let open = rot_after(on_ground(seed, OPEN), Sky::Clear);
        let dry = rot_after(on_ground(seed, CELLAR), Sky::Clear);
        let wet = rot_after(on_ground(seed, CELLAR), Sky::Rain);
        assert_eq!(dry, wet, "seed {seed}");
        assert!(
            dry < open * 0.5,
            "seed {seed}: the cellar keeps it: {dry} against {open}"
        );
    }
}

#[test]
fn a_shaft_open_to_the_sky_is_not_a_ceiling() {
    for seed in SEEDS {
        let dry = rot_after(on_ground(seed, SHAFT), Sky::Clear);
        let wet = rot_after(on_ground(seed, SHAFT), Sky::Rain);
        assert!(wet > dry * 1.4, "seed {seed}: dry {dry}, wet {wet}");
        let carried_dry = rot_after(carried_at(seed, SHAFT), Sky::Clear);
        let carried_wet = rot_after(carried_at(seed, SHAFT), Sky::Rain);
        assert!(carried_wet > carried_dry * 1.4, "seed {seed}");
    }
}

/// #1954: a carrier standing under an intact built roof shares its cover from the rain. The
/// carried food ages at the ordinary rate in rain as in clear weather, not the rainy one; it does
/// not get the slower rate of food lying under the roof, and carried food in the open is as before.
#[test]
fn rain_does_not_rot_food_carried_under_a_built_roof_faster() {
    const ROOF: TilePos = TilePos { x: 50, y: 10, z: 2 };
    for seed in SEEDS {
        let roofed = |sky| {
            let mut w = carried_at(seed, ROOF);
            w.roofs.insert(
                ROOF,
                hf_sim::building::Roof {
                    material: Material::WOOD,
                    quality: 0.7,
                    built: 0,
                    snow: 0.0,
                },
            );
            rot_after(w, sky)
        };
        let (clear, rain) = (roofed(Sky::Clear), roofed(Sky::Rain));
        assert!(
            (clear - rain).abs() < 1e-6,
            "seed {seed}: {clear} clear, {rain} rain"
        );
        let open_clear = rot_after(carried_at(seed, OPEN), Sky::Clear);
        assert!(
            (clear - open_clear).abs() < 1e-6,
            "ordinary carried rate, not storage"
        );
        let open_rain = rot_after(carried_at(seed, OPEN), Sky::Rain);
        assert!(
            open_rain > open_clear + 0.05,
            "open air still rots faster in rain"
        );
    }
}
