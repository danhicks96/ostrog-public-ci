//! #2029: a light that cannot be seen from where a person stands does not keep the night dark
//! off them.
//!
//! `underground::night_dark` took any lit light-giving structure or fire within six tiles on the
//! same level as reason enough for an awake person out of doors at night to feel no dark, with no
//! thought of what lay between: a hearth sealed in a stone ring, or inside a closed house, did as
//! much for someone standing outside it as a hearth beside them in the open. It now asks of each
//! such light what the below-ground light model asks (`underground::glow`): the ray from the
//! light to the person is not shut off by solid rock or a wall.

use hf_sim::ids::TilePos;
use hf_sim::mind::thoughts::ThoughtKind::NightDark;
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

/// One awake person standing in the open on flat ground, with no light anywhere, and the hour
/// set to 01:00.
fn night() -> (World, usize, TilePos) {
    let mut w = World::generate(5107, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.meta.autoplan = false;
    w.structures.clear();
    w.fires.clear();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let at = w.grid.surface(30, 30);
    w.agents[i].pos = at;
    w.meta.tick = 3 * TICKS_PER_DAY + TICKS_PER_HOUR;
    (w, i, at)
}

fn lit_hearth(w: &mut World, at: TilePos) {
    w.place_structure(StructureKind::Hearth, at, Material::GRANITE, true);
}

/// Granite on the eight sides of `p`, two high.
fn ring(w: &mut World, p: TilePos) {
    for z in p.z..=p.z + 1 {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx, dy) != (0, 0) {
                    w.grid.set(
                        TilePos::new(p.x + dx, p.y + dy, z),
                        Tile::solid(Material::GRANITE),
                    );
                }
            }
        }
    }
}

/// Whether the person feels the dark when the planner of moods runs at this hour.
fn feels_the_dark(w: &mut World, i: usize) -> bool {
    for a in w.agents.iter_mut() {
        a.thoughts.list.clear();
        a.activity = Activity::Idle;
    }
    hf_sim::underground::step(w);
    w.agents[i].thoughts.has(NightDark)
}

#[test]
fn with_no_light_anywhere_the_open_night_is_dark() {
    let (mut w, i, _) = night();
    assert!(feels_the_dark(&mut w, i));
}

#[test]
fn a_lit_hearth_beside_them_in_the_open_keeps_the_dark_off() {
    let (mut w, i, at) = night();
    lit_hearth(&mut w, at.offset(5, 0, 0));
    assert!(!feels_the_dark(&mut w, i));
}

#[test]
fn a_lit_hearth_sealed_in_stone_does_not() {
    let (mut w, i, at) = night();
    let hearth = at.offset(5, 0, 0);
    lit_hearth(&mut w, hearth);
    ring(&mut w, hearth);
    assert!(feels_the_dark(&mut w, i));
}

#[test]
fn a_lit_hearth_behind_a_wall_across_the_way_does_not() {
    let (mut w, i, at) = night();
    lit_hearth(&mut w, at.offset(5, 0, 0));
    for dy in -2..=2 {
        for z in at.z..=at.z + 1 {
            w.grid.set(
                TilePos::new(at.x + 2, at.y + dy, z),
                Tile::solid(Material::GRANITE),
            );
        }
    }
    assert!(feels_the_dark(&mut w, i));
}

#[test]
fn a_wall_that_is_not_in_the_way_changes_nothing() {
    // Control: the same wall, off to one side of the line from the light to the person.
    let (mut w, i, at) = night();
    lit_hearth(&mut w, at.offset(5, 0, 0));
    for dy in 3..=6 {
        for z in at.z..=at.z + 1 {
            w.grid.set(
                TilePos::new(at.x + 2, at.y + dy, z),
                Tile::solid(Material::GRANITE),
            );
        }
    }
    assert!(!feels_the_dark(&mut w, i));
}

#[test]
fn the_six_tile_reach_of_a_light_is_kept() {
    // Control: six tiles off in the open still keeps the dark off; seven does not.
    let (mut w, i, at) = night();
    lit_hearth(&mut w, at.offset(6, 0, 0));
    assert!(!feels_the_dark(&mut w, i));
    let (mut w, i, at) = night();
    lit_hearth(&mut w, at.offset(7, 0, 0));
    assert!(feels_the_dark(&mut w, i));
}

#[test]
fn a_light_in_the_next_room_with_the_door_open_still_lights_the_way() {
    // Control: a ring with one tile of it left open on the person's side lets the ray through.
    let (mut w, i, at) = night();
    let hearth = at.offset(5, 0, 0);
    lit_hearth(&mut w, hearth);
    ring(&mut w, hearth);
    for z in hearth.z..=hearth.z + 1 {
        w.grid
            .set(TilePos::new(hearth.x - 1, hearth.y, z), Tile::AIR);
    }
    assert!(!feels_the_dark(&mut w, i));
}
