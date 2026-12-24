//! #1622: a dug ditch waters a field only while there is water beside its first tile to carry.
//! When the stream it was cut from runs dry the ditch stops granting the watered growth bonus
//! and the drought relief; when the stream runs again it waters again, with no new cut.

use hf_sim::channels::{self, Channel};
use hf_sim::events::EventKind;
use hf_sim::floods;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::spells::{Spell, SpellKind};
use hf_sim::systems::plants::{step, watered};
use hf_sim::systems::weather::Sky;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    }
}

/// The whole map flat at level 1 (people stand at 2) with a stream two wide across it at y 30
/// and 31, surveyed.
fn territory(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(40, 45, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    for y in 30..=31 {
        for x in 2..=61 {
            w.grid.set(TilePos::new(x, y, 2), water_tile());
        }
    }
    w.rebuild_caches();
    floods::survey(&mut w);
    w
}

/// A ditch of `n` tiles from the shore tile (`x`, 29), beside the stream, running north; the
/// tile where a crop beside its end drinks is returned with it. `gap`: a tile left uncut.
fn cut_ditch(w: &mut World, x: i32, n: i32, gap: Option<usize>) -> (Vec<TilePos>, TilePos) {
    let tiles: Vec<TilePos> = (0..n).map(|i| w.grid.surface(x, 29 - i)).collect();
    let mut cut = vec![true; tiles.len()];
    if let Some(g) = gap {
        cut[g] = false;
    }
    w.channels.push(Channel {
        community: CommunityId(0),
        tiles: tiles.clone(),
        cut,
        done: gap.is_none(),
        gave_up: false,
        begun: 0,
        ended: 1,
    });
    let end = *tiles.last().unwrap();
    let site = w.grid.surface(end.x + 2, end.y - 1);
    (tiles, site)
}

fn set_weather(w: &mut World, sky: Sky, temp: f32) {
    let mut wx = w.weather;
    wx.sky = sky;
    wx.drizzle = false;
    wx.temperature_c = temp;
    w.weather = wx;
}

/// The real hourly water update, with `sky`, until `done` or a month has gone: the events it
/// said are returned.
fn hours_until(
    w: &mut World,
    sky: Sky,
    temp: f32,
    done: impl Fn(&World) -> bool,
) -> Vec<&'static str> {
    let mut said = Vec::new();
    for _ in 0..24 * 30 {
        if done(w) {
            return said;
        }
        set_weather(w, sky, temp);
        w.events.pending.clear();
        floods::hour(w);
        for e in &w.events.pending {
            match e.kind {
                EventKind::RanDry { .. } => said.push("dry"),
                EventKind::RanAgain { .. } => said.push("again"),
                _ => {}
            }
        }
    }
    panic!("the water did not change within a month");
}

fn stream_runs(w: &World) -> bool {
    w.grid.get(TilePos::new(30, 30, 2)).is_water()
}

/// A long dry spell: the stream runs dry.
fn run_dry(w: &mut World) {
    let said = hours_until(w, Sky::Clear, 25.0, |w| !stream_runs(w));
    assert_eq!(said, ["dry"]);
}

/// Rain: the stream runs again.
fn run_again(w: &mut World) {
    let said = hours_until(w, Sky::Rain, 15.0, stream_runs);
    assert_eq!(said, ["again"]);
}

const CROP_X: i32 = 30;
const LEN: i32 = 20;

#[test]
fn a_ditch_from_a_running_stream_waters_its_end() {
    let mut w = territory(1622);
    let (_, site) = cut_ditch(&mut w, CROP_X, LEN, None);
    assert!(stream_runs(&w));
    assert!(channels::waters(&w, site));
    assert!(watered(&w, site));
}

#[test]
fn a_ditch_waters_nothing_once_its_stream_has_run_dry() {
    let mut w = territory(1622);
    let (tiles, site) = cut_ditch(&mut w, CROP_X, LEN, None);
    run_dry(&mut w);
    assert!(!stream_runs(&w) && !w.grid.get(tiles[0].offset(0, 1, 0)).is_water());
    assert!(!channels::waters(&w, site), "the dry ditch waters its end");
    assert!(!watered(&w, site));
    assert!(!watered(&w, w.grid.surface(site.x, site.y + 2)));
    // Its tiles and its cut are as they were: only the water has gone.
    assert!(w.channels[0].done && w.channels[0].reached() == tiles.len());
}

#[test]
fn a_ditch_waters_again_when_its_stream_runs_again_without_a_new_cut() {
    let mut w = territory(1622);
    let (_, site) = cut_ditch(&mut w, CROP_X, LEN, None);
    let before = w.channels.clone();
    run_dry(&mut w);
    assert!(!watered(&w, site));
    run_again(&mut w);
    assert!(stream_runs(&w));
    assert!(watered(&w, site), "the water is back in the ditch");
    assert_eq!(w.channels, before, "nothing was cut or filled in between");
}

#[test]
fn a_cut_with_a_gap_waters_nothing_beyond_it_from_a_running_stream() {
    let mut w = territory(1622);
    let (_, site) = cut_ditch(&mut w, CROP_X, LEN, Some(8));
    assert!(stream_runs(&w));
    assert!(!watered(&w, site), "the end lies past the gap");
    // And it waters what lies by the stretch that is cut.
    let near = w.grid.surface(CROP_X + 2, 29 - 4);
    assert!(watered(&w, near));
}

#[test]
fn a_ditch_with_no_stream_recorded_beside_its_start_still_waters_as_before() {
    let mut w = territory(1622);
    // Cut from beside no surveyed water at all (a channel staged as other tests do, or one an
    // old save holds): there is no source to have dried.
    let tiles: Vec<TilePos> = (0..LEN).map(|i| w.grid.surface(10, 20 - i)).collect();
    w.channels.push(Channel {
        community: CommunityId(0),
        tiles: tiles.clone(),
        cut: vec![true; tiles.len()],
        done: true,
        gave_up: false,
        begun: 0,
        ended: 1,
    });
    let site = w.grid.surface(12, 0);
    assert!(watered(&w, site));
    run_dry(&mut w);
    assert!(watered(&w, site), "no source on record: as before");
}

#[test]
fn the_dry_stream_is_saved_and_the_ditch_waters_again_after_resuming_into_the_rain() {
    let mut w = territory(1622);
    let (_, site) = cut_ditch(&mut w, CROP_X, LEN, None);
    let wet = hf_sim::save::decode(
        &hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap(),
    )
    .unwrap()
    .restore();
    assert!(watered(&wet, site), "a saved world with the stream running");
    run_dry(&mut w);
    let mut dry = hf_sim::save::decode(
        &hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap(),
    )
    .unwrap()
    .restore();
    assert!(!stream_runs(&dry));
    assert!(!watered(&dry, site), "a saved world with the stream dry");
    run_again(&mut dry);
    assert!(
        watered(&dry, site),
        "the resumed world waters again after the rain"
    );
}

#[derive(Clone, Copy, PartialEq)]
enum Arm {
    Running,
    Dry,
    NoDitch,
}

/// Grain sown beside the end of the ditch (or where it would be), left to grow under a steady
/// forced weather, with the stream running, run dry before it was sown, or no ditch cut at all:
/// its growth.
fn grown(arm: Arm, drought: bool) -> f32 {
    let mut w = territory(1622);
    let (_, site) = match arm {
        Arm::NoDitch => {
            let end = w.grid.surface(CROP_X, 29 - (LEN - 1));
            (vec![end], w.grid.surface(end.x + 2, end.y - 1))
        }
        _ => cut_ditch(&mut w, CROP_X, LEN, None),
    };
    if arm == Arm::Dry {
        run_dry(&mut w);
    }
    assert_eq!(watered(&w, site), arm == Arm::Running);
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
fn a_crop_by_a_dry_ditch_grows_as_one_with_no_ditch_and_one_by_a_running_ditch_outgrows_both() {
    let (running, dry, none) = (
        grown(Arm::Running, false),
        grown(Arm::Dry, false),
        grown(Arm::NoDitch, false),
    );
    assert!(
        (dry - none).abs() < 1e-6,
        "dry ditch {dry} against none {none}"
    );
    assert!(
        running > none + 0.01,
        "running {running} against none {none}"
    );
}

#[test]
fn in_a_drought_a_crop_by_a_dry_ditch_withers_as_one_with_no_ditch_and_a_running_ditch_does_not() {
    let (running, dry, none) = (
        grown(Arm::Running, true),
        grown(Arm::Dry, true),
        grown(Arm::NoDitch, true),
    );
    assert!(
        (dry - none).abs() < 1e-6,
        "dry ditch {dry} against none {none}"
    );
    assert!(
        running > none + 0.01,
        "running {running} against none {none}"
    );
}
