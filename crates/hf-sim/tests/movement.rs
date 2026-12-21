//! Movement follows planned paths at docs/TIME.md speeds and recovers when a tile closes.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::time::WALK_TICKS_PER_TILE;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn flat_world() -> World {
    let mut w = World::generate(1, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w
}

#[test]
fn walks_a_straight_path_at_walk_speed() {
    let mut w = flat_world();
    let start = TilePos::new(5, 5, 2);
    let id = w.spawn_agent(Species::Person, start);
    let idx = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[idx].idle_ticks = u32::MAX; // keep the wander placeholder out of it
    assert!(w.path_agent_to(idx, TilePos::new(25, 5, 2)));
    assert_eq!(w.agents[idx].path.len(), 20);
    let t0 = w.tick();
    while !w.agents[idx].path.is_empty() || w.agents[idx].is_moving() {
        w.step();
        assert!(w.tick() - t0 < 1_000, "did not arrive");
    }
    assert_eq!(w.agents[idx].pos, TilePos::new(25, 5, 2));
    let ticks = w.tick() - t0;
    assert_eq!(
        ticks,
        20 * WALK_TICKS_PER_TILE as u64,
        "20 tiles at 4 ticks each"
    );
    assert_eq!(w.agents[idx].facing, 2, "facing east");
}

#[test]
fn blocked_tile_stops_the_path_and_flags_it() {
    let mut w = flat_world();
    let id = w.spawn_agent(Species::Person, TilePos::new(5, 10, 2));
    let idx = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[idx].idle_ticks = u32::MAX;
    assert!(w.path_agent_to(idx, TilePos::new(15, 10, 2)));
    w.run(8); // two tiles in
    w.grid
        .set(TilePos::new(10, 10, 2), Tile::solid(Material::STONE_BLOCK));
    w.run(60);
    let a = &w.agents[idx];
    assert!(a.path_blocked, "blocked flag set");
    assert!(a.path.is_empty());
    assert!(a.pos.x < 10, "stopped before the wall at {}", a.pos);
    // Regions caught up: the wall tile is now unreachable, its neighbours still are.
    assert!(!w
        .nav
        .as_ref()
        .unwrap()
        .reach(a.pos, TilePos::new(10, 10, 2)));
    assert!(w
        .nav
        .as_ref()
        .unwrap()
        .reach(a.pos, TilePos::new(15, 10, 2)));
}

#[test]
fn a_ford_step_is_counted() {
    use hf_sim::systems::movement::wading_step;
    use hf_sim::world::TileFlags;
    let mut w = flat_world();
    // A one-tile stream across x = 10, shallow water standing on the floor.
    for y in 0..64 {
        let p = TilePos::new(10, y, 2);
        let mut t = w.grid.get(p);
        t.flags = TileFlags(t.flags.0 | TileFlags::WATER);
        w.grid.set(p, t);
    }
    let id = w.spawn_agent(Species::Person, TilePos::new(5, 10, 2));
    let idx = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[idx].idle_ticks = u32::MAX;
    assert!(w.path_agent_to(idx, TilePos::new(15, 10, 2)));
    let mut waded = 0;
    let mut last = w.agents[idx].pos;
    for _ in 0..400 {
        w.step();
        let now = w.agents[idx].pos;
        if wading_step(last, now, &w.grid) {
            waded += 1;
        }
        last = now;
    }
    assert_eq!(w.agents[idx].pos, TilePos::new(15, 10, 2), "crossed");
    assert_eq!(
        waded, 1,
        "one crossing of a one-tile stream, one wading step"
    );
}

#[test]
fn a_wider_ford_counts_entry_and_each_step_along_but_not_the_exit() {
    use hf_sim::systems::movement::{wading_kind, Wade};
    use hf_sim::world::TileFlags;
    let mut w = flat_world();
    for x in 10..13 {
        for y in 0..64 {
            let p = TilePos::new(x, y, 2);
            let mut t = w.grid.get(p);
            t.flags = TileFlags(t.flags.0 | TileFlags::WATER);
            w.grid.set(p, t);
        }
    }
    let at = |x| TilePos::new(x, 10, 2);
    assert_eq!(wading_kind(at(9), at(10), &w.grid), Some(Wade::Entered));
    assert_eq!(wading_kind(at(10), at(11), &w.grid), Some(Wade::Along));
    assert_eq!(wading_kind(at(11), at(12), &w.grid), Some(Wade::Along));
    assert_eq!(
        wading_kind(at(12), at(13), &w.grid),
        None,
        "out onto dry ground"
    );
    assert_eq!(wading_kind(at(11), at(11), &w.grid), None, "standing still");
}

// ---- #1761: water over a muddy bed washes the feet; it does not load them ----

mod mud_and_water {
    use hf_sim::ids::TilePos;
    use hf_sim::systems::movement::MUD_STEPS;
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    use hf_sim::World;

    fn water() -> Tile {
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        }
    }

    /// One person with `mud` steps of mud on their feet, standing at (20, 20) on flat ground
    /// with the next tile east prepared by `bed` (what lies under the next step, z 1) and
    /// `cover` (what lies on it, z 2, if anything). Walks the one step and returns the mud
    /// still on their feet.
    fn one_step(mud: u8, bed: Material, cover: Option<Tile>) -> u8 {
        use hf_sim::setup::WorldSetup;
        let mut w = World::from_setup(&WorldSetup::new(1));
        w.flatten(2, 2, 60, 60, 1);
        w.structures.clear();
        w.items.clear();
        let (start, next) = (TilePos::new(20, 20, 2), TilePos::new(21, 20, 2));
        w.grid.set(next.offset(0, 0, -1), Tile::solid(bed));
        if let Some(t) = cover {
            w.grid.set(next, t);
        }
        let a = &mut w.agents[0];
        a.pos = start;
        a.from = start;
        a.move_ticks = 0;
        a.move_total = 0;
        a.mud_on_feet = mud;
        a.path = vec![next];
        for _ in 0..50 {
            hf_sim::systems::movement::step(&mut w);
            if w.agents[0].path.is_empty() && !w.agents[0].is_moving() {
                break;
            }
        }
        assert_eq!(w.agents[0].pos, next, "the step was taken");
        w.agents[0].mud_on_feet
    }

    #[test]
    fn shallow_water_over_a_muddy_bed_takes_no_mud_onto_clean_feet() {
        assert_eq!(one_step(0, Material::MUD, Some(water())), 0);
    }

    #[test]
    fn shallow_water_over_a_muddy_bed_washes_the_mud_already_on_the_feet() {
        assert_eq!(one_step(MUD_STEPS, Material::MUD, Some(water())), 0);
    }

    #[test]
    fn exposed_mud_still_loads_the_feet() {
        assert_eq!(one_step(0, Material::MUD, None), MUD_STEPS);
    }

    #[test]
    fn water_over_ground_that_is_not_mud_still_washes_the_feet() {
        assert_eq!(one_step(MUD_STEPS, Material::STONE_BLOCK, Some(water())), 0);
    }

    #[test]
    fn dry_ground_that_is_not_mud_still_wears_one_step_off() {
        assert_eq!(
            one_step(MUD_STEPS, Material::STONE_BLOCK, None),
            MUD_STEPS - 1
        );
    }
}
