//! #1006: a house grown by an annex keeps a way through between its parts on the upper storey.

use hf_sim::building::Roof;
use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn door() -> Tile {
    let mut t = Tile::solid(Material::WOOD);
    t.flags = TileFlags(TileFlags::DOOR);
    t
}

/// A roofed house of two rooms, 3×3 each, joined through a door at (41,43,2), its way in at
/// (43,45,2); granite all round so it cannot grow an annex, and a tired colonist without a bed.
fn annexed_house() -> (World, TilePos) {
    let mut w = World::generate(10061, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = 7 * TICKS_PER_HOUR;
    w.rebuild_caches();
    w.found_party(1);
    // This scene is set at 07:00 on the shared clock. A person with a late personal morning is
    // still in their own night then, outdoors with no known bed, so the storey would not be
    // judged secured (OST-262). Keep the shared morning the scene was written for.
    w.agents[0].rhythm = None;
    w.meta.autoplan = true;
    w.designations.clear();

    let floor: Vec<TilePos> = (40..=42)
        .chain(44..=46)
        .flat_map(|y| (40..=42).map(move |x| TilePos::new(x, y, 2)))
        .collect();
    let through = TilePos::new(41, 43, 2);
    let way_in = TilePos::new(43, 45, 2);
    let ring = hf_sim::houses::walls(&floor);
    for (p, _) in &ring {
        w.grid.set(
            *p,
            if *p == through || *p == way_in {
                door()
            } else {
                Tile::solid(Material::WOOD)
            },
        );
    }
    for p in &floor {
        w.roofs.insert(
            *p,
            Roof {
                material: Material::WOOD,
                quality: 0.6,
                built: 0,
                snow: 0.0,
            },
        );
    }
    let house: std::collections::BTreeSet<_> = floor
        .iter()
        .copied()
        .chain(ring.iter().map(|(p, _)| *p))
        .collect();
    for y in 34..=52 {
        for x in 34..=48 {
            let p = TilePos::new(x, y, 2);
            if !house.contains(&p) {
                w.grid.set(p, Tile::solid(Material::GRANITE));
            }
        }
    }
    let c = &mut w.communities[0];
    c.house_sites = vec![TilePos::new(41, 41, 2)];
    c.house_plans = vec![hf_sim::society::HousePlan {
        floor,
        doors: vec![way_in, through],
        ..Default::default()
    }];
    c.house_stage = vec![3];
    w.agents[0].needs.rest = 0.1;
    w.rebuild_caches();
    w.ensure_nav();
    (w, through.offset(0, 0, 1))
}

fn next_hour(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
}

#[test]
fn an_annexed_house_keeps_a_way_through_upstairs() {
    let (mut w, over_through) = annexed_house();
    hf_sim::systems::settlement::step(&mut w);
    let plan = hf_sim::houses::plan(&w, w.communities[0].house_sites[0]);
    let lower_stair = plan.upper_stair.expect("the house grows upward");
    let upper_stair = lower_stair.offset(0, 0, 1);
    assert!(
        plan.upper_floor.contains(&TilePos::new(41, 45, 3)),
        "the upper floor covers both rooms"
    );

    // The stair, then the upper floor, built as the workers would.
    w.designations.clear();
    for (p, shape) in [
        (lower_stair, Shape::StairsUp),
        (upper_stair, Shape::StairsDown),
    ] {
        w.grid.set(
            p,
            Tile {
                material: Material::WOOD,
                shape,
                flags: TileFlags::NONE,
            },
        );
    }
    for p in plan.upper_floor.iter().filter(|p| **p != upper_stair) {
        w.grid.set(*p, Tile::floor(Material::WOOD));
    }
    w.rebuild_caches();
    w.ensure_nav();
    next_hour(&mut w);

    // Over the door between the rooms the upper ring is a door, not a wall.
    let at = |p: TilePos| -> Vec<DesignationKind> {
        w.designations
            .iter()
            .filter(|d| !d.done && d.pos == p)
            .map(|d| d.kind)
            .collect()
    };
    assert_eq!(at(over_through), vec![DesignationKind::BuildDoor]);
    let walls = w
        .designations
        .iter()
        .filter(|d| !d.done && matches!(d.kind, DesignationKind::BuildWall(_)))
        .count();
    assert!(walls > 0, "the rest of the upper ring is walled");

    // Built as posted, every tile of the upper floor is still reached from the stair.
    let posted: Vec<_> = w
        .designations
        .iter()
        .filter(|d| !d.done)
        .map(|d| (d.pos, d.kind))
        .collect();
    for (p, k) in posted {
        match k {
            DesignationKind::BuildWall(_) => {
                w.grid.set(p, Tile::solid(Material::WOOD));
            }
            DesignationKind::BuildDoor => {
                w.grid.set(p, door());
            }
            _ => {}
        }
    }
    w.designations.clear();
    w.rebuild_caches();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    let cut: Vec<_> = plan
        .upper_floor
        .iter()
        .filter(|p| !nav.reach(upper_stair, **p))
        .collect();
    assert!(
        cut.is_empty(),
        "upper floor cut off from the stair: {cut:?}"
    );

    // Loading rebuilds navigation. The two rooms must still share the stair.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("annex.hfsave");
    let mut history = hf_sim::chronicle::Chronicle::in_memory().unwrap();
    hf_sim::save::write(&w, &mut history, &path).unwrap();
    let (mut w, _) = hf_sim::save::read(&path).unwrap();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    for &tile in &plan.upper_floor {
        assert!(nav.reach(upper_stair, tile), "cut off after load: {tile:?}");
    }

    // And the planner counts the storey's walls done: it goes on to the roof.
    next_hour(&mut w);
    assert!(
        w.designations
            .iter()
            .any(|d| !d.done && matches!(d.kind, DesignationKind::BuildRoof(_))),
        "{:?}",
        w.designations
            .iter()
            .map(|d| (d.pos, d.kind))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_wall_already_over_the_way_through_is_given_a_door() {
    // An older save: the upper ring was walled over the door between the rooms.
    let (mut w, over_through) = annexed_house();
    hf_sim::systems::settlement::step(&mut w);
    let plan = hf_sim::houses::plan(&w, w.communities[0].house_sites[0]);
    let lower_stair = plan.upper_stair.unwrap();
    let upper_stair = lower_stair.offset(0, 0, 1);
    w.designations.clear();
    w.grid.set(
        lower_stair,
        Tile {
            material: Material::WOOD,
            shape: Shape::StairsUp,
            flags: TileFlags::NONE,
        },
    );
    w.grid.set(
        upper_stair,
        Tile {
            material: Material::WOOD,
            shape: Shape::StairsDown,
            flags: TileFlags::NONE,
        },
    );
    for p in plan.upper_floor.iter().filter(|p| **p != upper_stair) {
        w.grid.set(*p, Tile::floor(Material::WOOD));
    }
    w.grid.set(over_through, Tile::solid(Material::WOOD));
    w.rebuild_caches();
    w.ensure_nav();
    next_hour(&mut w);
    assert!(
        w.designations
            .iter()
            .any(|d| !d.done && d.pos == over_through && d.kind == DesignationKind::BuildDoor),
        "no door posted into the wall over the way through"
    );
}
