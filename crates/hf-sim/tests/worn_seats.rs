//! #1726: a worn chair or stool rests a body less well than a sound one and is chosen after it,
//! not always before one a little farther off; mending it brings both back. A worn seat is still a
//! seat (it bears a body, only less well), and an unfinished one is none.

use hf_sim::houses::free_seat;
use hf_sim::ids::{StructureId, TilePos};
use hf_sim::mind::{Activity, Stay};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

fn flat(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 7;
    w.rebuild_caches();
    w.found_party(4);
    w.meta.autoplan = false;
    w
}

fn put(
    w: &mut World,
    kind: StructureKind,
    p: TilePos,
    progress: f32,
    condition: f32,
) -> StructureId {
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind,
        pos: p,
        material: Material::WOOD,
        progress,
        active: false,
        condition,
        owner: None,
        quality: 0.5,
    });
    id
}

fn seat_condition(w: &mut World, id: StructureId, c: f32) {
    w.structures
        .iter_mut()
        .find(|s| s.id == id)
        .unwrap()
        .condition = c;
}

/// Four hours' rest at the hearth on a seat of `kind` at this condition and `progress`, from 0.2.
fn rested(seed: u64, kind: StructureKind, progress: f32, condition: f32) -> f32 {
    let mut w = flat(seed);
    let i = 0;
    let p = TilePos::new(20, 20, 2);
    w.structures.retain(|s| s.pos != p);
    w.agents[i].pos = p;
    w.agents[i].from = p;
    w.agents[i].path.clear();
    w.agents[i].activity = Activity::Staying {
        why: Stay::AtHearth,
        ticks_left: (8 * TICKS_PER_HOUR) as u32,
    };
    w.agents[i].needs.comfort = 0.2;
    put(&mut w, kind, p, progress, condition);
    for _ in 0..4 * TICKS_PER_HOUR {
        w.meta.tick += 1;
        hf_sim::systems::needs::step(&mut w);
    }
    w.agents[i].needs.comfort
}

#[test]
fn a_worn_chair_rests_less_than_a_sound_one_and_mending_restores_it() {
    let sound = rested(4207, StructureKind::Chair, 1.0, 1.0);
    let worn = rested(4207, StructureKind::Chair, 1.0, 0.2);
    let wrecked = rested(4207, StructureKind::Chair, 1.0, 0.0);
    let bare = rested(4207, StructureKind::Chair, 0.5, 1.0);
    let mended = rested(4207, StructureKind::Chair, 1.0, 1.0);
    assert!(
        sound > worn && worn > wrecked,
        "sound {sound}, worn {worn}, wrecked {wrecked}"
    );
    assert!(
        wrecked > bare,
        "a wrecked chair still bears a body: {wrecked} against {bare}"
    );
    assert_eq!(mended, sound);
    // 0.2 at an eighth an hour for a chair: sound four hours gives 0.5 more; at a wear of 0.2 the
    // chair gives the share 0.6 of it, and at none, half.
    assert!((sound - 0.7).abs() < 0.001, "{sound}");
    assert!((worn - 0.5).abs() < 0.001, "{worn}");
    assert!((wrecked - 0.45).abs() < 0.001, "{wrecked}");
}

#[test]
fn a_worn_stool_rests_less_than_a_sound_one_too() {
    let sound = rested(4208, StructureKind::Stool, 1.0, 1.0);
    let worn = rested(4208, StructureKind::Stool, 1.0, 0.2);
    assert!(sound > worn, "sound {sound}, worn {worn}");
    assert!((sound - (0.2 + 4.0 / 12.0)).abs() < 0.001, "{sound}");
    assert!((worn - (0.2 + 4.0 / 12.0 * 0.6)).abs() < 0.001, "{worn}");
}

/// A seat with a table beside it, `d` tiles east of where the sitter stands at (20, 30), at `c`.
fn seat_at(w: &mut World, d: i32, c: f32) -> StructureId {
    let p = TilePos::new(20 + d, 30, 2);
    put(w, StructureKind::Table, p.offset(0, -1, 0), 1.0, 1.0);
    put(w, StructureKind::Chair, p, 1.0, c)
}

#[test]
fn a_worn_chair_a_step_off_beats_a_far_sound_one_but_not_one_close_by() {
    let near = TilePos::new(20, 30, 2);
    let who = hf_sim::ids::AgentId(0);
    // A worn chair one tile off counts as four, as against a sound one seven tiles off, which it
    // beats; against a sound one three tiles off, it does not.
    for (sound_at, worn_first) in [(7, true), (3, false)] {
        let mut w = flat(4209);
        let worn = seat_at(&mut w, 1, 0.2);
        let sound = seat_at(&mut w, sound_at, 1.0);
        w.rebuild_caches();
        w.ensure_nav();
        let first = free_seat(&w, near, 8, true, who).map(|s| s.0);
        assert_eq!(
            first,
            Some(if worn_first { worn } else { sound }),
            "sound seat {sound_at} tiles off"
        );
    }
}

#[test]
fn the_same_seat_is_chosen_again_once_it_is_mended() {
    let near = TilePos::new(20, 30, 2);
    let who = hf_sim::ids::AgentId(0);
    let mut w = flat(4210);
    let near_seat = seat_at(&mut w, 2, 1.0);
    let far_seat = seat_at(&mut w, 5, 1.0);
    w.rebuild_caches();
    w.ensure_nav();
    assert_eq!(
        free_seat(&w, near, 8, true, who).map(|s| s.0),
        Some(near_seat)
    );
    seat_condition(&mut w, near_seat, 0.0);
    assert_eq!(
        free_seat(&w, near, 8, true, who).map(|s| s.0),
        Some(far_seat),
        "worn through, the seat gives way to a sound one three tiles beyond"
    );
    seat_condition(&mut w, near_seat, 1.0);
    assert_eq!(
        free_seat(&w, near, 8, true, who).map(|s| s.0),
        Some(near_seat)
    );
}

#[test]
fn a_lone_worn_seat_is_still_a_seat_and_an_unfinished_one_is_none() {
    let near = TilePos::new(20, 30, 2);
    let who = hf_sim::ids::AgentId(0);
    let mut w = flat(4211);
    let only = seat_at(&mut w, 3, 0.0);
    w.rebuild_caches();
    w.ensure_nav();
    assert_eq!(free_seat(&w, near, 8, true, who).map(|s| s.0), Some(only));
    w.structures
        .iter_mut()
        .find(|s| s.id == only)
        .unwrap()
        .progress = 0.5;
    assert_eq!(free_seat(&w, near, 8, true, who), None);
}
