//! W1410 (#1731): a rescue party for a child taken below waits for its stragglers by how long
//! they need, not a flat six hours, and is as big as the people able to go make it, not four.

use hf_sim::agents::Species::Person;
use hf_sim::ids::TilePos as P;
use hf_sim::taken::{party_size, waits_on};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn world_with(far: i32) -> (World, Vec<hf_sim::ids::AgentId>, P) {
    let mut w = World::generate(1410, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    let stand = P::new(30, 30, 2);
    let near = w.spawn_agent(Person, stand);
    let late = w.spawn_agent(Person, P::new(30 - far, 30, 2));
    (w, vec![near, late], stand)
}

#[test]
fn a_straggler_close_by_is_waited_for_and_one_too_far_is_not() {
    let after = 2 * TICKS_PER_HOUR;
    let (w, party, stand) = world_with(30);
    assert!(
        waits_on(&w, &party, stand, after),
        "30 tiles is about two hours: wait"
    );
    let (w, party, stand) = world_with(55);
    // 55 tiles at four ticks a tile is over three hours; with six left it is waited for, with
    // two left it is not.
    assert!(waits_on(&w, &party, stand, after));
    assert!(!waits_on(&w, &party, stand, 7 * TICKS_PER_HOUR + 1500));
}

#[test]
fn nobody_leaves_in_the_first_hour_nor_waits_past_the_longest() {
    let (w, party, stand) = world_with(55);
    assert!(waits_on(&w, &party, stand, TICKS_PER_HOUR - 1));
    assert!(!waits_on(&w, &party, stand, 8 * TICKS_PER_HOUR));
}

#[test]
fn a_small_community_sends_fewer_and_a_larger_more_not_a_flat_four() {
    assert!(party_size(3) < party_size(25));
    assert_eq!(party_size(0), 2);
    assert_ne!(party_size(25), 4, "no flat four");
}
