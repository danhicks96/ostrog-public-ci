//! Firewood counts as the reserve only where one living member both knows of it and can walk to
//! it from where they stand (#1836). A stick known only to a settler shut in rock, with the home
//! tile or another member able to reach it but unaware of it, left a dark lamp with no split
//! ordered and no worker able to fetch anything.
use hf_sim::{
    agents::Species,
    ids::{AgentId, ItemId, TilePos},
    items::{ItemKind, ItemPlace},
    mind::Known,
    structures::StructureKind,
    systems::settlement,
    time::TICKS_PER_HOUR,
    work::{planner, DesignationKind},
    world::{gen::GenParams, tile::Tile, Material},
    World,
};

const HOME: TilePos = TilePos { x: 30, y: 29, z: 2 };
const POCKET: TilePos = TilePos { x: 10, y: 10, z: 2 };

/// A dark lamp with two logs known to the settler at home, a bench and a settlement of one.
fn dark_yard() -> World {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = 22 * TICKS_PER_HOUR;
    w.place_structure(
        StructureKind::Lamp,
        HOME.offset(4, 0, 0),
        Material::WOOD,
        false,
    );
    w.spawn_agent(Species::Person, HOME);
    let logs = w.create_item(ItemKind::Log, 2, ItemPlace::Ground(HOME), 0.6, "yard");
    w.agents[0]
        .knowledge
        .note(Known::Item(logs), HOME, w.meta.tick, ItemKind::Log as u16);
    w.place_structure(
        StructureKind::Workbench,
        HOME.offset(1, 0, 0),
        Material::WOOD,
        false,
    );
    let cid = w.found_community(HOME);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(w.agents[0].id);
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.ensure_nav();
    w
}

/// Granite on every side of `at`, at the two levels a person occupies.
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

/// A second member of the settlement, standing shut in granite at `POCKET`.
fn walled_member(w: &mut World) -> usize {
    let id = w.spawn_agent(Species::Person, POCKET);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let cid = w.communities[0].id;
    w.agents[i].community = Some(cid);
    w.communities[0].members.push(id);
    shut_in(w, POCKET);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!w.nav.as_ref().unwrap().reach(w.agents[i].pos, STICK));
    i
}

/// Fifteen tiles east of home: on the settlement's ground, in the open.
const STICK: TilePos = TilePos { x: 45, y: 29, z: 2 };

fn stick(w: &mut World, known_to: &[usize]) -> ItemId {
    let id = w.create_item(
        ItemKind::Firewood,
        1,
        ItemPlace::Ground(STICK),
        0.6,
        "stick",
    );
    for &k in known_to {
        w.agents[k].knowledge.note(
            Known::Item(id),
            STICK,
            w.meta.tick,
            ItemKind::Firewood as u16,
        );
    }
    id
}

fn splits(w: &World) -> usize {
    let batch = DesignationKind::Craft(hf_sim::work::recipes::SPLIT_FIREWOOD);
    w.designations
        .iter()
        .filter(|d| d.kind == batch && !d.done)
        .count()
}

fn lamp_plan(w: &World, who: AgentId) -> bool {
    let order = w
        .designations
        .iter()
        .find(|d| matches!(d.kind, DesignationKind::FuelLamp(_)) && !d.done)
        .expect("a fuel order for the dark lamp");
    planner::plan_for(w, who, order).is_some()
}

#[test]
fn a_stick_only_a_walled_in_member_knows_does_not_spare_the_split() {
    let mut w = dark_yard();
    let walled = walled_member(&mut w);
    let item = stick(&mut w, &[walled]);
    let reacher = w.agents[0].id;
    assert!(w.nav.as_ref().unwrap().reach(w.agents[0].pos, STICK));
    assert!(w.agents[0].knowledge.get(Known::Item(item)).is_none());
    settlement::step(&mut w);
    assert_eq!(splits(&w), 1, "one split for a stick nobody can fetch");
    assert!(
        !lamp_plan(&w, reacher),
        "the one who can walk there is not told of it"
    );
    assert!(
        w.agents[0].knowledge.get(Known::Item(item)).is_none(),
        "no worker gained knowledge of the stick"
    );
}

#[test]
fn a_stick_the_reacher_also_knows_still_spares_the_split() {
    // The control: the same walled-in knower, and the one who can walk there knows too.
    let mut w = dark_yard();
    let walled = walled_member(&mut w);
    stick(&mut w, &[walled, 0]);
    settlement::step(&mut w);
    assert_eq!(splits(&w), 0, "no splitting while there is wood to hand");
    assert!(lamp_plan(&w, w.agents[0].id));
}

#[test]
fn a_stick_the_home_tile_reaches_but_nobody_standing_there_knows_does_not_spare_the_split() {
    // The only member knows of the stick and is shut in rock; the home tile itself reaches it.
    let mut w = dark_yard();
    stick(&mut w, &[0]);
    w.agents[0].pos = POCKET;
    shut_in(&mut w, POCKET);
    w.rebuild_caches();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    assert!(nav.reach(HOME, STICK) && !nav.reach(w.agents[0].pos, STICK));
    settlement::step(&mut w);
    assert_eq!(splits(&w), 1);
}

#[test]
fn a_stick_nobody_knows_or_a_stick_known_and_reachable_behave_as_before() {
    // Controls: nobody knows it, one split; the one at home knows it and can reach it, none.
    let mut w = dark_yard();
    walled_member(&mut w);
    stick(&mut w, &[]);
    settlement::step(&mut w);
    assert_eq!(splits(&w), 1, "an unknown stick is no reserve");
    let mut w = dark_yard();
    stick(&mut w, &[0]);
    settlement::step(&mut w);
    assert_eq!(splits(&w), 0, "a known, reachable stick is");
    assert!(lamp_plan(&w, w.agents[0].id));
}

#[test]
fn a_known_stick_shut_in_rock_still_does_not_spare_the_split() {
    // A control that held before.
    let mut w = dark_yard();
    stick(&mut w, &[0]);
    shut_in(&mut w, STICK);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!w.nav.as_ref().unwrap().reach(w.agents[0].pos, STICK));
    settlement::step(&mut w);
    assert_eq!(splits(&w), 1, "a stick shut in rock");
}
