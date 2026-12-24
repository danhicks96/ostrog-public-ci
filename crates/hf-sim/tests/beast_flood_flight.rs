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
