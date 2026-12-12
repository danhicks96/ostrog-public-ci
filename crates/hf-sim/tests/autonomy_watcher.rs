//! The inspection panel reports the two minds and the chronicle separately.
use hf_sim::aims::AimKind;
use hf_sim::chronicle::Chronicle;
use hf_sim::digest::digest;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::mind::knowledge::Known;
use hf_sim::view::{causes, watcher};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn remembered_positions_do_not_follow_the_target_and_reading_is_passive() {
    let mut w = World::generate(7, GenParams::small());
    let ids = w.found_party(3);
    let [i, j, k] = [0, 1, 2].map(|n| w.agents.iter().position(|a| a.id == ids[n]).unwrap());
    let now = w.tick();
    let key = Known::Agent(ids[2]);
    w.agents[i]
        .knowledge
        .note(key, TilePos::new(9, 9, 2), now, 0);
    w.agents[j].knowledge.forget(key);
    w.agents[j]
        .knowledge
        .note_heard(key, TilePos::new(18, 7, 2), now, 0, 0.6);
    let water = TilePos::new(11, 12, 2);
    w.agents[i].knowledge.note(
        Known::Water(water),
        water,
        now,
        hf_sim::floods::TAG_WATER_FRESH,
    );
    w.agents[j].knowledge.note(
        Known::Water(water),
        water,
        now,
        hf_sim::floods::TAG_WATER_FOUL,
    );
    w.agents[k].pos = TilePos::new(33, 41, 2);
    w.agents[i].aims.take(AimKind::Win(ids[2]), now, 2);
    let before = digest(&w);
    let compared = watcher::compare(&w, ids[0], ids[1]).join("\n");
    assert!(compared.contains("(9, 9, z2)"));
    assert!(compared.contains("(18, 7, z2)"));
    assert!(compared.contains("60%"));
    assert!(compared.contains("fresh (11, 12, z2)"));
    assert!(compared.contains("foul (11, 12, z2)"));
    assert!(!compared.contains("(33, 41, z2)"));
    assert!(watcher::remembered(&w, i).join("\n").contains("(9, 9, z2)"));
    let aims = watcher::ambitions(&w, i).join("\n");
    assert!(aims.contains(&w.agents[k].name) && aims.contains("progress"));
    assert_eq!(before, digest(&w));
}

#[test]
fn rare_changes_and_recorded_causes_are_distinct() {
    let mut w = World::generate(7, GenParams::small());
    let ids = w.found_party(2);
    let agent = ids[0];
    let at = w.agents.iter().find(|a| a.id == agent).unwrap().pos;
    let mut c = Chronicle::in_memory().unwrap();
    let event = |n, kind| Event {
        id: EventId(n),
        tick: w.tick() + n as u64,
        at: Some(at),
        severity: Severity::Minor,
        kind,
    };
    let mut events: Vec<_> = (1..=24)
        .map(|n| event(n, EventKind::Starving { agent }))
        .collect();
    events.push(event(
        25,
        EventKind::Taught {
            teacher: ids[1],
            pupil: agent,
            craft: "masonry".into(),
        },
    ));
    events.push(event(
        26,
        EventKind::VerminBite {
            agent,
            at,
            cause: EventId(97),
        },
    ));
    events.push(event(
        27,
        EventKind::Festered {
            agent,
            cause: EventId(26),
        },
    ));
    c.record(&events).unwrap();
    let lines = watcher::moments(&w, &c, agent).unwrap();
    assert_eq!(lines.len(), 8);
    assert!(lines[0].contains("[url=why:27]"));
    assert_eq!(causes::chain(&w, &c, 27, 6).0.len(), 2);
    assert!(lines[2].contains("masonry"));
    assert!(lines[2].contains(&format!("url=inspect:{}", ids[1].0)));
    assert!(lines[2].contains("First of this kind in 25 records"));
    assert!(!lines[2].contains("why:"));
    assert!(!lines[3].contains("First of this kind"));
    assert!(watcher::moments(&w, &c, AgentId(u32::MAX))
        .unwrap()
        .is_empty());
}
