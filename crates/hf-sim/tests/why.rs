//! #292: the inspect panel says what someone feels and why their mood leans as it does.

use hf_sim::ids::TilePos;
use hf_sim::mind::feelings::FeelingKind as F;
use hf_sim::mind::ThoughtKind;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn what_they_feel_and_why() {
    let mut w = World::generate(2921, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    let (i, other) = (
        w.agents.iter().position(|a| a.id == ids[0]).unwrap(),
        ids[1],
    );
    let t = w.meta.tick;
    w.agents[i]
        .feelings
        .feel(F::Anger, Some(other), 0.8, t, None);
    w.agents[i].thoughts.add(ThoughtKind::Quarrel, t, None);
    w.agents[i].thoughts.add(ThoughtKind::SleptRough, t, None);
    let name = w
        .agents
        .iter()
        .find(|a| a.id == other)
        .unwrap()
        .name
        .clone();
    let a = &w.agents[i];
    assert_eq!(
        hf_sim::view::why::feeling(&w, a),
        format!("angry with {name}")
    );
    let why = hf_sim::view::why::because(&w, a);
    assert!(why.contains("slept on the ground"), "{why}");
}

/// OST-209: copies of one thought are named once, leaving room for the next cause.
#[test]
fn because_names_a_stacked_thought_once() {
    let mut w = World::generate(2922, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let t = w.meta.tick;
    let a = &mut w.agents[i];
    a.thoughts.list.clear();
    for _ in 0..3 {
        a.thoughts.add(ThoughtKind::Quarrel, t, None);
    }
    a.thoughts.add(ThoughtKind::SleptRough, t, None);
    assert_eq!(
        hf_sim::view::why::because(&w, &w.agents[i]),
        "quarrelled, slept on the ground"
    );
}

/// OST-209: the reason names what adds most to mood, a stack counted whole, not the single
/// heaviest thought: three quarrels add 0.525, more than one 0.4 or 0.35.
#[test]
fn because_ranks_a_kind_by_what_its_stack_adds() {
    let mut w = World::generate(2923, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let t = w.meta.tick;
    let a = &mut w.agents[i];
    a.thoughts.list.clear();
    a.thoughts.add(ThoughtKind::LostTreasure, t, None);
    a.thoughts.add(ThoughtKind::FeyLost, t, None);
    for _ in 0..3 {
        a.thoughts.add(ThoughtKind::Quarrel, t, None);
    }
    assert_eq!(
        hf_sim::view::why::because(&w, &w.agents[i]),
        "quarrelled, the work that would not come"
    );
}

/// OST-209: a stack is ranked by what it adds after the falloff. Two seen breakdowns add 0.15,
/// not the 0.2 of their two weights, so a single 0.17 comes before them.
#[test]
fn because_ranks_a_stack_after_its_falloff() {
    let mut w = World::generate(2924, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let t = w.meta.tick;
    let a = &mut w.agents[i];
    a.thoughts.list.clear();
    a.thoughts.add(ThoughtKind::SawBreak, t, None);
    a.thoughts.add(ThoughtKind::SawBreak, t, None);
    a.thoughts
        .add_shaped(ThoughtKind::SleptRough, -0.17, 1.0, t);
    assert_eq!(
        hf_sim::view::why::because(&w, &w.agents[i]),
        "slept on the ground, saw someone break down"
    );
}
