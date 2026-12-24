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
    // A real departure removes the person from the territory. Keep them here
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

fn record_life(c: &mut Chronicle, specs: Vec<(u64, Severity, EventKind)>) -> Vec<i64> {
    let evs: Vec<Event> = specs
        .into_iter()
        .enumerate()
        .map(|(i, (tick, severity, kind))| Event {
            id: EventId(i as u32 + 1),
            tick,
            at: None,
            severity,
            kind,
        })
        .collect();
    c.record(&evs).unwrap();
    evs.iter()
        .map(|e| c.history_id(e.id).unwrap().unwrap())
        .collect()
}

#[test]
fn biography_chapters_in_life_order() {
    use hf_sim::realm::culture::Rite;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    use hf_sim::view::biography::{biography, chapters, life_chapters};

    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(3);
    let (a, b, child) = (ids[0], ids[1], ids[2]);
    // A non-zero arrival epoch, so raw ticks are not already territory years.
    w.meta.epoch = 10 * TICKS_PER_YEAR;
    let epoch = w.meta.epoch;
    let mut c = Chronicle::in_memory().unwrap();

    let recorded = record_life(
        &mut c,
        vec![
            // Year 1: arrival outweighs a first role and a trouble in the same year.
            (
                epoch + TICKS_PER_DAY,
                Severity::Major,
                EventKind::Arrived {
                    agent: a,
                    community: None,
                },
            ),
            (
                epoch + 2 * TICKS_PER_DAY,
                Severity::Minor,
                EventKind::RoleTaken {
                    agent: a,
                    role: "smith".into(),
                },
            ),
            (
                epoch + 3 * TICKS_PER_DAY,
                Severity::Notable,
                EventKind::Suspected {
                    by: b,
                    of: a,
                    because: "crying out in sleep".into(),
                },
            ),
            // Year 2: pairing outweighs a wound.
            (
                epoch + TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Major,
                EventKind::Paired { a, b },
            ),
            (
                epoch + TICKS_PER_YEAR + 2 * TICKS_PER_DAY,
                Severity::Notable,
                EventKind::Wounded {
                    agent: a,
                    part: "arm".into(),
                    kind: "cut".into(),
                    cause: "a fall".into(),
                },
            ),
            // Year 3: a child born to the pair.
            (
                epoch + 2 * TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Major,
                EventKind::Born {
                    agent: child,
                    mother: a,
                    father: Some(b),
                },
            ),
            // Year 4: death and the rite's outcome.
            (
                epoch + 3 * TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Major,
                EventKind::Died {
                    agent: a,
                    cause: "old age".into(),
                },
            ),
            (
                epoch + 3 * TICKS_PER_YEAR + 2 * TICKS_PER_DAY,
                Severity::Notable,
                EventKind::LaidToRest {
                    agent: a,
                    rite: Rite::Bury,
                    by: b,
                    in_absence: false,
                },
            ),
            (
                epoch + 3 * TICKS_PER_YEAR + 2 * TICKS_PER_DAY,
                Severity::Notable,
                EventKind::RiteOutcome {
                    agent: a,
                    by: b,
                    outcome: "good".into(),
                    how: "the ground was kind".into(),
                },
            ),
        ],
    );

    let bio = biography(&w, &c, a).unwrap();
    let life = chapters(&bio, &w, &c, a).unwrap();
    assert_eq!(life, life_chapters(&w, &c, a).unwrap());
    assert_eq!(life.len(), 4, "{life:#?}");
    let titles: Vec<&str> = life.iter().map(|ch| ch.title.as_str()).collect();
    assert_eq!(
        titles,
        vec![
            "Year 1 · Arrived",
            "Year 2 · Paired",
            "Year 3 · A child",
            "Year 4 · Died"
        ]
    );
    assert_eq!(
        life.iter().map(|ch| ch.year).collect::<Vec<_>>(),
        vec![0, 1, 2, 3]
    );
    assert!(life.iter().all(|ch| ch.closing.is_none()));

    let flattened: Vec<i64> = life
        .iter()
        .flat_map(|ch| ch.lines.iter().map(|l| l.history_id))
        .collect();
    assert_eq!(
        flattened,
        bio.iter().map(|l| l.history_id).collect::<Vec<_>>(),
        "chaptering neither drops nor duplicates biography lines"
    );
    for id in flattened {
        assert!(recorded.contains(&id));
    }

    let last = &life[3].lines;
    assert!(
        last[last.len() - 3].line.contains("died: old age"),
        "{last:#?}"
    );
    assert!(
        last[last.len() - 2].line.contains("put in the ground"),
        "{last:#?}"
    );
    assert!(
        last[last.len() - 1]
            .line
            .contains("laid to rest as they should be: the ground was kind"),
        "{last:#?}"
    );
}

#[test]
fn biography_chapters_die_young_before_pairing() {
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    use hf_sim::view::biography::life_chapters;

    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (mother, child) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();

    record_life(
        &mut c,
        vec![
            (
                TICKS_PER_DAY,
                Severity::Major,
                EventKind::Born {
                    agent: child,
                    mother,
                    father: None,
                },
            ),
            (
                TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Notable,
                EventKind::FellIll {
                    agent: child,
                    what: "fever".into(),
                },
            ),
            (
                TICKS_PER_YEAR + 2 * TICKS_PER_DAY,
                Severity::Major,
                EventKind::Died {
                    agent: child,
                    cause: "fever".into(),
                },
            ),
        ],
    );
    let life = life_chapters(&w, &c, child).unwrap();
    assert_eq!(life.len(), 2, "{life:#?}");
    assert_eq!(life[0].title, "Year 1 · Born");
    assert_eq!(life[1].title, "Year 2 · Died");
    assert_eq!(
        life[1].lines.len(),
        2,
        "illness and death close the chapter"
    );
    assert!(life[1].lines[1].line.contains("died: fever"));
    assert_eq!(life[1].closing, None);
    assert!(!life.iter().any(|ch| ch.title.contains("Paired")));

    // Born and dead inside one year: a single chapter titled by the death.
    let mut same_year = Chronicle::in_memory().unwrap();
    record_life(
        &mut same_year,
        vec![
            (
                TICKS_PER_DAY,
                Severity::Major,
                EventKind::Born {
                    agent: child,
                    mother,
                    father: None,
                },
            ),
            (
                2 * TICKS_PER_DAY,
                Severity::Major,
                EventKind::Died {
                    agent: child,
                    cause: "the cold".into(),
                },
            ),
        ],
    );
    let one = life_chapters(&w, &same_year, child).unwrap();
    assert_eq!(one.len(), 1, "{one:#?}");
    assert_eq!(one[0].title, "Year 1 · Died");
    assert_eq!(one[0].lines.len(), 2);
    assert!(one[0].lines[1].line.contains("died: the cold"));
}

#[test]
fn biography_chapters_living_has_no_death_chapter() {
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    use hf_sim::view::biography::{chapters, life_chapters};

    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();

    record_life(
        &mut c,
        vec![
            (
                TICKS_PER_DAY,
                Severity::Major,
                EventKind::Arrived {
                    agent: a,
                    community: None,
                },
            ),
            (
                TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Minor,
                EventKind::RoleTaken {
                    agent: a,
                    role: "farmer".into(),
                },
            ),
            // A named tool is kept in the biography, but is not one of the chapter headings.
            (
                2 * TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Notable,
                EventKind::ItemNamed {
                    agent: a,
                    name: "Dawnmantle".into(),
                    what: "cloak".into(),
                    because: "fey work".into(),
                },
            ),
        ],
    );
    let life = life_chapters(&w, &c, a).unwrap();
    assert_eq!(life.len(), 3, "{life:#?}");
    let titles: Vec<&str> = life.iter().map(|ch| ch.title.as_str()).collect();
    assert_eq!(
        titles,
        vec!["Year 1 · Arrived", "Year 2 · A role", "Year 3"]
    );
    assert!(life[..2].iter().all(|ch| ch.closing.is_none()));
    assert_eq!(life[2].closing, Some("Still living."));
    assert!(!life.iter().any(|ch| ch.title.contains("Died")));

    let empty = chapters(&[], &w, &c, b).unwrap();
    assert_eq!(empty.len(), 1);
    assert_eq!(empty[0].title, "Year 1 · Still living");
    assert_eq!(empty[0].closing, Some("Still living."));
    assert!(empty[0].lines.is_empty());
}

#[test]
fn biography_chapters_close_the_death_with_a_rite_after_new_year() {
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    use hf_sim::view::biography::life_chapters;

    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    let (a, b) = (ids[0], ids[1]);
    let mut c = Chronicle::in_memory().unwrap();

    record_life(
        &mut c,
        vec![
            (
                TICKS_PER_DAY,
                Severity::Major,
                EventKind::Arrived {
                    agent: a,
                    community: None,
                },
            ),
            (
                2 * TICKS_PER_YEAR - TICKS_PER_DAY,
                Severity::Major,
                EventKind::Died {
                    agent: a,
                    cause: "old age".into(),
                },
            ),
            // Spring of Year 3: the rite's outcome still closes Year 2's death chapter.
            (
                2 * TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Notable,
                EventKind::RiteOutcome {
                    agent: a,
                    by: b,
                    outcome: "marred".into(),
                    how: "the grave was shallow".into(),
                },
            ),
        ],
    );
    let life = life_chapters(&w, &c, a).unwrap();
    assert_eq!(life.len(), 2, "{life:#?}");
    assert_eq!(life[0].title, "Year 1 · Arrived");
    assert_eq!(life[1].title, "Year 2 · Died");
    assert_eq!(life[1].lines.len(), 2);
    assert!(life[1].lines[0].line.contains("died: old age"));
    assert!(life[1].lines[1]
        .line
        .contains("was marred: the grave was shallow"));
    assert_eq!(life[1].closing, None);
}

#[test]
fn biography_chapters_handle_out_of_order_and_missing_rows() {
    use hf_sim::agents::Parted;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    use hf_sim::view::biography::{biography, chapters, BioLine};

    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(3);
    let (a, b, child) = (ids[0], ids[1], ids[2]);
    w.meta.epoch = 5 * TICKS_PER_YEAR;
    let epoch = w.meta.epoch;
    let mut c = Chronicle::in_memory().unwrap();

    // Insert later years first, so SQLite row ids run against chronological order.
    record_life(
        &mut c,
        vec![
            (
                epoch + 2 * TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Major,
                EventKind::Born {
                    agent: child,
                    mother: a,
                    father: Some(b),
                },
            ),
            (
                epoch + TICKS_PER_DAY,
                Severity::Major,
                EventKind::Arrived {
                    agent: a,
                    community: None,
                },
            ),
            (
                epoch + TICKS_PER_YEAR + TICKS_PER_DAY,
                Severity::Major,
                EventKind::Paired { a, b },
            ),
        ],
    );
    let bio = biography(&w, &c, a).unwrap();
    let life = chapters(&bio, &w, &c, a).unwrap();
    let titles: Vec<&str> = life.iter().map(|ch| ch.title.as_str()).collect();
    assert_eq!(
        titles,
        vec!["Year 1 · Arrived", "Year 2 · Paired", "Year 3 · A child"]
    );

    // Out-of-order input lines still group into life order.
    let mut reversed = bio.clone();
    reversed.reverse();
    assert_eq!(chapters(&reversed, &w, &c, a).unwrap(), life);

    // A missing row and an unreadable row never invent a heading or fail the page.
    let mut missing = bio.clone();
    missing.push(BioLine {
        history_id: 999_999,
        tick: epoch + 3 * TICKS_PER_YEAR + TICKS_PER_DAY,
        line: "A row no longer in the record.".into(),
        related_history_ids: Vec::new(),
    });
    let corrupt_id: i64 = c
        .conn
        .query_row(
            "INSERT INTO real_history(event_id, tick, severity, kind, detail) VALUES (9001, ?1, 2, 'unknown_future_kind', 'not json') RETURNING id",
            [epoch + 3 * TICKS_PER_YEAR + 2 * TICKS_PER_DAY],
            |r| r.get(0),
        )
        .unwrap();
    missing.push(BioLine {
        history_id: corrupt_id,
        tick: epoch + 3 * TICKS_PER_YEAR + 2 * TICKS_PER_DAY,
        line: "An unreadable older row.".into(),
        related_history_ids: Vec::new(),
    });
    let with_missing = chapters(&missing, &w, &c, a).unwrap();
    assert_eq!(with_missing.len(), 4, "{with_missing:#?}");
    assert_eq!(with_missing[3].title, "Year 4");
    assert_eq!(with_missing[3].lines.len(), 2);
    assert_eq!(with_missing[3].closing, Some("Still living."));

    // A recorded parting by death whose Died row is missing invents no loss.
    let mut no_death_row = World::generate(5, GenParams::small());
    let pair_ids = no_death_row.found_party(2);
    let (x, y) = (pair_ids[0], pair_ids[1]);
    no_death_row
        .agents
        .iter_mut()
        .find(|p| p.id == x)
        .unwrap()
        .former = vec![(y, TICKS_PER_YEAR + TICKS_PER_DAY, Parted::Died)];
    let mut sparse = Chronicle::in_memory().unwrap();
    record_life(
        &mut sparse,
        vec![(
            TICKS_PER_DAY,
            Severity::Major,
            EventKind::Arrived {
                agent: x,
                community: None,
            },
        )],
    );
    let sparse_life = hf_sim::view::biography::life_chapters(&no_death_row, &sparse, x).unwrap();
    assert_eq!(sparse_life.len(), 1);
    assert_eq!(sparse_life[0].title, "Year 1 · Arrived");
    assert_eq!(sparse_life[0].closing, Some("Still living."));

    // If the world says dead but the Died row is absent, claim neither a death nor "still living".
    no_death_row
        .agents
        .iter_mut()
        .find(|p| p.id == x)
        .unwrap()
        .alive = false;
    let dead_without_row =
        hf_sim::view::biography::life_chapters(&no_death_row, &sparse, x).unwrap();
    assert_eq!(dead_without_row.len(), 1);
    assert_eq!(dead_without_row[0].title, "Year 1 · Arrived");
    assert_eq!(dead_without_row[0].closing, None);
    assert!(hf_sim::view::biography::life_chapters(
        &no_death_row,
        &Chronicle::in_memory().unwrap(),
        x
    )
    .unwrap()
    .is_empty());
}
