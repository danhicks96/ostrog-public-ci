//! #1635: surface rain changes only the fires it can fall on. A fire under rock burns for the
//! same time, and spreads as often, in rain as in the dry; a fire in the open is still put out
//! faster by rain.

use hf_sim::ids::TilePos;
use hf_sim::structures::StructureKind;
use hf_sim::systems::hazards;
use hf_sim::systems::weather::Sky;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const AT: TilePos = TilePos::new(30, 30, 2);

/// A wooden bench burning at `AT` on flat ground, with rock over it when `covered`. Returns how
/// many fire ticks it has left after 5 steps, in rain or not.
fn left_after(covered: bool, rain: bool) -> u32 {
    let mut w = World::generate(7, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.place_structure(StructureKind::Workbench, AT, Material::WOOD, false);
    if covered {
        w.grid
            .set(AT.offset(0, 0, 1), Tile::solid(Material::GRANITE));
    }
    w.rebuild_caches();
    w.weather.temperature_c = 10.0;
    w.weather.sky = if rain { Sky::Rain } else { Sky::Clear };
    assert!(w.ignite(AT, "test"));
    for k in 1..=5u64 {
        w.meta.tick = k * hazards::FIRE_STEP;
        hazards::step(&mut w);
    }
    w.fires.iter().find(|f| f.pos == AT).map_or(0, |f| f.left)
}

#[test]
fn rain_does_not_hasten_a_fire_it_cannot_fall_on() {
    assert_eq!(left_after(true, true), left_after(true, false));
}

#[test]
fn rain_still_hastens_a_fire_in_the_open() {
    assert!(left_after(false, true) < left_after(false, false));
}
