//! Issue #95: nobody judges a person who is leaving as if they had come to join.
//!
//! `threats::a_hurt_raider_leaves_and_is_never_judged_a_newcomer` follows one raider out of the
//! valley, but the raider is usually out of range before the judgement comes round, so it passes
//! even when leavers are judged. This stands the person at the settlement's home on the tick
//! before the hourly judgement (systems/society.rs `judge_newcomers`), so the judgement always
//! has them in reach.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::World;

/// Whether a stranger standing at the home when newcomers are judged is taken in or turned away.
fn judged(leaving: bool) -> bool {
    let mut w = World::opening_world(7);
    while w.communities.iter().all(|c| c.dissolved)
        || !(w.meta.tick + 1).is_multiple_of(TICKS_PER_HOUR)
    {
        w.step();
    }
    let home = w.communities.iter().find(|c| !c.dissolved).unwrap().home;
    let who = w.spawn_agent(Species::Person, home);
    let a = w.agents.iter_mut().find(|a| a.id == who).unwrap();
    a.leaving = leaving;
    w.step();
    w.last_events.iter().any(|e| {
        matches!(e.kind, EventKind::Joined { agent, .. } | EventKind::TurnedAway { agent, .. }
            if agent == who)
    })
}

#[test]
fn a_stranger_at_the_home_is_judged() {
    assert!(judged(false), "the scene does reach the judgement");
}

#[test]
fn someone_on_their_way_out_is_not_judged() {
    assert!(!judged(true), "a leaver is not taken in or turned away");
}
