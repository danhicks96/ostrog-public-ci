//! #1654: light does not pass through stone. #1666: a lamp lit or put out mid-hour lights or
//! darkens the gallery at once, not at the next hourly rebuild.
use hf_sim::ids::TilePos;
use hf_sim::structures::StructureKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const LAMP: TilePos = TilePos::new(22, 12, -6);
const WATCHER: TilePos = TilePos::new(19, 12, -6);

/// A level of granite at z -6 with a gallery along y=12 from x=12 to x=19, and a lamp pocket
/// at x=22. `sealed` leaves granite at x=20,21; otherwise the gallery runs through to the lamp.
fn gallery(sealed: bool) -> World {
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
        if sealed && (x == 20 || x == 21) {
            continue;
        }
        w.grid.set(TilePos::new(x, 12, -6), Tile::AIR);
    }
    w.rebuild_caches();
    w
}

fn light_lamp(w: &mut World) {
    w.place_structure(StructureKind::Lamp, LAMP, Material::STONE_BLOCK, true);
}

#[test]
fn a_lamp_sealed_behind_granite_lights_nothing_beyond_it() {
    let mut w = gallery(true);
    light_lamp(&mut w);
    hf_sim::underground::rebuild_lights(&mut w);
    assert_eq!(hf_sim::underground::firelight_at(&w, WATCHER), 0.0);
}

#[test]
fn control_the_same_lamp_in_an_open_gallery_lights_it() {
    let mut w = gallery(false);
    light_lamp(&mut w);
    hf_sim::underground::rebuild_lights(&mut w);
    assert!(hf_sim::underground::firelight_at(&w, WATCHER) > 0.0);
}

#[test]
fn a_lamp_lit_and_removed_mid_hour_changes_the_light_at_once() {
    let mut w = gallery(false);
    // A cached list that is not empty, as in play, an hour already begun.
    w.meta.tick = hf_sim::time::TICKS_PER_HOUR + 1;
    w.lights = vec![(TilePos::new(10, 12, -6), 4.0, true)];
    light_lamp(&mut w);
    hf_sim::underground::step(&mut w);
    assert!(hf_sim::underground::firelight_at(&w, WATCHER) > 0.0);
    w.structures.retain(|s| s.kind != StructureKind::Lamp);
    w.meta.tick += 1;
    hf_sim::underground::step(&mut w);
    assert_eq!(hf_sim::underground::firelight_at(&w, WATCHER), 0.0);
}
