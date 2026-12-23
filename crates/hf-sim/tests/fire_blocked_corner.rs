//! #1930: a fire moves whoever and whatever stands on its tile to a tile beside it, but never
//! diagonally past a solid tile. A cell shut on all four sides but open at its four corners
//! carried them through the rock to a diagonal, where nobody could have walked; they stay where
//! they stand now, as in a cell shut on all eight sides (#1606). A side that is burning, deep
//! water or a drop does not shut a corner (the maintainer's ruling on the issue: solid only), so
//! someone ringed by fire still gets out across one. The builder's pocket rescue keeps its own
//! behaviour.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::StructureKind;
use hf_sim::systems::{hazards, work};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile, TileFlags};
use hf_sim::World;

const CELL: TilePos = TilePos::new(30, 30, 2);
const EAST: TilePos = TilePos::new(31, 30, 2);

/// A wooden bench at `CELL` with granite on each of its four sides except the ones named in
/// `open` (offsets), and open ground on its four corners and beyond. Five planks lie at the bench.
fn cell(open: &[(i32, i32)]) -> World {
    let mut w = World::generate(1930, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.place_structure(StructureKind::Workbench, CELL, Material::WOOD, false);
    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        if !open.contains(&(dx, dy)) {
            w.grid
                .set(CELL.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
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

/// A person, a body and a kept goat at `CELL`.
fn crowd(w: &mut World) -> (AgentId, AgentId, AgentId) {
    let person = w.spawn_agent(Species::Person, CELL);
    let body = w.spawn_agent(Species::Person, CELL);
    let i = w.agents.iter().position(|a| a.id == body).unwrap();
    w.agents[i].alive = false;
    let goat = w.spawn_agent(Species::Goat, CELL);
    (person, body, goat)
}

#[test]
fn the_corners_of_a_shut_cell_are_open_ground() {
    // The staging: the four corners can be walked, and nobody can walk to one from the cell.
    let w = cell(&[]);
    for (dx, dy) in [(1, 1), (-1, 1), (1, -1), (-1, -1)] {
        assert!(w.grid.walkable(CELL.offset(dx, dy, 0)), "corner {dx},{dy}");
    }
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(CELL, CELL.offset(1, 1, 0)));
}

#[test]
fn a_cell_open_only_at_its_corners_keeps_everyone_and_everything_in_it_when_the_fire_starts() {
    let mut w = cell(&[]);
    let (person, body, goat) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"), "the bench burns");
    assert_eq!(at(&w, person), CELL, "the person stays");
    assert_eq!(at(&w, body), CELL, "the body stays");
    assert_eq!(at(&w, goat), CELL, "the goat stays");
    assert_eq!(planks_at(&w), vec![CELL], "the planks stay");
}

#[test]
fn someone_who_comes_to_a_burning_cell_open_only_at_its_corners_is_not_carried_through_one() {
    let mut w = cell(&[]);
    assert!(w.ignite(CELL, "test"));
    let person = w.spawn_agent(Species::Person, CELL);
    hazards::step(&mut w);
    assert_eq!(at(&w, person), CELL, "burned where they stand");
}

#[test]
fn a_cell_open_on_one_side_still_steps_them_out_of_it_that_way() {
    let mut w = cell(&[(1, 0)]);
    let (person, body, goat) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, person), EAST, "the person steps through the opening");
    assert_eq!(at(&w, body), EAST, "the body is carried to it");
    assert_eq!(at(&w, goat), EAST, "the goat steps out");
    assert_eq!(planks_at(&w), vec![EAST], "the planks too");
}

#[test]
fn a_cell_open_on_one_side_does_not_send_them_diagonally_past_the_shut_one() {
    // North is open, east shut: the corner north-east lies behind the shut side, so it is not
    // a way out, and north is.
    let mut w = cell(&[(0, 1)]);
    let (person, _, _) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, person), CELL.offset(0, 1, 0));
}

#[test]
fn a_builder_closing_a_wall_is_still_rescued_from_a_pocket_open_only_at_its_corners() {
    // The construction path keeps its own rule: nobody and nothing is left inside the wall.
    let mut w = cell(&[]);
    let (person, _, _) = crowd(&mut w);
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

/// The tiles beside `CELL` at the given offsets, turned into `tile`, with the rest of the cell as
/// `cell(&[])` leaves it (solid), so the corners beyond the two named are shut by their other
/// side and the only diagonal left is the one between them.
fn cell_with_sides(sides: &[(i32, i32)], tile: Tile) -> World {
    let mut w = cell(sides);
    for (dx, dy) in sides {
        w.grid.set(CELL.offset(*dx, *dy, 0), tile);
    }
    w.rebuild_caches();
    w.ensure_nav();
    w
}

const NORTH_EAST: TilePos = TilePos::new(31, 31, 2);

#[test]
fn someone_ringed_by_fire_on_all_four_sides_steps_out_across_a_corner() {
    // Four benches burning on the cardinals: the sides are fire, not rock, so the corners are
    // open to a fire's step aside though no one could walk across a burning tile.
    let mut w = cell(&[(0, 1), (1, 0), (0, -1), (-1, 0)]);
    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        let p = CELL.offset(dx, dy, 0);
        w.place_structure(StructureKind::Workbench, p, Material::WOOD, false);
        assert!(w.ignite(p, "test"), "the bench beside it burns");
        assert!(w.grid.get(p).flags.has(TileFlags::FIRE), "ringed by fire");
        assert!(!w.grid.walkable(p) && !w.grid.get(p).is_solid());
    }
    let (person, body, goat) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    for (who, what) in [(person, "person"), (body, "body"), (goat, "goat")] {
        let to = at(&w, who);
        assert_ne!(to, CELL, "the {what} steps out");
        assert_eq!(to.dist(CELL), 1, "the {what} to a tile beside it, {to:?}");
        assert_ne!(to.x, CELL.x, "the {what} on a corner, {to:?}");
        assert_ne!(to.y, CELL.y, "the {what} on a corner, {to:?}");
    }
}

#[test]
fn a_corner_whose_sides_are_deep_water_is_open_to_a_fire_s_step_aside() {
    let deep = Tile {
        material: Material::WATER,
        shape: hf_sim::world::Shape::Open,
        flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
    };
    let mut w = cell_with_sides(&[(0, 1), (1, 0)], deep);
    for (dx, dy) in [(0, 1), (1, 0)] {
        let p = CELL.offset(dx, dy, 0);
        assert!(
            !w.grid.walkable(p) && !w.grid.get(p).is_solid(),
            "deep water"
        );
    }
    let (person, _, _) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, person), NORTH_EAST);
}

#[test]
fn a_corner_whose_sides_are_a_drop_is_open_to_a_fire_s_step_aside() {
    // The ground under the two sides is gone, so they are air with nothing to stand on.
    let mut w = cell(&[(0, 1), (1, 0)]);
    for (dx, dy) in [(0, 1), (1, 0)] {
        let p = CELL.offset(dx, dy, 0);
        w.grid.set(p.offset(0, 0, -1), Tile::AIR);
        w.grid.set(p, Tile::AIR);
    }
    w.rebuild_caches();
    w.ensure_nav();
    for (dx, dy) in [(0, 1), (1, 0)] {
        let p = CELL.offset(dx, dy, 0);
        assert!(!w.grid.walkable(p) && !w.grid.get(p).is_solid(), "a drop");
    }
    let (person, _, _) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, person), NORTH_EAST);
}

#[test]
fn a_corner_with_one_solid_side_stays_shut_whatever_the_other_is() {
    // North is deep water, east is rock: the north-east corner is shut by the rock.
    let deep = Tile {
        material: Material::WATER,
        shape: hf_sim::world::Shape::Open,
        flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
    };
    let mut w = cell(&[(0, 1)]);
    w.grid.set(CELL.offset(0, 1, 0), deep);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(w.grid.get(CELL.offset(1, 0, 0)).is_solid());
    let (person, _, _) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, person), CELL, "nowhere to go but through rock");
}

#[test]
fn a_stair_beside_the_cell_is_still_a_way_out_for_the_fire_s_step() {
    // A stair tile entered from the side is walkable ground, not rock: with the other three
    // sides shut, a fire on the cell steps whoever and whatever is on it onto the stair, as it
    // does through an open side (#1930's stair control).
    let mut w = cell(&[(1, 0)]);
    w.grid.set(
        EAST,
        Tile {
            material: Material::GRANITE,
            shape: hf_sim::world::Shape::StairsBoth,
            flags: TileFlags::NONE,
        },
    );
    w.rebuild_caches();
    w.ensure_nav();
    assert!(w.grid.walkable(EAST), "the stair can be stood on");
    assert!(!w.grid.get(EAST).is_solid(), "and is not rock");
    let (person, body, goat) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_eq!(at(&w, person), EAST, "the person steps onto the stair");
    assert_eq!(at(&w, body), EAST, "the body is carried to it");
    assert_eq!(at(&w, goat), EAST, "the goat steps out");
    assert_eq!(planks_at(&w), vec![EAST], "the planks too");
}

#[test]
fn a_stair_on_one_side_does_not_open_the_corner_behind_a_shut_side() {
    // The stair side is not rock, but the north side is: the corner between them is shut by
    // the north side, and the stair itself is the way out.
    let mut w = cell(&[(1, 0)]);
    w.grid.set(
        EAST,
        Tile {
            material: Material::GRANITE,
            shape: hf_sim::world::Shape::StairsBoth,
            flags: TileFlags::NONE,
        },
    );
    w.rebuild_caches();
    w.ensure_nav();
    let (person, _, _) = crowd(&mut w);
    assert!(w.ignite(CELL, "test"));
    assert_ne!(at(&w, person), NORTH_EAST, "not across the shut corner");
    assert_eq!(at(&w, person), EAST);
}
