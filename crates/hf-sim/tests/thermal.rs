//! #346: frost in the fields, hardening to the cold, and the even air below ground.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn cold_world() -> (World, usize) {
    let mut w = World::generate(3461, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.temperature_c = -12.0;
    w.weather = wx;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    (w, i)
}

#[test]
fn a_killing_frost_takes_the_growing_crop() {
    let (mut w, _) = cold_world();
    let at = w.grid.surface(35, 35);
    w.communities[0].field_tiles.push(at);
    w.plants.push(hf_sim::plants::Plant {
        pos: at,
        kind: hf_sim::plants::PlantKind::Grain,
        growth: 0.5,
        variant: 0,
        fruit: 0.0,
        alive: true,
    });
    // An early frost: an autumn night by the territory's calendar.
    let day = (0..40u64)
        .find(|&d| {
            w.meta.tick = w.meta.epoch + d * TICKS_PER_DAY;
            w.calendar().season == hf_sim::time::Season::Autumn
        })
        .unwrap();
    w.meta.tick = w.meta.epoch + day * TICKS_PER_DAY + 4 * TICKS_PER_HOUR + 555;
    hf_sim::thermal::step(&mut w);
    assert!(!w.plants.last().unwrap().alive);
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Frosted { .. })));
}

/// #268: the lapse is the simulation's one temperature rule, not only a warmth-drain detail.
#[test]
fn high_ground_frosts_before_the_low_ground() {
    let mut w = World::generate(2681, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    let _ = ids;
    w.meta.autoplan = false;
    // A plateau eight levels above the founding ground, inside the flattened field.
    w.flatten(38, 38, 8, 8, 9);
    w.rebuild_caches();
    // Above the killing frost at the datum, below it on the plateau.
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.temperature_c = -3.0;
    w.weather = wx;
    let low = w.grid.surface(20, 20);
    let high = w.grid.surface(40, 40);
    assert!(low.z < high.z);
    assert!(
        w.temp_at(low) >= hf_sim::thermal::KILLING_FROST,
        "the low ground is above the frost: {}",
        w.temp_at(low)
    );
    assert!(
        w.temp_at(high) < hf_sim::thermal::KILLING_FROST,
        "the plateau is under it: {}",
        w.temp_at(high)
    );
    for at in [low, high] {
        w.communities[0].field_tiles.push(at);
        w.plants.push(hf_sim::plants::Plant {
            pos: at,
            kind: hf_sim::plants::PlantKind::Grain,
            growth: 0.5,
            variant: 0,
            fruit: 0.0,
            alive: true,
        });
    }
    // An early frost: an autumn night by the territory's calendar.
    let day = (0..40u64)
        .find(|&d| {
            w.meta.tick = w.meta.epoch + d * TICKS_PER_DAY;
            w.calendar().season == hf_sim::time::Season::Autumn
        })
        .unwrap();
    w.meta.tick = w.meta.epoch + day * TICKS_PER_DAY + 4 * TICKS_PER_HOUR + 555;
    hf_sim::thermal::step(&mut w);
    assert!(
        w.plants.iter().find(|p| p.pos == low).unwrap().alive,
        "the low ground's crop stands"
    );
    assert!(
        !w.plants.iter().find(|p| p.pos == high).unwrap().alive,
        "the plateau's crop is frosted"
    );
}

#[test]
fn a_dug_cellar_reads_warmer_than_the_winter_surface() {
    let (w, _) = cold_world();
    let surface = w.grid.surface(30, 30);
    let cellar = surface.offset(0, 0, -3);
    assert!(
        w.temp_at(cellar) > w.temp_at(surface),
        "three levels down reads warmer: {} vs {}",
        w.temp_at(cellar),
        w.temp_at(surface)
    );
    assert!(
        (w.temp_at(cellar) - w.temp_at(surface) - 3.0 * hf_sim::thermal::LAPSE_C_PER_LEVEL).abs()
            < 1e-4,
        "the difference is exactly three levels of lapse"
    );
}

#[test]
fn a_winter_out_in_the_cold_hardens_them() {
    let (mut w, i) = cold_world();
    w.agents[i].needs.warmth = 0.5;
    for d in 1..6u64 {
        w.meta.tick = d * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 555;
        hf_sim::thermal::step(&mut w);
    }
    assert!(w.agents[i].hardened > 1.0, "{}", w.agents[i].hardened);
}

/// #405: the territory's own weather brings the killing frost. On the first morning of spring or
/// the last of autumn, one time in six, the night keeps winter's cold and the growing crop
/// dies; on the other mornings of those seasons the coldest hour stays above the frost.
#[test]
fn a_late_frost_comes_from_the_weather_itself() {
    let (mut w, _) = cold_world();
    w.force_weather = None;
    let at = w.grid.surface(35, 35);
    w.communities[0].field_tiles.push(at);
    let mut frosts = 0;
    let mut shoulder_mornings = 0;
    for d in 0..200u64 {
        let tick = w.meta.epoch + d * TICKS_PER_DAY + 4 * TICKS_PER_HOUR + 555;
        w.meta.tick = tick;
        let cal = w.calendar();
        if !matches!(
            cal.season,
            hf_sim::time::Season::Spring | hf_sim::time::Season::Autumn
        ) {
            continue;
        }
        shoulder_mornings += 1;
        w.plants.retain(|p| p.pos != at);
        w.plants.push(hf_sim::plants::Plant {
            pos: at,
            kind: hf_sim::plants::PlantKind::Grain,
            growth: 0.5,
            variant: 0,
            fruit: 0.0,
            alive: true,
        });
        w.weather = hf_sim::systems::weather::current(&w);
        let edge = hf_sim::systems::weather::late_or_early_frost(
            w.meta.seed,
            &hf_sim::time::Calendar::from_tick(tick),
        );
        w.events.pending.clear();
        hf_sim::thermal::step(&mut w);
        let frosted = w
            .events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::Frosted { .. }));
        assert_eq!(frosted, edge, "day {d}: {:.1} C", w.weather.temperature_c);
        assert_eq!(frosted, !w.plants.last().unwrap().alive);
        frosts += frosted as u32;
    }
    // Ten years: twenty turns of the year, about one in six of them a frost.
    assert_eq!(shoulder_mornings, 100);
    assert!((1..=8).contains(&frosts), "{frosts} frosts in 200 days");
}

// Hold the person, exposure time and weather fixed. The day starts cold even
// when the terrain fixture rebuilds its weather cache.
fn winter_meadow() -> (World, usize) {
    let (mut w, i) = cold_world();
    w.structures.clear();
    w.roofs.clear();
    w.fires.clear();
    w.bands.clear();
    for a in &mut w.agents {
        a.pos = TilePos::new(52, 52, 2);
        a.from = a.pos;
    }
    w.agents[i].clothes_wear = 1.0;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    // Set the air at head height to -8 C after the altitude adjustment.
    w.weather.temperature_c += -8.0 - w.temp_at(TilePos::new(30, 30, 2));
    assert_eq!(w.temp_at(TilePos::new(30, 30, 2)), -8.0);
    (w, i)
}

fn warmth_lost(w: &World, i: usize, p: TilePos) -> f32 {
    let mut trial = w.clone();
    let a = &mut trial.agents[i];
    a.pos = p;
    a.from = p;
    a.needs.warmth = 1.0;
    hf_sim::systems::hazards::cold_step(&mut trial);
    1.0 - trial.agents[i].needs.warmth
}

#[test]
fn a_hearth_does_not_warm_through_a_stone_wall() {
    use hf_sim::{
        structures::StructureKind,
        world::{Material, Tile},
    };
    let (mut w, i) = winter_meadow();
    let fire = TilePos::new(30, 30, 2);
    let outside = fire.offset(2, 0, 0);
    let inside = fire.offset(-2, 0, 0);
    w.build_house(25, 27, 7, 7, 1, Material::STONE_BLOCK, Material::WOOD);
    w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
    assert!(warmth_lost(&w, i, outside) > 0.0);
    assert_eq!(warmth_lost(&w, i, inside), 0.0);
    // Open just the tile between the person outside and the hearth.
    w.grid.set(fire.offset(1, 0, 0), Tile::AIR);
    assert_eq!(warmth_lost(&w, i, outside), 0.0);
}

#[test]
fn a_roof_without_walls_is_no_warmer_than_the_open() {
    use hf_sim::{building::Roof, world::Material};
    let (mut w, i) = winter_meadow();
    let p = TilePos::new(30, 30, 2);
    let open = warmth_lost(&w, i, p);
    assert!(open > 0.0);
    w.roofs.insert(
        p,
        Roof {
            material: Material::THATCH,
            quality: 0.7,
            built: w.tick(),
            snow: 0.0,
        },
    );
    let covered = warmth_lost(&w, i, p);
    assert!(
        covered >= open * 0.5 && covered <= open,
        "covered {covered}, open {open}"
    );
}

#[test]
fn the_far_side_of_a_roof_can_be_open() {
    use hf_sim::{
        systems::hazards::warmth_bucket,
        world::{Material, Tile},
    };
    let (mut w, i) = winter_meadow();
    let p = TilePos::new(30, 30, 2);
    w.build_house(26, 26, 9, 9, 1, Material::STONE_BLOCK, Material::WOOD);
    assert_eq!(warmth_bucket(&w, p), "roofed, no hearth");
    // The door still closes the house. A different wall is missing a tile,
    // beyond the eight immediate neighbours of the sleeper.
    w.grid.set(p.offset(4, 0, 0), Tile::AIR);
    assert_eq!(warmth_bucket(&w, p), "roofed, open side");
    assert!(warmth_lost(&w, i, p) > 0.0);
}

#[test]
fn outdoor_warmth_needs_a_clear_line_on_this_level_within_three_tiles() {
    use hf_sim::{
        structures::StructureKind,
        world::{Material, Tile},
    };
    let (mut w, i) = winter_meadow();
    let p = TilePos::new(30, 30, 2);
    let open = warmth_lost(&w, i, p);
    for hearth in [true, false] {
        for (dx, dz, blocked, warm) in [
            (3, 0, false, true),
            (3, 0, true, false),
            (4, 0, false, false),
            (0, 1, false, false),
        ] {
            let mut trial = w.clone();
            let q = p.offset(dx, 0, dz);
            if hearth {
                trial.place_structure(StructureKind::Hearth, q, Material::STONE_BLOCK, true);
            } else {
                trial.fires.push(hf_sim::systems::hazards::Fire {
                    pos: q,
                    left: 100,
                    since: 0,
                });
            }
            if blocked {
                trial
                    .grid
                    .set(p.offset(1, 0, 0), Tile::solid(Material::STONE_BLOCK));
            }
            assert_eq!(
                warmth_lost(&trial, i, p),
                if warm { 0.0 } else { open },
                "hearth={hearth} dx={dx} dz={dz} blocked={blocked}"
            );
        }
    }
    w.place_structure(StructureKind::Hearth, p, Material::STONE_BLOCK, true);
    w.structures.last_mut().unwrap().progress = 0.5;
    assert_eq!(warmth_lost(&w, i, p), open);
}

#[test]
fn only_a_lit_hearth_in_the_same_room_holds_off_deep_cold() {
    use hf_sim::{
        structures::StructureKind,
        systems::hazards::warmth_bucket,
        world::{Material, Tile},
    };
    let (mut w, i) = winter_meadow();
    w.build_house(24, 26, 13, 9, 1, Material::STONE_BLOCK, Material::WOOD);
    let p = TilePos::new(26, 30, 2);
    let fire = p.offset(8, 0, 0);
    w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
    w.weather.temperature_c -= 15.0;
    assert_eq!(warmth_bucket(&w, p), "hearth");
    assert_eq!(warmth_lost(&w, i, p), 0.0);
    w.structures.last_mut().unwrap().active = false;
    assert_eq!(warmth_bucket(&w, p), "roofed, no hearth");
    assert!(warmth_lost(&w, i, p) > 0.0);
    w.structures.last_mut().unwrap().active = true;
    for dy in -3..=3 {
        w.grid
            .set(p.offset(4, dy, 0), Tile::solid(Material::STONE_BLOCK));
    }
    assert_eq!(warmth_bucket(&w, p), "roofed, no hearth");
    assert!(warmth_lost(&w, i, p) > 0.0);
}

#[test]
fn an_open_roof_keeps_off_rain_but_does_not_stop_heat() {
    use hf_sim::{building::Roof, world::Material};
    let (mut w, i) = winter_meadow();
    let p = TilePos::new(30, 30, 2);
    w.agents[i].pos = p;
    w.agents[i].needs.comfort = 1.0;
    w.weather.sky = hf_sim::systems::weather::Sky::Rain;
    w.weather.temperature_c += 37.0;
    assert_eq!(w.temp_at(p), 29.0);
    w.roofs.insert(
        p,
        Roof {
            material: Material::THATCH,
            quality: 0.7,
            built: w.tick(),
            snow: 0.0,
        },
    );
    hf_sim::systems::hazards::cold_step(&mut w);
    assert!(w.agents[i].needs.comfort < 1.0);
    assert_eq!(w.agents[i].wet, 0.0);
}

#[test]
fn a_room_fire_cannot_leak_diagonally_between_two_walls() {
    use hf_sim::{
        structures::StructureKind,
        systems::hazards::warmth_bucket,
        world::{Material, Tile},
    };
    let (mut w, i) = winter_meadow();
    let fire = TilePos::new(30, 30, 2);
    let outside = fire.offset(1, 1, 0);
    w.build_house(29, 29, 3, 3, 1, Material::STONE_BLOCK, Material::WOOD);
    w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
    // The two edge walls still close off the fire. A line between
    // diagonal neighbours alone never tests either of them.
    w.grid.set(outside, Tile::AIR);
    assert_eq!(warmth_bucket(&w, fire), "hearth");
    assert!(warmth_lost(&w, i, outside) > 0.0);
}

#[test]
fn a_burning_room_is_not_heated_comfort() {
    use hf_sim::{structures::StructureKind, systems::hazards::warmth_bucket, world::Material};
    let (mut w, i) = winter_meadow();
    // Deep cold: an unheated 5x5 room reads -11 C, below comfort, while a
    // benign hearth holds the 18 C floor.
    w.weather.temperature_c -= 15.0;
    w.build_house(28, 28, 5, 5, 1, Material::STONE_BLOCK, Material::WOOD);
    let p = TilePos::new(30, 30, 2);
    let hearth = TilePos::new(29, 29, 2);
    w.place_structure(StructureKind::Hearth, hearth, Material::STONE_BLOCK, true);
    assert_eq!(warmth_bucket(&w, p), "hearth");
    assert_eq!(warmth_lost(&w, i, p), 0.0);

    // An interior tile catches from the hearth: the room is on fire, not cozy.
    let burning = p.offset(1, 0, 0);
    assert!(w.ignite(burning, "from the hearth"));
    assert_eq!(warmth_bucket(&w, p), "roofed, no hearth");
    assert!(warmth_lost(&w, i, p) > 0.0);

    // An uncontrolled fire alone in a closed room is not benign heating either.
    assert!(w.extinguish(burning));
    w.structures.clear();
    assert!(w.ignite(burning, "by lightning"));
    assert_eq!(warmth_bucket(&w, p), "roofed, no hearth");
    assert!(warmth_lost(&w, i, p) > 0.0);
}

#[test]
fn an_overlarge_roofed_space_stops_at_the_room_budget() {
    use hf_sim::{
        structures::StructureKind,
        systems::hazards::{warmth_bucket, ROOM_TILE_BUDGET},
        world::{Material, Tile},
    };
    let (mut w, i) = winter_meadow();
    // A fully enclosed roofed space larger than the room budget.
    let side = ((ROOM_TILE_BUDGET + 1).isqrt() + 3) as i32;
    let interior = ((side - 2) * (side - 2)) as usize;
    assert!(interior > ROOM_TILE_BUDGET);
    w.build_house(8, 8, side, side, 1, Material::STONE_BLOCK, Material::WOOD);
    let p = TilePos::new(8 + side / 2, 8 + side / 2, 2);
    let hearth = TilePos::new(10, 10, 2);
    w.place_structure(StructureKind::Hearth, hearth, Material::STONE_BLOCK, true);
    assert!(p.dist(hearth) > 3);
    assert_eq!(warmth_bucket(&w, p), "roofed, open side");
    assert!(warmth_lost(&w, i, p) > 0.0);

    // A house within the budget keeps its room warmth.
    w.build_house(40, 25, 13, 9, 1, Material::STONE_BLOCK, Material::WOOD);
    let home = TilePos::new(46, 29, 2);
    assert_eq!(warmth_bucket(&w, home), "roofed, no hearth");
    w.place_structure(StructureKind::Hearth, home, Material::STONE_BLOCK, true);
    assert_eq!(warmth_bucket(&w, home), "hearth");
    assert_eq!(warmth_lost(&w, i, home), 0.0);

    // Breaching the overlarge space still terminates quickly as an open roof.
    w.grid.set(TilePos::new(8, 8 + side / 2, 2), Tile::AIR);
    assert_eq!(warmth_bucket(&w, p), "roofed, open side");
}
