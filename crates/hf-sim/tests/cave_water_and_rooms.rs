//! Cave water, fishing and rooms: #1614 (a seep follows its water on), #1615 (a strike fills
//! only the open space joined to the cut), #1616 (a cave pool and a lake above keep their own
//! fish), #1618 (a fishing order goes to a bank the settlement can walk to), #1630 (rain after
//! a roof loss does not spoil container food as if it lay open), #1649 (an upper bedroom counts,
//! and a room with no cover left does not).

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{EventId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::society::HousePlan;
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn open_water(w: &mut World, p: TilePos) {
    let mut t = w.grid.get(p);
    t.flags = t.flags.with(TileFlags::WATER);
    w.grid.set(p, t);
}

fn cut(w: &mut World, at: TilePos) {
    w.grid.set(at, Tile::AIR);
    let agent = w.agents[0].id;
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        Some(at),
        Severity::Minor,
        EventKind::Mined {
            agent,
            at,
            found: None,
            rock: None,
        },
    );
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::aquifer::observe(w);
}

fn wet_rock(w: &World) -> TilePos {
    for y in 8..50 {
        for x in 8..40 {
            for depth in 3..8 {
                let p = TilePos::new(x, y, w.grid.ground_z(x, y) - depth);
                if w.grid.in_bounds(p)
                    && w.grid.get(p).shape == Shape::Wall
                    && hf_sim::aquifer::wet(w, p)
                {
                    return p;
                }
            }
        }
    }
    panic!("wet rock somewhere");
}

/// A cut into wet rock with a 12-tile tunnel running on from it, and a one-tile chamber three
/// tiles to the side shut in by solid rock. Returns the world, the cut and the chamber.
fn strike() -> (World, TilePos, TilePos) {
    let mut w = World::generate(2721, GenParams::small());
    w.found_party(1);
    let at = wet_rock(&w);
    for dx in 0..12 {
        w.grid
            .set(at.offset(dx, 0, -1), Tile::solid(Material::WOOD));
        w.grid.set(at.offset(dx, 0, 1), Tile::solid(Material::WOOD));
        if dx > 0 {
            w.grid.set(at.offset(dx, 0, 0), Tile::AIR);
        }
    }
    let chamber = at.offset(0, 3, 0);
    for (dx, dy, dz) in [
        (1, 0, 0),
        (-1, 0, 0),
        (0, 1, 0),
        (0, -1, 0),
        (0, 0, 1),
        (0, 0, -1),
    ] {
        w.grid
            .set(chamber.offset(dx, dy, dz), Tile::solid(Material::WOOD));
    }
    w.grid.set(chamber, Tile::AIR);
    cut(&mut w, at);
    (w, at, chamber)
}

#[test]
fn a_strike_does_not_fill_a_chamber_shut_in_by_rock() {
    let (w, at, chamber) = strike();
    assert!(w.grid.get(at).is_water());
    assert!(
        w.grid.get(at.offset(2, 0, 0)).is_water(),
        "the tunnel beside the cut fills"
    );
    assert!(
        !w.grid.get(chamber).is_water(),
        "the sealed chamber stays dry"
    );
    let struck = w.events.pending.iter().find_map(|e| match e.kind {
        EventKind::StruckWater { tiles, .. } => Some(tiles),
        _ => None,
    });
    let wet = (-3..=3)
        .filter(|d| w.grid.get(at.offset(*d, 0, 0)).is_water())
        .count() as u32;
    assert!(
        struck.is_some_and(|n| n >= wet),
        "the event counts what filled: {struck:?}"
    );
}

#[test]
fn a_seep_carries_its_water_the_length_of_the_tunnel() {
    let (mut w, at, chamber) = strike();
    let far = at.offset(11, 0, 0);
    assert!(!w.grid.get(far).is_water());
    for h in 1..60u64 {
        w.meta.tick = h * TICKS_PER_HOUR + 123;
        hf_sim::aquifer::flow(&mut w);
    }
    assert!(
        w.grid.get(far).is_water(),
        "the water reached the end of the tunnel"
    );
    assert!(!w.grid.get(chamber).is_water(), "and not through the rock");
}

#[test]
fn a_cave_pool_and_the_lake_above_it_keep_their_own_fish() {
    let mut w = World::generate(3, GenParams::small());
    w.found_party(1);
    w.weather.temperature_c = 15.0;
    let (x, y) = (30, 30);
    let lake = TilePos::new(x, y, w.grid.ground_z(x, y) + 1);
    let pool = TilePos::new(x, y, w.grid.ground_z(x, y) - 6);
    w.grid.set(pool, Tile::AIR);
    open_water(&mut w, lake);
    open_water(&mut w, pool);
    for k in 0..20 {
        w.meta.tick = 1000 + k;
        hf_sim::fish::caught(&mut w, 0, pool);
    }
    assert!(hf_sim::fish::stock(&w, pool) < hf_sim::fish::FULL - 5.0);
    assert_eq!(
        hf_sim::fish::stock(&w, lake),
        hf_sim::fish::FULL,
        "the lake is untouched"
    );
    let mut w2 = w.clone();
    w2.fish.clear();
    for k in 0..20 {
        w2.meta.tick = 1000 + k;
        hf_sim::fish::caught(&mut w2, 0, lake);
    }
    assert!(hf_sim::fish::stock(&w2, lake) < hf_sim::fish::FULL - 5.0);
    assert_eq!(
        hf_sim::fish::stock(&w2, pool),
        hf_sim::fish::FULL,
        "and the pool is too"
    );
}

fn pond_world() -> (World, TilePos, TilePos) {
    let mut w = World::generate(48317, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let near = home.offset(6, 0, 0);
    // The near pond and its banks are shut in by a ring of wall two levels high.
    for dy in -2i32..=2 {
        for dx in -2i32..=2 {
            if dx.abs() == 2 || dy.abs() == 2 {
                for dz in 0..2 {
                    w.grid
                        .set(near.offset(dx, dy, dz), Tile::solid(Material::WOOD));
                }
            }
        }
    }
    open_water(&mut w, near);
    w.rebuild_caches();
    w.ensure_nav();
    (w, home, near)
}

#[test]
fn a_pond_the_settlement_cannot_walk_to_is_not_where_the_fishing_goes() {
    let (mut w, home, near) = pond_world();
    assert_ne!(
        hf_sim::fish::surface_spot(&w, home),
        Some(near),
        "the walled-in pond is not offered"
    );
    let far = home.offset(15, 0, 0);
    open_water(&mut w, far);
    w.rebuild_caches();
    w.ensure_nav();
    assert_eq!(hf_sim::fish::surface_spot(&w, home), Some(far));
    assert_ne!(Some(near), hf_sim::fish::surface_spot(&w, home));
}

/// The settlement's marker built over, with someone of the place outside it, does not end the
/// fishing: water they can walk to is still fished. With nobody left outside, there is none.
#[test]
fn a_home_tile_built_over_does_not_end_the_fishing() {
    let (mut w, home, _) = pond_world();
    let far = home.offset(15, 0, 0);
    open_water(&mut w, far);
    w.meta.founding_site = home;
    let who = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    assert!(w
        .communities
        .iter()
        .any(|c| c.home == home && c.members.contains(&who)));
    w.agents[i].pos = home.offset(0, 1, 0);
    w.grid.set(home, Tile::solid(Material::WOOD));
    w.rebuild_caches();
    w.ensure_nav();
    assert_eq!(hf_sim::fish::surface_spot(&w, home), Some(far));
    w.agents[i].alive = false;
    assert_eq!(
        hf_sim::fish::surface_spot(&w, home),
        None,
        "nobody left who can walk there"
    );
}

fn rained_on(container: bool) -> u32 {
    let mut w = World::generate(7, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let p = TilePos::new(20, 20, 2);
    if container {
        w.place_structure(StructureKind::Barrel, p, Material::WOOD, false);
        let last = w.structures.len() - 1;
        w.structures[last].progress = 1.0;
        w.structures[last].condition = 1.0;
    }
    w.create_item(ItemKind::Berries, 40, ItemPlace::Ground(p), 0.6, "test");
    w.cascades.unroofed.insert(p, (EventId(1), 0));
    w.weather.sky = hf_sim::systems::weather::Sky::Rain;
    w.weather.temperature_c = 15.0;
    for h in 0..6u64 {
        w.meta.tick = (h + 1) * TICKS_PER_HOUR + 53;
        hf_sim::cascade::step(&mut w);
    }
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Berries)
        .map(|it| it.count)
        .sum()
}

#[test]
fn rain_after_a_roof_loss_spares_food_in_a_container() {
    let open = rained_on(false);
    let kept = rained_on(true);
    assert!(open < 40, "open food spoils in the rain: {open}");
    assert_eq!(kept, 40, "food in a barrel is kept from the same rain");
}

fn bedroom(world: &mut World, level: i32, roofed: bool) -> (HousePlan, TilePos) {
    let z = 2 + level;
    let floor: Vec<TilePos> = (20..24)
        .flat_map(|y| (20..25).map(move |x| TilePos::new(x, y, z)))
        .collect();
    for p in &floor {
        if level > 0 {
            world.grid.set(*p, Tile::floor(Material::WOOD));
        }
        if roofed {
            world.roofs.insert(
                *p,
                hf_sim::building::Roof {
                    material: Material::WOOD,
                    quality: 0.6,
                    built: 0,
                    snow: 0.0,
                },
            );
        }
    }
    let plan = if level > 0 {
        HousePlan {
            floor: floor.iter().map(|p| p.offset(0, 0, -1)).collect(),
            upper_floor: floor.clone(),
            ..HousePlan::default()
        }
    } else {
        HousePlan {
            floor: floor.clone(),
            ..HousePlan::default()
        }
    };
    for p in [floor[0], floor[1]] {
        world.place_structure(StructureKind::Bed, p, Material::WOOD, false);
        let last = world.structures.len() - 1;
        world.structures[last].progress = 1.0;
    }
    (plan, floor[6])
}

#[test]
fn an_upper_bedroom_counts_and_an_uncovered_ground_room_does_not() {
    let sleeps = |k: StructureKind| k == StructureKind::Bed;
    let mk = || {
        let mut w = World::generate(61219, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.structures.clear();
        w.items.clear();
        w
    };
    let mut w = mk();
    let (plan, at) = bedroom(&mut w, 0, true);
    let ground = hf_sim::houses::room_in_plan(&w, &plan, at, sleeps).expect("a roofed room");
    let mut w = mk();
    let (plan, at) = bedroom(&mut w, 1, true);
    let upper =
        hf_sim::houses::room_in_plan(&w, &plan, at, sleeps).expect("an upper room is a room");
    assert_eq!(upper.space, ground.space);
    let mut w = mk();
    let (plan, at) = bedroom(&mut w, 0, false);
    assert!(
        hf_sim::houses::room_in_plan(&w, &plan, at, sleeps).is_none(),
        "furniture on open ground is no fine room"
    );
}
