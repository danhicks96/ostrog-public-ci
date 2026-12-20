//! D142. A posted batch must actually travel from the log pile to the workbench.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::{Activity, Known},
    structures::StructureKind,
    systems::{movement, settlement, work},
    time::TICKS_PER_MINUTE,
    work::{planner, recipes, DesignationKind},
    world::{gen::GenParams, Material},
    World,
};

fn recipe_id() -> u8 {
    recipes::RECIPES
        .iter()
        .find(|r| r.output.0 == ItemKind::Firewood)
        .expect("no way to split a log")
        .id
}

fn yard() -> World {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    w.meta.tick = 9601;
    let start = TilePos::new(30, 29, 2);
    let bench = TilePos::new(36, 29, 2);
    w.spawn_agent(Species::Person, start);
    w.place_structure(StructureKind::Workbench, bench, Material::WOOD, false);
    let sid = w.structures.last().unwrap().id;
    w.agents[0].knowledge.note(
        Known::Structure(sid),
        bench,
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
    let job = settlement::make(&mut w, DesignationKind::Craft(recipe_id()), bench, 5);
    w.designations.push(job);
    w.rebuild_caches();
    w.ensure_nav();
    w
}
fn start(w: &mut World) {
    let who = w.agents[0].id;
    let job = planner::plan_for(w, who, &w.designations[0]).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 2000));
    w.agents[0].activity = Activity::Working { plan: job.plan };
}
fn finish(w: &mut World) {
    for _ in 0..2000 {
        if work::run(w, 0) {
            assert!(w.reservations.held_by(w.agents[0].id).is_empty());
            return;
        }
        movement::step(w);
        w.meta.tick += 1;
    }
    panic!("plan did not finish")
}
fn count(w: &World, k: ItemKind) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == k)
        .map(|it| it.count)
        .sum()
}
#[test]
fn one_log_yields_four_pieces_only_after_work() {
    let mut w = yard();
    let id = recipe_id();
    assert!(recipes::craft_of(id).is_none());
    assert_eq!(w.designations[0].work_total, 15 * TICKS_PER_MINUTE as u32);
    start(&mut w);
    finish(&mut w);
    assert_eq!(count(&w, ItemKind::Log), 1);
    assert_eq!(count(&w, ItemKind::Firewood), 0);
    assert!(w.designations[0].materials_complete());
    let data = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
    let mut resumed = hf_sim::save::decode(&data).unwrap().restore();
    for v in [&mut w, &mut resumed] {
        v.ensure_nav();
        start(v);
        finish(v);
        assert_eq!(count(v, ItemKind::Log), 1);
        assert_eq!(count(v, ItemKind::Firewood), 4);
        assert!(v
            .items
            .iter()
            .filter(|it| it.kind == ItemKind::Firewood)
            .all(|it| it.material == Material::PINE
                && it.place == ItemPlace::Ground(v.agents[0].pos)));
        assert_eq!(v.ledger.expected(), hf_sim::economy::live_counts(&v.items));
    }
    assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&resumed));
}

#[test]
fn no_log_no_batch() {
    let mut w = yard();
    w.items.clear();
    w.rebuild_caches();
    assert!(planner::plan_for(&w, w.agents[0].id, &w.designations[0]).is_none());
}

#[test]
fn flooding_during_delivery_returns_the_log() {
    let mut w = yard();
    start(&mut w);
    let pos = w.designations[0].pos;
    let mut tile = w.grid.get(pos);
    tile.flags.0 |= hf_sim::world::TileFlags::WATER;
    w.grid.set(pos, tile);
    finish(&mut w);
    assert!(!w.designations[0].materials_complete());
    assert_eq!(count(&w, ItemKind::Log), 2);
    assert_eq!(count(&w, ItemKind::Firewood), 0);
    assert!(planner::plan_for(&w, w.agents[0].id, &w.designations[0]).is_none());
}

#[test]
fn missing_bench_leaves_the_delivered_log_recoverable() {
    let mut w = yard();
    start(&mut w);
    finish(&mut w);
    start(&mut w);
    w.structures.clear();
    finish(&mut w);
    assert_eq!(count(&w, ItemKind::Firewood), 0);
    let order = w.designations.remove(0);
    w.give_back(vec![order]);
    assert_eq!(count(&w, ItemKind::Log), 2);
    assert_eq!(w.ledger.expected(), hf_sim::economy::live_counts(&w.items));
}
