//! #1672: a person who cannot leave a burning tile holds what they carry in the flames. What
//! burns goes with the fire, what does not is kept, and someone who steps out keeps it all.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::StructureKind;
use hf_sim::systems::hazards;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const CELL: TilePos = TilePos::new(30, 30, 2);
const EXIT: TilePos = TilePos::new(31, 30, 2);

fn cell(door: bool) -> World {
    let mut w = World::generate(1672, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.place_structure(StructureKind::Workbench, CELL, Material::WOOD, false);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let q = CELL.offset(dx, dy, 0);
            if q != CELL && !(door && q == EXIT) {
                w.grid.set(q, Tile::solid(Material::GRANITE));
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn carried(w: &World, kind: ItemKind) -> u32 {
    let who = w.agents.last().unwrap().id;
    w.items
        .iter()
        .filter(|i| i.kind == kind && i.place == ItemPlace::Carried(who))
        .map(|i| i.count)
        .sum()
}

fn carrier(w: &mut World) {
    let who = w.spawn_agent(Species::Person, CELL);
    for (k, m) in [
        (ItemKind::Log, Material::OAK),
        (ItemKind::RoughStone, Material::GRANITE),
    ] {
        w.create_item_of(k, m, 3, ItemPlace::Carried(who), 0.8, "test");
    }
}

#[test]
fn a_person_trapped_on_a_burning_tile_loses_what_burns_and_keeps_the_rest() {
    let mut w = cell(false);
    carrier(&mut w);
    assert!(w.ignite(CELL, "test"));
    hazards::step(&mut w);
    assert_eq!(carried(&w, ItemKind::Log), 0, "the logs burn");
    assert_eq!(carried(&w, ItemKind::RoughStone), 3, "the stone does not");
}

#[test]
fn a_person_who_steps_out_of_the_fire_keeps_everything() {
    let mut w = cell(true);
    carrier(&mut w);
    assert!(w.ignite(CELL, "test"));
    hazards::step(&mut w);
    assert_eq!(carried(&w, ItemKind::Log), 3);
    assert_eq!(carried(&w, ItemKind::RoughStone), 3);
}
