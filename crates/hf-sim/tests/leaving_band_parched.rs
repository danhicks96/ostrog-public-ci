//! A leaving band does not walk its parched members past water (W1455 seed 2): staged with a
//! band of eight on flat dry ground and one pond 20 tiles east of the camp.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::Dispositions;
use hf_sim::threat::{Band, BandState};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const CAMP: (i32, i32) = (40, 80);

/// A band of eight camped on flat dry ground, thirst 0.3, with a pond `pond_at` tiles east of
/// camp (none for `None`).
fn scene(pond_at: Option<i32>) -> World {
    let mut w = World::generate(
        1949,
        GenParams {
            width: 160,
            height: 160,
            ..GenParams::small()
        },
    );
    w.flatten(2, 2, 156, 156, 1);
    w.plants.clear();
    // The generated world has water of its own at its edges: take it out, so that the only
    // water there is, is the pond placed below.
    for y in 0..w.grid.height {
        for x in 0..w.grid.width {
            for z in -8..=6 {
                let at = TilePos::new(x, y, z);
                if w.grid.get(at).is_water() {
                    w.grid.set(
                        at,
                        Tile {
                            material: Material::SOIL,
                            shape: Shape::Floor,
                            flags: TileFlags(0),
                        },
                    );
                }
            }
        }
    }
    let camp = TilePos::new(CAMP.0, CAMP.1, 2);
    let tick = 12 * hf_sim::time::TICKS_PER_HOUR;
    w.meta.tick = tick;
    if let Some(d) = pond_at {
        for y in CAMP.1 - 2..=CAMP.1 + 2 {
            for x in CAMP.0 + d - 2..=CAMP.0 + d + 2 {
                w.grid.set(
                    TilePos::new(x, y, 2),
                    Tile {
                        material: Material::WATER,
                        shape: Shape::Floor,
                        flags: TileFlags(TileFlags::WATER),
                    },
                );
            }
        }
    }
    w.rebuild_caches();
    hf_sim::floods::survey(&mut w);
    // Somebody of the territory's own, so that it has a home: the band step looks to it.
    w.found_party(1);
    let mut members = vec![];
    for k in 0..8 {
        let id = w.spawn_agent(Species::Person, camp.offset(k % 4, k / 4, 0));
        members.push(id);
    }
    for (k, a) in w
        .agents
        .iter_mut()
        .filter(|a| members.contains(&a.id))
        .enumerate()
    {
        a.band = Some(1);
        a.needs.thirst = 0.3;
        a.needs.rest = 0.9;
        a.needs.hunger = 0.9;
        a.dispositions = Some(Dispositions {
            caution: (k as f32 + 0.5) / 8.0,
            ..Dispositions::default()
        });
    }
    w.bands.push(Band {
        id: 1,
        site: 0,
        site_name: "the test band".into(),
        members,
        size: 8,
        camp,
        state: BandState::Camped(tick),
        formed: tick,
        // Never sated: a band that has taken what it came for goes home, and this one is here
        // for water only.
        want: 1000,
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![],
        rations: Vec::new(),
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        host: false,
        captives: vec![],
        heard: vec![],
    });
    w.ensure_nav();
    w
}

/// A band that is leaving does not walk its parched members past water: the walk home is for
/// those with nothing they need to do first, and a member on their way to drink (or drinking, or
/// eating) goes on with it. With water 20 tiles off, a leaving member at the end of their thirst
/// drinks on the way; before, the band's step sent them on to the map edge again every few
/// seconds and they never reached it.
#[test]
fn a_parched_member_of_a_leaving_band_still_reaches_water_on_the_way() {
    let mut w = scene(Some(20));
    w.bands[0].state = BandState::Leaving;
    let id = w.bands[0].members[0];
    {
        let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
        a.needs.thirst = 0.08;
    }
    let mut drank = false;
    for _ in 0..6_000 {
        w.step();
        if let Some(a) = w.agents.iter().find(|a| a.id == id) {
            if a.needs.thirst > 0.9 {
                drank = true;
                break;
            }
            if !a.alive {
                break;
            }
        }
    }
    assert!(drank, "a parched leaver never got to the water");
}
