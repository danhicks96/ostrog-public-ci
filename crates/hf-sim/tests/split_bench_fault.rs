//! #1903: an order to split logs at a bench that cannot be used says so, on the block panel and in
//! the waiting reason, in the words a crafting order at a faulty station already uses (ruined,
//! unfinished, under water), instead of the line a sound bench gives. What can be taken up is not changed: each faulty bench
//! still plans nothing, and the sound bench still plans.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::Known,
    structures::StructureKind,
    systems::settlement,
    view::{block, waiting},
    work::{planner, recipes, DesignationKind},
    world::{gen::GenParams, Material, TileFlags},
    World,
};

const BENCH: TilePos = TilePos::new(36, 29, 2);

fn recipe_id() -> u8 {
    recipes::RECIPES
        .iter()
        .find(|r| r.output.0 == ItemKind::Firewood)
        .expect("no way to split a log")
        .id
}

/// One person, two pine logs at their feet that they know of, a sound dry workbench they know of,
/// and a posted order to split firewood at it.
fn yard() -> World {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    w.meta.tick = 9601;
    let start = TilePos::new(30, 29, 2);
    w.spawn_agent(Species::Person, start);
    w.place_structure(StructureKind::Workbench, BENCH, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    w.agents[0].knowledge.note(
        Known::Structure(sid),
        BENCH,
        w.meta.tick,
        StructureKind::Workbench as u16,
    );
    let log = w.create_item_of(
        ItemKind::Log,
        Material::PINE,
        2,
        ItemPlace::Ground(start),
        0.7,
        "woodpile",
    );
    w.agents[0]
        .knowledge
        .note(Known::Item(log), start, w.meta.tick, ItemKind::Log as u16);
    let job = settlement::make(&mut w, DesignationKind::Craft(recipe_id()), BENCH, 5);
    w.designations.push(job);
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn flag(w: &mut World, at: TilePos, bits: u8) {
    let mut t = w.grid.get(at);
    t.flags.0 |= bits;
    w.grid.set(at, t);
    w.ensure_nav();
}

fn plans(w: &World) -> bool {
    planner::plan_for(w, w.agents[0].id, &w.designations[0]).is_some()
}

/// The panel's line for the order, the way a player reads it on the bench's tile.
fn panel_line(w: &World) -> String {
    block::inspect(w, BENCH)
        .structures
        .into_iter()
        .find(|s| s.starts_with("Planned: firewood"))
        .expect("the order is on the panel")
}

#[test]
fn a_sound_bench_keeps_the_line_it_had() {
    let w = yard();
    assert!(plans(&w));
    // No fault is told of a sound, dry bench: the line is whatever the order's own state gives
    // (here nobody of a community is on hand, which is not the bench's doing).
    let line = panel_line(&w);
    for fault in ["not usable", "ruined", "unfinished", "water"] {
        assert!(!line.contains(fault), "{line}");
    }
}

#[test]
fn a_ruined_bench_is_named_on_the_panel() {
    let mut w = yard();
    w.structures[0].condition = 0.0;
    assert!(!plans(&w));
    let line = panel_line(&w);
    assert!(line.contains("ruined"), "{line}");
}

#[test]
fn an_unfinished_bench_is_named_on_the_panel() {
    let mut w = yard();
    w.structures[0].progress = 0.5;
    assert!(!plans(&w));
    let line = panel_line(&w);
    assert!(line.contains("unfinished"), "{line}");
}

#[test]
fn standing_water_at_the_bench_is_named_on_the_panel() {
    let mut w = yard();
    flag(&mut w, BENCH, TileFlags::WATER);
    assert!(!plans(&w));
    let line = panel_line(&w);
    assert!(line.contains("water"), "{line}");
}

#[test]
fn a_flooded_bench_is_named_as_under_water() {
    for deep in [false, true] {
        let mut w = yard();
        if deep {
            // Two wet levels: water on the bench's tile and on the one above it.
            flag(&mut w, BENCH, TileFlags::WATER);
            flag(&mut w, BENCH.offset(0, 0, 1), TileFlags::WATER);
        } else {
            flag(&mut w, BENCH, TileFlags::WATER | TileFlags::FULL);
        }
        assert!(w.grid.over_head(BENCH));
        assert!(!plans(&w), "deep {deep}");
        let line = panel_line(&w);
        assert!(line.contains("under water"), "deep {deep}: {line}");
    }
}

#[test]
fn the_waiting_reason_and_the_panel_say_the_same() {
    for fault in 0..3 {
        let mut w = yard();
        match fault {
            0 => w.structures[0].condition = 0.0,
            1 => w.structures[0].progress = 0.5,
            _ => flag(&mut w, BENCH, TileFlags::WATER),
        }
        let why = waiting::reason(&w, &w.designations[0]);
        let line = panel_line(&w);
        assert!(why.contains("not usable"), "fault {fault}: {why}");
        assert_eq!(line, format!("Planned: firewood ({why})"), "fault {fault}");
    }
}

#[test]
fn a_second_sound_bench_on_the_tile_means_nothing_is_faulty() {
    // Splitting takes any sound bench there: the ruined one beside it is not the reason.
    let mut w = yard();
    w.structures[0].condition = 0.0;
    w.place_structure(StructureKind::Workbench, BENCH, Material::WOOD, false);
    assert!(plans(&w));
    let line = panel_line(&w);
    assert!(!line.contains("not usable"), "{line}");
}

#[test]
fn a_bench_that_is_gone_is_not_called_faulty() {
    // Nothing to describe: the order keeps whatever reason it had without a bench.
    let mut w = yard();
    w.structures.clear();
    w.rebuild_caches();
    let line = panel_line(&w);
    assert!(!line.contains("not usable"), "{line}");
}
