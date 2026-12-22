//! #1676: salt water irrigates nothing. A crop beside the sea, or at the end of a ditch fed from
//! it, grows and weathers a drought as a dry one does; a crop beside fresh water, brackish
//! water, or water nobody has surveyed still drinks.

use hf_sim::channels::{self, Channel};
use hf_sim::floods::{self, WaterQuality};
use hf_sim::ids::TilePos;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::spells::{Spell, SpellKind};
use hf_sim::systems::plants::{step, watered};
use hf_sim::world::gen::{GenParams, Landform};
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    }
}

/// A flat coast: the sea in a strip down the west edge, a fresh pond far inland at (40..42,
/// 40..42), a lagoon two tiles from the sea at (2..4, 20..22) and open dry meadow between.
fn coast(seed: u64) -> World {
    let mut w = World::generate(
        seed,
        GenParams {
            landform: Landform::Coast,
            ..GenParams::small()
        },
    );
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    for y in 0..64 {
        w.grid.set(TilePos::new(0, y, 2), water_tile());
    }
    for y in 20..=22 {
        for x in 2..=4 {
            w.grid.set(TilePos::new(x, y, 2), water_tile());
        }
    }
    for y in 40..=42 {
        for x in 40..=42 {
            w.grid.set(TilePos::new(x, y, 2), water_tile());
        }
    }
    w.rebuild_caches();
    floods::survey(&mut w);
    w
}

fn at(w: &World, x: i32, y: i32) -> TilePos {
    w.grid.surface(x, y)
}

#[test]
fn the_staging_has_a_salt_sea_a_brackish_lagoon_and_a_fresh_pond() {
    let w = coast(1676);
    assert_eq!(
        floods::quality(&w, TilePos::new(0, 10, 2)),
        Some(WaterQuality::Salt)
    );
    assert_eq!(
        floods::quality(&w, TilePos::new(3, 20, 2)),
        Some(WaterQuality::Brackish)
    );
    assert_eq!(
        floods::quality(&w, TilePos::new(41, 41, 2)),
        Some(WaterQuality::Fresh)
    );
}

#[test]
fn a_crop_by_the_sea_is_not_watered() {
    let w = coast(1676);
    assert!(!watered(&w, at(&w, 2, 10)), "the sea is salt");
    assert!(
        !watered(&w, at(&w, 3, 50)),
        "three tiles from it is the edge of its reach"
    );
}

#[test]
fn a_crop_by_fresh_water_is_watered() {
    let w = coast(1676);
    assert!(watered(&w, at(&w, 38, 41)));
}

#[test]
fn a_crop_by_brackish_water_is_watered_as_before() {
    let w = coast(1676);
    // The lagoon is two tiles from the sea; stand east of it, out of the sea's reach.
    assert!(watered(&w, at(&w, 7, 20)));
}

#[test]
fn a_crop_with_no_water_near_is_not_watered() {
    let w = coast(1676);
    assert!(!watered(&w, at(&w, 20, 30)));
}

#[test]
fn a_crop_between_the_sea_and_a_fresh_pond_drinks_from_the_pond() {
    let mut w = coast(1676);
    // A pond tile placed two tiles from a crop that also has the sea at its other side.
    let p = TilePos::new(3, 40, 2);
    w.grid.set(p, water_tile());
    assert!(
        watered(&w, at(&w, 4, 40)),
        "within reach of the sea and of the stand-in tile"
    );
    assert!(
        floods::quality(&w, p).is_none(),
        "a tile of no surveyed body"
    );
}

#[test]
fn water_nobody_has_surveyed_still_waters_on_a_coast() {
    let mut w = coast(1676);
    let p = TilePos::new(30, 10, 2);
    w.grid.set(p, water_tile());
    assert!(floods::quality(&w, p).is_none());
    assert!(watered(&w, at(&w, 30, 12)));
}

/// A ditch of `n` tiles from a shore tile beside (`x0`, `y`) running east, all cut.
fn ditch(w: &mut World, x0: i32, y: i32, n: i32) -> Vec<TilePos> {
    let tiles: Vec<TilePos> = (0..n).map(|i| w.grid.surface(x0 + i, y)).collect();
    let cid = hf_sim::ids::CommunityId(0);
    w.channels.push(Channel {
        community: cid,
        tiles: tiles.clone(),
        cut: vec![true; tiles.len()],
        done: true,
        gave_up: false,
        begun: 0,
        ended: 1,
    });
    tiles
}

#[test]
fn a_ditch_from_the_sea_waters_nothing() {
    let mut w = coast(1676);
    // Shore tiles at x = 1, beside the sea at x = 0, running east to x = 20.
    let tiles = ditch(&mut w, 1, 30, 20);
    let end = *tiles.last().unwrap();
    assert!(!watered(&w, end), "the end of a salt ditch is dry");
    assert!(!watered(&w, at(&w, end.x, end.y + 2)));
}

#[test]
fn a_ditch_from_fresh_water_still_waters_its_end() {
    let mut w = coast(1676);
    // Shore tiles at x = 39, beside the pond's west bank at x = 40, running west.
    let tiles: Vec<TilePos> = (0..20).map(|i| w.grid.surface(39 - i, 41)).collect();
    let cid = hf_sim::ids::CommunityId(0);
    w.channels.push(Channel {
        community: cid,
        tiles: tiles.clone(),
        cut: vec![true; tiles.len()],
        done: true,
        gave_up: false,
        begun: 0,
        ended: 1,
    });
    let end = *tiles.last().unwrap();
    assert!(watered(&w, end));
}

#[test]
fn a_ditch_with_no_water_beside_its_start_is_taken_for_fresh() {
    let mut w = coast(1676);
    // The first tile of this cut has no surveyed water beside it (a channel staged as other
    // tests do, or one an old save holds): it keeps watering as before.
    let tiles = ditch(&mut w, 20, 30, 12);
    let end = *tiles.last().unwrap();
    assert!(watered(&w, end));
}

/// A cut that has not reached the field waters nothing, salt or fresh; a salt cut whole waters
/// nothing either (`channels::waters` agrees with `watered`).
#[test]
fn channels_waters_agrees_for_a_salt_ditch() {
    let mut w = coast(1676);
    let tiles = ditch(&mut w, 1, 30, 20);
    assert!(!channels::waters(&w, *tiles.last().unwrap()));
    assert!(!channels::waters(&w, at(&w, 5, 30)));
}

/// What the water by the crop is: the sea as surveyed (salt), the same water marked fresh, or
/// no water there at all. Only this changes between the arms, so the ground, the biome and the
/// weather are the same.
#[derive(Clone, Copy)]
enum Arm {
    Salt,
    Fresh,
    Dry,
}

/// Grain sown beside the sea's shore, left to grow under a steady forced weather: its growth.
fn grown(arm: Arm, drought: bool) -> f32 {
    let mut w = coast(1676);
    match arm {
        Arm::Salt => {}
        Arm::Fresh => {
            for b in w.waters.bodies.iter_mut() {
                b.quality = WaterQuality::Fresh;
            }
        }
        Arm::Dry => {
            for y in 0..64 {
                let open = w.grid.get(TilePos::new(1, y, 2));
                w.grid.set(TilePos::new(0, y, 2), open);
            }
            w.rebuild_caches();
        }
    }
    let site = at(&w, 2, 10);
    assert_eq!(watered(&w, site), matches!(arm, Arm::Fresh));
    grow(w, site, drought)
}

/// Grain sown at `site`, left to grow for 20,000 ticks under a steady forced weather (with a
/// drought spell over it, or without): its growth.
fn grow(mut w: World, site: TilePos, drought: bool) -> f32 {
    w.plants.push(Plant::new(site, PlantKind::Grain, 0.1, 0));
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.growth_factor = 0.8;
    w.force_weather = Some(wx);
    if drought {
        w.spells.push(Spell {
            kind: SpellKind::Drought,
            began: 0,
            until: 40_000,
        });
    }
    for t in 0..20_000u64 {
        w.meta.tick = t;
        w.weather = wx;
        step(&mut w);
    }
    w.plants.iter().find(|x| x.pos == site).unwrap().growth
}

#[test]
fn a_crop_by_the_sea_grows_as_a_dry_one_does_and_one_by_fresh_water_outgrows_both() {
    let (salt, fresh, dry) = (
        grown(Arm::Salt, false),
        grown(Arm::Fresh, false),
        grown(Arm::Dry, false),
    );
    assert!((salt - dry).abs() < 1e-6, "salt {salt} against dry {dry}");
    assert!(fresh > dry + 0.01, "fresh {fresh} against dry {dry}");
}

#[test]
fn in_a_drought_a_crop_by_the_sea_withers_as_a_dry_one_and_one_by_fresh_water_does_not() {
    let (salt, fresh, dry) = (
        grown(Arm::Salt, true),
        grown(Arm::Fresh, true),
        grown(Arm::Dry, true),
    );
    assert!((salt - dry).abs() < 1e-6, "salt {salt} against dry {dry}");
    assert!(fresh > dry + 0.01, "fresh {fresh} against dry {dry}");
}

/// Grain sown beside a ditch cut from the sea's shore, fifteen tiles from any water of its own
/// (#1676): the ditch as it is, the same ditch with its source marked fresh, and no ditch.
fn grown_by_a_ditch(arm: Arm, drought: bool) -> f32 {
    let mut w = coast(1676);
    match arm {
        Arm::Salt => {
            ditch(&mut w, 1, 30, 20);
        }
        Arm::Fresh => {
            for b in w.waters.bodies.iter_mut() {
                b.quality = WaterQuality::Fresh;
            }
            ditch(&mut w, 1, 30, 20);
        }
        Arm::Dry => {}
    }
    let site = at(&w, 15, 32);
    assert_eq!(watered(&w, site), matches!(arm, Arm::Fresh));
    grow(w, site, drought)
}

#[test]
fn a_crop_by_a_ditch_from_the_sea_grows_as_a_dry_one_does_and_one_by_a_fresh_ditch_outgrows_both() {
    let (salt, fresh, dry) = (
        grown_by_a_ditch(Arm::Salt, false),
        grown_by_a_ditch(Arm::Fresh, false),
        grown_by_a_ditch(Arm::Dry, false),
    );
    assert!((salt - dry).abs() < 1e-6, "salt {salt} against dry {dry}");
    assert!(fresh > dry + 0.01, "fresh {fresh} against dry {dry}");
}

#[test]
fn in_a_drought_a_crop_by_a_ditch_from_the_sea_withers_as_a_dry_one_and_a_fresh_ditch_does_not() {
    let (salt, fresh, dry) = (
        grown_by_a_ditch(Arm::Salt, true),
        grown_by_a_ditch(Arm::Fresh, true),
        grown_by_a_ditch(Arm::Dry, true),
    );
    assert!((salt - dry).abs() < 1e-6, "salt {salt} against dry {dry}");
    assert!(fresh > dry + 0.01, "fresh {fresh} against dry {dry}");
}

/// #1676: a ditch whose first tile has salt water on one side and some other water on another
/// carries salt only when every wet tile beside it is surveyed salt. Water not yet surveyed
/// counts as it does beside a crop, and a surveyed tile that has dried up counts for nothing.
#[test]
fn a_mixed_intake_is_judged_by_the_water_that_is_wet() {
    let mut w = coast(1676);
    let start = TilePos::new(1, 30, 2);
    let end = *ditch(&mut w, 1, 31, 20).last().unwrap();
    w.channels[0].tiles.insert(0, start);
    w.channels[0].cut.insert(0, true);
    let fresh = start.offset(1, 0, 0);
    let dry = w.grid.get(fresh);
    assert!(!dry.is_water() && !watered(&w, end));
    assert_eq!(
        floods::quality(&w, start.offset(-1, 0, 0)),
        Some(WaterQuality::Salt)
    );
    w.grid.set(fresh, water_tile());
    assert!(floods::quality(&w, fresh).is_none());
    let direct = watered(&w, at(&w, 3, 29));
    let mixed_unknown = channels::waters(&w, end);
    let mut only = w.clone();
    only.waters = Default::default();
    only.grid.set(start.offset(-1, 0, 0), Tile::AIR);
    let unsurveyed = channels::waters(&only, end);
    let b = w
        .waters
        .bodies
        .iter_mut()
        .find(|b| b.quality == WaterQuality::Fresh)
        .unwrap();
    b.tiles.push(fresh);
    let mixed_fresh = channels::waters(&w, end);
    w.grid.set(fresh, dry);
    assert_eq!(floods::quality(&w, fresh), Some(WaterQuality::Fresh));
    let mixed_dry = channels::waters(&w, end);
    assert_eq!(
        (direct, unsurveyed, mixed_unknown, mixed_fresh, mixed_dry),
        (true, true, true, true, false)
    );
}
