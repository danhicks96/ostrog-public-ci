//! The catch-up card's read models (#1443).

use hf_sim::agents::Species;
use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{EventId, ItemId, TilePos};
use hf_sim::view::summary;
use hf_sim::World;

/// #1443: coming back, the life events lead by name: the death, then the pairing; thirty
/// suspicions and a wound are not changes.
#[test]
fn changes_name_who_died_and_paired_first() {
    let w = World::opening_world(1);
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person)
        .map(|a| a.id)
        .collect();
    assert!(people.len() >= 3);
    let t0 = w.meta.tick;
    let mut n = 0u32;
    let mut ev = |tick: u64, kind: EventKind| {
        n += 1;
        Event {
            id: EventId(n),
            tick,
            at: None,
            severity: Severity::Notable,
            kind,
        }
    };
    let mut events = vec![ev(
        t0 + 10,
        EventKind::Paired {
            a: people[0],
            b: people[1],
        },
    )];
    for i in 0..30 {
        events.push(ev(
            t0 + 20 + i,
            EventKind::Suspected {
                by: people[0],
                of: people[1],
                because: "the sickness".into(),
            },
        ));
    }
    events.push(ev(
        t0 + 60,
        EventKind::Wounded {
            agent: people[1],
            part: "chest".into(),
            kind: "cut".into(),
            cause: "a wolf".into(),
        },
    ));
    events.push(ev(
        t0 + 80,
        EventKind::Died {
            agent: people[2],
            cause: "a fever".into(),
        },
    ));
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&events).unwrap();
    let ch = summary::changes(&w, &c, t0, t0 + 100).unwrap();
    assert_eq!(ch.len(), 2, "death and pairing only");
    assert_eq!(
        ch[0].agent,
        Some(people[2]),
        "the death first, though later"
    );
    assert_eq!(ch[1].agent, Some(people[0]));
    assert!(ch[0].tick > ch[1].tick);
    assert!(ch.iter().all(|c| !c.line.is_empty()));
}

fn chronicle_fixture(rows: Vec<(u64, Severity, EventKind)>) -> (Chronicle, Vec<Event>) {
    let events: Vec<_> = rows
        .into_iter()
        .enumerate()
        .map(|(i, (tick, severity, kind))| Event {
            // Simulation event IDs are deliberately different from the new history row IDs.
            id: EventId(1_000 + i as u32),
            tick,
            at: None,
            severity,
            kind,
        })
        .collect();
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&events).unwrap();
    (c, events)
}

#[test]
fn catch_up_folds_before_cap_without_changing_named_changes_or_raw_markers() {
    let w = World::opening_world(1);
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let &[a, b, d, ..] = people.as_slice() else {
        panic!("expected three known people");
    };
    let t0 = w.meta.tick;
    let notable = Severity::Notable;
    let suspect = |because: &str| EventKind::Suspected {
        by: a,
        of: b,
        because: because.into(),
    };
    let mut rows = vec![
        (t0 + 2, notable, EventKind::Paired { a, b }),
        (
            t0 + 3,
            Severity::Minor,
            EventKind::Died {
                agent: d,
                cause: "a fever".into(),
            },
        ),
        (t0 + 5, notable, suspect("the first alarm")),
        (
            t0 + 6,
            notable,
            EventKind::Suspected {
                by: a,
                of: d,
                because: "a different subject".into(),
            },
        ),
    ];
    for tick in t0 + 10..=t0 + 12 {
        // Same narration does not make these raids a repeat key.
        rows.push((
            tick,
            Severity::Major,
            EventKind::Raided {
                band: 7,
                what: "berries".into(),
                count: 2,
                open: false,
            },
        ));
    }
    for i in 0..30 {
        rows.push((t0 + 60 + i, notable, suspect("the sickness")));
    }
    rows.push((t0 + 30, notable, suspect("the newest account")));
    let anchor = rows.len() as i64;
    rows.extend([
        (t0, notable, suspect("outside the lower bound")),
        (t0 + 90, Severity::Minor, suspect("below notable")),
        (t0 + 91, notable, suspect("outside the upper bound")),
    ]);
    let (c, events) = chronicle_fixture(rows);
    let to = t0 + 90; // The minor row at this tick counts, but is not a notable detail.
    let raw = summary::since(&w, &c, t0, to, 4).unwrap();
    let named = summary::changes(&w, &c, t0, to).unwrap();
    assert_eq!(named.len(), 2);
    assert_eq!(named[0].agent, Some(d));
    assert_eq!(named[1].agent, Some(a));

    let details = summary::catch_up_details(&w, &c, t0, to, 4).unwrap();
    let ids = |details: &[summary::CatchUpDetail]| {
        details.iter().map(|d| d.history_id).collect::<Vec<_>>()
    };
    assert_eq!(ids(&details), vec![anchor, 7, 6, 5]);
    let folded = &details[0];
    assert_eq!(folded.count, 32);
    assert_eq!(folded.anchor_tick, t0 + 30);
    assert_eq!(folded.earliest_tick, t0 + 5);
    assert_eq!(folded.latest_tick, t0 + 89);
    assert_eq!(
        folded.line,
        hf_sim::view::narrate::line(&w, &events[anchor as usize - 1])
    );
    assert!(details[1..]
        .iter()
        .all(|d| d.count == 1 && d.line == details[1].line));
    let all = summary::catch_up_details(&w, &c, t0, to, 10).unwrap();
    assert_eq!(ids(&all), vec![anchor, 7, 6, 5, 4, 1]);
    assert_eq!(all[4].count, 1);
    assert!(all[4].line.contains("a different subject"));
    assert!(summary::catch_up_details(&w, &c, t0, to, 0)
        .unwrap()
        .is_empty());
    assert_eq!(
        summary::catch_up_details(&w, &c, t0, t0 + 12, 10)
            .unwrap()
            .first()
            .map(|d| d.anchor_tick),
        Some(t0 + 12),
        "the upper-bound row is included"
    );

    let after = summary::since(&w, &c, t0, to, 4).unwrap();
    assert_eq!(after.counts, raw.counts);
    assert!(after.counts.contains(&("suspected".into(), 34)));
    assert_eq!(after.major, raw.major);
    assert_eq!(
        after.major.iter().map(|r| r.0).collect::<Vec<_>>(),
        vec![anchor, anchor - 1, anchor - 2, anchor - 3]
    );
    let named_after = summary::changes(&w, &c, t0, to).unwrap();
    let named_rows = |changes: Vec<summary::Change>| {
        changes
            .into_iter()
            .map(|ch| (ch.agent, ch.history_id, ch.tick, ch.line))
            .collect::<Vec<_>>()
    };
    assert_eq!(named_rows(named_after), named_rows(named));
}

#[test]
fn viewer_hidden_repeats_cannot_change_visible_groups() {
    let w = World::opening_world(1);
    let lost = hf_sim::view::known::unfound(&w)[0];
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let t0 = w.meta.tick;
    let visible = EventKind::Suspected {
        by: people[0],
        of: people[1],
        because: "visible concern".into(),
    };
    // An unseen accuser of the same subject has the same fold key as the visible row.
    let hidden = EventKind::Suspected {
        by: lost,
        of: people[1],
        because: "private concern".into(),
    };
    let (c, events) = chronicle_fixture(vec![
        (t0 + 30, Severity::Notable, visible),
        (t0 + 40, Severity::Notable, hidden),
        (
            t0 + 50,
            Severity::Major,
            EventKind::Died {
                agent: lost,
                cause: "a fever".into(),
            },
        ),
    ]);
    assert_eq!(
        hf_sim::view::fold::key(&events[0]),
        hf_sim::view::fold::key(&events[1])
    );
    let details = summary::catch_up_details(&w, &c, t0, t0 + 50, 10).unwrap();
    assert_eq!(details.len(), 1);
    let detail = &details[0];
    assert_eq!(detail.history_id, 1);
    assert_eq!(detail.count, 1);
    assert_eq!(detail.earliest_tick, t0 + 30);
    assert_eq!(detail.latest_tick, t0 + 30);
    assert!(detail.line.contains("visible concern"));
}

/// OST-010: two deaths, a birth and many hauling rows read as "died 2, born 1"; the raw counts
/// still carry the hauling.
#[test]
fn summary_counts_read_as_words() {
    let w = World::opening_world(3);
    let a = w.agents[0].id;
    let mut evs = Vec::new();
    let mut push = |kind: EventKind, sev: Severity| {
        evs.push(Event {
            id: EventId(evs.len() as u32 + 1),
            tick: w.meta.epoch + 10,
            at: None,
            severity: sev,
            kind,
        });
    };
    for _ in 0..2 {
        push(
            EventKind::Died {
                agent: a,
                cause: "age".into(),
            },
            Severity::Major,
        );
    }
    push(
        EventKind::Born {
            agent: a,
            mother: a,
            father: None,
        },
        Severity::Major,
    );
    for _ in 0..40 {
        push(
            EventKind::Hauled {
                agent: a,
                item: ItemId(1),
                to: TilePos { x: 0, y: 0, z: 0 },
            },
            Severity::Minor,
        );
    }
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&evs).unwrap();
    let sum = summary::since(&w, &c, 0, w.meta.epoch + 20, 12).unwrap();
    assert_eq!(sum.counts_in_words(), "died 2, born 1");
    assert!(
        sum.counts.iter().any(|(k, n)| k == "hauled" && *n == 40),
        "raw counts keep the hauling"
    );
}

/// OST-011: the Catch Up card reads the headline, then the named changes, then the folded
/// details; a row told by name is not repeated below, and the raw counts stay as they were.
#[test]
fn catch_up_card_orders_headline_changes_then_folded_details() {
    let w = World::opening_world(1);
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let &[a, b, d, ..] = people.as_slice() else {
        panic!("expected three known people");
    };
    let t0 = w.meta.tick;
    let notable = Severity::Notable;
    let mut rows = vec![
        (t0 + 2, notable, EventKind::Paired { a, b }),
        (
            t0 + 3,
            notable,
            EventKind::Died {
                agent: d,
                cause: "a fever".into(),
            },
        ),
    ];
    for i in 0..3 {
        rows.push((
            t0 + 10 + i,
            notable,
            EventKind::Suspected {
                by: a,
                of: b,
                because: "the sickness".into(),
            },
        ));
    }
    for (n, what) in [(1u32, "berries"), (2, "grain")] {
        rows.push((
            t0 + 20 + n as u64,
            Severity::Major,
            EventKind::Raided {
                band: n,
                what: what.into(),
                count: 2,
                open: false,
            },
        ));
    }
    let (c, _) = chronicle_fixture(rows);
    let to = t0 + 50;
    let raw = summary::since(&w, &c, t0, to, 12).unwrap();
    let card = summary::catch_up_card(&w, &c, t0, to, 10).unwrap();
    assert_eq!(card.headline, raw.counts_in_words());
    assert_eq!(card.changes.len(), 2, "the death and the pairing");
    assert_eq!(card.details.len(), 3, "folded suspicions and two raids");
    assert!(
        card.details.iter().any(|l| l.ends_with("(x3)")),
        "the folded line says how many: {:?}",
        card.details
    );
    let text = card.bbcode();
    let head = text.find(&card.headline).unwrap();
    let changes = text.find("What changed").unwrap();
    let details = text.find("Also noted").unwrap();
    assert!(head < changes && changes < details);
    assert!(text.find(&card.changes[0]).unwrap() < details);
    let after = summary::since(&w, &c, t0, to, 12).unwrap();
    assert_eq!(after.counts, raw.counts, "raw counts unchanged");
}

fn born_at(a: hf_sim::ids::AgentId, tick: u64) -> (u64, Severity, EventKind) {
    (
        tick,
        Severity::Major,
        EventKind::Born {
            agent: a,
            mother: a,
            father: None,
        },
    )
}

fn born_count(card: &summary::CatchUpCard) -> String {
    card.headline.clone()
}

/// OST-012: a day or season span covers its first tick, so a row on the midnight (or season
/// boundary) belongs to the new span and not to the previous one.
#[test]
fn catch_up_spans_put_the_boundary_row_in_the_new_span() {
    use hf_sim::time::{DAYS_PER_SEASON, TICKS_PER_DAY};
    use summary::{catch_up_span_bounds as bounds, CatchUpSpan::*};
    let w = World::opening_world(3);
    let a = w.agents[0].id;
    let epoch = w.meta.epoch;
    let card = |from: i64, to: i64, rows: Vec<(u64, Severity, EventKind)>| {
        let (c, _) = chronicle_fixture(rows);
        summary::catch_up_card_between(&w, &c, from, to, 10).unwrap()
    };

    // Midnight: rows just before, on and just after it, in a world three days old.
    let mid = epoch + 3 * TICKS_PER_DAY;
    let now = mid + 100;
    let rows = || vec![born_at(a, mid - 1), born_at(a, mid), born_at(a, mid + 1)];
    let (f, t) = bounds(epoch, now, CurrentDay).unwrap();
    assert_eq!(
        born_count(&card(f, t, rows())),
        "born 2",
        "the midnight row and after"
    );
    let (f, t) = bounds(epoch, now, PreviousDay).unwrap();
    assert_eq!(
        born_count(&card(f, t, rows())),
        "born 1",
        "only the row before midnight"
    );

    // A season boundary, five days in: the same three rows.
    let sb = epoch + DAYS_PER_SEASON * TICKS_PER_DAY;
    let now = sb + 10;
    let rows = || vec![born_at(a, sb - 1), born_at(a, sb), born_at(a, sb + 1)];
    let (f, t) = bounds(epoch, now, CurrentSeason).unwrap();
    assert_eq!(born_count(&card(f, t, rows())), "born 2");
    let (f, t) = bounds(epoch, now, PreviousSeason).unwrap();
    assert_eq!(born_count(&card(f, t, rows())), "born 1");
    // The current day at that boundary is the new day too.
    let (f, t) = bounds(epoch, now, CurrentDay).unwrap();
    assert_eq!(born_count(&card(f, t, rows())), "born 2");

    // Tick zero: a row at tick zero is in the current day and season; there is no previous one.
    let (f, t) = bounds(0, 0, CurrentDay).unwrap();
    assert_eq!((f, t), (-1, 0));
    assert_eq!(born_count(&card(f, t, vec![born_at(a, 0)])), "born 1");
    let (f, t) = bounds(0, 0, CurrentSeason).unwrap();
    assert_eq!(born_count(&card(f, t, vec![born_at(a, 0)])), "born 1");
    assert_eq!(bounds(0, 0, PreviousDay), None);
    assert_eq!(bounds(0, 0, PreviousSeason), None);
    // Inside the first day and the first season there is still no previous span.
    assert_eq!(bounds(epoch, epoch + 5, PreviousDay), None);
    assert_eq!(
        bounds(epoch, epoch + 2 * TICKS_PER_DAY, PreviousSeason),
        None
    );
    // Day one's previous day is day zero.
    let (f, t) = bounds(epoch, epoch + TICKS_PER_DAY + 7, PreviousDay).unwrap();
    assert_eq!(
        (f, t),
        (epoch as i64 - 1, (epoch + TICKS_PER_DAY) as i64 - 1)
    );

    // Out of the chronicle too: a span with no previous day gives no card.
    let (c, _) = chronicle_fixture(vec![]);
    assert!(summary::catch_up_card_span(&w, &c, PreviousDay, 10)
        .unwrap()
        .is_none());
    assert!(summary::catch_up_card_span(&w, &c, CurrentDay, 10)
        .unwrap()
        .is_some());
    assert_eq!(
        summary::CatchUpSpan::parse("previous_day"),
        Some(PreviousDay)
    );
    assert_eq!(summary::CatchUpSpan::parse("last_week"), None);
}

/// OST-012: only a named change or a notable detail is news; counts of routine work are not.
#[test]
fn catch_up_has_news_only_for_a_named_change_or_a_notable_line() {
    let w = World::opening_world(3);
    let a = w.agents[0].id;
    let t0 = w.meta.epoch + 10;
    let hauled = |n: u64| {
        (
            t0 + n,
            Severity::Minor,
            EventKind::Hauled {
                agent: a,
                item: ItemId(1),
                to: TilePos { x: 0, y: 0, z: 0 },
            },
        )
    };
    let (c, _) = chronicle_fixture((0..20).map(hauled).collect());
    let quiet = summary::catch_up_card_between(&w, &c, t0 as i64 - 1, t0 as i64 + 50, 10).unwrap();
    assert!(!quiet.has_news, "hauling alone is not news");
    let (c, _) = chronicle_fixture(vec![born_at(a, t0 + 1)]);
    let busy = summary::catch_up_card_between(&w, &c, t0 as i64 - 1, t0 as i64 + 50, 10).unwrap();
    assert!(busy.has_news, "a birth is");
}

/// OST-013: clean window with all five qualifying kinds, folded repeats, and <= 3 notable
/// details per kind passes with zero missing events and zero crowding violations.
#[test]
fn census_clean_window_passes() {
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let w = World::opening_world(1);
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let &[a, b, d, ..] = people.as_slice() else {
        panic!("expected three known people");
    };
    let t0 = w.meta.tick;
    let mut rows = vec![
        (
            t0 + 5,
            Severity::Major,
            EventKind::Died {
                agent: d,
                cause: "a fever".into(),
            },
        ),
        (
            t0 + 10,
            Severity::Major,
            EventKind::Born {
                agent: d,
                mother: a,
                father: Some(b),
            },
        ),
        (t0 + 15, Severity::Notable, EventKind::Paired { a, b }),
        (
            t0 + 20,
            Severity::Notable,
            EventKind::Arrived {
                agent: a,
                community: None,
            },
        ),
        (t0 + 25, Severity::Notable, EventKind::Left { agent: b }),
    ];
    for i in 0..20 {
        rows.push((
            t0 + 30 + i,
            Severity::Notable,
            EventKind::Suspected {
                by: a,
                of: b,
                because: "the sickness".into(),
            },
        ));
    }
    for band in 1..=3 {
        rows.push((
            t0 + 60 + band as u64,
            Severity::Major,
            EventKind::Raided {
                band,
                what: "grain".into(),
                count: 2,
                open: false,
            },
        ));
    }
    let (c, _) = chronicle_fixture(rows);
    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);

    let audit = catch_up_census::audit_window(
        &w,
        &c,
        t0 as i64,
        (t0 + 100) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &known_names,
    )
    .unwrap();
    assert_eq!(audit.qualifying_events, 5);
    assert!(
        audit.missing_events.is_empty(),
        "{:?}",
        audit.missing_events
    );
    assert!(
        audit.displayed_kind_violations.is_empty(),
        "{:?}",
        audit.displayed_kind_violations
    );
    assert!(
        audit.pre_cap_kind_violations.is_empty(),
        "{:?}",
        audit.pre_cap_kind_violations
    );
}

/// OST-013: window bounds are half-open `(from, to]`: rows at `from` and `to + 1` are excluded,
/// while rows at `from + 1` and `to` are included.
#[test]
fn census_window_boundaries_exclude_from_and_include_to() {
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let w = World::opening_world(1);
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let &[a, b, d, ..] = people.as_slice() else {
        panic!("expected three known people");
    };
    let from = w.meta.tick + 100;
    let to = from + 200;
    let (c, _) = chronicle_fixture(vec![
        (from, Severity::Notable, EventKind::Left { agent: a }),
        (from + 1, Severity::Notable, EventKind::Left { agent: b }),
        (
            to,
            Severity::Major,
            EventKind::Died {
                agent: d,
                cause: "cold".into(),
            },
        ),
        (
            to + 1,
            Severity::Notable,
            EventKind::Arrived {
                agent: a,
                community: None,
            },
        ),
    ]);
    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);

    let audit = catch_up_census::audit_window(
        &w,
        &c,
        from as i64,
        to as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &known_names,
    )
    .unwrap();
    assert_eq!(audit.qualifying_events, 2);
    assert!(
        audit.missing_events.is_empty(),
        "{:?}",
        audit.missing_events
    );
}

/// OST-013: viewer-knowledge filtering excludes qualifying rows about unfound lost survivors
/// from both the independent expected set and the Catch Up card.
#[test]
fn census_respects_viewer_knowledge_filtering() {
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let w = World::opening_world(1);
    let lost = hf_sim::view::known::unfound(&w)[0];
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let &[a, b, ..] = people.as_slice() else {
        panic!("expected two known people");
    };
    let t0 = w.meta.tick;
    let (c, _) = chronicle_fixture(vec![
        (
            t0 + 5,
            Severity::Major,
            EventKind::Died {
                agent: lost,
                cause: "a fever".into(),
            },
        ),
        (t0 + 10, Severity::Notable, EventKind::Left { agent: lost }),
        (t0 + 15, Severity::Notable, EventKind::Paired { a, b: lost }),
        (t0 + 20, Severity::Notable, EventKind::Left { agent: a }),
        (
            t0 + 25,
            Severity::Notable,
            EventKind::Arrived {
                agent: b,
                community: None,
            },
        ),
    ]);
    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);

    let audit = catch_up_census::audit_window(
        &w,
        &c,
        t0 as i64,
        (t0 + 50) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &known_names,
    )
    .unwrap();
    assert_eq!(
        audit.qualifying_events, 2,
        "only viewer-known events qualify"
    );
    assert!(
        audit.missing_events.is_empty(),
        "{:?}",
        audit.missing_events
    );
}

/// OST-013: detects a qualifying event missing by name, including a missing line, a pairing
/// missing the second partner's name, and a departed person with an independent expected name
/// who is no longer in the live or away rosters (never silently treating absent rosters as named).
#[test]
fn census_detects_qualifying_event_missing_by_name_and_absent_roster() {
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let mut w = World::opening_world(1);
    let known_people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| (a.id, a.name.clone()))
        .collect();
    assert!(known_people.len() >= 3);
    let (a, ref name_a) = known_people[0];
    let (b, ref name_b) = known_people[1];
    let (departed_id, ref departed_name) = known_people[2];

    let t0 = w.meta.tick;

    // 1. Tampered card omitting a death and dropping the second partner's name in a pairing.
    let (c_pair, _) = chronicle_fixture(vec![
        (
            t0 + 5,
            Severity::Major,
            EventKind::Died {
                agent: a,
                cause: "a fever".into(),
            },
        ),
        (t0 + 10, Severity::Notable, EventKind::Paired { a, b }),
    ]);
    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);
    let expected =
        catch_up_census::expected_events(&w, &c_pair, t0 as i64, (t0 + 50) as i64, &known_names)
            .unwrap();
    let tampered_card = summary::CatchUpCard {
        has_news: true,
        headline: "died 1, paired 1".into(),
        changes: vec![format!("{name_a} and #999 became partners.")],
        details: Vec::new(),
    };
    let audit = catch_up_census::audit_card(
        t0 as i64,
        (t0 + 50) as i64,
        &expected,
        &tampered_card,
        &[],
        &[],
        catch_up_census::MAX_DETAILS_PER_KIND,
    );
    assert_eq!(audit.missing_events.len(), 2, "{:?}", audit.missing_events);
    assert_eq!(audit.missing_events[0].kind, "died");
    assert_eq!(audit.missing_events[0].reason, "missing_line");
    assert_eq!(audit.missing_events[0].missing_names, vec![name_a.clone()]);
    assert_eq!(audit.missing_events[1].kind, "paired");
    assert_eq!(audit.missing_events[1].reason, "missing_name");
    assert_eq!(audit.missing_events[1].missing_names, vec![name_b.clone()]);

    // 2. Qualifying departed person who is no longer in live or away rosters.
    w.agents.retain(|ag| ag.id != departed_id);
    w.overworld.away.retain(|ag| ag.id != departed_id);
    assert!(!w.agents.iter().any(|ag| ag.id == departed_id));
    assert!(!w.overworld.away.iter().any(|ag| ag.id == departed_id));

    let (c_left, _) = chronicle_fixture(vec![(
        t0 + 20,
        Severity::Notable,
        EventKind::Left { agent: departed_id },
    )]);

    // With independent expected name supplied: card renders `#id left the valley.`, missing name.
    let mut independent_names = BTreeMap::new();
    independent_names.insert(departed_id, departed_name.clone());
    let audit_known = catch_up_census::audit_window(
        &w,
        &c_left,
        t0 as i64,
        (t0 + 50) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &independent_names,
    )
    .unwrap();
    assert_eq!(audit_known.qualifying_events, 1);
    assert_eq!(
        audit_known.missing_events.len(),
        1,
        "must detect departed person missing by expected name"
    );
    assert_eq!(audit_known.missing_events[0].kind, "left");
    assert_eq!(audit_known.missing_events[0].reason, "missing_name");
    assert_eq!(
        audit_known.missing_events[0].missing_names,
        vec![departed_name.clone()]
    );

    // Without independent expected name: absent roster record is still NOT silently treated as named.
    let empty_names = BTreeMap::new();
    let audit_absent = catch_up_census::audit_window(
        &w,
        &c_left,
        t0 as i64,
        (t0 + 50) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &empty_names,
    )
    .unwrap();
    assert_eq!(audit_absent.qualifying_events, 1);
    assert_eq!(
        audit_absent.missing_events.len(),
        1,
        "absent roster must never silently pass as named"
    );
    assert_eq!(
        audit_absent.missing_events[0].reason,
        "unresolved_participant"
    );
}

/// OST-013 (CU-01 fix): a pairing of two same-named partners where the card renders
/// one as `#id` must be flagged `missing_name`. The checker used to match name
/// strings, not identities, so one occurrence of the shared name satisfied both
/// partners and the omission slipped past.
#[test]
fn census_same_named_partners_rendered_as_id_is_missing_name() {
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let w = World::opening_world(1);
    let known_people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| (a.id, a.name.clone()))
        .collect();
    assert!(known_people.len() >= 2);
    let (a, ref name_a) = known_people[0];
    let (b, _) = known_people[1];

    let t0 = w.meta.tick;
    let (c, _) = chronicle_fixture(vec![(
        t0 + 15,
        Severity::Notable,
        EventKind::Paired { a, b },
    )]);

    // Both partners share one name in the independent expected set: the second
    // partner's roster name is overridden to the first partner's name.
    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);
    known_names.insert(b, name_a.clone());
    let expected =
        catch_up_census::expected_events(&w, &c, t0 as i64, (t0 + 50) as i64, &known_names)
            .unwrap();
    assert_eq!(expected.len(), 1);
    assert_eq!(
        expected[0].expected_names,
        vec![name_a.clone(), name_a.clone()]
    );

    // The card renders only one partner by name; the other is `#id`.
    let card = summary::CatchUpCard {
        has_news: true,
        headline: "paired 1".into(),
        changes: vec![format!("{name_a} and #999 became partners.")],
        details: Vec::new(),
    };
    let audit = catch_up_census::audit_card(
        t0 as i64,
        (t0 + 50) as i64,
        &expected,
        &card,
        &[],
        &[],
        catch_up_census::MAX_DETAILS_PER_KIND,
    );
    assert_eq!(audit.missing_events.len(), 1, "{:?}", audit.missing_events);
    assert_eq!(audit.missing_events[0].kind, "paired");
    assert_eq!(audit.missing_events[0].reason, "missing_name");
    assert_eq!(audit.missing_events[0].missing_names, vec![name_a.clone()]);
}

/// OST-013 (CU-01 fix): a birth line naming a person only as the mother must not
/// credit that person's own birth. The checker used to search the whole line, so
/// "{baby} was born to {mother}." satisfied the mother's own expected Born event;
/// for `born` lines only the subject before "was born" counts.
#[test]
fn census_born_line_naming_mother_does_not_credit_her_own_birth() {
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let w = World::opening_world(1);
    let known_people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| (a.id, a.name.clone()))
        .collect();
    assert!(known_people.len() >= 3);
    let (_, ref baby_name) = known_people[0];
    let (mother, ref mother_name) = known_people[1];
    let (grandmother, _) = known_people[2];

    // The expected event is the mother's own birth; neither the baby nor the
    // grandmother is a qualifying participant in it.
    let t0 = w.meta.tick;
    let (c, _) = chronicle_fixture(vec![(
        t0 + 10,
        Severity::Major,
        EventKind::Born {
            agent: mother,
            mother: grandmother,
            father: None,
        },
    )]);
    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);
    let expected =
        catch_up_census::expected_events(&w, &c, t0 as i64, (t0 + 50) as i64, &known_names)
            .unwrap();
    assert_eq!(expected.len(), 1);
    assert_eq!(expected[0].expected_names, vec![mother_name.clone()]);

    // The card's only birth line is the baby's, naming the mother as mother.
    let card = summary::CatchUpCard {
        has_news: true,
        headline: "born 1".into(),
        changes: vec![format!("{baby_name} was born to {mother_name}.")],
        details: Vec::new(),
    };
    let audit = catch_up_census::audit_card(
        t0 as i64,
        (t0 + 50) as i64,
        &expected,
        &card,
        &[],
        &[],
        catch_up_census::MAX_DETAILS_PER_KIND,
    );
    assert_eq!(audit.missing_events.len(), 1, "{:?}", audit.missing_events);
    assert_eq!(audit.missing_events[0].kind, "born");
    assert_eq!(audit.missing_events[0].reason, "missing_name");
    assert_eq!(
        audit.missing_events[0].missing_names,
        vec![mother_name.clone()]
    );
}

/// OST-013: a qualifying departure is a `left` event, not a caravan setting out (`caravan_left`).
#[test]
fn census_distinguishes_left_from_caravan_set_out() {
    use hf_sim::ids::CommunityId;
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let w = World::opening_world(1);
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let &[leader, leaver, ..] = people.as_slice() else {
        panic!("expected two known people");
    };
    let community = w
        .communities
        .first()
        .map(|c| c.id)
        .unwrap_or(CommunityId(1));
    let t0 = w.meta.tick;

    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);

    // Caravan setting out alone is not a qualifying departure.
    let (c_caravan, _) = chronicle_fixture(vec![
        (
            t0 + 5,
            Severity::Notable,
            EventKind::CaravanFormed {
                caravan: 1,
                community,
                leader,
                members: 3,
                purpose: "trade".into(),
            },
        ),
        (
            t0 + 10,
            Severity::Notable,
            EventKind::CaravanLeft {
                caravan: 1,
                community,
                leader,
                members: 3,
            },
        ),
    ]);
    let audit_caravan = catch_up_census::audit_window(
        &w,
        &c_caravan,
        t0 as i64,
        (t0 + 50) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &known_names,
    )
    .unwrap();
    assert_eq!(audit_caravan.qualifying_events, 0);
    assert!(audit_caravan.missing_events.is_empty());

    // Caravan setting out alongside a true `left` event: only `left` qualifies.
    let (c_both, _) = chronicle_fixture(vec![
        (
            t0 + 10,
            Severity::Notable,
            EventKind::CaravanLeft {
                caravan: 1,
                community,
                leader,
                members: 3,
            },
        ),
        (
            t0 + 15,
            Severity::Notable,
            EventKind::Left { agent: leaver },
        ),
    ]);
    let audit_both = catch_up_census::audit_window(
        &w,
        &c_both,
        t0 as i64,
        (t0 + 50) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &known_names,
    )
    .unwrap();
    assert_eq!(audit_both.qualifying_events, 1);
    assert!(audit_both.missing_events.is_empty());
}

/// OST-013: detects > 3 folded notable-detail lines of one kind, reporting displayed crowding
/// (at the 12-detail cap) and pre-cap crowding separately without hiding named changes.
#[test]
fn census_reports_displayed_and_pre_cap_crowding_separately() {
    use hf_sim::view::catch_up_census;
    use std::collections::BTreeMap;

    let w = World::opening_world(1);
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .map(|a| a.id)
        .collect();
    let &[a, b, d, ..] = people.as_slice() else {
        panic!("expected three known people");
    };
    let t0 = w.meta.tick;
    let mut known_names = BTreeMap::new();
    catch_up_census::record_roster_names(&w, &mut known_names);

    // Case A: 4 unfolded raids crowd the pre-cap read, but the display counts the remainder.
    let mut rows_a = vec![(
        t0 + 2,
        Severity::Major,
        EventKind::Died {
            agent: d,
            cause: "a fever".into(),
        },
    )];
    for band in 1..=4 {
        rows_a.push((
            t0 + 10 + band as u64,
            Severity::Major,
            EventKind::Raided {
                band,
                what: "berries".into(),
                count: 2,
                open: false,
            },
        ));
    }
    let (c_a, _) = chronicle_fixture(rows_a);
    let audit_a = catch_up_census::audit_window(
        &w,
        &c_a,
        t0 as i64,
        (t0 + 100) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &known_names,
    )
    .unwrap();
    assert_eq!(audit_a.qualifying_events, 1);
    assert!(
        audit_a.missing_events.is_empty(),
        "named change stays visible"
    );
    assert!(audit_a.displayed_kind_violations.is_empty());
    assert_eq!(audit_a.pre_cap_kind_violations.len(), 1);
    assert_eq!(audit_a.pre_cap_kind_violations[0].kind, "raided");
    assert_eq!(audit_a.pre_cap_kind_violations[0].count, 4);

    // Case B: 4 older raids pushed below the 12-detail cap by 12 newer rows (4 kinds x 3 each) ->
    // displayed card has 0 crowding violations, while pre-cap crowding still reports `raided` = 4.
    let mut rows_b = vec![(
        t0 + 2,
        Severity::Major,
        EventKind::Died {
            agent: d,
            cause: "a fever".into(),
        },
    )];
    for band in 1..=4 {
        rows_b.push((
            t0 + 10 + band as u64,
            Severity::Major,
            EventKind::Raided {
                band,
                what: "grain".into(),
                count: 2,
                open: false,
            },
        ));
    }
    for i in 0..3u64 {
        rows_b.push((
            t0 + 30 + i,
            Severity::Notable,
            EventKind::Wounded {
                agent: a,
                part: "arm".into(),
                kind: "cut".into(),
                cause: format!("wolf {i}"),
            },
        ));
    }
    for i in 0..3u64 {
        rows_b.push((
            t0 + 40 + i,
            Severity::Notable,
            EventKind::Quarrelled { a, b },
        ));
    }
    for i in 0..3u64 {
        rows_b.push((
            t0 + 50 + i,
            Severity::Notable,
            EventKind::Rotted {
                what: format!("{} berries", i + 1),
            },
        ));
    }
    for i in 0..3u64 {
        rows_b.push((
            t0 + 60 + i,
            Severity::Notable,
            EventKind::BandLeft {
                band: 100 + i as u32,
                site: "north".into(),
                took: 1,
                lost: 0,
                peaceful: false,
                members: Vec::new(),
            },
        ));
    }
    let (c_b, _) = chronicle_fixture(rows_b);
    let audit_b = catch_up_census::audit_window(
        &w,
        &c_b,
        t0 as i64,
        (t0 + 100) as i64,
        summary::CATCH_UP_DETAIL_LIMIT,
        &known_names,
    )
    .unwrap();
    assert_eq!(audit_b.qualifying_events, 1);
    assert!(audit_b.missing_events.is_empty());
    assert!(
        audit_b.displayed_kind_violations.is_empty(),
        "displayed card has 4 kinds x 3 lines: {:?}",
        audit_b.displayed_kind_violations
    );
    assert_eq!(audit_b.pre_cap_kind_violations.len(), 1);
    assert_eq!(audit_b.pre_cap_kind_violations[0].kind, "raided");
    assert_eq!(audit_b.pre_cap_kind_violations[0].count, 4);
}

fn raid_rows(t0: u64, n: u32) -> Vec<(u64, Severity, EventKind)> {
    (1..=n)
        .map(|band| {
            (
                t0 + band as u64,
                Severity::Major,
                EventKind::Raided {
                    band,
                    what: format!("stores {band}"),
                    count: 2,
                    open: false,
                },
            )
        })
        .collect()
}

#[test]
fn catch_up_counts_the_remainder_when_a_fourth_line_would_crowd_one_kind() {
    let w = World::opening_world(1);
    let t0 = w.meta.tick;
    for n in [0, 3, 4] {
        let (c, _) = chronicle_fixture(raid_rows(t0, n));
        let (card, details) =
            summary::catch_up_card_with_details(&w, &c, t0 as i64, (t0 + 100) as i64, 12).unwrap();
        assert_eq!(card.details.len(), n.min(3) as usize);
        assert_eq!(details.len(), card.details.len());
        assert_eq!(
            summary::catch_up_details(&w, &c, t0, t0 + 100, 12)
                .unwrap()
                .len(),
            n as usize,
            "the raw fold can still see the crowding"
        );
        if n == 4 {
            assert!(card.details[0].contains("stores 4"));
            assert!(card.details[1].contains("stores 3"));
            assert_eq!(card.details[2], "2 more raided lines");
            assert_eq!(details[2].history_id, 2);
            assert_eq!(details[2].count, 2);
        } else {
            assert!(card.details.iter().all(|line| !line.contains("more")));
        }
    }
}

#[test]
fn catch_up_keeps_the_rollup_in_the_remaining_card_slots() {
    let w = World::opening_world(1);
    let t0 = w.meta.tick;
    let mut rows = raid_rows(t0, 4);
    for i in 0..3 {
        rows.extend([
            (
                t0 + 10 + i,
                Severity::Notable,
                EventKind::SiteHungry {
                    site: format!("store {i}"),
                },
            ),
            (
                t0 + 20 + i,
                Severity::Notable,
                EventKind::Rotted {
                    what: format!("food {i}"),
                },
            ),
            (
                t0 + 30 + i,
                Severity::Notable,
                EventKind::Flooded {
                    tiles: 10 + i as u32,
                },
            ),
        ]);
    }
    rows.push((
        t0 + 40,
        Severity::Notable,
        EventKind::Burned {
            at: TilePos::new(3, 4, 0),
            what: "the store".into(),
        },
    ));
    let (c, _) = chronicle_fixture(rows);
    for (limit, expected) in [(12, "3 more raided lines"), (11, "4 raided lines")] {
        let (card, details) =
            summary::catch_up_card_with_details(&w, &c, t0 as i64, (t0 + 100) as i64, limit)
                .unwrap();
        assert_eq!(card.details.len(), limit);
        assert_eq!(card.details.last().unwrap(), expected);
        let rollup = details.last().unwrap();
        assert_eq!(rollup.history_id, (15 - limit) as i64);
        assert_eq!(rollup.count, 15 - limit);
        assert_eq!(rollup.earliest_tick, t0 + 1);
        assert_eq!(rollup.latest_tick, t0 + (15 - limit) as u64);
    }
    let card = summary::catch_up_card(&w, &c, t0, t0 + 100, 10).unwrap();
    assert_eq!(card.details.len(), 10);
    assert!(card.details.iter().all(|line| !line.contains("raided")));
}

#[test]
fn catch_up_caps_unnamed_role_repeats_without_counting_named_changes_again() {
    use hf_sim::view::catch_up_census;
    let w = World::opening_world(1);
    let a = w
        .agents
        .iter()
        .find(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .unwrap()
        .id;
    let t0 = w.meta.tick;
    let role = |role: &str| EventKind::RoleTaken {
        agent: a,
        role: role.into(),
    };
    let mut rows = Vec::new();
    for (i, label) in ["farmer", "miller", "smith", "weaver"]
        .into_iter()
        .enumerate()
    {
        rows.push((t0 + 1 + i as u64, Severity::Notable, role(label)));
    }
    for (i, label) in ["farmer", "farmer", "miller", "smith", "weaver"]
        .into_iter()
        .enumerate()
    {
        rows.push((t0 + 11 + i as u64, Severity::Notable, role(label)));
    }
    let (c, _) = chronicle_fixture(rows);
    let (card, details) =
        summary::catch_up_card_with_details(&w, &c, t0 as i64, (t0 + 100) as i64, 12).unwrap();
    assert_eq!(card.changes.len(), 4);
    assert_eq!(card.details.len(), 3);
    assert_eq!(card.details[2], "2 more role lines (3 events)");
    assert_eq!(details[2].count, 3);
    assert_eq!(details[2].history_id, 7);
    assert_eq!(details[2].earliest_tick, t0 + 11);
    assert_eq!(details[2].latest_tick, t0 + 13);
    let audit = catch_up_census::audit_window(
        &w,
        &c,
        t0 as i64,
        (t0 + 100) as i64,
        12,
        &Default::default(),
    )
    .unwrap();
    assert!(audit.displayed_kind_violations.is_empty());
    assert_eq!(audit.pre_cap_kind_violations.len(), 1);
    assert_eq!(audit.pre_cap_kind_violations[0].kind, "role");
    assert_eq!(audit.pre_cap_kind_violations[0].count, 4);
}

#[test]
fn catch_up_counts_interleaved_crowded_kinds_independently() {
    use hf_sim::view::catch_up_census;
    let w = World::opening_world(1);
    let t0 = w.meta.tick;
    let mut rows = Vec::new();
    for (i, raid) in raid_rows(t0, 4).into_iter().enumerate() {
        rows.push(raid);
        rows.push((
            t0 + 1 + i as u64,
            Severity::Notable,
            EventKind::Flooded {
                tiles: 10 + i as u32,
            },
        ));
    }
    let (c, _) = chronicle_fixture(rows);
    let (card, details) =
        summary::catch_up_card_with_details(&w, &c, t0 as i64, (t0 + 100) as i64, 12).unwrap();
    let kinds = catch_up_census::detail_kinds(&c, &details).unwrap();
    assert_eq!(
        kinds,
        ["flooded", "raided", "flooded", "raided", "flooded", "raided"],
    );
    assert_eq!(card.details[4], "2 more flooded lines");
    assert_eq!(card.details[5], "2 more raided lines");
}

#[test]
fn catch_up_names_people_and_named_animals_before_folding_anonymous_wildlife() {
    use hf_sim::view::catch_up_census;

    let mut w = World::opening_world(1);
    let at = w.meta.founding_site;
    let t0 = w.meta.tick;
    let person = w
        .agents
        .iter()
        .find(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(&w, a.id))
        .unwrap()
        .id;
    let community = w
        .agents
        .iter()
        .find(|a| a.id == person)
        .unwrap()
        .community
        .unwrap();
    let deer = (0..5)
        .map(|_| w.spawn_agent(Species::Deer, at))
        .collect::<Vec<_>>();
    let famous = w.spawn_agent(Species::Wolf, at);
    let future_name = w.spawn_agent(Species::Wolf, at);
    let kept = w.spawn_agent(Species::Goat, at);
    for a in &mut w.agents {
        if a.id == famous {
            a.name = "Ashfang".into();
            a.named_at = Some(t0 + 1);
        }
        if a.id == future_name {
            a.name = "Snowpelt".into();
            a.named_at = Some(t0 + 30);
        }
        if a.id == kept {
            a.kept = Some(community);
        }
    }
    let died = |agent, cause: &str| EventKind::Died {
        agent,
        cause: cause.into(),
    };
    let mut rows = vec![(t0 + 1, Severity::Major, died(person, "a fever"))];
    for (i, id) in deer.iter().enumerate() {
        rows.push((
            t0 + 2 + i as u64,
            Severity::Major,
            died(*id, "brought down by wolves"),
        ));
    }
    rows.push((t0 + 7, Severity::Major, died(famous, "old age")));
    rows.push((t0 + 8, Severity::Major, died(future_name, "old age")));
    rows.push((t0 + 9, Severity::Major, died(kept, "old age")));
    let (c, events) = chronicle_fixture(rows);
    let named = summary::changes(&w, &c, t0, t0 + 10).unwrap();
    assert_eq!(
        named.iter().filter_map(|x| x.agent).collect::<Vec<_>>(),
        [person, famous, kept]
    );
    let (card, details) =
        summary::catch_up_card_with_details(&w, &c, t0 as i64, (t0 + 10) as i64, 12).unwrap();
    assert_eq!(card.changes.len(), 3);
    assert!(card.changes.iter().any(|x| x.starts_with("Ashfang died:")));
    assert!(!card.bbcode().contains("Snowpelt"));
    assert!(card.details.iter().any(|x| x.starts_with("A wolf died:")));
    assert!(card
        .details
        .iter()
        .any(|x| x.contains("A deer died: brought down by wolves. (x5)")));
    let grouped = details.iter().find(|x| x.count == 5).unwrap();
    assert_eq!(
        (grouped.earliest_tick, grouped.latest_tick),
        (t0 + 2, t0 + 6)
    );
    let counts = summary::since(&w, &c, t0, t0 + 10, 100).unwrap().counts;
    assert_eq!(counts, [("died".into(), events.len() as i64)]);
    assert_eq!(c.count().unwrap(), events.len() as i64);
    let audit =
        catch_up_census::audit_window(&w, &c, t0 as i64, (t0 + 10) as i64, 12, &Default::default())
            .unwrap();
    assert_eq!(audit.qualifying_events, 3);
    assert!(!audit.has_missing());
}

fn watched_people(w: &World) -> [hf_sim::ids::AgentId; 3] {
    let people: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !hf_sim::view::known::is_unfound(w, a.id))
        .take(3)
        .map(|a| a.id)
        .collect();
    people.try_into().unwrap()
}

#[test]
fn follow_promotes_a_patients_one_record_without_suppressing_an_urgent_change() {
    let w = World::opening_world(6);
    let [healer, patient, other] = watched_people(&w);
    let from = w.tick() as i64;
    let (c, _) = chronicle_fixture(vec![
        (
            w.tick() + 1,
            Severity::Major,
            EventKind::Died {
                agent: other,
                cause: "fever".into(),
            },
        ),
        (
            w.tick() + 2,
            Severity::Notable,
            EventKind::Tended { healer, patient },
        ),
    ]);
    let before = hf_sim::digest::digest(&w);
    let view = summary::catch_up_for_viewer(&w, &c, from, from + 2, Some(patient), &[other].into())
        .unwrap();
    let moment = view.moment.as_ref().unwrap();
    assert_eq!((moment.person, moment.history_id), (patient, 2));
    assert!(moment.following && view.card.has_news);
    assert_eq!(view.bbcode().matches("tended").count(), 1);
    assert!(view.card.changes[0].contains("fever"));
    assert!(view.card.details.is_empty());
    let without =
        summary::catch_up_for_viewer(&w, &c, from, from + 2, None, &Default::default()).unwrap();
    assert_eq!(
        without.bbcode(),
        summary::catch_up_card_between(&w, &c, from, from + 2, 12)
            .unwrap()
            .bbcode()
    );
    assert_eq!(hf_sim::digest::digest(&w), before);
    assert_eq!(c.count().unwrap(), 2);
}

#[test]
fn a_favourite_can_be_the_second_partner_and_names_are_never_identity() {
    let mut w = World::opening_world(6);
    let [a, b, other] = watched_people(&w);
    for person in &mut w.agents {
        if person.id == b || person.id == other {
            person.name = "Orsin".into();
        }
    }
    let t = w.tick();
    let (c, _) = chronicle_fixture(vec![(t + 1, Severity::Major, EventKind::Paired { a, b })]);
    let view =
        summary::catch_up_for_viewer(&w, &c, t as i64, t as i64 + 1, Some(other), &[b].into())
            .unwrap();
    let m = view.moment.as_ref().unwrap();
    assert_eq!(m.person, b);
    assert!(!m.following);
    assert_eq!(view.bbcode().matches("became partners").count(), 1);
    assert!(view.card.changes.is_empty());
    let quiet =
        summary::catch_up_for_viewer(&w, &c, t as i64 + 1, t as i64 + 2, Some(b), &[a].into())
            .unwrap();
    assert!(!quiet.card.has_news && quiet.moment.is_none());
}

#[test]
fn personal_catch_up_keeps_unfound_people_and_routine_events_out() {
    let w = World::opening_world(6);
    let [a, b, _] = watched_people(&w);
    let hidden = hf_sim::view::known::unfound(&w)[0];
    let t = w.tick();
    let (c, _) = chronicle_fixture(vec![
        (
            t + 1,
            Severity::Major,
            EventKind::Tended {
                healer: a,
                patient: hidden,
            },
        ),
        (
            t + 2,
            Severity::Minor,
            EventKind::Tended {
                healer: a,
                patient: b,
            },
        ),
    ]);
    let view =
        summary::catch_up_for_viewer(&w, &c, t as i64, t as i64 + 2, Some(a), &[hidden, b].into())
            .unwrap();
    assert!(view.moment.is_none());
    assert!(!view.card.has_news);
    assert!(!view.bbcode().contains("tended"));
}

#[test]
fn a_crowded_rollup_is_never_claimed_as_one_persons_story() {
    let w = World::opening_world(6);
    let [a, b, other] = watched_people(&w);
    let t = w.tick();
    let (c, _) = chronicle_fixture(
        (1..=6)
            .map(|n| {
                (
                    t + n,
                    Severity::Notable,
                    EventKind::Tended {
                        healer: a,
                        patient: if n <= 4 { other } else { b },
                    },
                )
            })
            .collect(),
    );
    let view = summary::catch_up_for_viewer(
        &w,
        &c,
        t as i64,
        t as i64 + 6,
        Some(other),
        &Default::default(),
    )
    .unwrap();
    assert!(view.moment.is_none());
    assert_eq!(view.card.details.len(), 3);
    assert_eq!(
        view.bbcode(),
        summary::catch_up_card_between(&w, &c, t as i64, t as i64 + 6, 12)
            .unwrap()
            .bbcode()
    );
}
