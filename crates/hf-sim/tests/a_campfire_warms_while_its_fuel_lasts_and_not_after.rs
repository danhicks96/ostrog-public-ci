//! FROZE-3c, the record: a small fire laid on bare ground from firewood to hand, no stone. It
//! warms those within three tiles while it burns, nobody further off, and it burns out when the
//! fuel put on it is gone. With no fuel there is no fire.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    policy::DecisionPolicy,
    structures::StructureKind,
    systems::{fuel, hazards},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::gen::GenParams,
    World,
};

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn scene() -> World {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 22 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = -5.0;
    w.ensure_nav();
    w
}

fn person(w: &mut World, x: i32) -> usize {
    w.spawn_agent(Species::Person, at(x));
    let i = w.agents.len() - 1;
    w.agents[i].needs.warmth = 0.5;
    i
}

fn warmth_after_a_cold_hour(w: &mut World, i: usize) -> f32 {
    w.agents[i].needs.warmth = 0.5;
    hazards::cold_step(w);
    w.agents[i].needs.warmth
}

#[test]
fn a_campfire_warms_the_near_and_not_the_far_while_it_burns() {
    let mut w = scene();
    let near = person(&mut w, 34);
    let far = person(&mut w, 50);
    let id = fuel::light_campfire(&mut w, at(35), 2).expect("fuel makes a fire");
    assert!(w
        .structures
        .iter()
        .any(|s| s.id == id && s.kind == StructureKind::Campfire));
    assert!(
        warmth_after_a_cold_hour(&mut w, near) >= 0.5,
        "the near one lost warmth"
    );
    assert!(
        warmth_after_a_cold_hour(&mut w, far) < 0.5,
        "the far one was warmed"
    );
}

#[test]
fn a_campfire_burns_out_when_its_fuel_is_gone() {
    let mut w = scene();
    let near = person(&mut w, 34);
    fuel::light_campfire(&mut w, at(35), 1).unwrap();
    assert!(
        warmth_after_a_cold_hour(&mut w, near) >= 0.5,
        "lit, it warmed"
    );
    w.meta.tick += 2 * TICKS_PER_HOUR;
    fuel::step(&mut w);
    assert!(
        warmth_after_a_cold_hour(&mut w, near) < 0.5,
        "a dead fire still warmed"
    );
}

#[test]
fn no_fuel_no_fire() {
    let mut w = scene();
    assert!(fuel::light_campfire(&mut w, at(35), 0).is_none());
    assert!(!w
        .structures
        .iter()
        .any(|s| s.kind == StructureKind::Campfire));
}
