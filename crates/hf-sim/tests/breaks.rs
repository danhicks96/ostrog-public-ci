//! #332: breakdowns of many kinds, each its own thing, and each person breaking their own way.

use hf_sim::events::{BreakExplanation, Event, EventKind, Severity};
use hf_sim::ids::{AgentId, EventId, StructureId, TilePos};
use hf_sim::mind::{Activity, MemKind, Stay, Subject};
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{DesignationId, ResKey};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;
use std::collections::BTreeMap;

/// Everyone at the end of their rope, broken once a day for `days` days: (agent, kind) rows.
fn breaks(seed: u64, n: usize, days: u64) -> (World, Vec<(hf_sim::ids::AgentId, String)>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(n);
    w.meta.autoplan = false;
    let mut out = Vec::new();
    for d in 0..days {
        for a in w.agents.iter_mut() {
            a.stress = 1.0;
            a.last_break = 0;
            a.needs.hunger = 1.0;
            a.activity = hf_sim::mind::Activity::Idle;
        }
        w.meta.tick = (d + 1) * 3 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 900;
        w.events.pending.clear();
        hf_sim::systems::strain::step(&mut w);
        for e in &w.events.pending {
            if let EventKind::Broke { agent, kind, .. } = &e.kind {
                out.push((*agent, kind.clone()));
            }
        }
    }
    (w, out)
}

#[test]
fn a_valley_breaks_in_many_ways_and_each_person_in_their_own() {
    let (_, rows) = breaks(3321, 20, 12);
    let kinds: std::collections::BTreeSet<&str> = rows.iter().map(|r| r.1.as_str()).collect();
    assert!(kinds.len() >= 5, "kinds seen: {kinds:?}");
    // Each person's most usual way is most of their breaks.
    let mut per: BTreeMap<hf_sim::ids::AgentId, BTreeMap<String, u32>> = BTreeMap::new();
    for (a, k) in &rows {
        *per.entry(*a).or_default().entry(k.clone()).or_default() += 1;
    }
    let (top, all): (u32, u32) = per.values().fold((0, 0), |(t, n), m| {
        (t + m.values().max().unwrap(), n + m.values().sum::<u32>())
    });
    assert!(top * 10 >= all * 4, "own way {top} of {all}");
}

#[test]
fn a_binge_eats_what_lies_near() {
    let mut w = World::generate(3322, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(6);
    w.meta.autoplan = false;
    let at = w.agents.iter().find(|a| a.alive).unwrap().pos;
    w.drop_item(hf_sim::items::ItemKind::Berries, 10, at);
    let food = |w: &World| -> u32 {
        w.items
            .iter()
            .filter(|it| it.kind.is_food())
            .map(|it| it.count)
            .sum()
    };
    let before = food(&w);
    // Everyone a glutton, at the end of their rope, beside the berries.
    for a in w.agents.iter_mut() {
        a.traits.list = vec![hf_sim::mind::Trait::Gourmet];
        a.pos = at;
    }
    let mut binged = false;
    for d in 0..10u64 {
        for a in w.agents.iter_mut() {
            a.stress = 1.0;
            a.last_break = 0;
        }
        w.meta.tick = (d + 1) * 3 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 900;
        w.events.pending.clear();
        hf_sim::systems::strain::step(&mut w);
        binged |= w
            .events
            .pending
            .iter()
            .any(|e| matches!(&e.kind, EventKind::Broke { kind, .. } if kind == "a binge"));
    }
    assert!(binged);
    assert!(food(&w) < before, "the food went");
}

/// A lone, settled pair; `a` is at the end of their rope with nothing else against them.
fn pair_at_the_end_of_a_rope(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(2);
    w.meta.autoplan = false;
    w.meta.tick = 3 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 900;
    w.events.pending.clear();
    let a = &mut w.agents[0];
    a.stress = 1.0;
    a.last_break = 0;
    a.thoughts.list.clear();
    a.feelings.list.clear();
    a.needs = hf_sim::mind::needs::Needs {
        hunger: 1.0,
        rest: 1.0,
        warmth: 1.0,
        social: 1.0,
        comfort: 1.0,
        thirst: 1.0,
        parched_ticks: 0,
        recreation: 1.0,
    };
    a.activity = hf_sim::mind::Activity::Idle;
    w.agents[1].stress = 0.0;
    w
}

fn only_break(w: &World, who: AgentId) -> &Event {
    let mut found = w
        .events
        .pending
        .iter()
        .filter(|e| matches!(&e.kind, EventKind::Broke { agent, .. } if *agent == who));
    let event = found.next().expect("the forced breakdown was recorded");
    assert!(found.next().is_none(), "only one breakdown was recorded");
    event
}

fn anger_about_other(w: &mut World) -> (AgentId, AgentId) {
    let (a, b) = (w.agents[0].id, w.agents[1].id);
    let tick = w.meta.tick;
    w.agents[0].feelings.feel(
        hf_sim::mind::feelings::FeelingKind::Anger,
        Some(b),
        0.7,
        tick,
        None,
    );
    (a, b)
}

#[test]
fn a_break_names_the_person_it_is_over() {
    let mut w = pair_at_the_end_of_a_rope(3323);
    let (a, b) = anger_about_other(&mut w);
    hf_sim::systems::strain::step(&mut w);
    let event = only_break(&w, a);
    assert_eq!(event.participants(), [a]);
    assert!(matches!(
        &event.kind,
        EventKind::Broke {
            explanation: Some(BreakExplanation::Known { about: Some(about), .. }),
            ..
        } if *about == b
    ));
    let expected = format!("It was over {}.", w.agents[1].name);
    assert_eq!(
        hf_sim::view::narrate::contextual_detail(&w, event),
        Some(expected)
    );
}

#[test]
fn a_break_with_no_cause_says_so() {
    let mut w = pair_at_the_end_of_a_rope(3324);
    let a = w.agents[0].id;
    hf_sim::systems::strain::step(&mut w);
    let event = only_break(&w, a);
    assert!(matches!(
        &event.kind,
        EventKind::Broke {
            explanation: Some(BreakExplanation::Unknown),
            ..
        }
    ));
    assert_eq!(
        hf_sim::view::narrate::contextual_detail(&w, event).as_deref(),
        Some("No one could name the cause.")
    );
}

#[test]
fn an_explanation_preserves_event_ids_and_observer_state() {
    let run = |with_explanation: bool| {
        let mut w = pair_at_the_end_of_a_rope(3323);
        let (a, b) = anger_about_other(&mut w);
        // Remove possible collateral events: no hostile target, fuel, furniture or food.
        w.agents[0].relationships.clear();
        w.agents[0].beliefs = Default::default();
        w.agents[0].came = w.meta.tick;
        w.structures.clear();
        w.items.clear();
        let pos = w.agents[0].pos;
        // Out of reach of a fight, which anger at someone close now brings (OST-549).
        w.agents[1].pos = pos.offset(9, 0, 0);
        w.agents[1].activity = hf_sim::mind::Activity::Idle;
        w.agents[1].techniques = Default::default();
        let tick = w.meta.tick;
        let next = w.events.next_id;

        hf_sim::systems::strain::step(&mut w);
        assert_eq!(
            w.events.pending.len(),
            1,
            "no second event or collateral event"
        );
        let event = only_break(&w, a);
        assert_eq!(
            (event.id, event.tick, event.at),
            (EventId(next), tick, Some(pos))
        );
        assert_eq!(event.severity, Severity::Major);
        assert_eq!(event.kind_name(), "broke");
        assert_eq!(event.participants(), [a]);
        if !with_explanation {
            let EventKind::Broke { explanation, .. } = &mut w.events.pending[0].kind else {
                unreachable!()
            };
            *explanation = None;
        }

        let followup = w.events.push(
            tick,
            Some(pos),
            Severity::Notable,
            EventKind::Doused { agent: a, at: pos },
        );
        assert_eq!(followup, EventId(next + 1));
        hf_sim::systems::flush::step(&mut w);
        hf_sim::systems::culture::observe(&mut w);
        hf_sim::systems::strain::observe(&mut w);
        hf_sim::systems::feel::observe(&mut w);
        hf_sim::systems::learn::observe(&mut w);
        assert!(matches!(
            w.culture_log.as_slice(),
            [(
                _,
                _,
                EventKind::Broke {
                    explanation: None,
                    ..
                }
            )]
        ));
        let learned = w
            .agents
            .iter()
            .find(|a| a.id == b)
            .unwrap()
            .techniques
            .knows(hf_sim::mind::Technique::CarryWater);

        // Match the serialized state after removing only the permitted narration difference.
        let EventKind::Broke { explanation, .. } = &mut w.last_events[0].kind else {
            unreachable!()
        };
        *explanation = None;
        (learned, hf_sim::digest::digest(&w), w.culture_log)
    };

    let (annotated_learned, annotated_digest, annotated_log) = run(true);
    let (baseline_learned, baseline_digest, baseline_log) = run(false);
    assert_eq!(annotated_log, baseline_log, "culture log without masking");
    assert_eq!(annotated_learned, baseline_learned);
    assert_eq!(annotated_digest, baseline_digest);
}

#[test]
fn legacy_break_payloads_have_no_explanation() {
    #[derive(serde::Serialize)]
    enum LegacyKind {
        Broke { agent: AgentId, kind: String },
    }
    #[derive(serde::Serialize)]
    struct LegacyEvent {
        id: EventId,
        tick: u64,
        at: Option<TilePos>,
        severity: Severity,
        kind: LegacyKind,
    }

    let old_json = r#"{"Broke":{"agent":7,"kind":"a daze"}}"#;
    let from_chronicle: EventKind = serde_json::from_str(old_json).unwrap();
    assert_eq!(serde_json::to_string(&from_chronicle).unwrap(), old_json);
    assert!(matches!(
        &from_chronicle,
        EventKind::Broke {
            explanation: None,
            ..
        }
    ));

    let old_event = LegacyEvent {
        id: EventId(8),
        tick: 12,
        at: Some(TilePos::new(3, 4, 0)),
        severity: Severity::Major,
        kind: LegacyKind::Broke {
            agent: AgentId(7),
            kind: "a daze".into(),
        },
    };
    // Save format 2 writes named-field MessagePack. Use the old event's actual field
    // layout here, not a new event initialized with an explicit None.
    let mut bytes = Vec::new();
    serde::Serialize::serialize(
        &old_event,
        &mut rmp_serde::Serializer::new(&mut bytes).with_struct_map(),
    )
    .unwrap();
    let decoded: Event = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(
        (decoded.id, decoded.tick, decoded.at),
        (old_event.id, old_event.tick, old_event.at)
    );
    assert_eq!(decoded.severity, old_event.severity);
    assert_eq!(decoded.kind, from_chronicle);
}

#[test]
fn recorded_explanations_round_trip_in_save_and_chronicle() {
    use hf_sim::save::{self, snapshot::Snapshot};

    let mut w = pair_at_the_end_of_a_rope(3323);
    let (a, b) = (w.agents[0].id, w.agents[1].id);
    let pos = w.agents[0].pos;
    let tick = w.meta.tick;
    let mut chronicle = hf_sim::chronicle::Chronicle::in_memory().unwrap();
    for (explanation, wire) in [
        (
            BreakExplanation::Known {
                about: Some(b),
                cause: "anger".into(),
            },
            serde_json::json!({"Known": {"about": b.0, "cause": "anger"}}),
        ),
        (
            BreakExplanation::Known {
                about: None,
                cause: "from hunger".into(),
            },
            serde_json::json!({"Known": {"about": null, "cause": "from hunger"}}),
        ),
        (BreakExplanation::Unknown, serde_json::json!("Unknown")),
    ] {
        let id = w.events.push(
            tick,
            Some(pos),
            Severity::Major,
            EventKind::Broke {
                agent: a,
                kind: "a daze".into(),
                explanation: Some(explanation),
            },
        );
        let event = w.events.pending.last().unwrap();
        chronicle.record(std::slice::from_ref(event)).unwrap();
        let (_, _, detail) = chronicle.row(id).unwrap().unwrap();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&detail).unwrap(),
            serde_json::json!({"Broke": {"agent": a.0, "kind": "a daze", "explanation": wire}})
        );
        assert_eq!(
            serde_json::from_str::<EventKind>(&detail).unwrap(),
            event.kind
        );
    }

    let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
    assert_eq!(
        save::decode(&bytes).unwrap().events.pending,
        w.events.pending
    );

    hf_sim::systems::flush::step(&mut w);
    hf_sim::systems::culture::observe(&mut w);
    let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
    let loaded = save::decode(&bytes).unwrap();
    assert_eq!(&*loaded.last_events, &w.last_events);
    assert_eq!(&*loaded.culture_log, &w.culture_log);
    assert_eq!(loaded.culture_log.len(), 3);
    for (logged, full) in loaded.culture_log.iter().zip(loaded.last_events.iter()) {
        assert_eq!((logged.0, logged.1), (full.id, full.tick));
        assert_eq!(
            logged.2,
            EventKind::Broke {
                agent: a,
                kind: "a daze".into(),
                explanation: None,
            }
        );
        assert!(matches!(
            &full.kind,
            EventKind::Broke {
                explanation: Some(_),
                ..
            }
        ));
    }
}

#[test]
fn an_unfound_subject_does_not_hide_the_break_or_leak_the_explanation() {
    use hf_sim::opening::{SurvivorSlot, SurvivorState};
    use hf_sim::view::{history, known, narrate};

    let mut w = pair_at_the_end_of_a_rope(3323);
    let (a, b) = (w.agents[0].id, w.agents[1].id);
    let actor = w.agents[0].name.clone();
    w.agents[1].name = "Unfound person".into();
    let event = Event {
        id: EventId(8),
        tick: w.meta.tick,
        at: Some(w.agents[0].pos),
        severity: Severity::Major,
        kind: EventKind::Broke {
            agent: a,
            kind: "a daze".into(),
            explanation: Some(BreakExplanation::Known {
                about: Some(b),
                cause: "hidden explanation".into(),
            }),
        },
    };
    let headline = format!("{actor} broke down: a daze.");
    assert_eq!(narrate::line(&w, &event), headline);
    assert_eq!(
        narrate::contextual_detail(&w, &event).as_deref(),
        Some("It was over Unfound person.")
    );
    w.survivor_pool.push(SurvivorSlot {
        index: 4,
        rerolls: 0,
        state: SurvivorState::Lost {
            agent: b,
            found: false,
        },
        past_events: Vec::new(),
    });

    assert!(known::told(&w, &event));
    assert_eq!(event.participants(), [a]);
    assert_eq!(narrate::line(&w, &event), headline);
    assert_eq!(narrate::detail(&event), None);
    assert_eq!(narrate::contextual_detail(&w, &event), None);

    let mut chronicle = hf_sim::chronicle::Chronicle::in_memory().unwrap();
    chronicle.record(std::slice::from_ref(&event)).unwrap();
    let shown = history::major(&w, &chronicle, 5).unwrap();
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].2, headline);
    assert_eq!(shown[0].3, None);
}

#[test]
fn thought_explanations_read_as_thoughts_in_the_feed_and_saved_history() {
    use hf_sim::view::{history, narrate};

    let w = pair_at_the_end_of_a_rope(3323);
    for (cause, expected) in [
        (
            "because they were the missing",
            "They were worried about the people still missing.",
        ),
        (
            "because they were a broken night",
            "The thought weighing most on them was “a broken night”.",
        ),
        ("from thirst", "They broke down from thirst."),
    ] {
        let event = Event {
            id: EventId(8),
            tick: w.meta.tick,
            at: Some(w.agents[0].pos),
            severity: Severity::Major,
            kind: EventKind::Broke {
                agent: w.agents[0].id,
                kind: "a daze".into(),
                explanation: Some(BreakExplanation::Known {
                    about: None,
                    cause: cause.into(),
                }),
            },
        };
        assert_eq!(
            narrate::contextual_detail(&w, &event).as_deref(),
            Some(expected)
        );

        let mut chronicle = hf_sim::chronicle::Chronicle::in_memory().unwrap();
        chronicle.record(std::slice::from_ref(&event)).unwrap();
        let (_, _, raw) = chronicle.row(event.id).unwrap().unwrap();
        assert_eq!(
            serde_json::from_str::<EventKind>(&raw).unwrap(),
            event.kind,
            "rendering must not rewrite the recorded cause"
        );
        let shown = history::major(&w, &chronicle, 5).unwrap();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].3.as_deref(), Some(expected));
    }
}

/// OST-241: the mood a person has `ticks` after a break day, with or without the break; the
/// needs pass rebuilds mood from its terms every stripe, so only a lasting term can show.
fn mood_after_break_day(broke: bool) -> (f32, bool) {
    let mut w = World::generate(3323, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(4);
    w.meta.autoplan = false;
    let who = w.agents[0].id;
    for a in w.agents.iter_mut() {
        a.stress = 0.0;
        a.last_break = 0;
        a.needs.hunger = 1.0;
        a.activity = hf_sim::mind::Activity::Idle;
    }
    w.meta.tick = 3 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 900;
    if broke {
        w.agents[0].stress = 1.0;
    }
    w.events.pending.clear();
    hf_sim::systems::strain::step(&mut w);
    let did_break = w
        .events
        .pending
        .iter()
        .any(|e| matches!(&e.kind, EventKind::Broke { agent, .. } if *agent == who));
    // One game hour on, needs pass every tick (it only touches its own stripe each time).
    for _ in 0..TICKS_PER_HOUR {
        w.meta.tick += 1;
        for a in w.agents.iter_mut() {
            a.needs.hunger = 1.0;
            a.needs.rest = 1.0;
            a.needs.social = 1.0;
            a.needs.comfort = 1.0;
            a.needs.thirst = 1.0;
            a.needs.warmth = 1.0;
        }
        hf_sim::systems::needs::step(&mut w);
    }
    (w.agents[0].mood, did_break)
}

#[test]
fn the_cost_of_a_break_lasts_beyond_a_minute() {
    let (with, did_break) = mood_after_break_day(true);
    let (without, none) = mood_after_break_day(false);
    assert!(did_break, "the stressed person did not break");
    assert!(!none, "the calm person broke");
    assert!(
        without - with >= 0.15,
        "an hour after a break mood {with} vs {without} without it"
    );
}

/// The kind of break one forced breakdown picks, for a person carrying `feel` (OST-549).
fn kind_with(seed: u64, feel: Option<(hf_sim::mind::feelings::FeelingKind, f32)>) -> String {
    let mut w = pair_at_the_end_of_a_rope(seed);
    // The other person is far away, so a fight is not on offer.
    w.agents[1].pos = TilePos::new(55, 55, 2);
    let (a, b) = (w.agents[0].id, w.agents[1].id);
    let tick = w.meta.tick;
    if let Some((k, s)) = feel {
        w.agents[0].feelings.feel(k, Some(b), s, tick, None);
    }
    hf_sim::systems::strain::step(&mut w);
    match &only_break(&w, a).kind {
        EventKind::Broke { kind, .. } => kind.clone(),
        _ => unreachable!(),
    }
}

#[test]
fn grief_breaks_into_a_daze() {
    use hf_sim::mind::feelings::FeelingKind::Grief;
    let kinds: Vec<String> = (0..20)
        .map(|s| kind_with(9000 + s, Some((Grief, 0.8))))
        .collect();
    let daze = kinds.iter().filter(|k| k.as_str() == "a daze").count();
    assert!(
        daze * 2 >= kinds.len(),
        "daze {daze} of {}: {kinds:?}",
        kinds.len()
    );
}

#[test]
fn without_a_cause_the_trait_bag_still_picks() {
    // No feeling: the kinds are spread as the bag leaves them, not mostly one.
    let kinds: Vec<String> = (0..20).map(|s| kind_with(9000 + s, None)).collect();
    let daze = kinds.iter().filter(|k| k.as_str() == "a daze").count();
    assert!(daze * 2 < kinds.len(), "{kinds:?}");
}

/// A world where one forced breakdown, at `hour`, is a daze: the first seed whose break is one
/// (a grieving person at the end of their rope breaks into a daze most of the time).
fn forced_daze(hour: u64) -> (World, usize) {
    daze_with(hour, false)
}

/// As `forced_daze`, with the first person bereaved of the second, whose grave lies twelve
/// tiles off when `grave` is set (OST-550).
fn daze_with(hour: u64, grave: bool) -> (World, usize) {
    daze_with_access(hour, grave, false, true)
}

/// As `daze_with`: `blocked` walls the grave in, and `known` is whether the first person saw the
/// burial, and so knows whose grave it is (#1819).
fn daze_with_access(hour: u64, grave: bool, blocked: bool, known: bool) -> (World, usize) {
    use hf_sim::mind::feelings::FeelingKind::Grief;
    for seed in 9000..9040 {
        let mut w = pair_at_the_end_of_a_rope(seed);
        w.agents[1].pos = TilePos::new(55, 55, 2);
        w.meta.tick = 3 * TICKS_PER_DAY + hour * TICKS_PER_HOUR + 900;
        let (b, tick) = (w.agents[1].id, w.meta.tick);
        if grave {
            w.agents[0]
                .bereaved
                .push(hf_sim::mind::bereavement::Bereavement {
                    who: b,
                    tie: hf_sim::mind::bereavement::Tie::Partner,
                    bond: 0.9,
                    since: tick,
                });
            let ev = w.events.push(
                tick,
                None,
                hf_sim::events::Severity::Major,
                EventKind::Died {
                    agent: b,
                    cause: "fever".into(),
                },
            );
            let from = w.agents[0].pos;
            let at = (-6..=6)
                .flat_map(|dy| (10..=14).map(move |dx| from.offset(dx, dy, 0)))
                .find(|p| w.grid.walkable(*p))
                .expect("a walkable tile near twelve tiles off");
            if blocked {
                for dy in -1..=1 {
                    for dx in -1..=1 {
                        if (dx, dy) != (0, 0) {
                            for dz in 0..=1 {
                                w.grid.set(
                                    at.offset(dx, dy, dz),
                                    hf_sim::world::Tile::solid(Material::STONE_BLOCK),
                                );
                            }
                        }
                    }
                }
                w.rebuild_caches();
                assert!(!w.path_agent_to(0, at));
            }
            w.graves.push(hf_sim::accounts::Grave {
                pos: at,
                dead: b,
                death: ev,
                rite: ev,
                laid: tick,
                words: None,
            });
            if known {
                w.agents[0].graves_known.push(hf_sim::accounts::KnownGrave {
                    at,
                    of: Some(b),
                    how: hf_sim::accounts::KnewBy::SawBurial,
                    teller: None,
                });
            }
        }
        w.agents[0].feelings.feel(Grief, Some(b), 0.8, tick, None);
        hf_sim::systems::strain::step(&mut w);
        let a = w.agents[0].id;
        if let EventKind::Broke { kind, .. } = &only_break(&w, a).kind {
            if kind == "a daze" {
                return (w, 0);
            }
        }
    }
    panic!("no seed gave a daze");
}

#[test]
fn an_unreachable_grave_preserves_the_whole_daze_in_place() {
    let (open, i) = daze_with(10, true);
    let Activity::Going { then, .. } = &open.agents[i].activity else {
        panic!("expected a walk to the grave");
    };
    let Activity::Mourning { ticks_left, .. } = **then else {
        panic!("expected mourning at the grave");
    };
    assert!(ticks_left > TICKS_PER_HOUR as u32);

    let (blocked, j) = daze_with_access(10, true, true, true);
    assert_eq!(open.meta.seed, blocked.meta.seed);
    assert_eq!(open.graves[0].pos, blocked.graves[0].pos);
    assert!(blocked.agents[j].path.is_empty());
    assert_eq!(
        blocked.agents[j].activity,
        Activity::Staying {
            why: Stay::Dazed,
            ticks_left,
        }
    );
}

/// OST-323: a daze is hours, not a whole day and night awake on one spot.
#[test]
fn a_daze_lasts_hours_not_a_day() {
    let (w, i) = forced_daze(10);
    match w.agents[i].activity {
        Activity::Staying {
            why: Stay::Dazed,
            ticks_left,
        } => {
            let hours = ticks_left as f32 / TICKS_PER_HOUR as f32;
            assert!(
                (2.0..=6.5).contains(&hours),
                "a daze at ten in the morning lasts {hours} hours"
            );
        }
        ref other => panic!("not dazed: {other:?}"),
    }
}

#[test]
fn a_night_daze_ends_into_sleep() {
    let (mut w, i) = forced_daze(23);
    match w.agents[i].activity {
        Activity::Staying {
            why: Stay::Dazed,
            ticks_left,
        } => {
            assert!(
                ticks_left as u64 <= TICKS_PER_HOUR,
                "a daze at eleven at night lasts {ticks_left} ticks"
            );
        }
        ref other => panic!("not dazed: {other:?}"),
    }
    w.agents[i].needs.rest = 0.3;
    w.run(TICKS_PER_HOUR * 2);
    assert!(
        w.agents[i].activity.is_asleep(),
        "still up at one in the morning: {:?}",
        w.agents[i].activity
    );
}

/// OST-550: a daze of grief for someone they lost is spent at their grave.
#[test]
fn a_grief_daze_is_spent_at_the_grave() {
    let (mut w, i) = daze_with(10, true);
    let at = w.graves[0].pos;
    let mut stood = false;
    for _ in 0..2 * TICKS_PER_HOUR {
        w.step();
        let a = &w.agents[i];
        if matches!(a.activity, hf_sim::mind::Activity::Mourning { .. }) && a.pos.dist(at) <= 1 {
            stood = true;
            break;
        }
    }
    assert!(
        stood,
        "not at the grave within two hours: {:?} at {:?}, grave {:?}",
        w.agents[i].activity, w.agents[i].pos, at
    );
}

/// #1819: nobody told them where the one they lost lies, so the daze does not take them there.
#[test]
fn a_grief_daze_does_not_find_a_grave_they_do_not_know() {
    let (known, _) = daze_with_access(10, true, false, true);
    let (w, i) = daze_with_access(10, true, false, false);
    assert_eq!(known.meta.seed, w.meta.seed);
    assert!(
        matches!(
            w.agents[i].activity,
            Activity::Staying {
                why: Stay::Dazed,
                ..
            }
        ),
        "{:?}",
        w.agents[i].activity
    );
}

#[test]
fn a_grief_daze_with_no_grave_is_spent_in_place() {
    let (w, i) = daze_with(10, false);
    assert!(matches!(
        w.agents[i].activity,
        Activity::Staying {
            why: Stay::Dazed,
            ..
        }
    ));
}

// OST-226: a tantrum over someone is taken to their things.

/// Where the one at the end of their rope stands, the stool beside them, and the bed of the
/// one they are angry at, ten tiles off. That one stands eighteen tiles beyond the bed.
const A_AT: TilePos = TilePos { x: 20, y: 30, z: 2 };
const STOOL_AT: TilePos = TilePos { x: 21, y: 30, z: 2 };
const BED_AT: TilePos = TilePos { x: 30, y: 30, z: 2 };
const B_AT: TilePos = TilePos { x: 30, y: 48, z: 2 };

fn put(w: &mut World, kind: StructureKind, pos: TilePos) -> StructureId {
    w.place_structure(kind, pos, Material::WOOD, false);
    w.structures.last().unwrap().id
}

fn stands(w: &World, id: StructureId) -> bool {
    w.structures.iter().any(|s| s.id == id)
}

/// A, a stool beside A, and B (who has slept nowhere yet), with nothing else standing.
fn quarrel(seed: u64) -> (World, StructureId) {
    let mut w = pair_at_the_end_of_a_rope(seed);
    w.structures.clear();
    for (i, at) in [(0, A_AT), (1, B_AT)] {
        w.agents[i].pos = at;
        w.agents[i].path.clear();
        w.agents[i].relationships.clear();
        w.agents[i].activity = Activity::Idle;
    }
    w.agents[0].traits.list = vec![hf_sim::mind::Trait::Industrious];
    let stool = put(&mut w, StructureKind::Stool, STOOL_AT);
    (w, stool)
}

/// Seed 9000 breaks A into a tantrum over B, and this tantrum is one of the third that
/// `justice::offence` makes a case of.
const AIMED_SEED: u64 = 9000;

fn broke_as(w: &World) -> String {
    match &only_break(w, w.agents[0].id).kind {
        EventKind::Broke { kind, .. } => kind.clone(),
        _ => unreachable!(),
    }
}

/// The first seed whose forced break, in the scene `scene` lays out, is a tantrum.
fn tantrum<T>(scene: impl Fn(&mut World) -> T) -> (World, StructureId, T) {
    for seed in 9000..9060 {
        let (mut w, stool) = quarrel(seed);
        let made = scene(&mut w);
        hf_sim::systems::strain::step(&mut w);
        if broke_as(&w) == "a tantrum" {
            return (w, stool, made);
        }
    }
    panic!("no seed gave a tantrum");
}

fn smashed(events: &[Event]) -> Vec<(AgentId, String, TilePos)> {
    events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::FurnitureBroken { agent, what } => {
                Some((*agent, what.clone(), e.at.unwrap()))
            }
            _ => None,
        })
        .collect()
}

/// Run the world until something is broken, and return what was (agent, what, where).
fn walk_to_the_smashing(w: &mut World) -> Vec<(AgentId, String, TilePos)> {
    for _ in 0..TICKS_PER_HOUR {
        w.step();
        let got = smashed(&w.last_events);
        if !got.is_empty() {
            return got;
        }
    }
    panic!("nothing broken within the hour: {:?}", w.agents[0].activity);
}

fn accused(w: &World) -> Vec<(AgentId, AgentId, AgentId, String)> {
    w.communities
        .iter()
        .flat_map(|c| c.accused.iter())
        .map(|x| (x.by, x.of, x.truly, x.what.clone()))
        .collect()
}

/// What B holds against A as company: (valence, salience) of each such record.
fn held_against(w: &World) -> Vec<(f32, f32)> {
    let a = w.agents[0].id;
    w.agents[1]
        .memories
        .short
        .iter()
        .filter(|m| m.kind == MemKind::Company && m.subject == Subject::Person(a))
        .map(|m| (m.valence, m.salience))
        .collect()
}

#[test]
fn a_tantrum_over_someone_is_aimed_at_their_things() {
    let (mut w, stool) = quarrel(AIMED_SEED);
    let bed = put(&mut w, StructureKind::Bed, BED_AT);
    // A lamp beside B: the bed they sleep in is gone for, not where they are standing.
    let lamp = put(&mut w, StructureKind::Lamp, B_AT.offset(1, 0, 0));
    w.agents[1].last_bed = Some(bed);
    let (a, b) = anger_about_other(&mut w);
    hf_sim::systems::strain::step(&mut w);
    assert_eq!(broke_as(&w), "a tantrum");
    // Nothing is broken from ten tiles off: they set out for the bed.
    assert!(smashed(&w.events.pending).is_empty());
    assert!(stands(&w, bed) && stands(&w, stool));
    assert_eq!(
        w.agents[0].activity,
        Activity::Going {
            to: BED_AT,
            then: Box::new(Activity::Smashing {
                at: BED_AT,
                over: b
            }),
        }
    );

    let got = walk_to_the_smashing(&mut w);
    assert_eq!(got, vec![(a, "bed".to_string(), BED_AT)]);
    assert!(w.agents[0].pos.dist(BED_AT) <= 1, "{:?}", w.agents[0].pos);
    assert!(!stands(&w, bed), "the bed is gone");
    assert!(stands(&w, stool), "the stool beside them stands");
    assert!(stands(&w, lamp), "the lamp by B stands");
    assert_eq!(accused(&w), vec![(b, a, a, "breaking the bed".to_string())]);
    assert_eq!(held_against(&w), vec![(-0.6, 0.8)]);
    assert_eq!(w.agents[1].opinion_of(a), -0.1);
    assert!(matches!(
        w.agents[0].activity,
        Activity::Staying {
            why: Stay::Sulking,
            ..
        }
    ));
}

/// With no bed to go to (none slept in, or the one slept in is gone), they go where B is.
#[test]
fn a_tantrum_over_someone_with_no_bed_goes_to_where_they_are() {
    for last in [None, Some(StructureId(9_999))] {
        let (mut w, stool) = quarrel(AIMED_SEED);
        w.agents[1].pos = BED_AT;
        w.agents[1].last_bed = last;
        let lamp = put(&mut w, StructureKind::Lamp, BED_AT.offset(0, 1, 0));
        let (a, b) = anger_about_other(&mut w);
        hf_sim::systems::strain::step(&mut w);
        assert_eq!(broke_as(&w), "a tantrum", "{last:?}");
        let got = walk_to_the_smashing(&mut w);
        assert_eq!(
            got,
            vec![(a, "lamp".to_string(), BED_AT.offset(0, 1, 0))],
            "{last:?}"
        );
        assert!(!stands(&w, lamp) && stands(&w, stool));
        assert_eq!(held_against(&w), vec![(-0.6, 0.8)]);
        assert_eq!(w.agents[1].opinion_of(a), -0.1);
        assert_eq!(
            accused(&w),
            vec![(b, a, a, "breaking the lamp".to_string())],
            "{last:?}"
        );
    }
}

/// A sleeping place that cannot itself be smashed: a piece up to three tiles from it goes.
#[test]
fn a_tantrum_reaches_three_tiles_round_their_bed() {
    let (mut w, stool, (tent, chest)) = tantrum(|w| {
        let tent = put(w, StructureKind::Tent, BED_AT);
        let chest = put(w, StructureKind::Chest, BED_AT.offset(3, 0, 0));
        w.agents[1].last_bed = Some(tent);
        anger_about_other(w);
        (tent, chest)
    });
    let a = w.agents[0].id;
    // They come to a stop a tile short, four from the chest: the reach is from the bed.
    w.agents[0].pos = BED_AT.offset(-1, 0, 0);
    w.agents[0].path.clear();
    let got = walk_to_the_smashing(&mut w);
    assert_eq!(got, vec![(a, "chest".to_string(), BED_AT.offset(3, 0, 0))]);
    assert!(!stands(&w, chest) && stands(&w, tent) && stands(&w, stool));
    // Broken as B's, not as whatever happened to be near where they came to stand.
    assert_eq!(held_against(&w), vec![(-0.6, 0.8)]);
    assert_eq!(w.agents[1].opinion_of(a), -0.1);
}

/// Setting out for someone's things drops whatever was held for other work.
#[test]
fn a_tantrum_setting_out_lets_go_of_what_was_held() {
    let (mut w, _) = quarrel(AIMED_SEED);
    let bed = put(&mut w, StructureKind::Bed, BED_AT);
    w.agents[1].last_bed = Some(bed);
    let (a, _) = anger_about_other(&mut w);
    let held = ResKey::Designation(DesignationId(77));
    assert!(w
        .reservations
        .acquire_all(a, &[held], w.meta.tick + TICKS_PER_DAY));
    hf_sim::systems::strain::step(&mut w);
    assert!(matches!(w.agents[0].activity, Activity::Going { .. }));
    assert_eq!(w.reservations.held_by(a), vec![]);
}

/// B's bed belongs to a third who sees it go: the owner is wronged as an owner is, and it is
/// still B it was over, so B accuses.
#[test]
fn a_tantrum_over_someone_accuses_for_them_where_the_piece_is_anothers() {
    let (mut w, _) = quarrel(AIMED_SEED);
    let bed = put(&mut w, StructureKind::Bed, BED_AT);
    w.agents[1].last_bed = Some(bed);
    let c = w.spawn_agent(hf_sim::agents::Species::Person, BED_AT.offset(0, 2, 0));
    // The world has beasts in it too: find the one just made.
    let ci = w.agents.iter().position(|x| x.id == c).unwrap();
    w.agents[ci].activity = Activity::Loitering {
        ticks_left: 2 * TICKS_PER_HOUR as u32,
    };
    w.structures.iter_mut().find(|s| s.id == bed).unwrap().owner = Some(c);
    let (a, b) = anger_about_other(&mut w);
    hf_sim::systems::strain::step(&mut w);
    assert_eq!(broke_as(&w), "a tantrum");
    let got = walk_to_the_smashing(&mut w);
    assert_eq!(
        got,
        vec![(a, format!("{}'s bed", w.agents[ci].name), BED_AT)]
    );
    assert_eq!(accused(&w), vec![(b, a, a, "breaking the bed".to_string())]);
    assert_eq!(held_against(&w), vec![(-0.6, 0.8)]);
    let owners: Vec<(f32, f32)> = w.agents[ci]
        .memories
        .short
        .iter()
        .filter(|m| m.kind == MemKind::Hardship && m.subject == Subject::Person(a))
        .map(|m| (m.valence, m.salience))
        .collect();
    assert_eq!(owners, vec![(-0.5, 0.8)]);
}

/// Every way there is nothing of B's to go for: the stool beside A goes at once, as before,
/// and B is neither named nor told.
#[test]
fn a_tantrum_with_nothing_to_aim_at_breaks_the_nearest_piece() {
    /// Lays out one case; returns what of B's must still stand afterwards.
    type Case = fn(&mut World) -> StructureId;
    fn bed_of_b(w: &mut World) -> StructureId {
        let bed = put(w, StructureKind::Bed, BED_AT);
        w.agents[1].last_bed = Some(bed);
        bed
    }
    let cases: [(&str, Case); 7] = [
        ("no anger at anyone", |w| bed_of_b(w)),
        ("nothing breakable within three of B's bed", |w| {
            let tent = put(w, StructureKind::Tent, BED_AT);
            w.agents[1].last_bed = Some(tent);
            anger_about_other(w);
            put(w, StructureKind::Chest, BED_AT.offset(4, 0, 0))
        }),
        ("B is dead", |w| {
            let bed = bed_of_b(w);
            anger_about_other(w);
            w.agents[1].alive = false;
            bed
        }),
        ("B has gone from the valley", |w| {
            let bed = bed_of_b(w);
            anger_about_other(w);
            w.agents.remove(1);
            bed
        }),
        ("the anger is at a beast", |w| {
            let bed = bed_of_b(w);
            anger_about_other(w);
            w.agents[1].species = hf_sim::agents::Species::Wolf;
            bed
        }),
        ("the anger is at one of a band of outsiders", |w| {
            let bed = bed_of_b(w);
            anger_about_other(w);
            w.agents[1].band = Some(1);
            bed
        }),
        ("there is no way to B's bed", |w| {
            let bed = bed_of_b(w);
            anger_about_other(w);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    for dz in 0..=1 {
                        if (dx, dy) != (0, 0) {
                            w.grid.set(
                                BED_AT.offset(dx, dy, dz),
                                hf_sim::world::Tile::solid(Material::STONE_BLOCK),
                            );
                        }
                    }
                }
            }
            w.rebuild_caches();
            assert!(!w.path_agent_to(0, BED_AT), "the bed is walled in");
            bed
        }),
    ];
    for (name, case) in cases {
        let (w, stool, theirs) = tantrum(case);
        let a = w.agents[0].id;
        assert_eq!(
            smashed(&w.events.pending),
            vec![(a, "stool".to_string(), STOOL_AT)],
            "{name}"
        );
        assert!(!stands(&w, stool) && stands(&w, theirs), "{name}");
        assert!(
            matches!(
                w.agents[0].activity,
                Activity::Staying {
                    why: Stay::Sulking,
                    ..
                }
            ),
            "{name}: {:?}",
            w.agents[0].activity
        );
        assert_eq!(accused(&w), vec![], "{name}");
        if w.agents[1].species == hf_sim::agents::Species::Person && w.agents[1].alive {
            assert_eq!(held_against(&w), vec![], "{name}");
        }
    }
}

/// Set out for B's bed with `then` happening before they get there.
fn on_the_way(then: impl Fn(&mut World)) -> (World, StructureId, StructureId) {
    let (mut w, stool, bed) = tantrum(|w| {
        let bed = put(w, StructureKind::Bed, BED_AT);
        w.agents[1].last_bed = Some(bed);
        anger_about_other(w);
        bed
    });
    assert!(matches!(w.agents[0].activity, Activity::Going { .. }));
    then(&mut w);
    (w, stool, bed)
}

/// B dies while they are on the way: the bed is still the nearest piece when they get there,
/// and nobody is named for it or told.
#[test]
fn a_tantrum_over_one_who_dies_on_the_way_names_nobody() {
    let (mut w, stool, bed) = on_the_way(|w| w.agents[1].alive = false);
    let a = w.agents[0].id;
    let got = walk_to_the_smashing(&mut w);
    assert_eq!(got, vec![(a, "bed".to_string(), BED_AT)]);
    assert!(!stands(&w, bed) && stands(&w, stool));
    assert_eq!(accused(&w), vec![]);
    assert_eq!(held_against(&w), vec![]);
    assert_eq!(w.agents[1].opinion_of(a), 0.0);
}

/// B's bed is gone by the time they get there: the nearest piece to where they now stand.
#[test]
fn a_tantrum_that_finds_their_bed_gone_breaks_what_is_there() {
    let (mut w, stool, bed) = on_the_way(|w| {
        w.structures.retain(|s| s.pos != BED_AT);
        put(w, StructureKind::Lamp, BED_AT.offset(4, 0, 0));
    });
    let a = w.agents[0].id;
    let got = walk_to_the_smashing(&mut w);
    assert_eq!(got, vec![(a, "lamp".to_string(), BED_AT.offset(4, 0, 0))]);
    assert!(!stands(&w, bed) && stands(&w, stool));
    assert_eq!(
        accused(&w).iter().filter(|x| x.0 == w.agents[1].id).count(),
        0
    );
    assert_eq!(held_against(&w), vec![]);
}

/// A named way of losing the walk.
type LostWay = (&'static str, fn(&mut World));

/// The way closes while they are on it, or runs out short of the bed: what is nearest where
/// they are, as before.
#[test]
fn a_tantrum_whose_way_closes_breaks_the_nearest_piece() {
    let ways: [LostWay; 2] = [
        ("blocked", |w| w.agents[0].path_blocked = true),
        ("ran out", |w| w.agents[0].path.clear()),
    ];
    for (name, lose) in ways {
        let (mut w, stool, bed) = on_the_way(lose);
        let a = w.agents[0].id;
        w.events.pending.clear();
        hf_sim::systems::act::step(&mut w);
        assert_eq!(
            smashed(&w.events.pending),
            vec![(a, "stool".to_string(), STOOL_AT)],
            "{name}"
        );
        assert!(!stands(&w, stool) && stands(&w, bed), "{name}");
        assert!(
            matches!(
                w.agents[0].activity,
                Activity::Staying {
                    why: Stay::Sulking,
                    ..
                }
            ),
            "{name}"
        );
        assert_eq!(held_against(&w), vec![], "{name}");
    }
}

/// A sleep in a bed leaves it as their last bed; a night on the ground does not forget it.
#[test]
fn a_sleep_in_a_bed_is_remembered_as_their_last_bed() {
    let (mut w, _) = quarrel(AIMED_SEED);
    let bed = put(&mut w, StructureKind::Bed, A_AT);
    assert_eq!(w.agents[0].last_bed, None);
    for slept_in in [Some(bed), None] {
        w.agents[0].activity = Activity::Sleeping {
            bed: slept_in,
            until: 0,
        };
        w.agents[0].activity_ticks = 5;
        hf_sim::systems::act::step(&mut w);
        assert_eq!(w.agents[0].activity, Activity::Idle, "the sleep ended");
        assert_eq!(w.agents[0].last_bed, Some(bed), "after {slept_in:?}");
    }
}

#[test]
fn the_last_bed_and_the_way_to_it_are_saved() {
    use hf_sim::save::{self, snapshot::Snapshot};

    let (mut w, _) = quarrel(AIMED_SEED);
    let blank = serde_json::to_value(&w.agents[0]).unwrap();
    assert!(!blank.as_object().unwrap().contains_key("last_bed"));

    let (a, b) = (w.agents[0].id, w.agents[1].id);
    let walk = Activity::Going {
        to: BED_AT,
        then: Box::new(Activity::Smashing {
            at: BED_AT,
            over: b,
        }),
    };
    w.agents[0].activity = walk.clone();
    w.agents[1].last_bed = Some(StructureId(7));
    let loaded = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap()).unwrap();
    let got = |id: AgentId| loaded.agents.iter().find(|x| x.id == id).unwrap();
    assert_eq!(got(a).activity, walk);
    assert_eq!(got(a).last_bed, None);
    assert_eq!(got(b).last_bed, Some(StructureId(7)));
}

#[test]
fn both_people_catch_their_breath_after_a_fight() {
    use rand::SeedableRng;
    let mut w = pair_at_the_end_of_a_rope(465);
    let other = w.agents[1].id;
    let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(465);
    hf_sim::systems::strain::fight(&mut w, 0, other, None, &mut rng);
    for a in &w.agents[..2] {
        assert_eq!(
            a.activity,
            Activity::Staying {
                ticks_left: TICKS_PER_HOUR as u32 / 2,
                why: Stay::CatchingBreath,
            }
        );
        assert!(a.path.is_empty());
    }
}
