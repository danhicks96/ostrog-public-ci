//! Lived pasts (design-organic.md section 1, decision D18): adults arrive having lived, their
//! lives are recorded history before the arrival, and the same upbringing can send siblings
//! opposite ways.

use hf_sim::agents::Species;
use hf_sim::chronicle::Chronicle;
use hf_sim::events::EventKind;
use hf_sim::opening::{identity, PARTY};
use hf_sim::past::{self, Formative, Topic};
use hf_sim::world::gen::GenParams;
use hf_sim::{Session, World};

#[test]
fn past_is_recorded_history() {
    let w = World::opening_world(7);
    let epoch = w.meta.epoch;
    assert!(epoch > 0, "an opening world starts at its arrival");
    assert_eq!(
        w.meta.tick,
        epoch + 7 * hf_sim::time::TICKS_PER_HOUR,
        "they step through at seven"
    );
    let mut s = Session::new(w, Chronicle::in_memory().unwrap());
    s.step().unwrap();
    let rows = s.chronicle.counts_between(0, epoch).unwrap();
    let lived: i64 = rows
        .iter()
        .filter(|(k, _)| k == "lived")
        .map(|(_, n)| *n)
        .sum();
    // Before the arrival: the survivors' own lives, the valley's past (deep.rs) and the wider
    // world's (realm/, M3). Nothing else is recorded there.
    let others: i64 = rows
        .iter()
        .filter(|(k, _)| k != "lived" && !k.starts_with("old_") && !k.starts_with("realm_"))
        .map(|(_, n)| *n)
        .sum();
    assert!(lived > PARTY as i64 * 3, "ten lives leave rows: {lived}");
    assert_eq!(
        others, 0,
        "nothing but lives and the valley's past before the arrival"
    );
    // Every person standing in the world carries their own past, as row ids, and each one is
    // a real row that narrates back to a line about them.
    let w = &s.world;
    for a in w.agents.iter().filter(|a| a.species == Species::Person) {
        assert!(!a.past.is_empty(), "{} arrived with no past", a.name);
        assert!(!a.home.is_empty());
        for id in &a.past {
            let row = s.chronicle.row(*id).unwrap();
            let (hid, tick, detail) = row.expect("the past is in the chronicle");
            assert!(
                tick < epoch,
                "{} remembers something after the arrival",
                a.name
            );
            let e = hf_sim::view::history::event_from_row(hid, tick, &detail).unwrap();
            match &e.kind {
                EventKind::Lived { name, .. } => assert_eq!(name, &a.name),
                k => panic!("a past row that is not a life: {k:?}"),
            }
            let line = hf_sim::view::narrate::line(w, &e);
            assert!(line.contains(&a.name), "the line names them: {line}");
            assert!(line.contains("before the arrival") || line.starts_with("At the portal"));
        }
    }
}

#[test]
fn ages_match_the_lives_they_lived() {
    for seed in 0..20 {
        let w = World::opening_world(seed);
        for a in w.agents.iter().filter(|a| a.species == Species::Person) {
            assert!(a.born >= 0, "born before the world's clock");
            let age = a.age_years(w.meta.tick) as u32;
            assert!((16..=50).contains(&age), "{} is {age}", a.name);
        }
    }
}

/// The reference case: two children of a parent who drank. Over many villages, some pairs of
/// siblings answer the same way and some opposite ways; neither outcome is fixed.
#[test]
fn siblings_diverge() {
    let mut pairs = 0;
    let mut opposite = 0;
    for seed in 0..400u64 {
        let hs = past::households(seed);
        let lives: Vec<_> = (0..PARTY as u8)
            .map(|i| past::life(seed, i, 0, &identity(seed, i, 0).traits))
            .collect();
        for i in 0..PARTY {
            for j in i + 1..PARTY {
                if hs[i] != hs[j] {
                    continue;
                }
                let drank_i = lives[i]
                    .events
                    .iter()
                    .any(|e| matches!(e.what, Formative::ParentDrank { .. }));
                if !drank_i {
                    continue;
                }
                if let (Some(a), Some(b)) =
                    (lives[i].stance(Topic::Drink), lives[j].stance(Topic::Drink))
                {
                    pairs += 1;
                    if (a < 0.0) != (b < 0.0) {
                        opposite += 1;
                    }
                }
            }
        }
    }
    assert!(
        pairs >= 30,
        "enough sibling pairs grew up with drink: {pairs}"
    );
    let share = opposite as f32 / pairs as f32;
    assert!(
        (0.15..=0.85).contains(&share),
        "siblings sometimes go opposite ways, not always: {opposite} of {pairs}"
    );
}

/// Someone who showed them another way (a kind elder) makes rejecting a parent's drinking more
/// likely, and never certain.
#[test]
fn past_shapes_but_does_not_decide() {
    let (mut with_n, mut with_reject, mut without_n, mut without_reject) = (0, 0, 0, 0);
    for seed in 0..600u64 {
        for i in 0..PARTY as u8 {
            let l = past::life(seed, i, 0, &identity(seed, i, 0).traits);
            let Some(s) = l.stance(Topic::Drink) else {
                continue;
            };
            let elder = l
                .events
                .iter()
                .any(|e| matches!(e.what, Formative::KindElder { .. }));
            if elder {
                with_n += 1;
                with_reject += (s < 0.0) as i32;
            } else {
                without_n += 1;
                without_reject += (s < 0.0) as i32;
            }
        }
    }
    let a = with_reject as f32 / with_n.max(1) as f32;
    let b = without_reject as f32 / without_n.max(1) as f32;
    assert!(with_n > 50 && without_n > 50, "{with_n} {without_n}");
    assert!(
        a > b + 0.1,
        "a counter-model shifts the answer: {a:.2} vs {b:.2}"
    );
    assert!(
        a < 0.97 && b > 0.03,
        "but never decides it: {a:.2} vs {b:.2}"
    );
}

#[test]
fn rerolling_keeps_the_family() {
    let seed = 11;
    let hs = past::households(seed);
    for i in 0..PARTY as u8 {
        let a = past::life(seed, i, 0, &identity(seed, i, 0).traits);
        let b = past::life(seed, i, 3, &identity(seed, i, 3).traits);
        assert_eq!(a.household, hs[i as usize]);
        assert_eq!(
            b.household, a.household,
            "a reroll is a different sibling, same house"
        );
        assert_eq!(a.home, b.home, "and the same village");
    }
}

#[test]
fn epoch_zero_unchanged() {
    let w = World::generate(3, GenParams::small());
    assert_eq!(w.meta.epoch, 0);
    assert_eq!(w.meta.tick, 0);
    assert_eq!(w.since_arrival(), 0);
    assert!(w.agents.iter().all(|a| a.past.is_empty()));
}

#[test]
fn the_calendar_counts_from_the_arrival() {
    let w = World::opening_world(5);
    let c = w.calendar();
    assert_eq!(c.year, 0, "the first year here is year 1");
    assert_eq!(c.day_of_year, 0);
}

fn namesakes(reroll: u32) -> World {
    // Slots 1 and 2 are siblings who both answer to Corric on the first roll.
    let mut setup = hf_sim::setup::WorldSetup::new(72);
    setup.history_years = 0;
    setup.realm_years = 0;
    setup.chosen = [1, 2, 0];
    setup.rerolls[2] = reroll;
    let w = World::from_setup(&setup);
    let family = past::households(72);
    assert_eq!(family[1], family[2]);
    assert_eq!(w.agents[0].name == w.agents[1].name, reroll == 0);
    assert_ne!(w.agents[0].id, w.agents[1].id);
    for i in 0..2 {
        assert_eq!(w.agents[i].past, w.survivor_pool[i + 1].past_events);
        assert!(!w.agents[i].past.is_empty());
    }
    w
}

#[test]
fn namesakes_keep_each_other_as_siblings() {
    for roll in [1, 0] {
        let w = namesakes(roll);
        for i in 0..2 {
            let a = &w.agents[i];
            assert!(a.relationships.contains_key(&w.agents[1 - i].id));
            assert!(!a.relationships.contains_key(&a.id));
        }
    }
}

#[test]
fn namesakes_recall_their_own_recorded_events_after_reload() {
    use hf_sim::save::{self, snapshot::Snapshot};
    let w = namesakes(0);
    let restored = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
        .unwrap()
        .restore();
    for (i, slot) in [(0, 1), (1, 2)] {
        let a = &w.agents[i];
        let recorded: Vec<_> = a
            .past
            .iter()
            .map(|&id| {
                let e = w.events.pending.iter().find(|e| e.id == id).unwrap();
                let EventKind::Lived {
                    slot: actual, what, ..
                } = &e.kind
                else {
                    panic!("missing past")
                };
                assert_eq!(*actual, slot);
                (id, what.clone())
            })
            .collect();
        assert_eq!(hf_sim::opening::formatives(&restored, a.id), recorded);
    }
}

#[test]
fn namesakes_need_an_unambiguous_past() {
    let mut w = namesakes(1);
    let id = w.agents[1].id;
    assert!(!hf_sim::opening::formatives(&w, id).is_empty());
    // An old record without evidence, and then two slots claiming the same events.
    let events = std::mem::take(&mut w.survivor_pool[2].past_events);
    assert!(hf_sim::opening::formatives(&w, id).is_empty());
    w.survivor_pool[2].past_events = events.clone();
    w.survivor_pool[1].past_events = events;
    assert!(hf_sim::opening::formatives(&w, id).is_empty());
}

#[test]
fn every_gift_uses_its_own_founders_record() {
    use hf_sim::rng::{purpose, stream};
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    use rand::Rng;
    for roll in [1, 0] {
        let mut w = namesakes(roll);
        let owners = [1, 2, 0].map(|slot: u8| {
            let person = w
                .agents
                .iter()
                .find(|a| a.past == w.survivor_pool[slot as usize].past_events)
                .unwrap();
            let makers = w
                .events
                .pending
                .iter()
                .filter_map(|e| match &e.kind {
                    EventKind::Lived {
                        slot: actual, what, ..
                    } if *actual == slot && person.past.contains(&e.id) => match what {
                        Formative::Apprenticed { master, .. } => Some(master.clone()),
                        Formative::Married { partner } => Some(partner.clone()),
                        Formative::LeftBehind { who } => Some(who.clone()),
                        Formative::KindElder { elder } => Some(elder.clone()),
                        _ => None,
                    },
                    _ => None,
                })
                .collect::<Vec<_>>();
            (person.id, makers)
        });
        assert_eq!(owners[1].1.len(), roll as usize);
        assert!(owners
            .iter()
            .zip(&w.agents)
            .all(|((owner, _), p)| *owner == p.id));
        assert_eq!(
            w.agents
                .iter()
                .filter(|p| p.alive
                    && p.community.is_some()
                    && p.species == hf_sim::agents::Species::Person)
                .count(),
            3
        );
        assert!(hf_sim::thin::stone(&w).is_some());
        w.thin.woke = Some(w.meta.tick);
        w.thin.strength = 1.0;
        let first = w.meta.tick / TICKS_PER_DAY + 1;
        assert_eq!(first, 741);
        let mut opportunities = [0; 3];
        let mut delivered = [0; 3];
        for day in first..first + 128 {
            let tick = day * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
            w.meta.tick = tick;
            let cut = w.events.pending.len();
            hf_sim::thin::step(&mut w);
            assert_eq!(w.thin.strength, 1.0);
            let now = w.events.pending[cut..]
                .iter()
                .filter_map(|e| match &e.kind {
                    EventKind::ThingFromHome { item, maker, .. } => {
                        assert_eq!(e.tick, tick);
                        let mut receipts = w.thin.from_home.iter().filter(|r| r.0 == *item);
                        let row = receipts.next().unwrap();
                        assert!(receipts.next().is_none());
                        assert_eq!(&row.2, maker);
                        let mut items = w.items.iter().filter(|it| it.id == *item);
                        let it = items.next().unwrap();
                        assert!(items.next().is_none());
                        assert_eq!(it.count, 1);
                        assert!(
                            matches!(it.place,hf_sim::items::ItemPlace::Ground(p) if Some(p)==e.at)
                        );
                        Some((row.1, maker.clone()))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            // Ask which person had an opportunity independently of the
            // resulting event, including a day when no maker exists.
            let mut gate = stream(72, &[purpose::THIN_HOME, tick]);
            if !gate.gen_bool(0.3_f32 as f64) {
                assert!(now.is_empty(), "unscheduled gift on day {day}");
                continue;
            }
            let index = gate.gen_range(0..owners.len());
            let (owner, makers) = &owners[index];
            opportunities[index] += 1;
            if makers.is_empty() {
                assert!(now.is_empty(), "borrowed a maker on day {day}");
            } else {
                assert_eq!(now.len(), 1, "day {day}");
                assert_eq!(now[0].0, *owner);
                assert!(makers.contains(&now[0].1));
                delivered[index] += 1;
            }
        }
        assert!(opportunities.iter().all(|n| *n > 0));
        assert_eq!(delivered[1], opportunities[1] * roll);
    }
}

#[test]
fn namesakes_require_consistent_ownership_before_recalling_a_life() {
    use hf_sim::opening::{formatives, SurvivorState};
    let mut w = namesakes(1);
    let founder = w.agents[1].id;
    let recalled = formatives(&w, founder);
    assert!(recalled.len() > 1);
    let slot = w.survivor_pool[2].clone();

    // Names can change. They never supply or cancel a claim to the record.
    w.agents[1].name = "Another".into();
    assert_eq!(formatives(&w, founder), recalled);

    let other = w.agents[0].id;
    let original = std::mem::replace(&mut w.agents[0].past, slot.past_events.clone());
    assert!(formatives(&w, other).is_empty());
    assert!(formatives(&w, founder).is_empty());
    w.agents[0].past = original;

    let old = w.survivor_pool[3].state;
    let SurvivorState::Lost { agent, found } = old else {
        panic!("expected a missing companion");
    };
    assert!(!formatives(&w, agent).is_empty());
    w.survivor_pool[3].state = SurvivorState::Lost {
        agent: founder,
        found,
    };
    assert!(formatives(&w, agent).is_empty());
    assert!(formatives(&w, founder).is_empty());
    w.survivor_pool[3].state = old;

    // The same damaged chain on both sides is still ambiguous.
    for repeat in [true, false] {
        let mut ids = slot.past_events.clone();
        if repeat {
            ids[1] = ids[0];
        } else {
            ids.swap(0, 1);
        }
        w.agents[1].past = ids.clone();
        w.survivor_pool[2].past_events = ids;
        assert!(formatives(&w, founder).is_empty());
    }
    w.agents[1].past = slot.past_events.clone();
    w.survivor_pool[2] = slot;
    assert_eq!(formatives(&w, founder), recalled);
}
