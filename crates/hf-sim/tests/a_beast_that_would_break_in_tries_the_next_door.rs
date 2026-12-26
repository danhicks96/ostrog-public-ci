//! #2070: a beast that has come to break in tries the next door when the nearest has no way up
//! to it.
//!
//! `break_in` took the one nearest breakable door among those that lead into the space of
//! someone under a roof, and looked for a tile beside it to stand on and walk to. When none of the
//! four could be (the door's one dry approach under deep water), the visit ended: no second door
//! was ever tried, however near and however open, and a beast held off by one flooded doorstep
//! never tried the open door of the next house.
//!
//! The doors are now tried in the order of their distance, and the beast goes for the first with a
//! tile beside it that it can stand on and walk to, or breaks the one it already stands beside.

use hf_sim::agents::Species;
use hf_sim::genetics::{body, locus};
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile, TileFlags};
use hf_sim::World;

/// A flat empty meadow, no people, no animals, no plants.
fn meadow() -> World {
    let mut w = World::generate(2070, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 5;
    w.rebuild_caches();
    w
}

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

/// A stone house five tiles across about (cx, cy), roofed over its inner three by three, with an
/// oak door in the middle of its east wall, and a person of the community standing in it.
fn house(w: &mut World, cx: i32, cy: i32) -> TilePos {
    for dy in -2i32..=2 {
        for dx in -2i32..=2 {
            let p = at(cx + dx, cy + dy);
            if dx.abs() == 2 || dy.abs() == 2 {
                w.grid.set(p, Tile::solid(Material::STONE_BLOCK));
                w.built_of.insert(p, Material::GRANITE);
            } else {
                w.grid.set(p.offset(0, 0, 1), Tile::solid(Material::WOOD));
            }
        }
    }
    let door = at(cx + 2, cy);
    let mut t = Tile::solid(Material::WOOD);
    t.flags = TileFlags(TileFlags::DOOR);
    w.grid.set(door, t);
    w.built_of.insert(door, Material::OAK);
    w.spawn_agent(Species::Person, at(cx, cy));
    door
}

/// A grown bear of middling size standing at `p`.
fn bear(w: &mut World, p: TilePos) -> usize {
    let id = w.spawn_agent(Species::Bear, p);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].born = w.meta.tick as i64 - 10 * TICKS_PER_YEAR as i64;
    w.agents[i].genome.body[body::SIZE] = 128;
    w.agents[i].genome.loci[locus::BUILD] = 128;
    let mut nonce = 0u8;
    while w.agents[i].build() != hf_sim::size::Build::Plain {
        w.agents[i].genome.loci[locus::LONGEVITY] = nonce;
        nonce += 1;
    }
    i
}

/// Deep water over the ground on the three tiles outside `door` (the one in front of it and the
/// two beside that), so that nothing can be stood on there and no way leads past them.
fn flood_doorstep(w: &mut World, door: TilePos) {
    for dy in -1..=1 {
        w.grid.set(
            door.offset(1, dy, -1),
            Tile {
                material: Material::WATER,
                shape: hf_sim::world::Shape::Open,
                flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
            },
        );
    }
}

fn settle(w: &mut World) {
    w.rebuild_caches();
    w.ensure_nav();
}

/// One visit: the bear back at `start`, `break_in` called as the predator rule calls it.
fn visit(w: &mut World, b: usize, start: TilePos) -> (bool, Option<TilePos>) {
    w.agents[b].pos = start;
    w.agents[b].path.clear();
    w.agents[b].activity = hf_sim::mind::Activity::Idle;
    w.agents[b].work_cooldowns.clear();
    let did = hf_sim::systems::animals::break_in(w, b);
    let to = match w.agents[b].activity {
        hf_sim::mind::Activity::Wandering { to } => Some(to),
        _ => None,
    };
    (did, to)
}

/// Is `p` one of the four tiles beside `door`.
fn beside(p: TilePos, door: TilePos) -> bool {
    p.z == door.z && (p.x - door.x).abs() + (p.y - door.y).abs() == 1
}

#[test]
fn a_flooded_doorstep_leaves_the_door_without_a_way_to_it() {
    // The fixture: the nearer house's door has a person inside, its only outside tile in deep
    // water, and the bear cannot stand on any tile beside it.
    let mut w = meadow();
    let near = house(&mut w, 30, 30);
    flood_doorstep(&mut w, near);
    settle(&mut w);
    assert!(
        !w.grid.walkable(near.offset(1, 0, 0)),
        "the doorstep is water"
    );
    let b = bear(&mut w, at(40, 30));
    settle(&mut w);
    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        let p = near.offset(dx, dy, 0);
        assert!(
            !(w.grid.walkable(p) && w.nav.as_ref().unwrap().reach(w.agents[b].pos, p)),
            "{p:?} can be stood on and walked to"
        );
    }
}

#[test]
fn a_bear_goes_to_the_open_door_when_the_nearer_one_is_flooded() {
    // The issue's case: house A's door is the nearer, with its doorstep under deep water; house B's
    // door is further off and open.
    let mut w = meadow();
    let near = house(&mut w, 30, 30);
    flood_doorstep(&mut w, near);
    let far = house(&mut w, 30, 50);
    let b = bear(&mut w, at(40, 30));
    settle(&mut w);
    for _ in 0..10 {
        let (did, to) = visit(&mut w, b, at(40, 30));
        assert!(did, "it took its turn");
        let to = to.expect("it set a course");
        assert!(beside(to, far), "{to:?} is beside the far door {far:?}");
    }
}

#[test]
fn a_bear_takes_the_nearest_of_the_doors_it_can_reach() {
    // Two open doors and a flooded one nearest: the nearer open one.
    let mut w = meadow();
    let flooded = house(&mut w, 30, 30);
    flood_doorstep(&mut w, flooded);
    let nearer = house(&mut w, 30, 42);
    let farther = house(&mut w, 30, 54);
    let b = bear(&mut w, at(40, 30));
    settle(&mut w);
    let (did, to) = visit(&mut w, b, at(40, 30));
    assert!(did);
    let to = to.expect("it set a course");
    assert!(
        beside(to, nearer),
        "{to:?} is beside {nearer:?}, not {farther:?}"
    );
}

#[test]
fn a_bear_goes_to_the_one_open_door() {
    // Control: one house, its doorstep open: the bear sets out for a tile beside the door.
    let mut w = meadow();
    let door = house(&mut w, 30, 30);
    let b = bear(&mut w, at(40, 30));
    settle(&mut w);
    let (did, to) = visit(&mut w, b, at(40, 30));
    assert!(did);
    assert!(beside(to.expect("a course"), door));
}

#[test]
fn a_bear_with_only_a_flooded_door_does_nothing() {
    // Control: no door it can get to, no turn taken, now as before.
    let mut w = meadow();
    let door = house(&mut w, 30, 30);
    flood_doorstep(&mut w, door);
    let b = bear(&mut w, at(40, 30));
    settle(&mut w);
    let (did, to) = visit(&mut w, b, at(40, 30));
    assert!(!did);
    assert_eq!(to, None);
    assert!(
        w.grid.get(door).flags.has(TileFlags::DOOR),
        "the door stands"
    );
}

#[test]
fn a_bear_beside_a_door_breaks_it() {
    // Control: standing beside the nearest door, the bear breaks it.
    let mut w = meadow();
    let door = house(&mut w, 30, 30);
    let b = bear(&mut w, door.offset(1, 0, 0));
    settle(&mut w);
    let did = hf_sim::systems::animals::break_in(&mut w, b);
    assert!(did);
    assert!(
        !w.grid.get(door).flags.has(TileFlags::DOOR),
        "the door is down"
    );
}
