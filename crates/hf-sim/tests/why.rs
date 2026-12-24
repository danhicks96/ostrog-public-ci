//! #292: the inspect panel says what someone feels and why their mood leans as it does.

use hf_sim::agents::Species;
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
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

/// A quarrel as `systems::strain::observe` takes it from its event.
fn quarrel(w: &mut World, a: AgentId, b: AgentId) {
    let tick = w.meta.tick;
    let id = w
        .events
        .push(tick, None, Severity::Minor, EventKind::Quarrelled { a, b });
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::systems::strain::observe(w);
}

/// OST-213: the reason names who a thought is about. After a quarrel between A and B, A's
/// because-line is "quarrelled with B"; a quarrel with one of the lost nobody has found yet
/// names nobody, since the viewer does not know of them.
#[test]
fn because_names_who_a_thought_is_about() {
    let mut w = World::opening_world(3);
    let lost = hf_sim::view::known::unfound(&w);
    let known: Vec<AgentId> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Person && !lost.contains(&a.id))
        .map(|a| a.id)
        .collect();
    let (a, b, c) = (known[0], known[1], known[2]);
    for x in [a, b, c] {
        let i = w.agents.iter().position(|o| o.id == x).unwrap();
        w.agents[i].thoughts.list.clear();
    }
    quarrel(&mut w, a, b);
    let at = |w: &World, id: AgentId| w.agents.iter().position(|o| o.id == id).unwrap();
    let b_name = w.agents[at(&w, b)].name.clone();
    let a_name = w.agents[at(&w, a)].name.clone();
    let why = hf_sim::view::why::because(&w, &w.agents[at(&w, a)]);
    assert!(why.contains(&b_name), "{why}");
    assert_eq!(why, format!("quarrelled with {b_name}"));
    assert_eq!(
        hf_sim::view::why::because(&w, &w.agents[at(&w, b)]),
        format!("quarrelled with {a_name}")
    );
    // Control: a quarrel with one of the unfound lost is told without their name.
    quarrel(&mut w, c, lost[0]);
    let lost_name = w.agents[at(&w, lost[0])].name.clone();
    let why = hf_sim::view::why::because(&w, &w.agents[at(&w, c)]);
    assert_eq!(why, "quarrelled", "{lost_name} is not known of yet");
}

/// #163 (OST-804): the inspect text names who someone is still mourning.
#[test]
fn inspect_names_who_they_mourn() {
    let mut w = World::generate(1630, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    let (me, dead) = (ids[0], ids[1]);
    let i = w.agents.iter().position(|a| a.id == me).unwrap();
    let name = w.agents.iter().find(|a| a.id == dead).unwrap().name.clone();
    let tick = w.meta.tick;
    assert!(hf_sim::view::why::mourning(&w, &w.agents[i]).is_empty());
    w.agents[i]
        .bereaved
        .push(hf_sim::mind::bereavement::Bereavement {
            who: dead,
            tie: hf_sim::mind::bereavement::Tie::Partner,
            bond: 0.9,
            since: tick,
        });
    let lines = hf_sim::view::why::mourning(&w, &w.agents[i]);
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(
        lines[0].starts_with(&format!("mourning {name} (since ")),
        "{lines:?}"
    );
}
