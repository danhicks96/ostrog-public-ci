//! #1664: the death behind a restless dead's haunting stays in the culture log while the
//! haunting does, so a carving can still lay it to rest after any number of later events; the
//! log stays bounded and a death with no haunting ages out as before.

use hf_sim::agents::Species;
use hf_sim::conditions::{Condition, ConditionKind};
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{EventId, TilePos};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn major(id: u32, agent: hf_sim::ids::AgentId) -> Event {
    Event {
        id: EventId(id),
        tick: u64::from(id),
        at: None,
        severity: Severity::Major,
        kind: EventKind::Died {
            agent,
            cause: "of a fever".into(),
        },
    }
}

#[test]
fn a_haunting_keeps_its_death_in_the_log_past_two_hundred_later_events() {
    let mut w = World::generate(1664, GenParams::small());
    let dead = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    let i = w.agents.iter().position(|a| a.id == dead).unwrap();
    w.agents[i].alive = false;
    w.agents[i].conditions.push(Condition {
        kind: ConditionKind::Unrested,
        since: 1,
        cause: EventId(1),
        from: None,
        stage: 1,
        last: 0,
        note: String::new(),
    });
    w.last_events = vec![major(1, dead), major(2, dead)];
    hf_sim::systems::culture::observe(&mut w);
    for n in 3..400u32 {
        w.last_events = vec![major(n, dead)];
        hf_sim::systems::culture::observe(&mut w);
    }
    let ids: Vec<u32> = w.culture_log.iter().map(|(id, _, _)| id.0).collect();
    assert!(ids.contains(&1), "the haunting's death is kept");
    assert!(!ids.contains(&2), "an unrelated death ages out");
    assert!(w.culture_log.len() <= 201, "the log stays bounded");
}
