//! #112, W1101: when every bed is cut off by water over the head, the tired lie down where they
//! are instead of choosing a bed they cannot walk to until they collapse. With a ford they sleep
//! in their own beds; a rested person does not take a bed by day.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn spate() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER | TileFlags::FULL),
    }
}

/// Six tired people at 20:00 north of a stream in spate, six beds south of it. `ford` leaves one
/// dry crossing; `tired` is how worn out they are.
fn scene(ford: bool, rest: f32) -> (World, Vec<usize>) {
    let mut w = World::generate(112, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    for y in 30..=31 {
        for x in 0..=63 {
            if ford && x == 40 {
                continue;
            }
            w.grid.set(TilePos::new(x, y, 2), spate());
        }
    }
    w.meta.tick = 5 * TICKS_PER_DAY + 20 * TICKS_PER_HOUR;
    let ids = w.found_party(6);
    let mut ix = Vec::new();
    for (k, id) in ids.iter().enumerate() {
        let i = w.agents.iter().position(|a| a.id == *id).unwrap();
        let p = TilePos::new(26 + k as i32, 27, 2);
        w.agents[i].pos = p;
        w.agents[i].from = p;
        w.agents[i].needs.rest = rest;
        ix.push(i);
        let bed = TilePos::new(26 + k as i32, 34, 2);
        let sid = w.alloc_structure_id();
        w.structures.push(Structure {
            id: sid,
            kind: StructureKind::Bed,
            pos: bed,
            material: Material::WOOD,
            progress: 1.0,
            active: false,
            condition: 1.0,
            owner: Some(*id),
            quality: 0.5,
        });
    }
    let _ = Species::Person;
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    (w, ix)
}

fn asleep(w: &World, ix: &[usize]) -> usize {
    ix.iter()
        .filter(|&&i| matches!(w.agents[i].activity, Activity::Sleeping { .. }))
        .count()
}

#[test]
fn the_tired_lie_down_here_when_no_bed_can_be_walked_to() {
    let (mut w, ix) = scene(false, 0.05);
    for _ in 0..(2 * TICKS_PER_HOUR) {
        w.step();
    }
    assert_eq!(
        asleep(&w, &ix),
        6,
        "they are not lying down: bed chosen but unreachable"
    );
}

#[test]
fn with_a_ford_they_cross_to_their_own_beds() {
    let (mut w, ix) = scene(true, 0.05);
    for _ in 0..(2 * TICKS_PER_HOUR) {
        w.step();
    }
    let in_bed = ix
        .iter()
        .filter(|&&i| {
            matches!(
                w.agents[i].activity,
                Activity::Sleeping { bed: Some(_), .. }
            )
        })
        .count();
    assert!(in_bed >= 1, "with a way over, somebody reached their bed");
}
