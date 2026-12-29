//! FROZE-2: people froze asleep in a roofed bed beside a dead hearth, four hours at warmth
//! nothing, the bed still the best thing on offer. Cold wakes a body: the wish to sleep fades
//! as warmth falls toward nothing, so something else (the fire, the camp) can win.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    mind::Known,
    policy::DecisionPolicy,
    structures::StructureKind,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::{gen::GenParams, Material},
    World,
};

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn sleep_score(warmth: f32) -> f32 {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 2 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = -5.0;
    w.ensure_nav();
    let me = w.spawn_agent(Species::Person, at(32));
    let a = &mut w.agents[0];
    a.traits.list.clear();
    a.needs.rest = 0.1;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = warmth;
    w.place_structure(StructureKind::Bed, at(33), Material::AIR, false);
    let bs = w.structures.last_mut().unwrap();
    bs.progress = 1.0;
    let (bid, bpos) = (bs.id, bs.pos);
    w.agents[0].knowledge.note(
        Known::Structure(bid),
        bpos,
        w.meta.tick,
        StructureKind::Bed as u16,
    );
    w.trace_why(Some(me));
    decide::step(&mut w);
    let c = w.why.as_ref().unwrap().latest().unwrap().clone();
    c.options
        .iter()
        .filter(|o| o.cycle == "sleep")
        .map(|o| o.score)
        .fold(0.0, f32::max)
}

#[test]
fn the_cold_takes_away_the_wish_to_sleep_and_warmth_does_not() {
    let warm = sleep_score(0.9);
    let cool = sleep_score(0.12);
    let frozen = sleep_score(0.0);
    assert!(warm > 0.5, "a tired warm person wants the bed: {warm}");
    assert!(cool < warm * 0.7 && cool > 0.0, "{cool} against {warm}");
    assert_eq!(frozen, 0.0, "at warmth nothing no bed pulls: {frozen}");
}
