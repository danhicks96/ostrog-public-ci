//! #1783: a finished first house and six people are no reason to dig a cellar. The stairs are
//! begun when the stores hold food enough to be kept below ground; with none stored, nothing is
//! dug.

use hf_sim::ids::TilePos;
use hf_sim::systems::settlement::CELLAR_FOOD_STACKS;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const ORIGIN: TilePos = TilePos::new(20, 22, 2);
/// Where the house's stair goes down (its layout's stair tile).
const STAIR: (i32, i32) = (22, 23);

fn colony() -> World {
    let mut w = World::generate(112, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.build_house(ORIGIN.x, ORIGIN.y, 7, 6, 1, Material::WOOD, Material::WOOD);
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .house_sites
        .push(ORIGIN);
    for i in 0..30 {
        w.drop_item(
            hf_sim::items::ItemKind::Log,
            3,
            TilePos::new(34 + i % 6, 34 + i / 6, 2),
        );
    }
    w
}

fn food_stacks(w: &World) -> usize {
    w.items.iter().filter(|it| it.kind.is_food()).count()
}

/// Whether stairs are ordered down from the house's stair tile within a day. Other orders for
/// stairs (a quarry's shaft, a well's) are elsewhere.
fn digs_a_cellar(w: &mut World) -> bool {
    for _ in 0..TICKS_PER_DAY {
        w.step();
        if w.designations.iter().any(|d| {
            d.kind == DesignationKind::DigStairs && d.pos.x == STAIR.0 && d.pos.y == STAIR.1
        }) {
            return true;
        }
    }
    false
}

#[test]
fn six_people_and_a_house_with_nothing_to_store_dig_no_cellar() {
    let mut w = colony();
    w.items.retain(|it| !it.kind.is_food());
    assert_eq!(food_stacks(&w), 0);
    assert!(!digs_a_cellar(&mut w));
}

#[test]
fn a_store_of_food_still_starts_the_cellar() {
    let mut w = colony();
    for i in 0..6 {
        w.drop_item(
            hf_sim::items::ItemKind::Berries,
            3,
            TilePos::new(28 + i, 33, 2),
        );
    }
    assert!(
        food_stacks(&w) >= CELLAR_FOOD_STACKS,
        "the stores hold enough: {}",
        food_stacks(&w)
    );
    assert!(digs_a_cellar(&mut w));
}

/// Six stacks behind a wall nobody can pass are no store: the ledger of food leaves them out
/// (#2144), and so does the reason to dig. One gap in the wall and the stairs are begun; a cellar
/// already begun is carried on whatever the stores hold.
#[test]
fn food_shut_away_from_everyone_starts_no_cellar() {
    use hf_sim::items::{ItemKind, ItemPlace};
    use hf_sim::systems::settlement::{food_days, house_complete, step};
    use hf_sim::world::{Shape, Tile};
    let floor = TilePos::new(STAIR.0, STAIR.1, 1);
    let ground = floor.offset(0, 0, -1);
    for (n, sealed, begun) in [
        (6, false, false),
        (5, false, false),
        (0, true, true),
        (6, true, false),
    ] {
        let mut w = colony();
        w.meta.autoplan = true;
        w.items.retain(|it| !it.kind.is_food());
        w.designations.clear();
        let pocket = TilePos::new(38, 30, 2);
        for dx in -1..=3 {
            for dy in -1..=2 {
                if (dx == -1 || dx == 3 || dy == -1 || dy == 2) && (sealed || (dx, dy) != (-1, 0)) {
                    w.grid
                        .set(pocket.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
                }
            }
        }
        for i in 0..n {
            w.create_item(
                ItemKind::Berries,
                3,
                ItemPlace::Ground(pocket.offset(i % 3, i / 3, 0)),
                0.6,
                "test",
            );
        }
        if begun {
            w.grid.set(
                floor,
                Tile {
                    shape: Shape::StairsUp,
                    ..w.grid.get(floor)
                },
            );
        }
        w.rebuild_caches();
        w.ensure_nav();
        w.meta.tick += TICKS_PER_HOUR;
        let c = w
            .communities
            .iter()
            .find(|c| c.house_sites.contains(&ORIGIN))
            .unwrap();
        let cid = c.id;
        let nav = w.nav.as_ref().unwrap();
        let living: Vec<_> = w
            .agents
            .iter()
            .filter(|a| a.alive && (a.community == Some(cid) || c.members.contains(&a.id)))
            .collect();
        assert!(living.len() >= 6);
        assert!(house_complete(&w, ORIGIN));
        let plan = hf_sim::houses::plan(&w, ORIGIN);
        assert_eq!(
            hf_sim::houses::layout(&plan, hf_sim::houses::bed_gap(&w, cid)).stair,
            Some(floor.offset(0, 0, 1))
        );
        if !begun {
            assert!(plan.floor.iter().all(|p| !matches!(
                w.grid.get(p.offset(0, 0, -1)).shape,
                Shape::StairsUp | Shape::StairsDown | Shape::StairsBoth
            )));
        }
        eprintln!("members={} home={:?}", living.len(), c.home);
        assert_eq!(w.grid.get(floor).shape == Shape::Wall, !begun);
        assert_eq!(w.grid.get(ground).shape, Shape::Wall);
        assert!(!w
            .designations
            .iter()
            .any(|d| d.pos == floor || d.pos == ground));
        assert_eq!(food_stacks(&w), n as usize);
        for i in 0..n {
            let p = pocket.offset(i % 3, i / 3, 0);
            assert_eq!(
                w.items
                    .iter()
                    .filter(|it| it.kind == ItemKind::Berries && it.place == ItemPlace::Ground(p))
                    .count(),
                1
            );
            assert_ne!(nav.region_of(p), u32::MAX);
            assert!(nav.reach(pocket, p));
            assert_eq!(nav.reach(c.home, p), !sealed);
            assert!(living
                .iter()
                .all(|a| nav.reach(c.home, a.pos) && nav.reach(a.pos, p) != sealed));
        }
        let days = food_days(&w, cid);
        step(&mut w);
        assert_eq!(days, food_days(&w, cid));
        let stairs: Vec<_> = w
            .designations
            .iter()
            .filter(|d| {
                !d.done
                    && d.community == Some(cid)
                    && d.kind == DesignationKind::DigStairs
                    && (d.pos == floor || d.pos == ground)
            })
            .map(|d| d.pos.z)
            .collect();
        eprintln!("n={n} sealed={sealed} begun={begun} days={days} stairs={stairs:?}");
        if sealed {
            assert_eq!(days, 0.0)
        } else {
            assert!(days > 0.0)
        }
        let expected = if begun {
            vec![0]
        } else if !sealed && n == 6 {
            vec![1]
        } else {
            vec![]
        };
        assert_eq!(stairs, expected);
    }
}
