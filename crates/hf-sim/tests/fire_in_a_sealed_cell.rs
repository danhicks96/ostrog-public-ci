//! #1606: a fire that starts under people and goods, or burns on them later, moves them to a tile
//! beside it, but never across rock. With every neighbour shut it carried them to open ground
//! two or three tiles off, through the wall; the pocket rescue is for a builder closing a wall
//! (work.rs `displace_from`) and keeps its own behaviour.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::StructureKind;
use hf_sim::systems::{hazards, work};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const CELL: TilePos = TilePos::new(30, 30, 2);
const EXIT: TilePos = TilePos::new(31, 30, 2);

/// A wooden bench at `CELL` ringed by granite on all eight sides, open ground beyond it; with
/// `door` the tile east of it is left open. Five planks lie at the bench.
fn cell(door: bool) -> World {
    let mut w = World::generate(1606, GenParams::small());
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
    w.create_item_of(
        ItemKind::Plank,
        Material::OAK,
        5,
        ItemPlace::Ground(CELL),
        0.6,
        "test",
    );
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn planks_at(w: &World) -> Vec<TilePos> {
    w.items
        .iter()
        .filter(|i| i.kind == ItemKind::Plank)
        .filter_map(|i| match i.place {
            ItemPlace::Ground(p) => Some(p),
            _ => None,
        })
        .collect()
}

fn at(w: &World, id: AgentId) -> TilePos {
    w.agents.iter().find(|a| a.id == id).unwrap().pos
}

/// A person and a body at `CELL`.
fn people(w: &mut World) -> (AgentId, AgentId) {
    let person = w.spawn_agent(Species::Person, CELL);
    let body = w.spawn_agent(Species::Person, CELL);
    let i = w.agents.iter().position(|a| a.id == body).unwrap();
    w.agents[i].alive = false;
    (person, body)
}

#[test]
fn a_sealed_cell_keeps_everyone_and_everything_in_it_when_the_fire_starts() {
    let mut w = cell(false);
    let (person, body) = people(&mut w);
    assert!(w.ignite(CELL, "test"), "the bench burns");
    assert_eq!(at(&w, person), CELL, "the person stays");
    assert_eq!(at(&w, body), CELL, "the body stays");
    assert_eq!(planks_at(&w), vec![CELL], "the planks stay");
}

#[test]
fn a_cell_with_a_door_still_steps_them_out_of_it() {
    let mut w = cell(true);
    let (person, body) = people(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, person), EXIT, "the person steps through the door");
    assert_eq!(at(&w, body), EXIT, "the body is carried to it");
    assert_eq!(planks_at(&w), vec![EXIT], "the planks too");
}

#[test]
fn someone_who_comes_to_a_burning_sealed_cell_is_not_thrown_out_of_it() {
    let mut w = cell(false);
    assert!(w.ignite(CELL, "test"));
    let person = w.spawn_agent(Species::Person, CELL);
    hazards::step(&mut w);
    assert_eq!(
        at(&w, person),
        CELL,
        "burned where they stand, not carried off"
    );
}

#[test]
fn someone_who_comes_to_a_burning_cell_with_a_door_steps_out_of_it() {
    let mut w = cell(true);
    assert!(w.ignite(CELL, "test"));
    let person = w.spawn_agent(Species::Person, CELL);
    hazards::step(&mut w);
    assert_eq!(at(&w, person), EXIT);
}

#[test]
fn a_builder_closing_a_wall_is_still_rescued_from_a_pocket() {
    // The construction path keeps its own rule: nobody and nothing is left inside the wall.
    let mut w = cell(false);
    let (person, _) = people(&mut w);
    work::displace_from(&mut w, CELL);
    let to = at(&w, person);
    assert_ne!(to, CELL, "put out of the pocket");
    assert!(
        w.grid.walkable(to) && to.dist(CELL) <= 3,
        "on open ground near it"
    );
    assert!(
        planks_at(&w).iter().all(|p| *p != CELL),
        "and the planks with them"
    );
}

/// A goat at `CELL`.
fn goat(w: &mut World) -> AgentId {
    w.spawn_agent(Species::Goat, CELL)
}

#[test]
fn a_goat_is_kept_in_a_sealed_cell_by_the_fire_and_steps_out_by_a_door() {
    let mut w = cell(false);
    let sealed = goat(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, sealed), CELL, "the goat stays in the sealed cell");

    let mut w = cell(true);
    let by_the_door = goat(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, by_the_door), EXIT, "the goat steps out by the door");
}

#[test]
fn a_goat_that_comes_to_a_burning_sealed_cell_is_not_thrown_out_of_it() {
    let mut w = cell(false);
    assert!(w.ignite(CELL, "test"));
    let g = goat(&mut w);
    hazards::step(&mut w);
    assert_eq!(at(&w, g), CELL);
}

#[test]
fn loose_stock_on_open_ground_is_still_moved_aside_when_its_tile_ignites() {
    // The control that tells the two apart: no wall at all. The fire still moves the stock one
    // step off its own tile, as before; what it no longer does is carry it across rock.
    let mut w = World::generate(1606, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.place_structure(StructureKind::Workbench, CELL, Material::WOOD, false);
    w.create_item_of(
        ItemKind::Plank,
        Material::OAK,
        5,
        ItemPlace::Ground(CELL),
        0.6,
        "test",
    );
    w.rebuild_caches();
    w.ensure_nav();
    assert!(w.ignite(CELL, "test"));
    let planks = planks_at(&w);
    assert_eq!(planks.len(), 1);
    assert_ne!(planks[0], CELL, "moved off the burning tile");
    assert_eq!(planks[0].dist(CELL), 1, "to the tile beside it: {planks:?}");
}
