//! #1795: the weather puts out a pyre in the open, and nothing else: a burial, an exposure or a
//! hall rite has no fire to quench, and a pyre under rock is sheltered.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

use hf_sim::realm::culture::Rite;
use hf_sim::systems::weather::Sky;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use rand::Rng;

#[derive(Clone, Copy, PartialEq)]
enum Cover {
    Open,
    UnderRock,
}

/// The outcome and its reason for the rite of the dead, in a small flattened world with five
/// mourners, at a tick chosen so that the roll falls between the unpenalised and the
/// penalised chance of a marred rite (0.06 and 0.12): the rite is marred when the weather
/// counts against it, and is not when it does not.
fn held(rite: Rite, sky: Sky, drizzle: bool, cover: Cover) -> (String, String) {
    let mut w = World::generate(4207, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(5);
    w.meta.autoplan = false;
    let cid = w.communities[0].id;
    for a in w.agents.iter_mut() {
        a.rite = rite;
    }
    hf_sim::systems::life::die(&mut w, ids[0], "a test".into());
    let d = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let at = TilePos::new(30, 30, 2);
    w.agents[d].pos = at;
    if cover == Cover::UnderRock {
        w.grid.set(
            at.offset(0, 0, 1),
            Tile {
                material: Material::STONE_BLOCK,
                shape: Shape::Wall,
                flags: TileFlags(0),
            },
        );
        w.rebuild_caches();
    }
    // The tick at which this death's roll is neither low nor high.
    let tick = (w.meta.tick..)
        .find(|&t| {
            let mut r = hf_sim::rng::stream(
                w.meta.seed,
                &[
                    hf_sim::rng::purpose::AGENT_SOCIAL,
                    0x2173,
                    ids[0].0 as u64,
                    t,
                ],
            );
            let roll: f32 = r.gen();
            (0.075..0.105).contains(&roll)
        })
        .unwrap();
    w.meta.tick = tick;
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.sky = sky;
    wx.drizzle = drizzle;
    w.weather = wx;
    w.events.pending.clear();
    assert!(hf_sim::systems::rites::lay_to_rest(
        &mut w, ids[0], cid, None, false
    ));
    w.events
        .pending
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::RiteOutcome { outcome, how, .. } => Some((outcome.clone(), how.clone())),
            _ => None,
        })
        .unwrap_or_default()
}

fn marred(r: &(String, String)) -> bool {
    r.0 == "marred"
}

#[test]
fn a_pyre_in_the_open_is_put_out_by_rain_snow_and_a_storm() {
    for sky in [Sky::Rain, Sky::Snow, Sky::Storm] {
        let r = held(Rite::Burn, sky, false, Cover::Open);
        assert!(marred(&r), "{sky:?}: {r:?}");
        assert_eq!(r.1, "the rain put out the fire", "{sky:?}");
    }
}

#[test]
fn a_pyre_in_clear_weather_or_fog_is_not_marred_by_it() {
    for sky in [Sky::Clear, Sky::Overcast, Sky::Fog] {
        let r = held(Rite::Burn, sky, false, Cover::Open);
        assert!(!marred(&r), "{sky:?}: {r:?}");
    }
}

#[test]
fn a_pyre_under_rock_is_sheltered_from_the_rain() {
    for sky in [Sky::Rain, Sky::Storm] {
        let r = held(Rite::Burn, sky, false, Cover::UnderRock);
        assert!(!marred(&r), "{sky:?}: {r:?}");
    }
}

#[test]
fn a_burial_a_hall_rite_or_an_exposure_has_no_fire_for_the_rain_to_put_out() {
    for rite in [Rite::Bury, Rite::Hall, Rite::Expose] {
        for (sky, drizzle) in [(Sky::Rain, false), (Sky::Rain, true), (Sky::Snow, false)] {
            for cover in [Cover::Open, Cover::UnderRock] {
                let r = held(rite, sky, drizzle, cover);
                assert!(
                    !marred(&r),
                    "{rite:?} in {sky:?} (drizzle {drizzle}) outdoors={}: {r:?}",
                    cover == Cover::Open
                );
            }
        }
    }
}
