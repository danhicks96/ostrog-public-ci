//! #1453: the biography keeps the rows that make a life and drops the routine.

use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{AgentId, EventId};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn biography_keeps_life_events_drops_routine() {
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();
    let mut n = 0u32;
    let mut ev = |tick: u64, severity: Severity, kind: EventKind| {
        n += 1;
        Event {
            id: EventId(n),
            tick,
            at: None,
            severity,
            kind,
        }
    };
    let mut evs = vec![ev(100, Severity::Notable, EventKind::Paired { a, b })];
    for i in 0..50 {
        evs.push(ev(
            110 + i,
            Severity::Minor,
            EventKind::Talked { a, b, warmth: 0.5 },
        ));
    }
    evs.push(ev(
        200,
        Severity::Notable,
        EventKind::ItemNamed {
            agent: a,
            name: "Dawnmantle".into(),
            what: "cloak".into(),
            because: "fey work".into(),
        },
    ));
    for t in [300, 310] {
        evs.push(ev(
            t,
            Severity::Minor,
            EventKind::RoleTaken {
                agent: a,
                role: "smith".into(),
            },
        ));
    }
    evs.push(ev(
        400,
        Severity::Major,
        EventKind::Died {
            agent: a,
            cause: "old age".into(),
        },
    ));
    c.record(&evs).unwrap();

    let bio = hf_sim::view::biography::biography(&w, &c, a).unwrap();
    let ticks: Vec<u64> = bio.iter().map(|l| l.tick).collect();
    assert_eq!(ticks, vec![100, 200, 300, 400], "{bio:#?}");
    for l in &bio {
        let n: i64 = c
            .conn
            .query_row(
                "SELECT COUNT(*) FROM real_history WHERE id = ?1",
                [l.history_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(n, 1, "line {l:?} must be a recorded row");
    }
}

#[test]
fn biography_folds_repeats_with_count_and_span() {
    // OST-137: thirty nightly suspicions over two years are one line naming 30 and the span, and
    // it keeps the first row's history id.
    use hf_sim::time::TICKS_PER_YEAR;
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();
    let evs: Vec<Event> = (0..30u64)
        .map(|n| Event {
            id: EventId(n as u32 + 1),
            tick: 100 + n * (2 * TICKS_PER_YEAR / 30),
            at: None,
            severity: Severity::Notable,
            kind: EventKind::Suspected {
                by: b,
                of: a,
                because: "crying out in sleep".into(),
            },
        })
        .collect();
    c.record(&evs).unwrap();
    let bio = hf_sim::view::biography::biography(&w, &c, a).unwrap();
    assert_eq!(bio.len(), 1, "{bio:?}");
    assert!(bio[0].line.contains("x 30"), "{}", bio[0].line);
    assert!(bio[0].line.contains("over"), "{}", bio[0].line);
    let first = c
        .conn
        .query_row("SELECT MIN(id) FROM real_history", [], |r| {
            r.get::<_, i64>(0)
        })
        .unwrap();
    assert_eq!(bio[0].history_id, first);
}

fn pair(w: &mut World, a: AgentId, b: AgentId) {
    for (me, other) in [(a, b), (b, a)] {
        w.agents.iter_mut().find(|p| p.id == me).unwrap().partner = Some(other);
    }
    w.events.push(
        w.meta.tick,
        None,
        Severity::Major,
        EventKind::Paired { a, b },
    );
}

fn history_ids(w: &World, c: &Chronicle, agent: AgentId) -> Vec<i64> {
    hf_sim::view::biography::biography(w, c, agent)
        .unwrap()
        .iter()
        .map(|line| line.history_id)
        .collect()
}

#[test]
fn biography_includes_the_original_death_only_for_the_surviving_partner() {
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    pair(&mut w, a, b);
    w.meta.tick += 1;
    // Both people remember this pairing ending in a death on this tick, but
    // only one lived to see their partner die.
    hf_sim::systems::life::die(&mut w, b, "old age".into());
    hf_sim::systems::life::die(&mut w, a, "old age".into());
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&w.events.pending).unwrap();
    let deaths: Vec<_> = w
        .events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| c.history_id(e.id).unwrap().unwrap())
        .collect();
    let survivor = history_ids(&w, &c, a);
    assert_eq!(
        survivor
            .into_iter()
            .filter(|id| deaths.contains(id))
            .collect::<Vec<_>>(),
        deaths
    );
    assert!(!history_ids(&w, &c, b).contains(&deaths[1]));
}

#[test]
fn biography_uses_the_dead_partners_record_if_the_survivor_forgot() {
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    pair(&mut w, a, b);
    w.meta.tick += 1;
    hf_sim::systems::life::die(&mut w, b, "old age".into());
    w.agents
        .iter_mut()
        .find(|p| p.id == a)
        .unwrap()
        .former
        .clear();
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&w.events.pending).unwrap();
    let death = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { .. }))
        .unwrap();
    assert!(history_ids(&w, &c, a).contains(&c.history_id(death.id).unwrap().unwrap()));
}

#[test]
fn biography_does_not_invent_a_loss_after_the_partnership_ended() {
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    pair(&mut w, a, b);
    w.meta.tick += 1;
    w.unpair(b, hf_sim::agents::Parted::Left);
    // A real departure removes the person from the valley. Keep them here
    // for the fixture but clear their lingering link before the later death.
    w.agents.iter_mut().find(|p| p.id == b).unwrap().partner = None;
    w.meta.tick += 1;
    hf_sim::systems::life::die(&mut w, b, "old age".into());
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&w.events.pending).unwrap();
    let death = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { .. }))
        .unwrap();
    assert!(!history_ids(&w, &c, a).contains(&c.history_id(death.id).unwrap().unwrap()));
}

#[test]
fn long_biography_summarizes_routine_without_hiding_milestones_or_sources() {
    use std::collections::BTreeSet;

    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(4);
    let (a, b) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();
    let mut evs = Vec::new();
    let mut add = |kind| {
        let n = evs.len() as u32 + 1;
        evs.push(Event {
            id: EventId(n),
            tick: u64::from(n) * hf_sim::time::TICKS_PER_DAY,
            at: None,
            severity: Severity::Notable,
            kind,
        });
    };
    add(EventKind::Paired { a, b });
    for child in &ids[2..] {
        add(EventKind::Born {
            agent: *child,
            mother: a,
            father: Some(b),
        });
    }
    for n in 0..64 {
        add(EventKind::HearthTale {
            teller: b,
            listeners: vec![a],
            what: format!("tale {n}"),
        });
    }
    for name in ["Dawnmantle", "Trailcloak"] {
        add(EventKind::ItemNamed {
            agent: a,
            name: name.into(),
            what: "cloak".into(),
            because: "fey work".into(),
        });
    }
    c.record(&evs).unwrap();
    let bio = hf_sim::view::biography::biography(&w, &c, a).unwrap();
    assert_eq!(bio.len(), 60);
    let id = |e: &Event| c.history_id(e.id).unwrap().unwrap();
    let represented = bio
        .iter()
        .flat_map(|l| std::iter::once(l.history_id).chain(l.related_history_ids.iter().copied()))
        .collect::<BTreeSet<_>>();
    assert_eq!(represented, evs.iter().map(id).collect());
    for e in evs
        .iter()
        .filter(|e| !matches!(e.kind, EventKind::HearthTale { .. }))
    {
        assert!(bio
            .iter()
            .any(|l| l.history_id == id(e) && l.related_history_ids.is_empty()));
    }
    let summary = bio
        .iter()
        .find(|l| !l.related_history_ids.is_empty())
        .unwrap();
    assert_eq!(summary.history_id, id(&evs[3]));
    assert_eq!(summary.related_history_ids.len(), evs.len() - bio.len());
    assert!(summary.line.contains("more entries of this kind"));
    assert!(bio.windows(2).all(|p| p[0].tick < p[1].tick));
}

#[test]
fn a_page_never_drops_births_to_meet_the_line_target() {
    let mut w = World::generate(5, GenParams::small());
    let parent = w.found_party(1)[0];
    let mut c = Chronicle::in_memory().unwrap();
    let evs: Vec<_> = (1..=61)
        .map(|n| Event {
            id: EventId(n),
            tick: u64::from(n) * hf_sim::time::TICKS_PER_DAY,
            at: None,
            severity: Severity::Major,
            kind: EventKind::Born {
                agent: AgentId(parent.0 + n),
                mother: parent,
                father: None,
            },
        })
        .collect();
    c.record(&evs).unwrap();
    let bio = hf_sim::view::biography::biography(&w, &c, parent).unwrap();
    assert_eq!(bio.len(), evs.len());
    for (line, event) in bio.iter().zip(evs) {
        assert_eq!(line.history_id, c.history_id(event.id).unwrap().unwrap());
        assert!(line.related_history_ids.is_empty());
    }
}
