//! What two people can tell one another at the start of a conversation.
use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::mind::beliefs::{Beliefs, Source, Topic};
use hf_sim::mind::Activity;
use hf_sim::save::{self, snapshot::Snapshot};
use hf_sim::systems::{act, beliefs::share};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn pair() -> (World, usize, usize) {
    let mut w = World::generate(5470, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let place = hf_sim::ids::TilePos::new(20, 20, 2);
    w.meta.founding_site = place;
    let now = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR + 66;
    w.meta.tick = now;
    w.rebuild_caches();
    let party = w.found_party(3);
    let [i, j] = [party[0], party[1]].map(|id| w.agents.iter().position(|a| a.id == id).unwrap());
    for (k, other) in [(i, party[1]), (j, party[0])] {
        let a = &mut w.agents[k];
        assert!(a.alive && a.species == Species::Person && a.of_age(now));
        a.pos = place;
        a.from = place;
        a.path.clear();
        a.activity = Activity::Talking {
            with: other,
            ticks_left: 1,
        };
        a.beliefs = Beliefs::default();
        a.relate(other, 2.0, 0.9, now);
        assert!(a.opinion_of(other) >= 0.9);
    }
    w.rebuild_caches();
    (w, i, j)
}

#[test]
fn a_conversation_uses_two_prior_views_in_either_order() {
    let (base, i, j) = pair();
    for (a, b, agree) in [(i, j, false), (j, i, false), (i, j, true)] {
        let mut w = base.clone();
        let now = w.meta.tick;
        let topic = Topic::Merriment;
        w.agents[a]
            .beliefs
            .hold(topic, 1., 0.65, Source::Culture(0), now - 5);
        if agree {
            w.agents[b]
                .beliefs
                .hold(topic, 0.8, 0.7, Source::Culture(1), now - 4);
        }
        let original = w.agents[a].beliefs.get(topic).unwrap().clone();
        let (aid, bid) = (w.agents[a].id, w.agents[b].id);
        let start = w.events.pending.len();
        act::step(&mut w);
        assert_eq!(w.events.pending[start..].iter().filter(|e| {
            matches!(e.kind, EventKind::Talked { a,b,.. } if (a,b)==(aid,bid) || (a,b)==(bid,aid))
        }).count(),1);
        let heard = w.agents[b].beliefs.get(topic).unwrap();
        assert!(heard.sources.contains(&Source::Person(aid)));
        let after = w.agents[a].beliefs.get(topic).unwrap();
        if agree {
            assert!(after.confidence > original.confidence);
            assert!(after.sources.contains(&Source::Person(bid)));
        } else {
            assert_eq!(after, &original);
        }
    }
}

#[test]
fn another_topic_can_be_said_instead_of_sending_a_claim_back() {
    let (mut w, i, j) = pair();
    let now = w.meta.tick;
    let topic = Topic::Merriment;
    w.agents[i]
        .beliefs
        .hold(topic, 1., 0.65, Source::Culture(0), now - 5);
    let prior = w.agents[i].beliefs.get(topic).unwrap().clone();
    share(&mut w, j, i, now);
    let learned = w.agents[j].beliefs.get(topic).unwrap();
    assert_eq!(learned.sources, vec![Source::Person(w.agents[i].id)]);
    assert!(learned.stance * learned.confidence > 0.205);
    w.agents[j]
        .beliefs
        .hold(Topic::Fire, -1., 0.205, Source::Culture(1), now);
    let mut restored = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
        .unwrap()
        .restore();
    for world in [&mut w, &mut restored] {
        world.meta.tick = now + 1;
        share(world, j, i, now + 1);
        assert_eq!(world.agents[i].beliefs.get(topic).unwrap(), &prior);
        let alternative = world.agents[i].beliefs.get(Topic::Fire).unwrap();
        assert!(alternative.stance < 0.);
        assert_eq!(
            alternative.sources,
            vec![Source::Person(world.agents[j].id)]
        );
    }
    assert_eq!(
        hf_sim::digest::digest(&w),
        hf_sim::digest::digest(&restored)
    );
}

#[test]
fn a_foreign_or_late_claim_is_not_needed_for_an_honest_reply() {
    let (mut w, i, j) = pair();
    let now = w.meta.tick;
    let a = w.agents[i].id;
    // Even a losing view dated after the contact invalidates this speaker's frame.
    w.agents[i]
        .beliefs
        .hold(Topic::Fire, -1., 0.9, Source::Culture(0), now);
    w.agents[i]
        .beliefs
        .hold(Topic::Drink, 1., 0.1, Source::Culture(0), now + 1);
    w.agents[j]
        .beliefs
        .hold(Topic::Trust, 1., 0.4, Source::Culture(1), now);
    share(&mut w, i, j, now);
    assert!(w.agents[j].beliefs.get(Topic::Fire).is_none());
    assert!(w.agents[i].beliefs.get(Topic::Trust).is_some());
    // Retaining an older unrelated source cannot turn the listener's direct
    // contribution into independent evidence.
    w.agents[i].beliefs = Beliefs::default();
    w.agents[j]
        .beliefs
        .hold(Topic::Trust, 1., 0.8, Source::Person(a), now);
    share(&mut w, j, i, now);
    assert!(w.agents[i].beliefs.get(Topic::Trust).is_none());
}

#[test]
fn all_canonical_topics_participate_on_the_exact_boundary() {
    let (mut w, i, j) = pair();
    let now = w.meta.tick;
    for topic in Topic::every() {
        w.agents[i]
            .beliefs
            .hold(topic, -1., 0.2, Source::Culture(0), now);
    }
    w.agents[i].beliefs.list.reverse();
    share(&mut w, i, j, now);
    assert_eq!(w.agents[j].beliefs.list.len(), 1);
    let heard = &w.agents[j].beliefs.list[0];
    assert_eq!(heard.topic, Topic::Hospitality);
    assert!(heard.stance < 0.);
}

#[test]
fn confidence_can_change_which_of_two_eligible_views_is_heard() {
    let (base, i, j) = pair();
    let now = base.meta.tick;
    let speaker = base.agents[i].id;
    let listener = base.agents[j].id;
    for (confidence, expected) in [(0.8, Topic::Fire), (0.3, Topic::Drink)] {
        for reverse in [false, true] {
            let mut w = base.clone();
            let views = &mut w.agents[i].beliefs;
            views.hold(Topic::Merriment, 1.0, 0.1, Source::Culture(0), now - 3);
            views.hold(Topic::Drink, 0.8, 0.5, Source::Culture(0), now - 2);
            views.hold(Topic::Fire, -0.9, confidence, Source::Culture(0), now - 1);
            if reverse {
                views.list.reverse();
            }
            let prior = views.clone();
            let start = w.events.pending.len();
            act::step(&mut w);
            let count = w.events.pending[start..]
                .iter()
                .filter(|e| {
                    matches!(e.kind, EventKind::Talked { a, b, .. }
                    if (a,b)==(speaker,listener) || (a,b)==(listener,speaker))
                })
                .count();
            assert_eq!(count, 1);
            assert_eq!(w.agents[i].beliefs, prior);
            let heard = &w.agents[j].beliefs.list;
            assert_eq!(heard.len(), 1);
            assert_eq!(heard[0].topic, expected);
            assert_eq!(heard[0].stance < 0., expected == Topic::Fire);
            assert_eq!(heard[0].sources, vec![Source::Person(speaker)]);
        }
    }
}
