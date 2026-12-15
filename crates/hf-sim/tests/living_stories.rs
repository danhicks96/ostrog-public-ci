//! Inputs here exercise the read model. The final test runs the actual settlement.
use hf_sim::{
    agents::Species,
    chronicle::Chronicle,
    digest::digest,
    events::{
        Event, EventKind as K,
        Severity::{self, Minor, Notable, Trace},
    },
    ids::{AgentId, EventId, TilePos},
    save,
    time::TICKS_PER_DAY,
    view::{known, stories, summary},
    Session, World,
};

fn world() -> (World, [AgentId; 3]) {
    let mut w = World::opening_world(6);
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !known::is_unfound(&w, a.id))
        .take(3)
        .map(|a| a.id)
        .collect();
    w.meta.tick += 100;
    (w, ids.try_into().unwrap())
}

fn record(w: &World, input: Vec<(u64, Severity, K)>) -> Chronicle {
    let mut c = Chronicle::in_memory().unwrap();
    let rows: Vec<_> = input
        .into_iter()
        .enumerate()
        .map(|(i, (offset, severity, kind))| Event {
            id: EventId(100 + i as u32),
            tick: w.tick() - 100 + offset,
            at: None,
            severity,
            kind,
        })
        .collect();
    c.record(&rows).unwrap();
    c
}

fn view(w: &World, c: &Chronicle, person: Option<AgentId>, back: u64) -> summary::ViewerCard {
    summary::catch_up_for_viewer(
        w,
        c,
        (w.tick() - back) as i64,
        w.tick() as i64,
        person,
        &Default::default(),
    )
    .unwrap()
}
fn ill(agent: AgentId) -> K {
    K::FellIll {
        agent,
        what: "a fever".into(),
    }
}
fn well(agent: AgentId) -> K {
    K::Recovered {
        agent,
        what: "a fever".into(),
    }
}
fn heard(teller: AgentId, listener: AgentId, version: &str) -> K {
    K::TaleTold {
        teller,
        listener,
        version: version.into(),
        changed: false,
    }
}
fn hearth(teller: AgentId, listener: AgentId, version: &str) -> K {
    K::HearthTale {
        teller,
        listeners: vec![listener],
        what: format!("the tale that {version}"),
    }
}

#[test]
fn an_inhabitants_guess_can_travel_without_becoming_world_truth() {
    let (w, [a, b, d]) = world();
    let c = record(
        &w,
        vec![
            (50, Notable, hearth(b, d, "the mill sank")),
            (
                10,
                Notable,
                K::RuinWondered {
                    agent: a,
                    site: "Reed".into(),
                    guess: "the mill sank".into(),
                },
            ),
            (20, Minor, heard(a, b, "the mill sank")),
        ],
    );
    let v = view(&w, &c, Some(b), 60);
    let s = v.story.as_ref().unwrap();
    assert_eq!(s.title, "A tale travels");
    assert_eq!(
        s.beats.iter().map(|b| b.history_id).collect::<Vec<_>>(),
        [2, 3, 1]
    );
    assert!(s.beats[0].line.contains("perhaps"));
    assert_eq!(v.bbcode().matches("By the hearth").count(), 1);
    assert!(v.card.details.is_empty());
    assert!(v.card.has_news);
    assert!(
        view(&w, &c, None, 50).story.is_none(),
        "prior context alone cannot reopen a quiet card"
    );
    assert_eq!(
        stories::for_person(&w, &c, d).unwrap(),
        vec![stories::for_person(&w, &c, a).unwrap().remove(0)]
    );
}

#[test]
fn no_transfer_from_a_lookalike_a_different_claim_a_hidden_listener_or_a_future_row() {
    let (mut w, [a, b, d]) = world();
    for x in &mut w.agents {
        x.name = "Ash".into();
    }
    let lost = known::unfound(&w)[0];
    for (tick, sev, first) in [
        (1, Minor, heard(a, d, "rain")),
        (1, Minor, heard(a, b, "snow")),
        (1, Minor, heard(lost, b, "rain")),
        (1, Trace, heard(a, b, "rain")),
        (30, Minor, heard(a, b, "rain")),
        (101, Minor, heard(a, b, "rain")),
    ] {
        let c = record(
            &w,
            vec![(tick, sev, first), (30, Notable, hearth(b, d, "rain"))],
        );
        assert!(stories::for_person(&w, &c, b).unwrap().is_empty());
        assert!(view(&w, &c, None, 100).story.is_none());
    }
    let c = record(
        &w,
        vec![
            (10, Minor, heard(a, b, "rain")),
            (30, Notable, hearth(b, lost, "rain")),
        ],
    );
    assert!(stories::for_person(&w, &c, lost).unwrap().is_empty());
    assert!(!view(&w, &c, Some(b), 100).card.has_news);
}

#[test]
fn skill_needs_the_same_learner_as_source_and_the_same_craft() {
    let (w, [a, b, d]) = world();
    for (from, technique, expected) in [
        (b, "weaving", true),
        (a, "weaving", false),
        (b, "dyeing", false),
    ] {
        let c = record(
            &w,
            vec![
                (
                    10,
                    Notable,
                    K::Taught {
                        teacher: a,
                        pupil: b,
                        craft: "weaving".into(),
                    },
                ),
                (
                    20,
                    Notable,
                    K::LearnedByWatching {
                        agent: d,
                        from,
                        technique: technique.into(),
                    },
                ),
            ],
        );
        let v = view(&w, &c, None, 100);
        assert_eq!(v.story.is_some(), expected);
        assert_eq!(v.bbcode().matches("at the bench").count(), 1);
        assert_eq!(v.bbcode().matches("picked up").count(), 1);
        if expected {
            assert_eq!(v.story.unwrap().title, "A skill passes on");
        }
    }
}

#[test]
fn care_has_a_chronology_but_does_not_establish_a_cure() {
    let (w, [patient, healer, other]) = world();
    let c = record(
        &w,
        vec![
            (10, Notable, ill(patient)),
            (20, Notable, K::Tended { healer, patient }),
            (40, Notable, well(patient)),
            (
                50,
                Notable,
                K::Died {
                    agent: other,
                    cause: "a fall".into(),
                },
            ),
        ],
    );
    let before = digest(&w);
    let v = view(&w, &c, Some(patient), 100);
    let text = v.bbcode();
    assert_eq!(v.story.unwrap().beats.len(), 3);
    assert_eq!(text.matches("tended").count(), 1);
    assert!(text.contains("a fall") && !text.contains("cured") && !text.contains("because"));
    assert!(v.card.details.is_empty());
    assert_eq!(before, digest(&w));
    assert_eq!(c.count().unwrap(), 4);
    assert_eq!(stories::for_person(&w, &c, healer).unwrap().len(), 1);
    assert!(stories::for_person(&w, &c, other).unwrap().is_empty());
}

#[test]
fn recovery_closes_the_episode_and_different_patients_stay_separate() {
    let (w, [patient, healer, other]) = world();
    let c = record(
        &w,
        vec![
            (10, Notable, ill(patient)),
            (15, Notable, well(patient)),
            (30, Notable, ill(other)),
            (45, Notable, K::Tended { healer, patient }),
        ],
    );
    assert!(stories::for_person(&w, &c, healer).unwrap().is_empty());
    assert!(view(&w, &c, None, 60).story.is_none());
}

#[test]
fn treatment_does_not_explain_an_unrelated_healed_limb() {
    let (w, [agent, _, _]) = world();
    let c = record(
        &w,
        vec![
            (
                10,
                Notable,
                K::Wounded {
                    agent,
                    part: "arm".into(),
                    kind: "cut".into(),
                    cause: "a fall".into(),
                },
            ),
            (
                20,
                Minor,
                K::Healed {
                    agent,
                    part: "leg".into(),
                },
            ),
            (
                30,
                Minor,
                K::Healed {
                    agent,
                    part: "arm".into(),
                },
            ),
            (
                40,
                Minor,
                K::Healed {
                    agent,
                    part: "arm".into(),
                },
            ),
        ],
    );
    let s = stories::for_person(&w, &c, agent).unwrap();
    assert_eq!(s.len(), 1);
    assert_eq!(s[0].beats[1].history_id, 3);
    assert!(view(&w, &c, None, 80).story.is_none());
}

#[test]
fn an_accusation_is_not_a_conviction() {
    let (w, [by, of, judge]) = world();
    let c = record(
        &w,
        vec![
            (
                1,
                Notable,
                K::Accused {
                    by,
                    of,
                    what: "taking food".into(),
                },
            ),
            (
                2,
                Notable,
                K::Accused {
                    by,
                    of,
                    what: "a quarrel".into(),
                },
            ),
            (
                3,
                Notable,
                K::Judged {
                    judge,
                    of,
                    what: "taking food".into(),
                    verdict: "to make amends".into(),
                    wrongly: true,
                },
            ),
        ],
    );
    let s = stories::for_person(&w, &c, judge).unwrap();
    assert_eq!(s[0].beats[0].history_id, 1);
    assert!(s[0].beats[1].line.contains("wrongly"));
}

#[test]
fn cause_ids_are_not_history_ids_and_unseen_or_missing_causes_end_the_chain() {
    let (w, [agent, _, _]) = world();
    let at = TilePos::new(1, 2, 3);
    for (id, expected) in [(100, true), (1, false), (101, false), (999, false)] {
        let c = record(
            &w,
            vec![
                (
                    10,
                    Notable,
                    K::VerminBite {
                        agent,
                        at,
                        cause: EventId(99),
                    },
                ),
                (
                    11,
                    Notable,
                    K::Festered {
                        agent,
                        cause: EventId(id),
                    },
                ),
            ],
        );
        let v = view(&w, &c, None, 100);
        assert_eq!(v.story.is_some(), expected);
        if let Some(s) = v.story {
            assert_eq!(s.title, "Cause and consequence");
            assert_eq!(s.beats[0].event_id, EventId(100));
        }
    }
    let c = record(
        &w,
        vec![
            (
                10,
                Notable,
                K::VerminBite {
                    agent: known::unfound(&w)[0],
                    at,
                    cause: EventId(99),
                },
            ),
            (
                11,
                Notable,
                K::Festered {
                    agent,
                    cause: EventId(100),
                },
            ),
        ],
    );
    assert!(view(&w, &c, None, 100).story.is_none());
}

#[test]
fn no_stale_context_or_resurrection_of_folded_rows() {
    let (mut w, [patient, healer, other]) = world();
    let c = record(
        &w,
        vec![
            (10, Notable, ill(patient)),
            (20, Notable, K::Tended { healer, patient }),
            (
                30,
                Notable,
                K::Tended {
                    healer,
                    patient: other,
                },
            ),
            (
                40,
                Notable,
                K::Tended {
                    healer,
                    patient: other,
                },
            ),
            (
                50,
                Notable,
                K::Tended {
                    healer,
                    patient: other,
                },
            ),
        ],
    );
    assert!(view(&w, &c, None, 100).story.is_none());
    w.meta.tick += 3 * TICKS_PER_DAY;
    assert!(stories::for_person(&w, &c, patient).unwrap().is_empty());
}

#[test]
fn a_real_opening_replays_the_same_stories_after_a_save_without_changing_the_world() {
    let mut setup = hf_sim::setup::WorldSetup::new(6);
    setup.premise = hf_sim::crossing::Premise::MissingSeven;
    setup.lifepaths = true;
    setup.ancient_years = 5000;
    let mut s = Session::new(World::from_setup(&setup), Chronicle::in_memory().unwrap());
    s.write_pending().unwrap();
    s.run(3 * TICKS_PER_DAY).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("watch.hfsave");
    save::write(&s.world, &mut s.chronicle, &path).unwrap();
    let (loaded, c) = save::read(&path).unwrap();
    let before = (digest(&s.world), s.chronicle.count().unwrap());
    let mut count = 0;
    for a in &s.world.agents {
        if a.species != Species::Person || known::is_unfound(&s.world, a.id) {
            continue;
        }
        let threads = stories::for_person(&s.world, &s.chronicle, a.id).unwrap();
        assert_eq!(threads, stories::for_person(&loaded, &c, a.id).unwrap());
        let mut seen = std::collections::BTreeSet::new();
        assert!(threads.len() <= 2);
        for story in threads {
            count += 1;
            assert!((2..=3).contains(&story.beats.len()));
            assert!(story.beats.windows(2).all(|b| b[0].tick <= b[1].tick));
            for b in story.beats {
                assert!(seen.insert(b.history_id));
                let (id, tick, detail) = s.chronicle.row(b.event_id).unwrap().unwrap();
                assert_eq!((b.history_id, b.tick), (id, tick));
                let event = hf_sim::view::history::event_from_row(id, tick, &detail).unwrap();
                assert!(known::told(&s.world, &event));
                assert_eq!(b.line, hf_sim::view::narrate::line(&s.world, &event));
            }
        }
    }
    assert!(
        count > 0,
        "a live settlement must exercise at least one path"
    );
    assert_eq!(before, (digest(&s.world), s.chronicle.count().unwrap()));
    let mut control = Session::new(loaded, c);
    s.run(1200).unwrap();
    control.run(1200).unwrap();
    assert_eq!(digest(&s.world), digest(&control.world));
    assert_eq!(
        s.chronicle.count().unwrap(),
        control.chronicle.count().unwrap()
    );
}

#[test]
fn taking_part_comes_before_an_audience_seat_even_for_a_favourite() {
    let (w, [a, b, d]) = world();
    let c = record(
        &w,
        vec![
            (
                10,
                Notable,
                K::Taught {
                    teacher: b,
                    pupil: a,
                    craft: "pottery".into(),
                },
            ),
            (
                20,
                Notable,
                K::LearnedByWatching {
                    agent: d,
                    from: a,
                    technique: "pottery".into(),
                },
            ),
            (30, Minor, heard(d, b, "the mill sank")),
            (40, Notable, hearth(b, a, "the mill sank")),
        ],
    );
    let stories = stories::for_person(&w, &c, a).unwrap();
    assert_eq!(stories.len(), 2);
    assert_eq!(stories[0].title, "A skill passes on");
    assert_eq!(stories[1].title, "A tale travels");
    let fav = summary::catch_up_for_viewer(
        &w,
        &c,
        w.tick() as i64 - 100,
        w.tick() as i64,
        None,
        &[a].into(),
    )
    .unwrap();
    assert_eq!(fav.story.as_ref(), Some(&stories[0]));
    assert_eq!(fav.bbcode().matches("By the hearth").count(), 1);
}
