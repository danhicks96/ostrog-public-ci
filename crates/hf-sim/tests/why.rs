//! #292: the inspect panel says what someone feels and why their mood leans as it does.
//! OST-832 (#317): and why someone chose to needle or comfort another.

use hf_sim::accounts::{Account, How, Said};
use hf_sim::agents::{Parted, Species};
use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::mind::feelings::FeelingKind as F;
use hf_sim::mind::interactions::Interaction;
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::{Activity, ThoughtKind};
use hf_sim::systems::{act, decide};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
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

fn camp(seed: u64, n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    let t = w.meta.tick;
    for (k, &i) in idx.iter().enumerate() {
        let p = w.grid.surface(30 + (k % 4) as i32, 30 + (k / 4) as i32);
        let a = &mut w.agents[i];
        a.pos = p;
        a.from = p;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.activity_ticks = decide::RETHINK_TICKS + 1;
        a.needs.hunger = 0.95;
        a.needs.thirst = 0.95;
        a.needs.rest = 0.95;
        a.needs.warmth = 1.0;
        a.needs.social = 0.9;
        a.mood = 0.6;
        a.stress = 0.0;
        a.feelings.list.clear();
        a.bereaved.clear();
    }
    for &i in &idx {
        for &other in &idx {
            if other != i {
                let (oid, op) = (w.agents[other].id, w.agents[other].pos);
                w.agents[i].knowledge.note(Known::Agent(oid), op, t, 0);
            }
        }
    }
    w.ensure_nav();
    (w, idx)
}

fn account_of(dead: AgentId, at: TilePos, tick: u64) -> Account {
    Account {
        death: EventId(900),
        of: Some(dead),
        at,
        said: Said::Age,
        teller: None,
        how: How::Saw,
        heard: tick,
        capture: None,
    }
}

fn interacted(w: &World) -> Vec<(Severity, AgentId, AgentId, Interaction, String)> {
    w.events
        .pending
        .iter()
        .chain(w.last_events.iter())
        .filter_map(|e| match &e.kind {
            EventKind::Interacted {
                a,
                b,
                interaction,
                because,
            } => Some((e.severity, *a, *b, *interaction, because.clone())),
            _ => None,
        })
        .collect()
}

fn run_talk(w: &mut World, i: usize, j: usize) {
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    for _ in 0..20 {
        w.events.pending.clear();
        w.last_events.clear();
        w.agents[i].activity = Activity::Talking {
            with: b,
            ticks_left: 1,
        };
        w.agents[j].activity = Activity::Talking {
            with: a,
            ticks_left: 1,
        };
        act::step(w);
        if !interacted(w).is_empty()
            || w.events
                .pending
                .iter()
                .any(|e| matches!(e.kind, EventKind::Talked { .. }))
        {
            return;
        }
        w.meta.tick += 1;
    }
    panic!("no social act resolved in 20 ticks");
}

fn dead_partner(w: &mut World, b: usize, t: u64) -> AgentId {
    let at = w.agents[b].pos;
    let dead = w.spawn_agent(Species::Person, at);
    let di = w.agents.iter().position(|o| o.id == dead).unwrap();
    w.agents[di].alive = false;
    w.agents[b].partner = Some(dead);
    w.agents[b].former.push((dead, t, Parted::Died));
    w.agents[b].relate(dead, 0.9, 0.9, t);
    w.agents[b]
        .feelings
        .feel(F::Grief, Some(dead), 0.85, t, Some(EventId(900)));
    dead
}

fn grieving_friend(w: &mut World, p: &[usize]) -> (usize, usize) {
    let (a, b) = (p[0], p[1]);
    let (at, t) = (w.agents[b].pos, w.meta.tick);
    let dead = dead_partner(w, b, t);
    w.agents[a].dispositions.as_mut().unwrap().warmth = 0.9;
    w.agents[a].mood = 0.0;
    w.agents[a].needs.social = 0.1;
    let bid = w.agents[b].id;
    w.agents[a].relate(bid, 0.7, 0.5, t);
    w.agents[a].accounts.push(account_of(dead, at, t));
    w.agents[b].accounts.push(account_of(dead, at, t));
    (a, b)
}

#[test]
fn a_chosen_interaction_has_a_reason() {
    let (mut w, p) = camp(3171, 2);
    let (a, b) = grieving_friend(&mut w, &p);
    let (aid, bid) = (w.agents[a].id, w.agents[b].id);
    let bname = w.agents[b].name.clone();
    let grief_before = w.agents[b].feelings.of(F::Grief);

    // The Why? lens names the comfort when the talk is weighed.
    w.trace_why(Some(aid));
    decide::step(&mut w);
    let cycle = w.why.as_ref().unwrap().latest().unwrap().clone();
    assert_eq!(cycle.chosen, format!("talk with {bname}"), "{cycle:#?}");
    assert!(
        cycle
            .because
            .iter()
            .any(|b| b.starts_with(&format!("chose to comfort {bname}:"))
                && b.contains("grieving")
                && b.contains("close friends")),
        "{:?}",
        cycle.because
    );

    // Force the talk to finish and record the act.
    w.agents[a].activity = Activity::Talking {
        with: bid,
        ticks_left: 1,
    };
    w.agents[b].activity = Activity::Talking {
        with: aid,
        ticks_left: 1,
    };
    act::step(&mut w);
    let rows = interacted(&w);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (severity, by, to, interaction, because) = &rows[0];
    assert_eq!(*severity, Severity::Minor);
    assert_eq!((*by, *to, *interaction), (aid, bid, Interaction::Console));
    assert!(because.contains("grieving for "), "{because}");
    assert!(because.contains("close friends"), "{because}");
    assert_eq!(
        because.matches(';').count(),
        1,
        "top two terms only: {because}"
    );
    assert!(w.agents[b].feelings.of(F::Grief) < grief_before);

    let said = hf_sim::why::social_act_reason(&w, None, aid, bid).unwrap();
    assert_eq!(said, format!("chose to comfort {bname}: {because}"));
    let ev = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Interacted { .. }))
        .unwrap();
    let line_before = hf_sim::view::narrate::line(&w, ev);

    // Hours later, with live feelings cleared, the recorded reason reads the same (D9).
    w.agents[a].feelings.list.clear();
    w.agents[b].feelings.list.clear();
    assert_eq!(
        hf_sim::why::social_act_reason(&w, None, aid, bid).unwrap(),
        said
    );
    assert_eq!(hf_sim::view::narrate::line(&w, ev), line_before);
}

#[test]
fn a_needle_names_the_grudge_and_temperament() {
    let (mut w, p) = camp(3172, 2);
    let (a, b) = (p[0], p[1]);
    let (aid, bid) = (w.agents[a].id, w.agents[b].id);
    let bname = w.agents[b].name.clone();
    let t = w.meta.tick;
    w.agents[a].relate(bid, -0.7, 0.3, t);
    w.agents[a].feelings.feel(F::Anger, Some(bid), 0.4, t, None);
    w.agents[a].dispositions.as_mut().unwrap().warmth = 0.2;

    let choice = hf_sim::mind::interactions::choose(&w, a, b);
    assert_eq!(choice.interaction, Interaction::Needle);

    run_talk(&mut w, a, b);
    let rows = interacted(&w);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (severity, by, to, interaction, because) = &rows[0];
    assert_eq!(*severity, Severity::Minor);
    assert_eq!((*by, *to, *interaction), (aid, bid, Interaction::Needle));
    assert!(
        because.contains(&format!("grudge against {bname}")),
        "{because}"
    );
    assert!(because.contains("angry with"), "{because}");
    assert_eq!(
        hf_sim::why::social_act_reason(&w, None, aid, bid).unwrap(),
        format!("chose to needle {bname}: {because}")
    );
    assert!(w.agents[b].opinion_of(aid) < 0.0);
}

#[test]
fn old_interacted_row_without_because_invents_no_motive() {
    let (mut w, p) = camp(3173, 2);
    let (aid, bid) = (w.agents[p[0]].id, w.agents[p[1]].id);
    let bname = w.agents[p[1]].name.clone();
    let old_json = format!(
        r#"{{"Interacted":{{"a":{},"b":{},"interaction":"Console"}}}}"#,
        aid.0, bid.0
    );
    let kind: EventKind = serde_json::from_str(&old_json).unwrap();
    let EventKind::Interacted { because, .. } = &kind else {
        panic!("decoded the wrong variant: {kind:?}");
    };
    assert!(because.is_empty());

    let e = Event {
        id: EventId(950),
        tick: w.meta.tick,
        at: None,
        severity: Severity::Minor,
        kind,
    };
    w.events.pending.push(e.clone());
    let said = hf_sim::why::social_act_reason(&w, None, aid, bid).unwrap();
    assert_eq!(
        said,
        format!("chose to comfort {bname}: no recorded reason")
    );
    let line = hf_sim::view::narrate::line(&w, &e);
    assert!(line.contains("no recorded reason"), "{line}");
    assert!(!line.contains("grieving"), "{line}");
    assert!(!line.contains(": ."), "{line}");
}

#[test]
fn routine_first_of_kind_interaction_stays_minor() {
    let (mut w, p) = camp(3174, 42);
    let mut c = Chronicle::in_memory().unwrap();
    let mut rows = Vec::new();
    // Twenty first-of-kind comforts between twenty distinct pairs.
    for pair in 0..20 {
        let (a, b) = grieving_friend(&mut w, &p[2 * pair..2 * pair + 2]);
        run_talk(&mut w, a, b);
        assert!(w.agents[b].opinion_of(w.agents[a].id) >= 0.05);
        let mut comforts = 0;
        for e in w.events.pending.drain(..) {
            assert_eq!(e.severity, Severity::Minor, "{e:?}");
            if matches!(e.kind, EventKind::Interacted { .. }) {
                comforts += 1;
                rows.push(e);
            }
        }
        assert_eq!(comforts, 1, "one comfort spoken in the pair");
        w.last_events.clear();
    }
    assert_eq!(rows.len(), 20);
    c.record(&rows).unwrap();
    for pair in 0..20 {
        let bio = hf_sim::view::biography::biography(&w, &c, w.agents[p[2 * pair]].id).unwrap();
        assert!(
            bio.is_empty(),
            "routine comfort entered a biography: {bio:?}"
        );
    }

    // Ordinary friendly chat emits no Interacted rows at all: no per-tick feed spam.
    let (x, y) = (p[40], p[41]);
    w.events.pending.clear();
    run_talk(&mut w, x, y);
    assert!(interacted(&w).is_empty(), "{:?}", interacted(&w));
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Talked { .. })));
}

#[test]
fn comfort_reason_uses_only_perceived_grief() {
    let (mut w, p) = camp(3175, 3);
    let (a, b) = (p[0], p[1]);
    let (aid, bid) = (w.agents[a].id, w.agents[b].id);
    let t = w.meta.tick;
    let dead = dead_partner(&mut w, b, t);
    w.agents[a].dispositions.as_mut().unwrap().warmth = 0.9;
    w.agents[a].mood = 0.0;
    w.agents[a].relate(bid, 0.8, 0.5, t);

    // `b` grieves in secret: `a` stands beside them with no account of the death.
    let choice = hf_sim::mind::interactions::choose(&w, a, b);
    assert_ne!(choice.interaction, Interaction::Console, "{choice:?}");
    assert!(!choice.because().contains("grieving"), "{choice:?}");

    // Seeing `b` mourn at the dead one's grave is perceived, even with no account.
    let grave_pos = w.grid.surface(32, 30);
    w.graves.push(hf_sim::accounts::Grave {
        pos: grave_pos,
        dead,
        death: EventId(900),
        rite: EventId(901),
        laid: t,
        words: None,
    });
    w.agents[b].pos = grave_pos;
    w.agents[b].activity = Activity::Mourning {
        at: grave_pos,
        ticks_left: 60,
    };
    let seen = hf_sim::mind::interactions::choose(&w, a, b);
    assert_eq!(seen.interaction, Interaction::Console, "{seen:?}");
    assert!(seen.because().contains("grieving"), "{seen:?}");

    // Back on ordinary ground with hidden grief again, an account is required.
    w.agents[b].pos = w.agents[a].pos.offset(1, 0, 0);
    w.agents[b].activity = Activity::Idle;
    assert_ne!(
        hf_sim::mind::interactions::choose(&w, a, b).interaction,
        Interaction::Console
    );
    w.agents[a].accounts.push(account_of(dead, grave_pos, t));
    let told = hf_sim::mind::interactions::choose(&w, a, b);
    assert_eq!(told.interaction, Interaction::Console, "{told:?}");
    assert!(told.because().contains("grieving"), "{told:?}");
    assert_ne!(aid, bid);
}

#[test]
fn interaction_reason_comes_from_the_originating_talk_cycle() {
    let (mut w, p) = camp(3176, 2);
    let (a, b) = grieving_friend(&mut w, &p);
    let (aid, bid) = (w.agents[a].id, w.agents[b].id);
    let t = w.meta.tick;

    w.trace_why(Some(aid));
    decide::step(&mut w);
    assert!(w
        .why
        .as_ref()
        .unwrap()
        .latest()
        .unwrap()
        .interaction
        .as_ref()
        .is_some_and(|s| s.with == bid && s.interaction == Interaction::Console));

    // Mid-talk, a pressing hunger cuts in and the traced person re-decides to eat, so the
    // latest cycle is no longer the talk. The talk's own act still fires for the partner.
    w.agents[a].activity = Activity::Idle;
    w.agents[a].needs.hunger = 0.05;
    w.agents[a].activity_ticks = decide::RETHINK_TICKS + 1;
    decide::step(&mut w);
    assert_ne!(
        w.why.as_ref().unwrap().latest().unwrap().chosen,
        format!("talk with {}", w.agents[b].name)
    );

    // Force the originating speaker's act to complete now.
    w.agents[a].activity = Activity::Talking {
        with: bid,
        ticks_left: 1,
    };
    w.agents[b].activity = Activity::Talking {
        with: aid,
        ticks_left: 1,
    };
    w.meta.tick = t + 1;
    act::step(&mut w);
    let rows = interacted(&w);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (_, by, to, interaction, because) = &rows[0];
    assert_eq!((*by, *to, *interaction), (aid, bid, Interaction::Console));
    assert!(because.contains("grieving"), "{because}");
    assert!(because.contains("close friends"), "{because}");
    assert!(!because.contains("ordinary"), "{because}");
}

#[test]
fn old_interacted_row_is_answered_from_chronicle_after_reload() {
    use hf_sim::save::{decode, encode, snapshot::Snapshot};
    let (mut w, p) = camp(3177, 2);
    let (a, b) = grieving_friend(&mut w, &p);
    let (aid, bid) = (w.agents[a].id, w.agents[b].id);
    let bname = w.agents[b].name.clone();
    run_talk(&mut w, a, b);
    let rows = interacted(&w);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (_, _, _, interaction, because) = &rows[0];
    assert_eq!(*interaction, Interaction::Console);
    let expected = format!("chose to comfort {bname}: {because}");

    let mut c = Chronicle::in_memory().unwrap();
    let recorded: Vec<Event> = w.events.pending.drain(..).collect();
    c.record(&recorded).unwrap();
    w.last_events.clear();
    w.meta.tick += 5;

    // Reload the world from a snapshot with no live or last-tick events and no Why? trace.
    let mut w = decode(&encode(&Snapshot::capture(&w)).unwrap())
        .unwrap()
        .restore();
    w.ensure_nav();
    assert!(w.last_events.is_empty() && w.events.pending.is_empty());
    assert_eq!(
        hf_sim::why::social_act_reason(&w, Some(&c), aid, bid).as_deref(),
        Some(expected.as_str()),
        "the persisted Interacted row in Chronicle answers after reload"
    );

    // A pre-field row in the chronicle still says "no recorded reason", never a live re-derivation.
    let old_json = format!(
        r#"{{"Interacted":{{"a":{},"b":{},"interaction":"Console"}}}}"#,
        aid.0, bid.0
    );
    let old_kind: EventKind = serde_json::from_str(&old_json).unwrap();
    c.record(&[Event {
        id: EventId(951),
        tick: w.meta.tick,
        at: None,
        severity: Severity::Minor,
        kind: old_kind,
    }])
    .unwrap();
    assert_eq!(
        hf_sim::why::social_act_reason(&w, Some(&c), aid, bid).as_deref(),
        Some(format!("chose to comfort {bname}: no recorded reason").as_str())
    );
}

#[test]
fn recorded_motive_matches_choice_time_trace_even_if_feelings_change_mid_talk() {
    use hf_sim::systems::movement;
    let (mut w, p) = camp(3178, 2);
    let (a, b) = grieving_friend(&mut w, &p);
    let (aid, bid) = (w.agents[a].id, w.agents[b].id);
    let t = w.meta.tick;
    let far = w.agents[a].pos.offset(5, 0, 0);
    w.agents[b].pos = far;
    w.agents[b].from = far;
    w.agents[b].path.clear();
    w.agents[b].move_ticks = 0;
    w.agents[b].move_total = 0;
    w.agents[a].path.clear();
    w.agents[a].move_ticks = 0;
    w.agents[a].move_total = 0;
    w.agents[a].knowledge.note(Known::Agent(bid), far, t, 0);
    w.ensure_nav();

    // `a` weighs and chooses the comfort, then sets out on the walk.
    w.trace_why(Some(aid));
    decide::step(&mut w);
    assert!(
        matches!(&w.agents[a].activity, Activity::Going { then, .. } if matches!(**then, Activity::Talking { with, .. } if with == bid)),
        "{:?}",
        w.agents[a].activity
    );

    // Mid-walk, the grief and the account are gone and `a` is now cold-hearted, so weighing
    // again at the end of the walk would choose ordinary chat (and record no Interacted row).
    w.agents[b].feelings.list.clear();
    w.agents[a].accounts.clear();
    w.agents[a].dispositions.as_mut().unwrap().warmth = 0.1;
    let live = hf_sim::why::social_act_reason(&w, None, aid, bid).unwrap();
    assert!(live.starts_with(&format!("chose to comfort {}", w.agents[b].name)));
    assert!(live.contains("grieving for"), "{live}");

    // Walk until `Going { then: Talking }` arrives, then let `a`'s talk complete.
    for _ in 0..200 {
        w.meta.tick += 1;
        act::step(&mut w);
        movement::step(&mut w);
        if matches!(w.agents[a].activity, Activity::Talking { .. }) {
            break;
        }
    }
    assert!(
        matches!(w.agents[a].activity, Activity::Talking { .. }),
        "a never arrived: {:?}",
        w.agents[a].activity
    );
    let beside = w.agents[a].pos.offset(1, 0, 0);
    w.agents[b].pos = beside;
    w.agents[b].from = beside;
    w.agents[b].path.clear();
    w.agents[b].move_ticks = 0;
    w.agents[b].move_total = 0;
    for _ in 0..10 {
        w.events.pending.clear();
        w.last_events.clear();
        w.agents[a].activity = Activity::Talking {
            with: bid,
            ticks_left: 1,
        };
        w.agents[b].activity = Activity::Idle;
        act::step(&mut w);
        if !interacted(&w).is_empty() {
            break;
        }
        assert!(
            w.events
                .pending
                .iter()
                .any(|e| matches!(e.kind, EventKind::Quarrelled { .. })),
            "talk ended without an interaction or a quarrel: {:?}",
            w.events.pending
        );
        w.meta.tick += 1;
    }

    let rows = interacted(&w);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let (_, by, to, interaction, because) = &rows[0];
    assert_eq!((*by, *to, *interaction), (aid, bid, Interaction::Console));
    assert!(because.contains("grieving for"), "{because}");
    assert!(because.contains("close friends"), "{because}");
    assert!(!because.contains("ordinary"), "{because}");
}

/// A loss draws comfort while it is young, the longer from someone warm and close. An old one
/// does not turn every later talk into a condolence, unless the bereaved is seen weeping.
#[test]
fn an_old_loss_stops_drawing_comfort_unless_it_shows() {
    let (mut w, p) = camp(3176, 3);
    let (a, b) = grieving_friend(&mut w, &p);
    let dead = w.agents[b].partner.unwrap();
    w.agents[b].feelings.list.clear();
    let t = w.meta.tick;
    let picks = |w: &World| hf_sim::mind::interactions::choose(w, a, b).interaction;

    w.meta.tick = t + 2 * TICKS_PER_DAY;
    assert_eq!(picks(&w), Interaction::Console, "two days after");
    w.meta.tick = t + 80 * TICKS_PER_DAY;
    assert_eq!(picks(&w), Interaction::Chat, "four years after");

    let now = w.meta.tick;
    w.agents[b]
        .feelings
        .feel(F::Grief, Some(dead), 0.85, now, None);
    assert_eq!(picks(&w), Interaction::Console, "seen weeping");
}

/// What `a` can know of a loss: grief that shows, and whose kin the dead was, which neighbours
/// know and a stranger does not until told (as `accounts::knows_fellow_mourner` has it).
#[test]
fn a_trace_of_grief_or_a_strangers_tie_is_not_known() {
    let (mut w, p) = camp(3177, 4);
    let (a, b, dead) = (p[0], p[1], w.agents[p[2]].id);
    let (bid, at, t) = (w.agents[b].id, w.agents[b].pos, w.meta.tick);
    w.agents[p[2]].alive = false;
    w.agents[a].dispositions.as_mut().unwrap().warmth = 0.9;
    w.agents[a].relate(bid, 0.7, 0.5, t);
    w.agents[a].accounts.push(account_of(dead, at, t));
    let picks = |w: &World| hf_sim::mind::interactions::choose(w, a, b).interaction;

    // A friend of the dead, no kin: only what shows counts.
    let mourn = |w: &mut World, s: f32| {
        w.agents[b].feelings.list.clear();
        w.agents[b].feelings.feel(F::Grief, Some(dead), s, t, None);
    };
    mourn(&mut w, 0.1);
    assert_eq!(picks(&w), Interaction::Chat, "a trace nobody sees");
    mourn(&mut w, 0.85);
    assert_eq!(picks(&w), Interaction::Console, "weeping");

    // The dead's parent, hiding it: neighbours know whose child it was, a stranger does not.
    w.agents[b].feelings.list.clear();
    w.agents[p[2]].mother = Some(bid);
    assert_eq!(picks(&w), Interaction::Console, "a neighbour knows");
    w.agents[a].community = None;
    assert_eq!(picks(&w), Interaction::Chat, "a stranger does not");
    w.agents[a].accounts.last_mut().unwrap().teller = Some(bid);
    assert_eq!(picks(&w), Interaction::Console, "told by the bereaved");
}

/// Word that someone was carried off (#98) is an account like that of a death. Once they are home
/// there is nothing to comfort their parent for.
#[test]
fn someone_home_from_captivity_is_no_loss() {
    let (mut w, p) = camp(3178, 4);
    let (a, b, captive) = (p[0], p[1], w.agents[p[2]].id);
    let (bid, at, t) = (w.agents[b].id, w.agents[b].pos, w.meta.tick);
    w.agents[a].dispositions.as_mut().unwrap().warmth = 0.9;
    w.agents[a].relate(bid, 0.7, 0.5, t);
    w.agents[p[2]].mother = Some(bid);
    let mut word = account_of(captive, at, t);
    word.said = hf_sim::accounts::Said::Taken;
    w.agents[a].accounts.push(word);
    let picks = |w: &World| hf_sim::mind::interactions::choose(w, a, b).interaction;

    assert_eq!(picks(&w), Interaction::Chat, "home and well");
    w.agents[p[2]].alive = false;
    assert_eq!(picks(&w), Interaction::Console, "dead");
}
