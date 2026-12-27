//! #1928: water someone believes salt must not fill the nearest-48 shortlist.
use hf_sim::floods::{self, TAG_WATER_FRESH, TAG_WATER_SALT};
use hf_sim::ids::{StructureId, TilePos};
use hf_sim::mind::knowledge::Known;
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const START: TilePos = TilePos::new(20, 24, 2);

/// `salty` wells known salt, one nearer-than-nothing fresh well beyond them all.
fn staged(salty: usize, mark_salt: bool) -> (World, usize, TilePos) {
    let mut w = World::generate(4571, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = START.offset(2, 0, 0);
    w.meta.autoplan = false;
    w.weather.temperature_c = 15.0;
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let tick = w.meta.tick;
    let put = |w: &mut World, n: u32, pos: TilePos, tag: u16| {
        w.structures.push(Structure {
            id: StructureId(n + 1),
            kind: StructureKind::Well,
            pos,
            material: Material::AIR,
            progress: 1.0,
            active: false,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        });
        w.agents[i]
            .knowledge
            .note(Known::Water(pos), pos, tick, tag);
    };
    for n in 0..salty {
        let pos = TilePos::new(26 + (n as i32 % 12), 20 + (n as i32 / 12), 2);
        let tag = if mark_salt {
            TAG_WATER_SALT
        } else {
            TAG_WATER_FRESH
        };
        put(&mut w, n as u32, pos, tag);
    }
    let fresh = TilePos::new(45, 40, 2);
    put(&mut w, salty as u32, fresh, TAG_WATER_FRESH);
    w.rebuild_caches();
    floods::survey(&mut w);
    w.ensure_nav();
    (w, i, fresh)
}

#[test]
fn fifty_known_salt_places_do_not_hide_the_fresh_well_beyond() {
    let (w, i, fresh) = staged(50, true);
    let k = &w.agents[i].knowledge;
    let c = hf_sim::water::nearest_knowing(&w, i, START, 60, k, false)
        .expect("the fresh well is in reach");
    // Not any of the fifty known salt wells; the valley's own water or the fresh well serves.
    assert!(
        c.source == fresh || w.structures.iter().all(|s| s.pos != c.source),
        "{:?}",
        c.source
    );
}

#[test]
fn control_a_near_fresh_place_is_still_chosen() {
    let (w, i, _) = staged(50, false);
    let k = &w.agents[i].knowledge;
    let c = hf_sim::water::nearest_knowing(&w, i, START, 60, k, false).unwrap();
    assert_ne!(c.source, TilePos::new(45, 40, 2));
}
