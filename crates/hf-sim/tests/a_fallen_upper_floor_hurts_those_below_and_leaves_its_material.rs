//! An upper room that loses its support comes down (building.rs `collapse_unsupported_upper`);
//! the fall used to be accounted only on the tiles it left (#2008): whoever stood in the room
//! under it was not hurt and not named in the event, and what the floor, its walls and its roof
//! were made of vanished. A falling roof (`step_roofs`) and a cave-in (underground `collapse`)
//! account for where they land; these pin the same for the upper floor.

use hf_sim::building::{self, Roof};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile};
use hf_sim::World;

/// The support: a built wall one step beside the floor and one level under it.
const SUPPORT: TilePos = TilePos::new(39, 40, 2);
/// The finished floor and, beside it, the upper wall; both are of the upper room.
const FLOOR: TilePos = TilePos::new(40, 40, 3);
const UPPER_WALL: TilePos = TilePos::new(41, 40, 3);
/// The tile in the room below that the floor lands on, and the one the wall lands on.
const UNDER_FLOOR: TilePos = TilePos::new(40, 40, 2);
const UNDER_WALL: TilePos = TilePos::new(41, 40, 2);

/// A small flat world with the upper room of tests/upper_collapse.rs: an oak floor at
/// (40,40,3) with a wood roof, an oak upper wall, one wood support. Four founded, placed by
/// name: on the floor, under it, beside the fall, and far off.
fn upper_room() -> (World, [AgentId; 4]) {
    let mut w = World::generate(48302, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(41, 45, 2);
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    w.designations.clear();
    w.grid.set(SUPPORT, Tile::solid(Material::WOOD));
    w.built_of.insert(SUPPORT, Material::OAK);
    w.grid.set(FLOOR, Tile::floor(Material::WOOD));
    w.built_of.insert(FLOOR, Material::OAK);
    w.grid.set(UPPER_WALL, Tile::solid(Material::WOOD));
    w.built_of.insert(UPPER_WALL, Material::OAK);
    w.roofs.insert(
        FLOOR,
        Roof {
            material: Material::WOOD,
            quality: 0.6,
            built: 0,
            snow: 0.0,
        },
    );
    w.rebuild_caches();
    w.ensure_nav();
    for (id, at) in ids.iter().zip([
        FLOOR,
        UNDER_FLOOR,
        TilePos::new(43, 43, 2),
        TilePos::new(50, 50, 2),
    ]) {
        let i = w.agents.iter().position(|a| a.id == *id).unwrap();
        w.agents[i].pos = at;
        w.agents[i].from = at;
        w.agents[i].path.clear();
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    (w, [ids[0], ids[1], ids[2], ids[3]])
}

/// Take the support away and let the building step find the room unsupported.
fn let_it_fall(w: &mut World) {
    w.grid.set(SUPPORT, Tile::AIR);
    w.built_of.remove(&SUPPORT);
    w.meta.tick = TICKS_PER_HOUR + 41;
    w.events.drain();
    building::step(w);
}

fn hurt_in_the_event(w: &World) -> Vec<AgentId> {
    w.events
        .pending
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::UpperFloorFell { hurt, .. } => Some(hurt.clone()),
            _ => None,
        })
        .expect("the upper room came down")
}

fn wounds(w: &World, who: AgentId) -> usize {
    w.agents
        .iter()
        .find(|a| a.id == who)
        .unwrap()
        .body
        .wounds
        .len()
}

/// How many of `kind` made of `material` lie on `at`.
fn lying(w: &World, kind: ItemKind, material: Material, at: TilePos) -> u32 {
    w.items
        .iter()
        .filter(|i| i.kind == kind && i.material == material && i.place == ItemPlace::Ground(at))
        .map(|i| i.count)
        .sum()
}

/// Everything of `kind` made of `material` on the ground anywhere.
fn lying_anywhere(w: &World, kind: ItemKind, material: Material) -> u32 {
    w.items
        .iter()
        .filter(|i| {
            i.kind == kind && i.material == material && matches!(i.place, ItemPlace::Ground(_))
        })
        .map(|i| i.count)
        .sum()
}

// ---------------------------------------------------------------------------------------------
// People.

#[test]
fn someone_standing_under_the_falling_floor_is_hurt_and_named_in_the_event() {
    let (mut w, [_, below, _, _]) = upper_room();
    let before = wounds(&w, below);
    let_it_fall(&mut w);
    assert_eq!(w.grid.get(FLOOR).shape, Shape::Open, "the floor came down");
    let hurt = hurt_in_the_event(&w);
    assert!(hurt.contains(&below), "hurt in the event: {hurt:?}");
    assert!(wounds(&w, below) > before, "and wounded");
    let who = w.agents.iter().find(|a| a.id == below).unwrap();
    assert_eq!(
        who.pos, UNDER_FLOOR,
        "they are not moved: the room is theirs"
    );
}

#[test]
fn someone_on_the_floor_is_still_hurt_and_moved_off_it() {
    let (mut w, [on, _, _, _]) = upper_room();
    let before = wounds(&w, on);
    let_it_fall(&mut w);
    assert!(hurt_in_the_event(&w).contains(&on));
    assert!(wounds(&w, on) > before);
    let who = w.agents.iter().find(|a| a.id == on).unwrap();
    assert!(w.grid.walkable(who.pos), "set down on open ground");
}

#[test]
fn someone_beside_the_fall_or_far_off_is_not_hurt() {
    let (mut w, [_, _, beside, far]) = upper_room();
    let b = (wounds(&w, beside), wounds(&w, far));
    let_it_fall(&mut w);
    let hurt = hurt_in_the_event(&w);
    assert!(!hurt.contains(&beside) && !hurt.contains(&far), "{hurt:?}");
    assert_eq!((wounds(&w, beside), wounds(&w, far)), b);
}

#[test]
fn the_event_names_exactly_those_on_the_floor_and_under_it() {
    let (mut w, [on, below, _, _]) = upper_room();
    let_it_fall(&mut w);
    let mut hurt = hurt_in_the_event(&w);
    hurt.sort();
    let mut want = vec![on, below];
    want.sort();
    assert_eq!(hurt, want);
}

// ---------------------------------------------------------------------------------------------
// Material.

#[test]
fn the_floor_the_wall_and_the_roof_leave_their_wood_where_they_fell() {
    let (mut w, _) = upper_room();
    let oak_before = lying_anywhere(&w, ItemKind::Log, Material::OAK);
    let wood_before = lying_anywhere(&w, ItemKind::Log, Material::WOOD);
    let_it_fall(&mut w);
    assert_eq!(
        lying(&w, ItemKind::Log, Material::OAK, UNDER_FLOOR),
        1,
        "the floor"
    );
    assert_eq!(
        lying(&w, ItemKind::Log, Material::OAK, UNDER_WALL),
        1,
        "the wall"
    );
    assert_eq!(
        lying(&w, ItemKind::Log, Material::WOOD, UNDER_FLOOR),
        1,
        "the roof"
    );
    assert_eq!(
        lying_anywhere(&w, ItemKind::Log, Material::OAK),
        oak_before + 2
    );
    assert_eq!(
        lying_anywhere(&w, ItemKind::Log, Material::WOOD),
        wood_before + 1
    );
}

#[test]
fn a_thatch_roof_leaves_wood() {
    let (mut w, _) = upper_room();
    w.roofs.get_mut(&FLOOR).unwrap().material = Material::THATCH;
    let wood_before = lying_anywhere(&w, ItemKind::Log, Material::WOOD);
    let_it_fall(&mut w);
    assert_eq!(
        lying_anywhere(&w, ItemKind::Log, Material::WOOD),
        wood_before + 1,
        "as step_roofs leaves wood for thatch"
    );
    assert_eq!(lying_anywhere(&w, ItemKind::Log, Material::THATCH), 0);
}

#[test]
fn a_stone_wall_leaves_rough_stone_not_a_log() {
    let (mut w, _) = upper_room();
    w.grid.set(UPPER_WALL, Tile::solid(Material::STONE_BLOCK));
    w.built_of.insert(UPPER_WALL, Material::GRANITE);
    let stone_before = lying_anywhere(&w, ItemKind::RoughStone, Material::GRANITE);
    let_it_fall(&mut w);
    assert_eq!(
        lying(&w, ItemKind::RoughStone, Material::GRANITE, UNDER_WALL),
        1
    );
    assert_eq!(
        lying_anywhere(&w, ItemKind::RoughStone, Material::GRANITE),
        stone_before + 1
    );
    assert_eq!(
        lying(&w, ItemKind::Log, Material::GRANITE, UNDER_WALL),
        0,
        "no log of stone"
    );
}

#[test]
fn what_falls_on_solid_ground_goes_to_open_ground_beside_it() {
    // A second floor tile whose tile below is natural rock (not built, so it holds nothing up):
    // it falls with the room, and what it was made of cannot lie inside the rock.
    let (mut w, _) = upper_room();
    let floor2 = TilePos::new(40, 41, 3);
    let rock = TilePos::new(40, 41, 2);
    w.grid.set(floor2, Tile::floor(Material::WOOD));
    w.built_of.insert(floor2, Material::PINE);
    w.grid.set(rock, Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    w.ensure_nav();
    let pine_before = lying_anywhere(&w, ItemKind::Log, Material::PINE);
    let_it_fall(&mut w);
    assert_eq!(
        w.grid.get(floor2).shape,
        Shape::Open,
        "it fell with the room"
    );
    assert_eq!(
        lying_anywhere(&w, ItemKind::Log, Material::PINE),
        pine_before + 1,
        "its material was kept"
    );
    let at = w
        .items
        .iter()
        .find(|i| i.kind == ItemKind::Log && i.material == Material::PINE)
        .map(|i| i.place)
        .unwrap();
    match at {
        ItemPlace::Ground(p) => {
            assert_ne!(p, rock, "not inside the rock");
            assert!(w.grid.walkable(p), "{p:?} is open ground");
        }
        other => panic!("on the ground: {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// Controls: nothing falls, nothing changes.

#[test]
fn while_the_support_stands_nobody_is_hurt_and_nothing_is_left() {
    let (mut w, [on, below, _, _]) = upper_room();
    let oak = lying_anywhere(&w, ItemKind::Log, Material::OAK);
    let wood = lying_anywhere(&w, ItemKind::Log, Material::WOOD);
    let b = (wounds(&w, on), wounds(&w, below));
    w.meta.tick = TICKS_PER_HOUR + 41;
    w.events.drain();
    building::step(&mut w);
    assert_eq!(w.grid.get(FLOOR).shape, Shape::Floor, "the floor stands");
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::UpperFloorFell { .. })));
    assert_eq!((wounds(&w, on), wounds(&w, below)), b);
    assert_eq!(lying_anywhere(&w, ItemKind::Log, Material::OAK), oak);
    assert_eq!(lying_anywhere(&w, ItemKind::Log, Material::WOOD), wood);
}
