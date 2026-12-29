//! FROZE-2: on one seed people stood at warmth nothing beside a lit hearth, the air there no
//! longer took warmth, so the cold goal never opened and they went off hauling and froze. A
//! body at the edge of frostbite stays by the fire: the keep-warm option is on offer.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    mind::Known,
    policy::DecisionPolicy,
    structures::StructureKind,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    why::Cycle,
    world::{gen::GenParams, Material},
    World,
};

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn scene(warmth: f32, wet_side: bool, near: bool) -> Vec<(String, Option<&'static str>)> {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = -5.0;
    w.ensure_nav();
    let me = w.spawn_agent(Species::Person, if near { at(34) } else { at(26) });
    let a = &mut w.agents[0];
    a.traits.list.clear();
    a.needs.rest = 1.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = warmth;
    w.place_structure(StructureKind::Hearth, at(35), Material::AIR, false);
    let hs = w.structures.last_mut().unwrap();
    hs.progress = 1.0;
    hs.active = true;
    let (hid, hpos) = (hs.id, hs.pos);
    w.agents[0].knowledge.note(
        Known::Structure(hid),
        hpos,
        w.meta.tick,
        StructureKind::Hearth as u16,
    );
    if wet_side {
        // The side the walk would take first has water on it.
        let side = at(35).offset(0, 1, 0);
        let mut tile = w.grid.get(side);
        tile.flags.0 |= hf_sim::world::TileFlags::WATER | hf_sim::world::TileFlags::FULL;
        w.grid.set(side, tile);
    }
    w.trace_why(Some(me));
    decide::step(&mut w);
    let c: Cycle = w.why.as_ref().unwrap().latest().unwrap().clone();
    c.options
        .iter()
        .map(|o| (o.cycle.to_string(), o.rejected))
        .collect()
}

#[test]
fn a_frozen_person_beside_a_lit_fire_still_weighs_staying_warm() {
    let frozen = scene(0.02, false, true);
    assert!(
        frozen.iter().any(|(c, _)| c == "keep_warm"),
        "no keep-warm option at warmth nothing beside a lit fire: {frozen:?}"
    );
}

#[test]
fn a_warm_person_beside_a_lit_fire_does_not() {
    let warm = scene(0.9, false, true);
    assert!(!warm.iter().any(|(c, _)| c == "keep_warm"), "{warm:?}");
}

#[test]
fn a_fire_with_water_on_its_first_side_is_stood_at_from_the_next_side() {
    let opts = scene(0.02, true, false);
    let warm: Vec<_> = opts.iter().filter(|(c, _)| c == "keep_warm").collect();
    assert!(!warm.is_empty(), "no keep-warm option at all: {opts:?}");
    assert!(
        warm.iter().all(|(_, r)| r.is_none()),
        "the walk to the fire was thrown out: {warm:?}"
    );
}
