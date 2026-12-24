//! #1666: a lamp lit or put out mid-hour lights or darkens the gallery at once, not at the next
//! hourly rebuild.
use hf_sim::ids::TilePos;
use hf_sim::structures::StructureKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const LAMP: TilePos = TilePos::new(22, 12, -6);
const WATCHER: TilePos = TilePos::new(19, 12, -6);

/// A level of granite at z -6 with an open gallery along y=12 from x=12 to the lamp at x=22.
fn gallery() -> World {
    let mut w = World::generate(1654, GenParams::small());
    for x in 8..=30 {
        for y in 8..=16 {
            for z in -8..=-5 {
                w.grid
                    .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
            }
        }
    }
    for x in 12..=22 {
        w.grid.set(TilePos::new(x, 12, -6), Tile::AIR);
    }
    w.rebuild_caches();
    w
}

#[test]
fn a_lamp_lit_and_removed_mid_hour_changes_the_light_at_once() {
    let mut w = gallery();
    // A cached list that is not empty, as in play, an hour already begun.
    w.meta.tick = hf_sim::time::TICKS_PER_HOUR + 1;
    w.lights = vec![(TilePos::new(10, 12, -6), 4.0, true)];
    w.place_structure(StructureKind::Lamp, LAMP, Material::STONE_BLOCK, true);
    hf_sim::underground::step(&mut w);
    assert!(hf_sim::underground::firelight_at(&w, WATCHER) > 0.0);
    w.structures.retain(|s| s.kind != StructureKind::Lamp);
    w.meta.tick += 1;
    hf_sim::underground::step(&mut w);
    assert_eq!(hf_sim::underground::firelight_at(&w, WATCHER), 0.0);
}
