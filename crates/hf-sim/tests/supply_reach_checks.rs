//! Supply, crafting and aims judged by what the people can reach, see and own
//! (#1646, #1656, #1673, #1674).
use hf_sim::{
    aims::{self, AimKind},
    ids::TilePos,
    items::{ItemKind as K, ItemPlace},
    mind::Dispositions,
    plants::{Plant, PlantKind},
    structures::{Structure, StructureKind},
    systems::{moods, plants::crop_for},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    work::{Designation, DesignationKind},
    world::{gen::GenParams, tile::Tile, Material as M},
    World,
};

fn shut_in(w: &mut World, at: TilePos) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                for dz in 0..=1 {
                    w.grid.set(at.offset(dx, dy, dz), Tile::solid(M::GRANITE));
                }
            }
        }
    }
}

// ---- #1646: a fey mood picks a bench its maker can walk to ----

fn bench(w: &mut World, at: TilePos) {
    let id = w.alloc_structure_id();
    w.structures.insert(
        0,
        Structure {
            id,
            kind: StructureKind::Workbench,
            pos: at,
            material: M::OAK,
            progress: 1.0,
            active: false,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        },
    );
}

#[test]
fn a_fey_mood_takes_the_bench_it_can_reach_whatever_the_listing_order() {
    let mut w = World::opening_world(3503);
    let home = w.communities[0].home;
    let marble_at = home.offset(1, 1, 0);
    let marble = w.create_item_of(
        K::StoneBlock,
        M::MARBLE,
        4,
        ItemPlace::Ground(marble_at),
        0.6,
        "t",
    );
    let tick = w.meta.tick;
    for a in w.agents.iter_mut().filter(|a| a.community.is_some()) {
        a.knowledge.note(
            hf_sim::mind::knowledge::Known::Item(marble),
            marble_at,
            tick,
            K::StoneBlock as u16,
        );
    }
    let open = home.offset(7, 0, 0);
    bench(&mut w, open);
    // A finished bench sealed in granite, listed first and standing as near to home.
    let sealed = home.offset(-5, 0, 0);
    for dz in 0..=1 {
        w.grid.set(sealed.offset(0, 0, dz), Tile::AIR);
    }
    shut_in(&mut w, sealed);
    bench(&mut w, sealed);
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    let i = (0..w.agents.len())
        .filter(|&i| w.agents[i].community.is_some())
        .find(|&i| moods::take(&mut w.clone(), i, 0))
        .expect("someone has a cause");
    assert!(moods::take(&mut w, i, 0));
    let order = w
        .designations
        .iter()
        .find(|d| matches!(d.kind, DesignationKind::Craft(_)))
        .expect("a craft order");
    assert_eq!(order.pos, open, "the bench they can walk to");
}

// ---- #1656: no aim to finish a job behind rock ----

fn job(w: &mut World, at: TilePos) {
    let id = w.alloc_designation_id();
    let community = w.agents.iter().find_map(|a| a.community);
    let now = w.tick();
    w.designations.push(Designation {
        id,
        kind: DesignationKind::Mine,
        pos: at,
        requirements: vec![],
        work_left: 100,
        work_total: 200,
        max_workers: 1,
        priority: 3,
        created: now.saturating_sub(2 * TICKS_PER_DAY),
        failures: 0,
        done: false,
        community,
        owner: None,
    });
}

fn finishes(seed: u64, hidden: bool) -> bool {
    let mut w = World::generate(seed, GenParams::small());
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(3);
    w.meta.tick = 20 * TICKS_PER_DAY;
    let at = TilePos::new(34, 30, 2);
    if hidden {
        // The order lies a level down, in granite.
        let below = at.offset(0, 0, -1);
        w.grid.set(below, Tile::solid(M::GRANITE));
        job(&mut w, below);
    } else {
        job(&mut w, at);
    }
    w.nav = None;
    w.ensure_nav();
    for a in w.agents.iter_mut() {
        a.pos = TilePos::new(30, 30, 2);
        a.dispositions = Some(Dispositions {
            industry: 0.9,
            ..Default::default()
        });
    }
    w.meta.tick = 21 * TICKS_PER_DAY + aims::AT;
    aims::step(&mut w);
    w.agents.iter().any(|a| {
        a.aims
            .wants
            .iter()
            .any(|x| matches!(x.kind, AimKind::Finish(_)))
    })
}

#[test]
fn nobody_takes_up_work_behind_rock_they_have_never_seen() {
    assert!(
        finishes(2851, false),
        "control: work in plain sight is taken up"
    );
    assert!(!finishes(2851, true), "work behind rock is not");
}

// ---- #1674: flax only for a loom that is theirs and usable ----

fn field() -> (World, TilePos) {
    let mut w = World::generate(61221, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.rebuild_caches();
    w.found_community(TilePos::new(10, 30, 2));
    // (30, 30) is one of the tiles in six that may take flax.
    (w, TilePos::new(30, 30, 2))
}

fn loom(w: &mut World, at: TilePos) -> usize {
    w.place_structure(StructureKind::Loom, at, M::OAK, false);
    w.structures.len() - 1
}

#[test]
fn flax_wants_their_own_working_loom_and_no_grown_wild_fibre() {
    let (mut w, plot) = field();
    assert_ne!(crop_for(&w, plot), PlantKind::Flax, "no loom");
    let k = loom(&mut w, TilePos::new(14, 30, 2));
    assert_eq!(crop_for(&w, plot), PlantKind::Flax, "their own loom");
    w.structures[k].condition = 0.0;
    assert_ne!(crop_for(&w, plot), PlantKind::Flax, "a wrecked loom");
    w.structures[k].condition = 1.0;
    // An immature reed is no substitute for weaving; a grown one is.
    w.plants.push(Plant::new(
        TilePos::new(34, 30, 2),
        PlantKind::Reed,
        0.01,
        1,
    ));
    assert_eq!(crop_for(&w, plot), PlantKind::Flax, "a seedling reed");
    w.plants[0].growth = 1.0;
    assert_ne!(crop_for(&w, plot), PlantKind::Flax, "grown reeds to cut");
}

#[test]
fn another_settlements_loom_does_not_make_flax() {
    let (mut w, plot) = field();
    // A second community's home, and its loom beside it, within plot range of the field.
    w.found_community(TilePos::new(52, 30, 2));
    loom(&mut w, TilePos::new(50, 30, 2));
    assert_ne!(crop_for(&w, plot), PlantKind::Flax);
}

// ---- #1673: rock between chambers is no crowding ----

fn carve(w: &mut World, x0: i32, x1: i32, y0: i32, y1: i32) {
    for y in y0..=y1 {
        for x in x0..=x1 {
            w.grid.set(TilePos::new(x, y, 0), Tile::AIR);
        }
    }
}

fn patch(w: &mut World, x: i32, y: i32) {
    w.plants.push(Plant::new(
        TilePos::new(x, y, 0),
        PlantKind::Mushroom,
        1.0,
        1,
    ));
}

fn mushrooms(w: &World, y0: i32, y1: i32) -> usize {
    w.plants
        .iter()
        .filter(|p| p.alive && p.kind == PlantKind::Mushroom && (y0..=y1).contains(&p.pos.y))
        .count()
}

fn grow(w: &mut World, days: u64) {
    for d in 1..=days {
        w.meta.tick = (200 + d) * TICKS_PER_DAY + 3 * TICKS_PER_HOUR + 444;
        hf_sim::cave_life::step(w);
    }
}

fn caves(neighbours_across_rock: bool, same_chamber: bool) -> World {
    let mut w = World::generate(27120, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    carve(&mut w, 10, 16, 20, 20);
    patch(&mut w, 12, 20);
    if neighbours_across_rock {
        carve(&mut w, 8, 18, 24, 24);
        for x in 9..=15 {
            patch(&mut w, x, 24);
        }
    }
    if same_chamber {
        carve(&mut w, 10, 13, 21, 22);
        for (x, y) in [
            (10, 21),
            (11, 21),
            (12, 21),
            (13, 21),
            (10, 22),
            (11, 22),
            (12, 22),
        ] {
            patch(&mut w, x, y);
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    w
}

#[test]
fn mushrooms_across_solid_rock_do_not_crowd_a_chamber() {
    let mut control = caves(false, false);
    grow(&mut control, 60);
    assert!(
        mushrooms(&control, 20, 20) > 1,
        "an uncrowded patch spreads"
    );
    let mut w = caves(true, false);
    grow(&mut w, 60);
    assert!(
        mushrooms(&w, 20, 20) > 1,
        "seven patches behind rock do not stop it"
    );
}

#[test]
fn mushrooms_in_one_open_chamber_still_crowd_each_other() {
    let mut w = caves(false, true);
    let before = mushrooms(&w, 20, 22);
    assert_eq!(before, 8);
    grow(&mut w, 60);
    assert_eq!(mushrooms(&w, 20, 22), 8, "eight in one chamber stay capped");
}
