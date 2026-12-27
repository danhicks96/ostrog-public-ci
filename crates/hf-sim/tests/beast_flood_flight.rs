//! #1609: a beast beside rising flood water gets out before it is under, as a person does. The
//! early flight pass skipped every non-person, leaving beasts to the drowning pass. Tested at
//! the decision itself: who flees, and who counts as already on the way out.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::{Activity, Stay};
use hf_sim::systems::hazards::{flees_rising_flood, on_flood_errand};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn agent_of(w: &mut World, species: Species) -> usize {
    let id = w.spawn_agent(species, w.meta.founding_site);
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn errand(to: TilePos) -> Activity {
    Activity::Going {
        to,
        then: Box::new(Activity::Staying {
            why: Stay::HigherGround,
            ticks_left: 600,
        }),
    }
}

#[test]
fn beasts_and_people_flee_a_rising_flood() {
    let mut w = World::generate(2851, GenParams::small());
    for s in [
        Species::Person,
        Species::Goat,
        Species::Deer,
        Species::Bear,
        Species::Hare,
        Species::Crow,
    ] {
        let i = agent_of(&mut w, s);
        assert!(flees_rising_flood(&w.agents[i]), "{s:?} flees");
    }
}

#[test]
fn a_wandering_beast_is_not_on_the_way_out_but_its_own_errand_is() {
    let mut w = World::generate(2851, GenParams::small());
    let g = agent_of(&mut w, Species::Goat);
    let to = w.meta.founding_site.offset(5, 0, 0);
    // A goat sleeping or penned is not on an errand.
    w.agents[g].activity = Activity::Idle;
    assert!(!on_flood_errand(&w.agents[g], true));
    // Wandering about to a clear tile is not an escape.
    w.agents[g].activity = Activity::Going {
        to,
        then: Box::new(Activity::Idle),
    };
    assert!(!on_flood_errand(&w.agents[g], true));
    // Its own errand for higher ground is, while the target is clear of the flood.
    w.agents[g].activity = errand(to);
    assert!(on_flood_errand(&w.agents[g], true));
    assert!(!on_flood_errand(&w.agents[g], false));
    // A person walking anywhere clear is on the way out, as before.
    let p = agent_of(&mut w, Species::Person);
    w.agents[p].activity = Activity::Going {
        to,
        then: Box::new(Activity::Idle),
    };
    assert!(on_flood_errand(&w.agents[p], true));
}

/// #1609: with water rising beside it, a goat sets out for higher ground, and nothing about it
/// is written to the feed; a person in the same place still is.
#[test]
fn a_beast_beside_rising_water_flees_and_leaves_no_record() {
    let chose = |species: Species| {
        let mut w = World::generate(2851, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.autoplan = false;
        let i = agent_of(&mut w, species);
        w.agents[i].activity = Activity::Idle;
        let p = w.agents[i].pos;
        w.waters.full.insert(p.offset(1, 0, 0));
        w.waters.full.insert(p.offset(2, 0, 0));
        w.rebuild_caches();
        w.ensure_nav();
        while w.meta.tick % hf_sim::systems::hazards::FLEE_STEP != 50 {
            w.meta.tick += 1;
        }
        hf_sim::systems::hazards::step(&mut w);
        let set_out = matches!(w.agents[i].activity, Activity::Going { .. });
        let recorded = w.events.pending.iter().any(|e| {
            matches!(&e.kind, hf_sim::events::EventKind::Chose { agent, .. } if *agent == w.agents[i].id)
        });
        (set_out, recorded)
    };
    let (goat_out, goat_record) = chose(Species::Goat);
    assert!(goat_out, "the goat sets out for higher ground");
    assert!(!goat_record, "a fleeing beast writes no record");
    let (person_out, person_record) = chose(Species::Person);
    assert!(person_out && person_record, "a person is still recorded");
}

/// W691-S3 lets a person near freezing stay by a fire with dangerous water two tiles off. That is
/// a person's weighing: a beast as cold, in the same place, still gets out.
#[test]
fn a_freezing_beast_by_a_fire_still_flees_the_flood() {
    use hf_sim::structures::StructureKind;
    let sets_out = |species: Species| {
        let mut w = World::generate(2851, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.autoplan = false;
        let i = agent_of(&mut w, species);
        w.agents[i].activity = Activity::Idle;
        w.agents[i].needs.warmth = 0.1;
        let p = w.agents[i].pos;
        w.place_structure(
            StructureKind::Hearth,
            p.offset(-1, 0, 0),
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
        w.waters.full.insert(p.offset(2, 0, 0));
        w.rebuild_caches();
        w.ensure_nav();
        while w.meta.tick % hf_sim::systems::hazards::FLEE_STEP != 50 {
            w.meta.tick += 1;
        }
        hf_sim::systems::hazards::step(&mut w);
        matches!(w.agents[i].activity, Activity::Going { .. })
    };
    assert!(sets_out(Species::Goat), "the goat gets out");
    assert!(
        !sets_out(Species::Person),
        "a freezing person stays by the fire"
    );
}
