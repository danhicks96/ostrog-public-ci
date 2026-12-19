//! OST-872. Smelter heat must come from actual work on a batch.
use hf_sim::{
    ids::TilePos,
    structures::StructureKind,
    time::TICKS_PER_HOUR,
    world::{gen::GenParams, Material},
    World,
};
#[test]
fn idle_smelter_cools_without_a_batch() {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let at = TilePos::new(30, 29, 2);
    w.place_structure(StructureKind::Smelter, at, Material::STONE_BLOCK, true);
    w.rebuild_caches();
    w.run(2 * TICKS_PER_HOUR + 1);
    assert!(
        !w.structures[0].active_on(&w.grid),
        "lit after two hours with no work, fuel or people"
    );
}

use hf_sim::{
    agents::Species,
    items::{ItemKind, ItemPlace},
    mind::{Activity, Known},
    systems::{fuel, movement, settlement, work},
    work::{planner, recipes, DesignationKind},
};

fn run_order(w: &mut World) {
    let who = w.agents[0].id;
    let job = planner::plan_for(w, who, &w.designations[0]).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 4000));
    w.agents[0].activity = Activity::Working { plan: job.plan };
    for _ in 0..4000 {
        if work::run(w, 0) {
            return;
        }
        movement::step(w);
        w.meta.tick += 1;
        fuel::step(w);
    }
    panic!("smelting order stalled");
}

#[test]
fn ore_and_coal_need_a_worker_then_heat_expires_after_the_last_work_tick() {
    check_heat(true);
}
#[test]
fn even_a_spoiled_batch_heat_expires_after_the_last_work_tick() {
    check_heat(false);
}
fn check_heat(trained: bool) {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = 9601;
    let at = TilePos::new(36, 29, 2);
    let home = TilePos::new(30, 29, 2);
    w.place_structure(StructureKind::Smelter, at, Material::STONE_BLOCK, false);
    w.spawn_agent(Species::Person, home);
    if trained {
        w.agents[0].techniques.learn(
            hf_sim::mind::Technique::Smelting,
            hf_sim::mind::techniques::Learned::Past,
            1.0,
            w.meta.tick,
        );
    }
    let id = w.structures[0].id;
    w.agents[0].knowledge.note(
        Known::Structure(id),
        at,
        w.meta.tick,
        StructureKind::Smelter as u16,
    );
    for (k, n) in [(ItemKind::CopperOre, 2), (ItemKind::Coal, 1)] {
        let it = w.create_item(k, n, ItemPlace::Ground(home), 0.6, "yard");
        w.agents[0]
            .knowledge
            .note(Known::Item(it), home, w.meta.tick, k as u16);
    }
    let d = settlement::make(&mut w, DesignationKind::Craft(recipes::COPPER_BAR), at, 6);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    for _ in 0..2 {
        run_order(&mut w);
        assert!(!w.structures[0].active);
    }
    assert!(w.designations[0].materials_complete());
    run_order(&mut w);
    assert!(w.structures[0].active);
    assert_eq!(
        w.items.iter().any(|it| it.kind == ItemKind::CopperBar),
        trained
    );
    assert_eq!(w.ledger.destroyed["CopperOre"], 2);
    assert_eq!(w.ledger.destroyed["Coal"], 1);
    let end = w.heat_until[&id];
    assert_eq!(end, w.meta.tick + 2 * TICKS_PER_HOUR);
    let data = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
    let mut again = hf_sim::save::decode(&data).unwrap().restore();
    for v in [&mut w, &mut again] {
        v.meta.tick = end - 1;
        fuel::step(v);
        assert!(v.structures[0].active);
        v.meta.tick = end;
        fuel::step(v);
        assert!(!v.structures[0].active);
    }
    assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&again));
}
