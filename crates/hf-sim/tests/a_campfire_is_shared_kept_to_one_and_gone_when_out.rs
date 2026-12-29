//! FROZE-3c, what a campfire is to the people round it: whoever lit it stays by it and does not
//! light a second one on top; a cold person who has seen it goes to it; it is laid beside them,
//! on bare ground; and when its fuel is gone, or water stands over it, the ground is free again.
//! The tile inspector reads the ground beside one as warm while it burns.
//! The cold is held through every scene.

use hf_sim::{
    agents::Species,
    ids::{AgentId, TilePos},
    items::{ItemKind, ItemPlace},
    plants::{Plant, PlantKind},
    policy::DecisionPolicy,
    structures::StructureKind,
    systems::{fuel, weather::Sky},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    view::block,
    world::{gen::GenParams, Material, TileFlags},
    World,
};

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

fn scene(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30, 30);
    w.rebuild_caches();
    w.ensure_nav();
    w.found_community(at(30, 30));
    w
}

fn person(w: &mut World, p: TilePos, warmth: f32, pieces: u32) -> AgentId {
    let me = w.spawn_agent(Species::Person, p);
    let a = w.agents.last_mut().unwrap();
    a.traits.list.clear();
    a.needs.rest = 1.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = warmth;
    a.skills.states[hf_sim::mind::Skill::Cooking as usize].level = 9.0;
    let cid = w.communities[0].id;
    w.join_community(me, cid);
    if pieces > 0 {
        let held = ItemPlace::Carried(me);
        w.create_item(ItemKind::Firewood, pieces, held, 0.6, "test");
    }
    me
}

/// One step in a clear hard frost, whatever the day's own weather.
fn cold_step(w: &mut World) {
    let mut frost = w.weather;
    frost.temperature_c = -12.0;
    frost.sky = Sky::Clear;
    w.force_weather = Some(frost);
    w.weather = frost;
    w.step();
}

fn campfires(w: &World) -> Vec<TilePos> {
    w.structures
        .iter()
        .filter(|s| s.kind == StructureKind::Campfire)
        .map(|s| s.pos)
        .collect()
}

fn pieces(w: &World) -> u32 {
    w.items
        .iter()
        .filter(|i| i.kind == ItemKind::Firewood)
        .map(|i| i.count)
        .sum()
}

#[test]
fn a_campfire_that_is_out_leaves_the_ground_free() {
    let mut w = scene(7);
    let id = fuel::light_campfire(&mut w, at(35, 35), 1).unwrap();
    fuel::step(&mut w);
    assert_eq!(campfires(&w), [at(35, 35)], "it burns");
    w.meta.tick += TICKS_PER_HOUR;
    fuel::step(&mut w);
    assert!(campfires(&w).is_empty(), "an hour's fuel, two hours on");
    assert!(!w.heat_until.contains_key(&id));
}

#[test]
fn a_campfire_under_water_is_gone_and_a_drowned_hearth_still_stands() {
    let mut w = scene(7);
    fuel::light_campfire(&mut w, at(35, 35), 4).unwrap();
    w.place_structure(
        StructureKind::Hearth,
        at(40, 35),
        Material::STONE_BLOCK,
        true,
    );
    for x in [35, 40] {
        let mut t = w.grid.get(at(x, 35));
        t.flags = t.flags.with(TileFlags::FULL);
        w.grid.set(at(x, 35), t);
        assert!(w.grid.over_head(at(x, 35)), "the scene floods {x}");
    }
    w.meta.tick += TICKS_PER_HOUR - w.meta.tick % TICKS_PER_HOUR;
    fuel::step(&mut w);
    assert!(campfires(&w).is_empty());
    assert!(w.structures.iter().any(|s| s.kind == StructureKind::Hearth));
}

/// Out of the worst of it: below this a body is at the edge of frostbite (decide.rs `warm_gate`).
const WARM: f32 = 0.25;

#[test]
fn someone_with_plenty_of_firewood_keeps_to_one_fire_until_they_are_warm() {
    for seed in [7, 8, 9] {
        let mut w = scene(seed);
        let me = person(&mut w, at(30, 56), 0.02, 12);
        let mut fire = None;
        let mut warm = false;
        for _ in 0..(3 * TICKS_PER_HOUR) {
            cold_step(&mut w);
            assert!(campfires(&w).len() <= 1, "seed {seed}: {:?}", campfires(&w));
            // Four pieces burn four hours: no more of the wood goes while they do.
            assert!(pieces(&w) >= 8, "seed {seed}: {} left", pieces(&w));
            fire = fire.or(campfires(&w).first().copied());
            let a = w.agents.iter().find(|a| a.id == me).unwrap();
            warm |= a.needs.warmth > WARM;
            if let Some(f) = fire.filter(|_| !warm) {
                let (d, h) = (f.dist(a.pos), a.needs.warmth);
                assert!(d <= 3, "seed {seed}: {d} tiles from it at warmth {h}");
            }
        }
        assert!(fire.is_some(), "seed {seed}: no fire was lit");
        assert!(warm, "seed {seed}: it never warmed them");
    }
}

/// The warmest a cold person gets in three hours who starts eight tiles off a place, with a
/// campfire burning there or none.
fn warmest(seed: u64, fire: bool) -> f32 {
    let mut w = scene(seed);
    if fire {
        fuel::light_campfire(&mut w, at(30, 56), 12).unwrap();
    }
    let me = person(&mut w, at(38, 56), 0.1, 0);
    let mut best: f32 = 0.0;
    for _ in 0..(3 * TICKS_PER_HOUR) {
        cold_step(&mut w);
        let a = w.agents.iter().find(|a| a.id == me).unwrap();
        best = best.max(a.needs.warmth);
    }
    best
}

#[test]
fn a_cold_person_who_sees_a_campfire_goes_to_it() {
    for seed in [7, 8, 9] {
        let (with, without) = (warmest(seed, true), warmest(seed, false));
        assert!(with > WARM, "seed {seed}: warmth {with} at the most");
        assert!(
            without <= 0.1,
            "seed {seed}: control: no fire, yet {without}"
        );
    }
}

#[test]
fn the_fire_is_laid_beside_them_on_bare_ground() {
    let mut w = scene(7);
    let p = at(30, 56);
    person(&mut w, p, 0.02, 4);
    // A crop on one side, somebody's stool on another: neither is the place for a fire.
    let crop = Plant::new(p.offset(0, 1, 0), PlantKind::Barley, 0.5, 0);
    w.plants.push(crop);
    w.place_structure(
        StructureKind::Stool,
        p.offset(0, -1, 0),
        Material::WOOD,
        false,
    );
    w.rebuild_caches();
    w.ensure_nav();
    for _ in 0..TICKS_PER_HOUR {
        cold_step(&mut w);
        if let Some(fire) = campfires(&w).first() {
            assert!(
                [p.offset(1, 0, 0), p.offset(-1, 0, 0)].contains(fire),
                "laid at {fire}, the person at {p}"
            );
            return;
        }
    }
    panic!("no fire was lit");
}

#[test]
fn the_inspector_reads_the_ground_by_a_campfire_as_warm_while_it_burns() {
    let mut w = scene(7);
    w.weather.temperature_c = -12.0;
    let beside = at(36, 35);
    let warm = |w: &World| {
        let line = block::inspect(w, beside).temperature;
        println!("{line}");
        line.contains("warmed by a fire")
    };
    assert!(!warm(&w), "no fire yet");
    fuel::light_campfire(&mut w, at(35, 35), 1).unwrap();
    assert!(warm(&w), "it burns beside this tile");
    w.meta.tick += 2 * TICKS_PER_HOUR - w.meta.tick % TICKS_PER_HOUR;
    fuel::step(&mut w);
    assert!(!warm(&w), "it is out");
}
