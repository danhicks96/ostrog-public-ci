//! #1679: a barrel, crate or chest with no condition left keeps nothing. Food beside one rots as
//! it does in the open; beside an unfinished one it does too, and beside a sound one it keeps
//! about seven times as long, as before.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::systems::weather::Sky;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const HOURS: u64 = 48;

fn flat(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

/// Forty raw meat on one tile, with a container of the given kind, progress and condition on it
/// (none for the open control); the rot after `HOURS` hourly steps of clear weather at 15 degrees.
fn rot_beside(seed: u64, with: Option<(StructureKind, f32, f32)>) -> f32 {
    let mut w = flat(seed);
    let at = TilePos::new(20, 20, 2);
    if let Some((kind, progress, condition)) = with {
        let id = w.alloc_structure_id();
        w.structures.push(Structure {
            id,
            kind,
            pos: at,
            material: Material::WOOD,
            progress,
            active: false,
            condition,
            owner: None,
            quality: 0.5,
        });
        w.rebuild_caches();
    }
    w.create_item(ItemKind::RawMeat, 40, ItemPlace::Ground(at), 0.6, "test");
    for _ in 0..HOURS {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 37;
        w.weather.temperature_c = 15.0;
        w.weather.sky = Sky::Clear;
        hf_sim::systems::spoil::step(&mut w);
    }
    w.items[0].rot
}

const SEEDS: [u64; 3] = [7421, 7422, 7423];
const KINDS: [StructureKind; 3] = [
    StructureKind::Barrel,
    StructureKind::Crate,
    StructureKind::Chest,
];

#[test]
fn a_sound_container_keeps_food_far_longer_than_the_open() {
    for seed in SEEDS {
        let open = rot_beside(seed, None);
        for kind in KINDS {
            let kept = rot_beside(seed, Some((kind, 1.0, 1.0)));
            assert!(
                open > 0.5,
                "seed {seed}: the open control is well on its way: {open}"
            );
            assert!(
                kept < open * 0.3,
                "seed {seed} {kind:?}: {kept} against {open}"
            );
        }
    }
}

#[test]
fn a_ruined_container_keeps_nothing() {
    for seed in SEEDS {
        let open = rot_beside(seed, None);
        for kind in KINDS {
            assert_eq!(
                rot_beside(seed, Some((kind, 1.0, 0.0))),
                open,
                "seed {seed} {kind:?}: a container with no condition is no container"
            );
        }
    }
}

#[test]
fn a_container_still_standing_keeps_food_however_worn() {
    for seed in SEEDS {
        let open = rot_beside(seed, None);
        for kind in KINDS {
            let worn = rot_beside(seed, Some((kind, 1.0, 0.05)));
            let sound = rot_beside(seed, Some((kind, 1.0, 1.0)));
            assert_eq!(
                worn, sound,
                "seed {seed} {kind:?}: condition is not a rate here"
            );
            assert!(worn < open, "seed {seed} {kind:?}");
        }
    }
}

#[test]
fn an_unfinished_container_keeps_nothing_as_before() {
    for seed in SEEDS {
        let open = rot_beside(seed, None);
        for kind in KINDS {
            assert_eq!(
                rot_beside(seed, Some((kind, 0.5, 1.0))),
                open,
                "seed {seed} {kind:?}"
            );
        }
    }
}
