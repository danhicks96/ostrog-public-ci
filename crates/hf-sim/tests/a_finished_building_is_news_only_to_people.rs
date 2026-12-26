//! #2033: the record of a finished building is told to the people nearby, and to no beast.
//!
//! The completion step of a structure told every agent within fourteen tiles what had been built
//! and where, animals included. Nothing in the game reads an animal's knowledge, so the records
//! were write-only state a deer or a crow carried in its save for good. The broadcast is now for
//! people alone; who among them is told, by distance, is as it was.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, StructureId, TilePos};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// Where the bed is built, at the surface of a flattened meadow.
const T: TilePos = TilePos::new(26, 20, 2);

/// The beasts that stand about the site, each well inside fourteen tiles of it.
const BEASTS: [Species; 6] = [
    Species::Deer,
    Species::Hare,
    Species::Crow,
    Species::Duck,
    Species::Goat,
    Species::Fox,
];

struct Built {
    w: World,
    sid: StructureId,
    builder: AgentId,
    neighbour: AgentId,
    far: AgentId,
    beasts: Vec<(Species, AgentId)>,
}

/// A bed built by one worker with its materials delivered, a second person standing near the
/// site, a third far from it and one of each of the beasts near it.
fn built() -> Built {
    let mut w = World::generate(2033, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + 10 * TICKS_PER_HOUR;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let at = w.grid.surface(20, 20);
    {
        let a = &mut w.agents[i];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Idle;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
    }
    let builder = w.agents[i].id;
    let spot = |w: &World, x, y| w.grid.surface(x, y);
    let p = spot(&w, 24, 24);
    let neighbour = w.spawn_agent(Species::Person, p);
    let p = spot(&w, 50, 50);
    let far = w.spawn_agent(Species::Person, p);
    let beasts: Vec<(Species, AgentId)> = BEASTS
        .iter()
        .enumerate()
        .map(|(k, sp)| {
            let p = spot(&w, 29 + (k as i32 % 3), 17 + 2 * (k as i32 / 3));
            (*sp, w.spawn_agent(*sp, p))
        })
        .collect();
    w.rebuild_caches();
    w.ensure_nav();
    let mut order = settlement::make(
        &mut w,
        DesignationKind::BuildStructure(StructureKind::Bed, Material::WOOD),
        T,
        3,
    );
    for r in order.requirements.iter_mut() {
        r.delivered = r.needed;
        r.material = Material::WOOD;
        r.quality = 0.5;
    }
    let job = planner::plan_for(&w, builder, &order).expect("the bed can be planned");
    w.designations.push(order);
    assert!(w
        .reservations
        .acquire_all(builder, &job.keys, w.meta.tick + 4000));
    w.agents[i].activity = Activity::Working { plan: job.plan };
    for _ in 0..2500 {
        if w.structures.iter().any(|s| s.kind == StructureKind::Bed) {
            break;
        }
        if work::run(&mut w, i) {
            break;
        }
        movement::step(&mut w);
        w.meta.tick += 1;
    }
    let sid = w
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::Bed)
        .expect("the bed stands")
        .id;
    Built {
        w,
        sid,
        builder,
        neighbour,
        far,
        beasts,
    }
}

fn knows(b: &Built, id: AgentId) -> bool {
    b.w.agents
        .iter()
        .find(|a| a.id == id)
        .unwrap()
        .knowledge
        .get(Known::Structure(b.sid))
        .is_some()
}

#[test]
fn the_beasts_stand_about_the_site() {
    let b = built();
    for (sp, id) in &b.beasts {
        let a = b.w.agents.iter().find(|a| a.id == *id).unwrap();
        assert_eq!(a.species, *sp);
        assert!(
            a.pos.dist(T) <= 14,
            "{sp:?} stands {} tiles off",
            a.pos.dist(T)
        );
    }
    let far = b.w.agents.iter().find(|a| a.id == b.far).unwrap();
    assert!(far.pos.dist(T) > 14);
}

#[test]
fn the_builder_and_a_neighbour_are_told() {
    // Control: people near the site learn of it as before.
    let b = built();
    assert!(knows(&b, b.builder), "the builder knows");
    assert!(knows(&b, b.neighbour), "a person nearby knows");
}

#[test]
fn a_person_far_off_is_not_told() {
    // Control: the distance rule is untouched.
    let b = built();
    assert!(!knows(&b, b.far));
}

#[test]
fn no_beast_nearby_is_told() {
    let b = built();
    for (sp, id) in &b.beasts {
        assert!(!knows(&b, *id), "{sp:?} holds a record of the bed");
    }
}

#[test]
fn a_beast_carries_no_knowledge_at_all() {
    let b = built();
    for (sp, id) in &b.beasts {
        let a = b.w.agents.iter().find(|a| a.id == *id).unwrap();
        assert_eq!(a.knowledge.map.len(), 0, "{sp:?} holds records");
    }
}
