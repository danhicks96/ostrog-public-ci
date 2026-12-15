//! A shelter is reported once, when a person actually finishes it (OST-106).
use hf_sim::{
    aims::AimKind,
    chronicle::Chronicle,
    events::{Event, EventKind, Severity},
    ids::TilePos,
    initiative,
    items::ItemKind,
    mind::{Activity, Dispositions, Known},
    policy::DecisionPolicy,
    structures::StructureKind,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    view::{history, narrate},
    work::DesignationKind,
    world::gen::GenParams,
    World,
};

fn proposal() -> World {
    let home = TilePos::new(30, 30, 2);
    let store = home.offset(1, 0, 0);
    let mut w = World::generate(4830, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.clear();
    w.plants.clear();
    w.structures.clear();
    w.meta.founding_site = home;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let cid = w.found_community(home);
    w.arrive_party(1, home, Some(cid));
    w.meta.autoplan = false;
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.items.clear();
    let a = &mut w.agents[0];
    a.pos = home;
    a.from = home;
    a.activity = Activity::Idle;
    a.needs.hunger = 1.0;
    a.needs.rest = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    a.dispositions = Some(Dispositions {
        industry: 1.0,
        ..Default::default()
    });
    a.rough_nights = 4;
    assert!(a.aims.take(AimKind::OwnBed, w.meta.tick, 3));
    for kind in [ItemKind::Log, ItemKind::Hide] {
        w.drop_item(kind, 2, store);
        let id = w.items.iter().find(|it| it.kind == kind).unwrap().id;
        w.agents[0]
            .knowledge
            .note(Known::Item(id), store, w.meta.tick, kind as u16);
    }
    w.ensure_nav();
    initiative::step(&mut w);
    assert_eq!(w.designations.len(), 1);
    let d = &w.designations[0];
    assert!(matches!(
        d.kind,
        DesignationKind::BuildStructure(StructureKind::LeanTo, _)
    ));
    assert_eq!(d.owner, Some(w.agents[0].id));
    assert!(w.structures.is_empty());
    w
}

fn finish(w: &mut World) -> Event {
    let pos = w.designations[0].pos;
    decide::step(w);
    for _ in 0..4 * TICKS_PER_HOUR {
        w.step();
        let Some(s) = w
            .structures
            .iter()
            .find(|s| s.pos == pos && s.progress >= 1.0)
        else {
            assert!(!w
                .last_events
                .iter()
                .any(|e| matches!(e.kind, EventKind::Built { at, .. } if at == pos)));
            continue;
        };
        assert_eq!(s.kind, StructureKind::LeanTo);
        let mut rows = w
            .last_events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Built { structure, .. } if structure == s.id));
        let event = rows.next().unwrap();
        assert!(rows.next().is_none());
        return event.clone();
    }
    panic!("the shelter was never completed");
}

#[test]
fn a_raised_shelter_is_told_with_its_nights_on_the_ground() {
    let mut w = proposal();
    let who = w.agents[0].id;
    let event = finish(&mut w);
    let pos = event.at.unwrap();
    assert_eq!(event.participants(), [who]);
    assert_eq!(event.severity, Severity::Notable);
    let expected = format!(
        "After 4 nights on the ground, {} put up a lean-to.",
        w.agents[0].name
    );
    assert_eq!(narrate::line(&w, &event), expected);

    // Retelling the event must not consult today's bedding or the surviving structure.
    let mut c = Chronicle::in_memory().unwrap();
    c.record(std::slice::from_ref(&event)).unwrap();
    assert_eq!(c.built_at(pos).unwrap(), Some((event.tick, who)));
    let rows = c.recent(Severity::Notable, 5).unwrap();
    assert_eq!(rows.len(), 1);
    let (id, tick, _, json) = &rows[0];
    assert_eq!(*tick, event.tick);
    w.agents[0].rough_nights = 0;
    w.structures.clear();
    let past = history::event_from_row(*id, *tick, json).unwrap();
    assert_eq!(narrate::line(&w, &past), expected);

    // An older completion at the same spot had no personal context.
    let mut old: serde_json::Value = serde_json::from_str(json).unwrap();
    assert_eq!(
        old["Built"]
            .as_object_mut()
            .unwrap()
            .remove("shelter_nights")
            .unwrap(),
        4
    );
    let legacy = history::event_from_row(*id, *tick, &old.to_string()).unwrap();
    assert_eq!(
        narrate::line(&w, &legacy),
        format!("{} finished the lean-to.", w.agents[0].name)
    );
}

#[test]
fn a_community_shelter_does_not_borrow_the_builders_nights() {
    let mut w = proposal();
    w.designations[0].owner = None;
    let event = finish(&mut w);
    assert!(!serde_json::to_string(&event.kind)
        .unwrap()
        .contains("shelter_nights"));
    assert_eq!(
        narrate::line(&w, &event),
        format!("{} finished the lean-to.", w.agents[0].name)
    );
}

#[test]
fn the_line_uses_the_count_at_completion_and_respects_its_limit() {
    let pending = proposal();
    for (nights, start) in [
        (0, ""),
        (1, "After 1 night on the ground, "),
        (u8::MAX, "After at least 255 nights on the ground, "),
    ] {
        let mut w = pending.clone();
        w.agents[0].rough_nights = nights;
        let event = finish(&mut w);
        let end = if nights == 0 { " to sleep in" } else { "" };
        assert_eq!(
            narrate::line(&w, &event),
            format!("{start}{} put up a lean-to{end}.", w.agents[0].name)
        );
    }
}
