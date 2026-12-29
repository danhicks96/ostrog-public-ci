//! #1638: depth alone is not heat for thirst. The thirst rate rises by half above 25 C and doubles
//! above 30 C, reckoned where the person stands from the valley's reading and the lapse of 1.5 C
//! a level (`thermal::lapse_c`), and the lapse reads warmer by depth below the founding site's
//! ground. So someone six levels down a shaft, in mild 22 C weather, was "at 31 C" and drank twice
//! as fast as on the surface, while heat discomfort (`hazards`) leaves everyone below ground out
//! of it. Heat now dries only those above ground, so the two rules agree; the weather's heat and
//! the surface's height keep their effect.
//!
//! The staging is the issue's: seed 4242, an awake idle settler with a full thirst bar, the needs
//! step run for two hours with the valley reading held, the founding site's ground as the datum.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::systems::needs;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// The founding site, on flat ground at height 1.
const SITE: TilePos = TilePos::new(30, 30, 2);
/// A low floor six levels under the site's ground, and a plateau at the top of the grid.
const LOW: (i32, i32) = (52, 52);
const HIGH: (i32, i32) = (12, 12);

/// A meadow with the founding site at height 1, a pit-floor meadow at height -6 and a plateau one
/// level under the top of the grid, and the weather reading `valley_c`.
fn staged(valley_c: f32) -> World {
    let mut w = World::generate(4242, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.flatten(LOW.0, LOW.1, 6, 6, -6);
    let top = w.grid.z_max - 1;
    w.flatten(HIGH.0, HIGH.1, 6, 6, top);
    w.meta.tick = 2 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.meta.founding_site = SITE;
    w.rebuild_caches();
    w.weather.temperature_c = valley_c;
    w
}

/// How far an awake idle settler's thirst bar falls in two hours of the needs step, standing at
/// `at`, with the valley reading `valley_c`.
fn thirst_lost(valley_c: f32, at: impl Fn(&World) -> TilePos) -> f32 {
    let mut w = staged(valley_c);
    let pos = at(&w);
    let id = w.spawn_agent(Species::Person, pos);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let a = &mut w.agents[i];
    a.pos = pos;
    a.from = pos;
    a.activity = Activity::Idle;
    a.needs.thirst = 1.0;
    a.needs.hunger = 1.0;
    a.needs.rest = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    let before = w.agents[i].needs.thirst;
    for _ in 0..2 * TICKS_PER_HOUR {
        w.meta.tick += 1;
        w.weather.temperature_c = valley_c;
        needs::step(&mut w);
    }
    before - w.agents[i].needs.thirst
}

/// The founding site's ground is the datum (height 1), so the surface is one level above it and
/// `levels` below the datum is a tile that many levels under the site's ground.
fn site_at(levels_above_ground: i32) -> impl Fn(&World) -> TilePos {
    move |w| {
        let g = w.grid.ground_z(SITE.x, SITE.y);
        TilePos::new(SITE.x, SITE.y, g + levels_above_ground)
    }
}

const MILD_TWO_HOURS: f32 = 0.5;

#[test]
fn the_staging_reads_as_issue_1638_did() {
    let w = staged(22.0);
    let base = w.grid.ground_z(SITE.x, SITE.y);
    assert_eq!(base, 1);
    assert_eq!(w.grid.ground_z(LOW.0, LOW.1), -6);
    let plateau = w.grid.ground_z(HIGH.0, HIGH.1);
    assert_eq!(plateau, w.grid.z_max - 1);
    // Standing on it the lapse takes at least 7.5 C off the valley reading, enough to bring a
    // 30 C valley under the 25 C threshold.
    assert!(plateau + 1 - base >= 5, "{plateau}");
    let at = |z: i32| hf_sim::thermal::lapse_c(22.0, base, z);
    // The surface reads 20.5 C; six levels under the ground 31.0 C; fifteen under 44.5 C.
    assert!((at(base + 1) - 20.5).abs() < 1e-3);
    assert!((at(base - 6) - 31.0).abs() < 1e-3);
    assert!((at(base - 15) - 44.5).abs() < 1e-3);
    // A mild surface hour and a hot one, as the issue's table has them.
    assert!((thirst_lost(22.0, site_at(1)) - MILD_TWO_HOURS).abs() < 1e-3);
    assert!((thirst_lost(33.0, site_at(1)) - 2.0 * MILD_TWO_HOURS).abs() < 1e-3);
}

#[test]
fn depth_alone_does_not_double_the_thirst_in_mild_weather() {
    let surface = thirst_lost(22.0, site_at(1));
    for levels_under_the_ground in [0, 1, 6, 15] {
        let lost = thirst_lost(22.0, site_at(-levels_under_the_ground));
        assert!(
            (lost - surface).abs() < 1e-3,
            "{levels_under_the_ground} levels under the ground: {lost}, the surface's {surface}"
        );
    }
}

#[test]
fn depth_alone_does_not_dry_a_body_faster_in_cooler_weather_either() {
    // The issue's 12 C arm: the deepest tile read 34.5 C and crossed the double threshold.
    let surface = thirst_lost(12.0, site_at(1));
    for levels_under_the_ground in [6, 15] {
        let lost = thirst_lost(12.0, site_at(-levels_under_the_ground));
        assert!(
            (lost - surface).abs() < 1e-3,
            "{levels_under_the_ground}: {lost} vs {surface}"
        );
    }
}

#[test]
fn a_hot_day_on_the_surface_still_dries_a_body_faster() {
    let mild = thirst_lost(22.0, site_at(1));
    let hot = thirst_lost(33.0, site_at(1));
    assert!(hot > mild * 1.9, "doubled above 30 C: {hot} vs {mild}");
    let warm = thirst_lost(27.0, site_at(1));
    assert!(
        warm > mild * 1.4 && warm < hot,
        "half as fast again above 25 C: {warm}"
    );
}

#[test]
fn heat_in_the_weather_does_not_reach_someone_below_ground() {
    // As heat discomfort does not (`hazards`): a heat wave at the surface is not one in a mine.
    let mild = thirst_lost(22.0, site_at(1));
    for levels_under_the_ground in [1, 6, 15] {
        let lost = thirst_lost(33.0, site_at(-levels_under_the_ground));
        assert!(
            (lost - mild).abs() < 1e-3,
            "{levels_under_the_ground} under in a heat wave: {lost} vs {mild}"
        );
    }
}

#[test]
fn cold_weather_keeps_its_own_effect() {
    // Cold does not dry a body faster, on the surface or below it.
    let mild = thirst_lost(22.0, site_at(1));
    assert!((thirst_lost(-5.0, site_at(1)) - mild).abs() < 1e-3);
    assert!((thirst_lost(-5.0, site_at(-6)) - mild).abs() < 1e-3);
}

#[test]
fn a_surface_far_below_the_founding_site_is_still_hotter_by_the_lapse() {
    // Altitude keeps its effect: the pit-floor meadow is a surface (its ground is at height -6,
    // seven levels under the site's), where the lapse reads 31.0 C in 22 C weather; it is not
    // "below ground", so the heat counts.
    let mild = thirst_lost(22.0, site_at(1));
    let on_the_pit_floor = thirst_lost(22.0, |w| {
        let g = w.grid.ground_z(LOW.0, LOW.1);
        TilePos::new(LOW.0, LOW.1, g + 1)
    });
    assert!(
        on_the_pit_floor > mild * 1.9,
        "doubled on a low surface: {on_the_pit_floor} vs {mild}"
    );
}

#[test]
fn a_plateau_is_cooler_than_the_valley_by_the_lapse() {
    // And a height still tempers the heat: a 30 C valley dries a body half as fast again on the
    // floor (28.5 C there), but reads under 25 C on the plateau, where it does not.
    let mild = thirst_lost(22.0, site_at(1));
    let on_the_floor = thirst_lost(30.0, site_at(1));
    assert!(on_the_floor > mild * 1.4, "{on_the_floor} vs {mild}");
    let on_the_plateau = thirst_lost(30.0, |w| {
        let g = w.grid.ground_z(HIGH.0, HIGH.1);
        TilePos::new(HIGH.0, HIGH.1, g + 1)
    });
    assert!(
        (on_the_plateau - mild).abs() < 1e-3,
        "{on_the_plateau} vs {mild}"
    );
}

/// Two hours' thirst lost by someone six levels down at the founding column, with a lit hearth
/// two tiles off if `fire`, in the mild 22 C weather.
fn down_a_shaft(fire: bool) -> f32 {
    let mut w = staged(22.0);
    let g = w.grid.ground_z(SITE.x, SITE.y);
    let pos = TilePos::new(SITE.x, SITE.y, g - 6);
    // A short tunnel through the rock at that depth, open to its air along its length.
    for dx in 0..=3 {
        w.grid.set(pos.offset(dx, 0, 0), hf_sim::world::Tile::AIR);
    }
    if fire {
        w.place_structure(
            hf_sim::structures::StructureKind::Hearth,
            pos.offset(2, 0, 0),
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
    }
    w.rebuild_caches();
    let id = w.spawn_agent(Species::Person, pos);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let a = &mut w.agents[i];
    a.pos = pos;
    a.from = pos;
    a.activity = Activity::Idle;
    a.needs.thirst = 1.0;
    a.needs.hunger = 1.0;
    a.needs.rest = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    let before = a.needs.thirst;
    for _ in 0..2 * TICKS_PER_HOUR {
        w.meta.tick += 1;
        w.weather.temperature_c = 22.0;
        needs::step(&mut w);
    }
    before - w.agents[i].needs.thirst
}

#[test]
fn somebody_by_a_lit_fire_below_ground_dries_faster_than_one_in_a_cold_tunnel() {
    let cold = down_a_shaft(false);
    let warm = down_a_shaft(true);
    assert!(
        (cold - MILD_TWO_HOURS).abs() < 0.05,
        "the cold tunnel is the surface rate: {cold}"
    );
    assert!(
        warm > cold * 1.2,
        "a real fire dries a body: {warm} vs {cold}"
    );
}
