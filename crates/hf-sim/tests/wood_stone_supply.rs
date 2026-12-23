//! A settlement does not wrongly stop gathering wood or stone (#1922, #1943, #1944, #1951).
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::beliefs::{Source, Topic},
    plants::{Plant, PlantKind},
    systems::{decide::refuses_living_tree, settlement},
    time::TICKS_PER_HOUR,
    work::DesignationKind,
    world::{gen::GenParams, tile::Tile, Material},
    World,
};

const HOME: TilePos = TilePos { x: 10, y: 29, z: 2 };

/// A bare flat yard with one settler at `HOME`, no trees and no items.
fn yard() -> World {
    let mut w = World::generate(1951, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.tick = 9 * TICKS_PER_HOUR;
    w.spawn_agent(Species::Person, HOME);
    let cid = w.found_community(HOME);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(w.agents[0].id);
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn tree(w: &mut World, at: TilePos) {
    w.plants.push(Plant::new(at, PlantKind::Tree, 1.0, 7));
    w.rebuild_caches();
    w.ensure_nav();
}

fn chops(w: &World) -> usize {
    w.designations
        .iter()
        .filter(|d| d.kind == DesignationKind::Chop && !d.done)
        .count()
}

#[test]
fn a_tree_past_forty_is_felled_when_none_is_nearer() {
    let mut w = yard();
    tree(&mut w, HOME.offset(41, 0, 0));
    let found = settlement::chop_candidates(&w, HOME);
    assert_eq!(
        found,
        vec![HOME.offset(41, 0, 0)],
        "the far pine is offered"
    );
    // Past sixty, or with a nearer tree, nobody is sent farther.
    let mut w = yard();
    tree(&mut w, HOME.offset(41, 0, 0));
    tree(&mut w, HOME.offset(30, 0, 0));
    assert_eq!(
        settlement::chop_candidates(&w, HOME),
        vec![HOME.offset(30, 0, 0)]
    );
}

#[test]
fn a_walled_in_far_tree_is_never_offered() {
    let mut w = yard();
    let far = HOME.offset(41, 0, 0);
    for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
        w.grid
            .set(far.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
    }
    tree(&mut w, far);
    assert!(settlement::chop_candidates(&w, HOME).is_empty());
}

/// Twelve logs on the ground at `at`, a settlement with nothing else to do but want wood.
fn logs_at(w: &mut World, at: TilePos) {
    w.create_item(ItemKind::Log, 12, ItemPlace::Ground(at), 0.6, "stock");
}

fn shut_in(w: &mut World, at: TilePos) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                for dz in 0..=1 {
                    w.grid
                        .set(at.offset(dx, dy, dz), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
}

#[test]
fn logs_nobody_can_walk_to_do_not_hold_back_felling() {
    let pocket = HOME.offset(12, 0, 0);
    let mut w = yard();
    tree(&mut w, HOME.offset(8, 3, 0));
    logs_at(&mut w, pocket);
    shut_in(&mut w, pocket);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!w.nav.as_ref().unwrap().reach(HOME, pocket));
    settlement::step(&mut w);
    assert!(chops(&w) > 0, "twelve unreachable logs are no stock");
}

#[test]
fn logs_in_reach_still_hold_back_felling() {
    let mut w = yard();
    tree(&mut w, HOME.offset(8, 3, 0));
    logs_at(&mut w, HOME.offset(12, 0, 0));
    w.rebuild_caches();
    w.ensure_nav();
    settlement::step(&mut w);
    assert_eq!(chops(&w), 0, "stock in reach is stock");
}

#[test]
fn a_firm_scruple_gives_way_to_need_but_not_to_comfort() {
    let mut w = yard();
    let t = w.tick();
    w.agents[0]
        .beliefs
        .hold(Topic::CutLivingTree, -0.7, 1.0, Source::Culture(0), t);
    assert!(w.agents[0].beliefs.lean(Topic::CutLivingTree) <= -0.4);
    w.agents[0].needs.warmth = 1.0;
    w.agents[0].needs.thirst = 1.0;
    assert!(refuses_living_tree(&w.agents[0]), "comfortable: refuses");
    w.agents[0].needs.thirst = 0.6;
    assert!(refuses_living_tree(&w.agents[0]), "mildly thirsty: refuses");
    w.agents[0].needs.thirst = 0.05;
    assert!(!refuses_living_tree(&w.agents[0]), "parched: takes the axe");
    w.agents[0].needs.thirst = 1.0;
    w.agents[0].needs.warmth = 0.05;
    assert!(
        !refuses_living_tree(&w.agents[0]),
        "freezing: takes the axe"
    );
    // A mild reluctance never refuses.
    w.agents[0].beliefs = Default::default();
    assert!(!refuses_living_tree(&w.agents[0]));
}
