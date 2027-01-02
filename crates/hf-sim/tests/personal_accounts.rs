use hf_sim::{
    agents::Species,
    events::EventKind,
    ids::TilePos,
    mind::{
        beliefs::{self as views, Beliefs, Source, Topic},
        Activity,
    },
    save::{self, snapshot::Snapshot},
    structures::StructureKind,
    systems::{beliefs, culture, flush, settlement, work},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    work::{DesignationKind, Plan, Step},
    world::{gen::GenParams, Material, Shape, Tile, TileFlags},
    World,
};
#[test]
fn one_witness_teaches_only_the_lesson_they_told() {
    let mut base = World::generate(5470, GenParams::small());
    base.flatten(2, 2, 60, 60, 1);
    base.plants.clear();
    let at = TilePos::new(17, 17, 2);
    let h = TilePos::new(37, 37, 2);
    base.meta.founding_site = h;
    let then = 30 * TICKS_PER_DAY + 13 * TICKS_PER_HOUR;
    base.meta.tick = then;
    base.rebuild_caches();
    let party = base.found_party(4);
    let [a, b, c, d] = [party[0], party[1], party[2], party[3]]
        .map(|id| base.agents.iter().position(|p| p.id == id).unwrap());
    let (sender, one, two) = (party[0], party[1], party[2]);
    let cid = base.agents[a].community.unwrap();
    for p in &mut base.agents {
        p.pos = h.offset(10, 10, 0);
        p.from = p.pos;
        p.activity = Activity::Idle;
        p.path.clear();
        p.beliefs = Beliefs::default();
        p.stories.clear();
        p.tales.clear();
        p.hearth_heard.clear();
    }
    for i in [a, b, c, d] {
        let q = &mut base.agents[i];
        assert!(q.alive && q.species == Species::Person);
        q.born = -30 * TICKS_PER_YEAR as i64;
        q.band = None;
        q.community = Some(cid);
    }
    base.agents[a].pos = at.offset(-1, 0, 0);
    base.agents[a].from = base.agents[a].pos;
    base.agents[a]
        .beliefs
        .hold(Topic::Fire, -0.55, 0.6, Source::Culture(0), then - 1);
    base.rebuild_caches();
    let mut task = settlement::make(&mut base, DesignationKind::Douse, at, 9);
    let id = task.id;
    task.work_left = 1;
    base.designations.push(task);
    base.agents[a].activity = Activity::Working {
        plan: Plan {
            designation: id,
            cursor: 0,
            label: "dousing".into(),
            steps: vec![Step::Work {
                designation: id,
                station: None,
            }],
        },
    };
    base.grid.set(
        at,
        Tile {
            material: Material::WOOD,
            shape: Shape::Floor,
            flags: TileFlags::NONE,
        },
    );
    assert!(base.ignite(at, "fixture"));
    assert!(work::run(&mut base, a));
    assert!(base.fires.is_empty());
    flush::step(&mut base);
    let cause = base
        .last_events
        .iter()
        .find(|e| matches!(e.kind,EventKind::Doused{agent,at:tile}if agent==sender && tile==at))
        .unwrap()
        .id;
    beliefs::observe(&mut base);
    let lived = base.agents[a].beliefs.get(Topic::Fire).unwrap().clone();
    assert!(lived.sources.contains(&Source::Event(cause)));
    assert!(lived.stance < 0. && lived.stance.abs() * lived.confidence > 0.2);
    for i in [b, c, d] {
        assert!(base.agents[i].beliefs.list.is_empty());
    }
    if culture::hearth_of(&base, cid).is_none() {
        base.place_structure(StructureKind::Hearth, h, Material::STONE_BLOCK, true);
    }
    let hearth = culture::hearth_of(&base, cid).unwrap();
    for (i, x) in [(a, 1), (b, -1), (c, 0)] {
        let p = &mut base.agents[i];
        p.pos = hearth.offset(x, 1, 0);
        p.from = p.pos;
        p.activity = Activity::Idle;
        if i != a {
            p.relate(sender, 2.0, 0.9, then);
            assert!(p.opinion_of(sender) > 0.8);
        }
    }
    base.agents[a].relate(one, 2., 0.9, then);
    let now = 30 * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    base.meta.tick = now;
    base.rebuild_caches();

    use views::{Account, Experience, Reception};
    let proof = Experience {
        event: cause,
        known: then,
    };
    assert_eq!(lived.supporting_experience(), Some(proof));
    assert!(lived.direct_source().is_none());
    base.agents[b]
        .beliefs
        .hold(Topic::Knowledge, -1., 0.95, Source::Culture(1), then + 1);
    let roundtrip = |w: &World| {
        save::decode(&save::encode(&Snapshot::capture(w)).unwrap())
            .unwrap()
            .restore()
    };

    for arm in [
        "first",
        "repeat",
        "dissent",
        "superseded",
        "duplicate",
        "future",
        "both_future",
    ] {
        let mut w = roundtrip(&base);
        if matches!(arm, "repeat" | "duplicate") {
            let actual = (sender, Some(Topic::Fire), then + 10);
            w.agents[b].hearth_heard.push(actual);
            if arm == "duplicate" {
                w.agents[b].hearth_heard.push(actual);
            }
        }
        if matches!(arm, "future" | "both_future") {
            let future = (sender, Some(Topic::Fire), now + 1);
            w.agents[b].hearth_heard.push(future);
            if arm == "both_future" {
                w.agents[c].hearth_heard.push(future);
            }
        }
        if arm == "dissent" {
            w.agents[b]
                .beliefs
                .hold(Topic::Fire, 1., 0.95, Source::Culture(1), then + 2);
        }
        if arm == "superseded" {
            w.agents[a]
                .beliefs
                .hold(Topic::Fire, 1., 0.95, Source::Culture(1), then + 2);
        }
        let before = w.agents[a].beliefs.clone();
        let n = w.events.pending.len();
        culture::step(&mut w);
        let events = &w.events.pending[n..];
        assert!(!events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Talked { .. })));
        assert_eq!(before, w.agents[a].beliefs);
        assert!(w.agents[d].latest_account.is_none());
        let accounts: Vec<_> = events
            .iter()
            .filter_map(|e| match &e.kind {
                EventKind::HearthTale {
                    teller,
                    listeners,
                    what,
                } if *teller == sender => Some((e.id, listeners, what)),
                _ => None,
            })
            .collect();
        if arm == "superseded" {
            assert!(accounts.iter().all(|(_, _, s)| !s.contains("came to hold")));
            assert!(w.agents[c].beliefs.list.is_empty());
            continue;
        }
        let [(event, people, words)] = accounts.as_slice() else {
            panic!("one actual teaching")
        };
        assert_eq!(people.len(), 2);
        assert!(people.contains(&one) && people.contains(&two));
        assert!(words.contains(views::phrase(Topic::Fire, lived.stance)));
        let restored = roundtrip(&w);
        for i in [b, c] {
            let q = &w.agents[i];
            assert_eq!(restored.agents[i].latest_account, q.latest_account);
            let receipt = q.latest_account.unwrap();
            assert_eq!(
                (
                    receipt.teller,
                    receipt.listener,
                    receipt.telling,
                    receipt.tick
                ),
                (sender, q.id, *event, now)
            );
            assert_eq!(
                receipt.account,
                Account::Lesson {
                    topic: Topic::Fire,
                    stance: lived.stance,
                    confidence: lived.confidence,
                    last_input: then,
                    support: proof
                }
            );
            let learned = q.beliefs.get(Topic::Fire);
            if i == b && matches!(arm, "repeat" | "duplicate") {
                assert_eq!(receipt.reception, Reception::Repeat);
                assert!(learned.is_none());
                continue;
            }
            let belief = learned.unwrap();
            assert!(belief.sources.contains(&Source::Person(sender)));
            let Reception::Considered {
                trust,
                before,
                after,
            } = receipt.reception
            else {
                panic!("first hearing")
            };
            assert_eq!(trust, 1.);
            assert_eq!(after, Some((belief.stance, belief.confidence)));
            if i == b && arm == "dissent" {
                assert_eq!(before, Some((1., 0.95)));
                assert!(belief.stance > 0.);
            } else {
                assert_eq!(before, None);
                assert!(belief.stance < 0.);
            }
        }
    }
}

#[test]
fn an_experience_must_still_support_the_position() {
    use hf_sim::ids::{AgentId, EventId};
    use views::{Experience, MAX_SOURCES};
    let topic = Topic::Fire;
    let mut held = Beliefs::default();
    let support = |b: &Beliefs| b.get(topic).unwrap().supporting_experience();
    let event = Source::Event(EventId(2));
    let proof = Some(Experience {
        event: EventId(2),
        known: 9,
    });

    held.hold(topic, -0.8, 0.6, Source::Culture(0), 4);
    held.experience(topic, -1., 0., Source::Event(EventId(0)), 6);
    assert!(held
        .get(topic)
        .unwrap()
        .sources
        .contains(&Source::Event(EventId(0))));
    assert_eq!(support(&held), None);
    held.experience(topic, 1., 0.05, Source::Event(EventId(1)), 8);
    assert!(held.lean(topic) < 0.);
    assert_eq!(support(&held), None);
    held.experience(topic, -1., 0.4, event, 9);
    assert_eq!(support(&held), proof);
    assert_eq!(held.get(topic).unwrap().direct_source(), None);
    held.hear(topic, -1., AgentId(7), 0.8, 10);
    assert_eq!(support(&held), proof);

    let mut encoded = serde_json::to_value(&held).unwrap();
    assert_eq!(
        support(&serde_json::from_value(encoded.clone()).unwrap()),
        proof
    );
    assert!(encoded["list"][0]["revision"]
        .as_object_mut()
        .unwrap()
        .remove("support")
        .is_some());
    assert_eq!(
        support(&serde_json::from_value(encoded.clone()).unwrap()),
        None
    );
    assert!(encoded["list"][0]
        .as_object_mut()
        .unwrap()
        .remove("revision")
        .is_some());
    let mut old: Beliefs = serde_json::from_value(encoded).unwrap();
    old.hear(topic, -1., AgentId(5), 1., 11);
    assert_eq!(support(&old), None);

    let mut replaced = held.clone();
    replaced.hold(topic, -0.8, 1., Source::Culture(1), 11);
    replaced.hear(topic, -1., AgentId(8), 1., 12);
    assert!(replaced.get(topic).unwrap().sources.contains(&event));
    assert_eq!(support(&replaced), None);

    let mut lost = held.clone();
    for i in 0..MAX_SOURCES {
        lost.hear(topic, -1., AgentId(12 + i as u32), 0.8, 11 + i as u64);
    }
    assert!(!lost.get(topic).unwrap().sources.contains(&event));
    assert_eq!(support(&lost), None);

    let mut direct = Beliefs::default();
    direct.hold(topic, -0.01, 0.1, event, 9);
    assert_eq!(support(&direct), proof);
    direct.hear(topic, 1., AgentId(7), 1., 11);
    assert!(direct.lean(topic) > 0.);
    direct.hear(topic, -1., AgentId(8), 1., 12);
    assert!(direct.lean(topic) < 0.);
    assert!(direct.get(topic).unwrap().sources.contains(&event));
    assert_eq!(support(&direct), None);
}
