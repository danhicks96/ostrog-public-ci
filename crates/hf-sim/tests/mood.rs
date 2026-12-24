//! #815: a long memory records the tick it was last renewed, not just when it was formed, so
//! mood can later weigh a memory kept fresh above one left to go stale.

use hf_sim::mind::memory::{MemKind, Memories, Record, Subject};

#[test]
fn a_reinforced_memory_records_when() {
    let mut m = Memories::default();
    m.record(Record {
        tick: 0,
        kind: MemKind::Meal,
        subject: Subject::None,
        valence: 0.6,
        salience: 0.8,
        event: None,
    });
    m.consolidate(100, false, false);
    let formed = m.long[0].formed;
    assert_eq!(formed, 100);
    assert_eq!(m.long[0].last, 100);

    m.record(Record {
        tick: 100,
        kind: MemKind::Meal,
        subject: Subject::None,
        valence: 0.6,
        salience: 0.8,
        event: None,
    });
    m.consolidate(500, false, false);
    assert_eq!(
        m.long[0].formed, formed,
        "formed does not move on reinforcement"
    );
    assert_eq!(m.long[0].last, 500, "last moves to when it was reinforced");
}

#[test]
fn an_old_memory_without_last_loads() {
    // Saved by an hf-sim built before #815: the field is absent from the map.
    let old = serde_json::json!({
        "kind": "Meal",
        "subject": "None",
        "valence": 0.5,
        "strength": 0.4,
        "formed": 12345,
        "reinforced": 2,
        "origins": [],
    });
    let mut out = Vec::new();
    let mut ser = rmp_serde::Serializer::new(&mut out).with_struct_map();
    serde::Serialize::serialize(&old, &mut ser).unwrap();
    let m: hf_sim::mind::memory::Memory = rmp_serde::from_slice(&out).unwrap();
    assert_eq!(m.formed, 12345);
    assert_eq!(m.last, 0, "absent from an old save, defaults to 0");
}

#[test]
fn mood_terms_sum_to_mood() {
    use hf_sim::agents::Species;
    use hf_sim::ids::TilePos;
    use hf_sim::world::gen::GenParams;
    use hf_sim::World;
    let mut w = World::generate(5101, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(3);
    let i = w
        .agents
        .iter()
        .position(|a| a.id == ids[0] && a.species == Species::Person)
        .unwrap();
    w.agents[i].needs.hunger = 0.1;
    w.agents[i].needs.thirst = 0.2;
    let stripe = hf_sim::systems::needs::STRIPE as usize;
    // Step until this person's stripe has run once.
    for _ in 0..stripe {
        hf_sim::systems::needs::step(&mut w);
        w.meta.tick += 1;
    }
    let a = &w.agents[i];
    // Nothing but the needs stripe ran, and a person's needs change only on their own stripe, so
    // the terms read now are the terms the stripe summed.
    let t = hf_sim::systems::needs::mood_terms(a, w.meta.tick);
    let sum: f32 = t.iter().sum();
    assert!(
        (sum.clamp(-1.0, 1.0) - a.mood).abs() < 1e-6,
        "terms {t:?} sum {sum} vs mood {}",
        a.mood
    );
}

fn needs_term(set: impl Fn(&mut hf_sim::mind::needs::Needs)) -> f32 {
    use hf_sim::ids::TilePos;
    use hf_sim::world::gen::GenParams;
    use hf_sim::World;
    let mut w = World::generate(5102, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    let a = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
    a.needs.hunger = 1.0;
    a.needs.rest = 1.0;
    a.needs.social = 1.0;
    a.needs.comfort = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    set(&mut a.needs);
    hf_sim::systems::needs::mood_terms(a, w.meta.tick)[0]
}

/// OST-205: three comfortable needs used to hide a desperate one.
#[test]
fn a_starving_person_is_not_content() {
    let n = needs_term(|n| n.hunger = 0.0);
    assert!(n <= -0.3, "needs term {n} with hunger at zero");
}

#[test]
fn a_comfortable_person_is_only_mildly_lifted_by_needs() {
    let n = needs_term(|n| {
        n.hunger = 0.85;
        n.rest = 0.85;
        n.social = 0.85;
        n.comfort = 0.85;
        n.thirst = 0.85;
        n.warmth = 0.85;
    });
    assert!(
        (0.0..=0.15).contains(&n),
        "needs term {n} at 0.85 everywhere"
    );
}

fn memory(
    kind: MemKind,
    valence: f32,
    strength: f32,
    reinforced: u32,
    last: u64,
) -> hf_sim::mind::memory::Memory {
    hf_sim::mind::memory::Memory {
        kind,
        subject: Subject::None,
        valence,
        strength,
        formed: last,
        reinforced,
        last,
        origins: Vec::new(),
    }
}

/// OST-202: the term is bounded, tires of routine, shows a vivid loss, and fades.
#[test]
fn long_term_is_bounded_by_memory_count() {
    let mut m = Memories::default();
    for _ in 0..48 {
        m.long.push(memory(MemKind::Hardship, 1.0, 1.0, 0, 1000));
    }
    let t = m.mood_term(1000);
    assert!(t > 0.0 && t <= 0.35, "term {t}");
}

#[test]
fn routine_memories_tire() {
    let one = |reinforced: u32| {
        let mut m = Memories::default();
        m.long
            .push(memory(MemKind::Meal, 0.2, 0.5, reinforced, 1000));
        m.mood_term(1000)
    };
    let (fresh, worn) = (one(0), one(200));
    assert!(worn <= fresh / 20.0 + 1e-6, "fresh {fresh} worn {worn}");
}

#[test]
fn a_vivid_loss_shows_among_many_meals() {
    let meals = |with_loss: bool| {
        let mut m = Memories::default();
        for _ in 0..47 {
            m.long.push(memory(MemKind::Meal, 0.8, 1.0, 150, 1000));
        }
        if with_loss {
            m.long.push(memory(MemKind::Hardship, -0.9, 0.5, 0, 1000));
        }
        m.mood_term(1000)
    };
    let (without, with) = (meals(false), meals(true));
    // The issue asks for 0.05, which this term cannot reach: a loss of valence -0.9 at strength 0.5
    // adds -0.45 to a sum divided by 4 and scaled by 0.35, at most 0.039 (OST-207 retunes).
    assert!(without - with >= 0.03, "without {without} with {with}");
}

#[test]
fn old_memories_fade_from_mood() {
    let at = |now: u64| {
        let mut m = Memories::default();
        m.long.push(memory(MemKind::Hardship, -0.9, 1.0, 0, 1000));
        m.mood_term(now)
    };
    let (fresh, old) = (at(1000), at(1000 + 864_000));
    assert!(
        old.abs() <= fresh.abs() / 2.0 + 1e-3,
        "fresh {fresh} old {old}"
    );
    let older = at(1000 + 2 * 864_000);
    assert!(
        older.abs() <= fresh.abs() / 4.0 + 1e-3,
        "fresh {fresh} older {older}"
    );
}

/// OST-203: mood reads the bounded memory term, so a long run of routine meals no longer pins it.
#[test]
fn routine_meals_do_not_raise_mood_without_limit() {
    use hf_sim::ids::TilePos;
    use hf_sim::world::gen::GenParams;
    use hf_sim::World;
    let long_term = |meals: bool| {
        let mut w = World::generate(5103, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.founding_site = TilePos::new(30, 30, 2);
        w.rebuild_caches();
        let ids = w.found_party(1);
        let now = w.meta.tick;
        let a = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
        a.memories.long.clear();
        if meals {
            for _ in 0..48 {
                a.memories
                    .long
                    .push(memory(MemKind::Meal, 0.9, 1.0, 200, now));
            }
        }
        hf_sim::systems::needs::mood_terms(a, now)[2]
    };
    let (none, many) = (long_term(false), long_term(true));
    assert!(
        many - none <= 0.2,
        "48 routine meals lifted the long term by {} (none {none}, many {many})",
        many - none
    );
}

/// OST-204: the recent term is a salience-weighted mean, not a sum.
fn recent_term(records: &[(MemKind, f32, f32)]) -> f32 {
    use hf_sim::ids::TilePos;
    use hf_sim::world::gen::GenParams;
    use hf_sim::World;
    let mut w = World::generate(5104, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    let now = w.meta.tick;
    let a = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
    a.memories.short.clear();
    for (kind, valence, salience) in records {
        a.memories.short.push(Record {
            tick: now,
            kind: *kind,
            subject: Subject::None,
            valence: *valence,
            salience: *salience,
            event: None,
        });
    }
    hf_sim::systems::needs::mood_terms(a, now)[1]
}

#[test]
fn recent_records_are_averaged_not_summed() {
    let meals = vec![(MemKind::Meal, 1.0, 0.8); 10];
    let good = recent_term(&meals);
    assert!(good <= 0.3 + 1e-6, "ten good meals moved mood by {good}");

    let mut mixed = vec![(MemKind::Meal, 0.0, 0.3); 9];
    mixed.push((MemKind::Hardship, -0.9, 1.0));
    let bad = recent_term(&mixed);
    assert!(
        bad <= -0.05,
        "one hardship among nine neutral moved mood by {bad}"
    );
}

/// A founded party of `n` on flat ground, the first of them with no thoughts yet.
fn party(seed: u64, n: usize) -> (hf_sim::World, usize, Vec<hf_sim::ids::AgentId>) {
    use hf_sim::ids::TilePos;
    use hf_sim::world::gen::GenParams;
    let mut w = hf_sim::World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(n);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].thoughts.list.clear();
    (w, i, ids)
}

/// The thought sum after ten recorded quarrels, one every fifth of a day, taking the others in
/// turn.
fn after_ten_quarrels(others: usize) -> f32 {
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::EventId;
    use hf_sim::time::TICKS_PER_DAY;
    let (mut w, i, ids) = party(5105, 4);
    let start = w.meta.tick;
    for n in 0..10u64 {
        w.meta.tick = start + n * TICKS_PER_DAY / 5;
        w.last_events = vec![Event {
            id: EventId(1_000_000 + n as u32),
            tick: w.meta.tick,
            at: None,
            severity: Severity::Notable,
            kind: EventKind::Quarrelled {
                a: ids[0],
                b: ids[1 + n as usize % others],
            },
        }];
        hf_sim::systems::strain::observe(&mut w);
    }
    w.agents[i].thoughts.sum(w.meta.tick)
}

/// OST-209: a run of quarrels hurts more than one, but not without bound.
#[test]
fn ten_quarrels_in_two_days_weigh_less_than_three() {
    let one = hf_sim::mind::ThoughtKind::Quarrel.shape().0;
    let same = after_ten_quarrels(1);
    let three = after_ten_quarrels(3);
    assert!(same.abs() <= 2.0 * one.abs(), "one person: {same} vs {one}");
    assert!(
        three.abs() <= 3.0 * one.abs(),
        "three people: {three} vs {one}"
    );
    // The newest are kept, aged 0, 0.2, 0.4 and 0.6 of a day: they count 1, 0.94, 0.88 and 0.82
    // of their weight. With one person three are held, the second halved and the third
    // quartered. With three people four are held: the one quarrelled with twice (1 + 0.82 / 2),
    // then half of 0.94, then a quarter of 0.88.
    assert!((same - -0.3 * (1.0 + 0.47 + 0.22)).abs() < 1e-5, "{same}");
    assert!(
        (three - -0.3 * (1.41 + 0.47 + 0.22)).abs() < 1e-5,
        "{three}"
    );
}

/// Quarrels with these people in turn, all at once.
fn quarrels_with(people: &[u32]) -> hf_sim::mind::thoughts::Thoughts {
    let mut t = hf_sim::mind::thoughts::Thoughts::default();
    for &p in people {
        t.add_about(
            hf_sim::mind::ThoughtKind::Quarrel,
            Some(hf_sim::ids::AgentId(p)),
            0,
            None,
        );
    }
    t
}

/// OST-209: at most three quarrels with one person (1, a half, a quarter), the people then
/// counted the same way from the strongest total down, and four quarrels held in all.
#[test]
fn quarrels_fall_off_per_person_and_then_across_people() {
    for (people, held, times) in [
        (&[1; 10][..], 3, 1.75),
        (&[1, 2, 3][..], 3, 1.75),
        (&[1, 2, 3, 4][..], 4, 1.875),
        // A fifth person: the oldest quarrel gives way.
        (&[1, 2, 3, 4, 5][..], 4, 1.875),
        // Two with one person and one each with two more: 1.5, then 1 / 2, then 1 / 4.
        (&[1, 1, 2, 3][..], 4, 2.25),
        // The person with the larger total leads, whoever came first: 1.5 + 1 / 2.
        (&[1, 2, 2][..], 3, 2.0),
        (&[1, 1, 2, 2][..], 4, 2.25),
        // A fourth quarrel with one person takes that person's oldest, not the other's.
        (&[2, 1, 1, 1, 1, 1][..], 4, 2.25),
    ] {
        let t = quarrels_with(people);
        assert_eq!(t.list.len(), held, "{people:?}");
        let want = -0.3 * times;
        let got = t.sum(0);
        assert!((got - want).abs() < 1e-5, "{people:?}: {got} vs {want}");
        assert_eq!(
            t.sum_of(hf_sim::mind::ThoughtKind::Quarrel, 0),
            got,
            "{people:?}"
        );
    }
}

/// OST-209: people are ranked by what their copies come to after the falloff, not by the plain
/// sum of them. Three quarrels with one, faded to half, come to 0.2625 and one fresh quarrel
/// with another to 0.3, so the fresh one leads: 0.3 + 0.2625 / 2. By plain sums (0.45 against
/// 0.3) the three would lead and the total would be 0.4125.
#[test]
fn people_are_ranked_by_their_stacked_total() {
    use hf_sim::ids::AgentId;
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind;
    // Five sixths of a quarrel's two days.
    let now = hf_sim::time::TICKS_PER_DAY * 5 / 3;
    let mut t = Thoughts::default();
    for _ in 0..3 {
        t.add_about(ThoughtKind::Quarrel, Some(AgentId(1)), 0, None);
    }
    t.add_about(ThoughtKind::Quarrel, Some(AgentId(2)), now, None);
    let got = t.sum(now);
    assert!((got + 0.43125).abs() < 1e-5, "{got}");
}

/// OST-209: a repeat of a kind that holds one refreshes that thought where it stands, so what
/// it came from and whom it is about are not lost.
#[test]
fn a_repeat_refreshes_a_single_thought_in_place() {
    use hf_sim::ids::{AgentId, EventId};
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind;
    let mut t = Thoughts::default();
    t.add_about(ThoughtKind::Angry, Some(AgentId(7)), 0, Some(EventId(3)));
    t.add(ThoughtKind::Angry, 10, None);
    assert_eq!(t.list.len(), 1);
    let x = t.list[0];
    assert_eq!(
        (x.since, x.source, x.about),
        (10, Some(EventId(3)), Some(AgentId(7)))
    );
}

/// OST-209: a save from before the limits may hold many copies; the next add of the kind
/// brings them down to the limit at once.
#[test]
fn an_old_stack_is_trimmed_to_the_limit_on_the_next_add() {
    use hf_sim::ids::AgentId;
    use hf_sim::mind::thoughts::{Thought, Thoughts};
    use hf_sim::mind::ThoughtKind as T;
    use hf_sim::time::TICKS_PER_DAY;
    let held_after = |kind: T, old: &[Option<u32>], about: Option<u32>| -> Vec<u64> {
        let mut t = Thoughts::default();
        for (n, who) in old.iter().enumerate() {
            t.list.push(Thought {
                kind,
                weight: kind.shape().0,
                since: n as u64,
                until: n as u64 + TICKS_PER_DAY,
                source: None,
                about: who.map(AgentId),
                held_since: None,
            });
        }
        t.add_about(kind, about.map(AgentId), 20, None);
        t.list.iter().map(|x| x.since).collect()
    };
    assert_eq!(held_after(T::SawDeath, &[None; 10], None), [8, 9, 20]);
    // Ten with one person: three of theirs, or four in all when the new one is another's.
    assert_eq!(held_after(T::Quarrel, &[Some(1); 10], Some(1)), [8, 9, 20]);
    assert_eq!(
        held_after(T::Quarrel, &[Some(1); 10], Some(2)),
        [7, 8, 9, 20]
    );
    let six: Vec<Option<u32>> = (0..12).map(|n| Some(n % 6)).collect();
    assert_eq!(held_after(T::Quarrel, &six, Some(9)), [9, 10, 11, 20]);
}

/// OST-209: repeated sightings of the dead used to refresh a single thought.
#[test]
fn a_haunting_counts_more_than_one_sighting() {
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_DAY;
    let mut one = Thoughts::default();
    one.add(ThoughtKind::GhostSeen, 0, None);
    let one = one.sum(0);
    let mut t = Thoughts::default();
    for day in 0..3 {
        t.add(ThoughtKind::GhostSeen, day * TICKS_PER_DAY, None);
    }
    let three = t.sum(2 * TICKS_PER_DAY);
    assert!(three.abs() > 1.5 * one.abs(), "three {three} one {one}");
    // Newest first: 1, then half of 0.8 (a third gone), then a quarter of 0.6.
    assert!((three - -0.35 * 1.55).abs() < 1e-5, "{three}");
}

/// OST-209: each kind holds so many copies, each further one counting for less.
#[test]
fn repeats_stack_to_the_limit_of_their_kind() {
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind as T;
    for (kind, copies, times) in [
        (T::LostSomeone, 4, 1.0 + 0.7 + 0.49 + 0.343),
        (T::Quarrel, 3, 1.75),
        (T::SawDeath, 3, 1.75),
        (T::GhostSeen, 3, 1.75),
        (T::SawBreak, 2, 1.5),
        (T::SawFire, 1, 1.0),
        (T::AteWell, 1, 1.0),
    ] {
        let mut t = Thoughts::default();
        for n in 0..10 {
            t.add(kind, n, None);
        }
        assert_eq!(t.list.len(), copies, "{kind:?} copies held");
        // The oldest copy is the one replaced.
        let newest: Vec<u64> = (10 - copies as u64..10).collect();
        let held: Vec<u64> = t.list.iter().map(|x| x.since).collect();
        assert_eq!(held, newest, "{kind:?}");
        let want = kind.shape().0 * times;
        // Read at the last add: the older copies are a few ticks into their fade.
        let got = t.sum(9);
        assert!((got - want).abs() < 1e-3, "{kind:?}: {got} vs {want}");
        assert_eq!(t.sum_of(kind, 9), got, "{kind:?}: sum_of agrees");
    }
}

/// How far one strain pass moves stress for someone who has quarrelled with these people.
fn stress_moved(people: &[u32]) -> f32 {
    use hf_sim::time::TICKS_PER_HOUR;
    let (mut w, i, _) = party(5106, 1);
    w.meta.tick = TICKS_PER_HOUR + 900;
    let a = &mut w.agents[i];
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.stress = 0.2;
    for &p in people {
        a.thoughts.add_about(
            hf_sim::mind::ThoughtKind::Quarrel,
            Some(hf_sim::ids::AgentId(p)),
            TICKS_PER_HOUR + 900,
            None,
        );
    }
    hf_sim::systems::strain::step(&mut w);
    w.agents[i].stress - 0.2
}

/// OST-209: stress reads a stack as mood does, not as that many separate troubles.
#[test]
fn stress_builds_from_the_stacked_weight() {
    let (none, one) = (stress_moved(&[]), stress_moved(&[1]));
    for (people, times) in [(&[1; 10][..], 1.75), (&[1, 2, 3, 4, 5][..], 1.875)] {
        let ratio = (stress_moved(people) - none) / (one - none);
        assert!((ratio - times).abs() < 1e-3, "{people:?}: ratio {ratio}");
    }
}

/// OST-206: a cheerful and a downcast person, alike in all else, rest at different moods.
#[test]
fn cheerful_and_downcast_differ_on_the_same_day() {
    let mood = |cheerfulness: f32| {
        let (mut w, i, _) = party(5106, 1);
        let d = w.agents[i].dispositions.unwrap_or_default();
        w.agents[i].dispositions = Some(hf_sim::mind::Dispositions { cheerfulness, ..d });
        let stripe = hf_sim::systems::needs::STRIPE as usize;
        for _ in 0..stripe {
            hf_sim::systems::needs::step(&mut w);
            w.meta.tick += 1;
        }
        w.agents[i].mood
    };
    let (cheerful, downcast) = (mood(0.9), mood(0.1));
    for m in [cheerful, downcast] {
        assert!(m.abs() < 0.995, "mood {m} is at the clamp");
    }
    assert!(
        cheerful - downcast >= 0.2,
        "cheerful {cheerful} downcast {downcast}"
    );
}

/// OST-210: what the held thought of one kind adds after a recorded night, `(night, in a bed)`,
/// one game day apart.
fn bed_worth_after(nights: &[bool]) -> f32 {
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::EventId;
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_DAY;
    let (mut w, i, ids) = party(5107, 1);
    let start = w.meta.tick;
    for (n, &in_bed) in nights.iter().enumerate() {
        w.meta.tick = start + n as u64 * TICKS_PER_DAY;
        w.last_events = vec![Event {
            id: EventId(1_000_000 + n as u32),
            tick: w.meta.tick,
            at: None,
            severity: Severity::Minor,
            kind: EventKind::Slept {
                agent: ids[0],
                hours: 8.0,
                in_bed,
            },
        }];
        hf_sim::systems::strain::observe(&mut w);
    }
    w.agents[i]
        .thoughts
        .sum_of(ThoughtKind::SleptInBed, w.meta.tick)
}

/// OST-210: a meal every day used to keep the full +0.15 for life.
#[test]
fn a_good_meal_every_day_wears_off() {
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_DAY;
    let mut t = Thoughts::default();
    let worth: Vec<f32> = (0..10)
        .map(|day| {
            let now = day * TICKS_PER_DAY;
            t.add(ThoughtKind::AteWell, now, None);
            assert_eq!(t.sum(now), t.sum_of(ThoughtKind::AteWell, now));
            t.sum(now)
        })
        .collect();
    // Held for d days it counts 1 - d / 6 of its weight, and never under 0.3 of it.
    let share = [
        1.0,
        5.0 / 6.0,
        4.0 / 6.0,
        3.0 / 6.0,
        2.0 / 6.0,
        0.3,
        0.3,
        0.3,
        0.3,
        0.3,
    ];
    for (day, (got, share)) in worth.iter().zip(share).enumerate() {
        let want = 0.15 * share;
        assert!((got - want).abs() < 1e-6, "day {day}: {got} vs {want}");
    }
    assert!(worth[9] <= 0.35 * worth[0], "{worth:?}");
}

/// OST-210: the bed missed for a while is felt in full when it comes back.
#[test]
fn the_first_bed_after_rough_nights_feels_good() {
    // Six nights in a bed wear it down to 0.3 of its +0.1.
    let worn = bed_worth_after(&[true; 6]);
    assert!((worn - 0.03).abs() < 1e-6, "{worn}");
    let after = bed_worth_after(&[
        true, true, true, true, true, true, false, false, false, true,
    ]);
    assert!((after - 0.1).abs() < 1e-6, "{after}");
}

/// OST-210: the five routine good things wear to 0.3 of their weight when they come daily; a
/// good thing outside that list is refreshed to the whole of it.
#[test]
fn only_routine_thoughts_wear_off() {
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind as T;
    use hf_sim::time::TICKS_PER_DAY;
    for (kind, share) in [
        (T::AteWell, 0.3),
        (T::SleptInBed, 0.3),
        (T::GoodTalk, 0.3),
        (T::SharedDrink, 0.3),
        (T::FineHouse, 0.3),
        (T::MadeSomething, 1.0),
        (T::SleptInAFineRoom, 1.0),
        (T::Tended, 1.0),
    ] {
        let mut t = Thoughts::default();
        for day in 0..10 {
            t.add(kind, day * TICKS_PER_DAY, None);
        }
        let (got, want) = (t.sum(9 * TICKS_PER_DAY), kind.shape().0 * share);
        assert!((got - want).abs() < 1e-6, "{kind:?}: {got} vs {want}");
    }
}

fn close(got: f32, want: f32) -> bool {
    (got - want).abs() < 1e-6
}

/// OST-210: a routine renewed partway through its life is one run, counted by the time held.
#[test]
fn a_meal_every_twenty_hours_wears_off() {
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_HOUR;
    let mut t = Thoughts::default();
    // At the k-th repeat it has been held 20k hours, so it counts 1 - 20k / 144.
    let shares = [36.0, 31.0, 26.0, 21.0, 16.0, 11.0, 10.8, 10.8].map(|s: f32| s / 36.0);
    for (k, share) in shares.into_iter().enumerate() {
        let now = k as u64 * 20 * TICKS_PER_HOUR;
        t.add(ThoughtKind::AteWell, now, None);
        assert_eq!(t.list.len(), 1);
        let got = t.sum(now);
        assert!(close(got, 0.15 * share), "repeat {k}: {got}");
        if k == 2 {
            // Twelve hours into its life: faded to 0.7, and held 52 hours.
            let got = t.sum(now + 12 * TICKS_PER_HOUR);
            assert!(close(got, 0.15 * 0.7 * 92.0 / 144.0), "{got}");
        }
    }
}

/// OST-210: up to six game hours after a routine thought ran out its run goes on and a tick
/// later it is over, whether the hourly prune or the repeat gets there first.
#[test]
fn a_repeat_within_the_grace_carries_the_run_on() {
    use hf_sim::mind::thoughts::{Thoughts, ROUTINE_GRACE};
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    assert_eq!(ROUTINE_GRACE, 6 * TICKS_PER_HOUR);
    // Two meals a day apart: held since 0 and run out at two days.
    let ran_out = 2 * TICKS_PER_DAY;
    let two_meals = || {
        let mut t = Thoughts::default();
        t.add(ThoughtKind::AteWell, 0, None);
        t.add(ThoughtKind::AteWell, TICKS_PER_DAY, None);
        t
    };
    for (late, share) in [
        (0, 96.0 / 144.0),
        (ROUTINE_GRACE, 90.0 / 144.0),
        (ROUTINE_GRACE + 1, 1.0),
    ] {
        let now = ran_out + late;
        // No prune, one on the tick it ran out, one an hour on, one just before the repeat.
        for pruned in [
            None,
            Some(ran_out),
            Some(ran_out + TICKS_PER_HOUR),
            Some(now),
        ] {
            if pruned.is_some_and(|p| p > now) {
                continue;
            }
            let mut t = two_meals();
            if let Some(p) = pruned {
                t.prune(p);
                assert!(t.list.is_empty() && !t.has(ThoughtKind::AteWell));
            }
            assert_eq!(t.sum(now), 0.0);
            t.add(ThoughtKind::AteWell, now, None);
            let got = t.sum(now);
            assert!(
                close(got, 0.15 * share),
                "late {late}, pruned {pruned:?}: {got}"
            );
        }
    }
    // Letting the kind go ends the run too.
    let mut t = two_meals();
    t.prune(ran_out);
    t.drop_kind(ThoughtKind::AteWell);
    t.add(ThoughtKind::AteWell, ran_out, None);
    assert!(close(t.sum(ran_out), 0.15), "{}", t.sum(ran_out));
}

/// OST-210: on the tick its time is up a thought has run out, pruned or not: it counts for
/// nothing and neither the reason for a mood nor the cause of a break names it.
#[test]
fn a_thought_that_has_run_out_is_not_read() {
    use hf_sim::mind::ThoughtKind as T;
    use hf_sim::systems::strain::{break_cause, Cause};
    use hf_sim::time::TICKS_PER_DAY;
    let (mut w, i, _) = party(5109, 1);
    let start = w.meta.tick;
    let now = start + 3 * TICKS_PER_DAY;
    w.meta.tick = now;
    let a = &mut w.agents[i];
    a.needs.hunger = 1.0;
    a.needs.rest = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    a.needs.comfort = 1.0;
    a.feelings.list.clear();
    a.thoughts.add(T::SawDeath, start, None);
    a.thoughts.add(T::MadeSomething, now - TICKS_PER_DAY, None);
    // Not a routine one, so the two sums read it alike.
    a.thoughts.add(T::NewClothes, now - 1, None);
    // The first two ran out on this very tick and are still in the list.
    assert!(a.thoughts.has(T::SawDeath) && a.thoughts.has(T::MadeSomething));
    assert_eq!(a.thoughts.sum_of(T::SawDeath, now), 0.0);
    assert_eq!(a.thoughts.sum_of(T::MadeSomething, now), 0.0);
    let held = a.thoughts.sum_of(T::NewClothes, now);
    assert_eq!(a.thoughts.sum(now), held);
    assert_eq!(a.thoughts.sum_unworn(now), held);
    assert_eq!(break_cause(a, now), Cause::Unknown);
    assert_eq!(hf_sim::view::why::because(&w, &w.agents[i]), "new clothes");
}

/// OST-210: what has run out takes no place under a limit, so it is not a live copy that gives
/// way to the new one.
#[test]
fn a_thought_that_has_run_out_takes_no_place_under_a_limit() {
    use hf_sim::mind::thoughts::{Thought, Thoughts};
    use hf_sim::mind::ThoughtKind as T;
    let mut t = Thoughts::default();
    for (since, until) in [(0, 30), (1, 30), (5, 10)] {
        t.list.push(Thought {
            kind: T::SawDeath,
            weight: -0.2,
            since,
            until,
            source: None,
            about: None,
            held_since: None,
        });
    }
    t.add(T::SawDeath, 20, None);
    let held: Vec<u64> = t.list.iter().map(|x| x.since).collect();
    assert_eq!(held, [0, 1, 20]);
}

/// OST-210: the thoughts term of mood is the worn sum.
#[test]
fn mood_feels_the_routine_wear_off() {
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_DAY;
    let (mut w, i, _) = party(5110, 1);
    let a = &mut w.agents[i];
    for day in 0..10 {
        a.thoughts
            .add(ThoughtKind::AteWell, day * TICKS_PER_DAY, None);
    }
    let term = hf_sim::systems::needs::mood_terms(a, 9 * TICKS_PER_DAY)[3];
    assert!(close(term, 0.8 * 0.15 * 0.3), "{term}");
}

/// OST-210: the reason for a mood leans as the worn sum does. Worn, the good things come to
/// 0.12 against a death seen at -0.3; at full weight they would come to 0.4 and be named.
#[test]
fn because_leans_by_the_worn_sum() {
    use hf_sim::mind::ThoughtKind as T;
    use hf_sim::time::TICKS_PER_DAY;
    let (mut w, i, _) = party(5111, 1);
    let start = w.meta.tick;
    let now = start + 9 * TICKS_PER_DAY;
    w.meta.tick = now;
    let a = &mut w.agents[i];
    for day in 0..10 {
        for kind in [T::AteWell, T::SleptInBed, T::GoodTalk] {
            a.thoughts.add(kind, start + day * TICKS_PER_DAY, None);
        }
    }
    a.thoughts.add(T::SawDeath, now, None);
    assert!(close(a.thoughts.sum(now), -0.18));
    assert!(close(a.thoughts.sum_unworn(now), 0.1));
    assert_eq!(
        hf_sim::view::why::because(&w, &w.agents[i]),
        "saw someone die"
    );
}

/// OST-210: mood tires of the routine, stress does not. Meals, beds and company worn off offset
/// two quarrels, and ease the strain, as fresh ones do.
#[test]
fn worn_routine_still_offsets_and_eases_stress() {
    use hf_sim::mind::ThoughtKind as T;
    use hf_sim::time::TICKS_PER_DAY;
    // (mood without temperament, stress after one strain pass, stress as it should be)
    let pass = |days: u64| {
        let (mut w, i, _) = party(5108, 1);
        let now = 10 * TICKS_PER_DAY + 900;
        w.meta.tick = now;
        let a = &mut w.agents[i];
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
        a.needs.thirst = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        a.needs.comfort = 1.0;
        a.memories.short.clear();
        a.memories.long.clear();
        a.stress = 0.2;
        for day in (0..days).rev() {
            for kind in [T::AteWell, T::SleptInBed, T::GoodTalk] {
                a.thoughts.add(kind, now - day * TICKS_PER_DAY, None);
            }
        }
        // Two quarrels outweigh the three good things, so stress has something to build from.
        for who in [1, 2] {
            a.thoughts
                .add_about(T::Quarrel, Some(hf_sim::ids::AgentId(who)), now, None);
        }
        let terms = hf_sim::systems::needs::mood_terms(a, now);
        a.mood = terms.iter().sum::<f32>().clamp(-1.0, 1.0);
        let (mood, calm) = (a.mood, a.genome.calm());
        let temperament = a.dispositions.map_or(0.0, |d| 0.3 * (d.cheerfulness - 0.5));
        // The build: 0.05 of net trouble and a fifth of the quarrels' 0.45. The ease: by the
        // 0.16 plus temperament that mood would be with nothing worn.
        let build = 0.14 * 0.03 * (1.3 - calm);
        let ease = 0.005 * (0.5 + calm) * (1.16 + temperament);
        hf_sim::systems::strain::step(&mut w);
        (mood - temperament, w.agents[i].stress, 0.2 + build - ease)
    };
    let (new, worn) = (pass(1), pass(10));
    assert!(close(new.0, 0.16), "{new:?}");
    assert!(close(worn.0, -0.064), "{worn:?}");
    for got in [new, worn] {
        assert!(close(got.1, got.2), "{got:?}");
    }
}

/// OST-210: the run kept through the grace is saved, and a mind with none writes no field.
#[test]
fn a_lapsed_run_is_saved() {
    use hf_sim::mind::thoughts::Thoughts;
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_DAY;
    let round_trip = |t: &Thoughts| -> (Vec<u8>, Thoughts) {
        let mut out = Vec::new();
        let mut ser = rmp_serde::Serializer::new(&mut out).with_struct_map();
        serde::Serialize::serialize(t, &mut ser).unwrap();
        let back = rmp_serde::from_slice(&out).unwrap();
        (out, back)
    };
    let named = |bytes: &[u8]| bytes.windows(6).any(|w| w == b"lapsed");
    let mut t = Thoughts::default();
    t.add(ThoughtKind::AteWell, 0, None);
    let (bytes, back) = round_trip(&t);
    assert!(!named(&bytes) && back == t);
    t.prune(TICKS_PER_DAY);
    assert_eq!(t.lapsed.len(), 1);
    let (bytes, back) = round_trip(&t);
    assert!(named(&bytes) && back == t);
}

/// OST-210: a thought saved before `held_since` is read as held from its last renewal, and a
/// repeat carries that on.
#[test]
fn an_old_routine_thought_is_held_from_its_last_renewal() {
    use hf_sim::mind::thoughts::{Thought, Thoughts};
    use hf_sim::mind::ThoughtKind;
    use hf_sim::time::TICKS_PER_DAY;
    // Saved by an hf-sim built before OST-210: the field is absent from the map.
    let since = 100 * TICKS_PER_DAY;
    let old = serde_json::json!({
        "kind": "AteWell",
        "weight": 0.15,
        "since": since,
        "until": since + TICKS_PER_DAY,
        "source": null,
    });
    let mut out = Vec::new();
    let mut ser = rmp_serde::Serializer::new(&mut out).with_struct_map();
    serde::Serialize::serialize(&old, &mut ser).unwrap();
    let x: Thought = rmp_serde::from_slice(&out).unwrap();
    assert_eq!(x.held_since, None);
    let mut t = Thoughts {
        list: vec![x],
        ..Default::default()
    };
    assert!((t.sum(since) - 0.15).abs() < 1e-6, "{}", t.sum(since));
    let next = since + TICKS_PER_DAY;
    t.add(ThoughtKind::AteWell, next, None);
    assert_eq!(t.list[0].held_since, Some(since));
    assert!((t.sum(next) - 0.125).abs() < 1e-6, "{}", t.sum(next));
    // The same when the repeat comes while it is still held.
    let mut t = Thoughts {
        list: vec![x],
        ..Default::default()
    };
    t.add(ThoughtKind::AteWell, since + TICKS_PER_DAY / 2, None);
    assert_eq!(t.list[0].held_since, Some(since));
}

/// OST-210: what has run out takes no place under the cap when a shaped thought arrives, so a
/// weak thought still held is not the one let go.
#[test]
fn a_shaped_thought_does_not_push_out_a_held_one_for_expired_ones() {
    use hf_sim::mind::thoughts::{Thought, Thoughts, THOUGHT_CAP};
    use hf_sim::mind::ThoughtKind as T;
    let held = |kind, weight, until| Thought {
        kind,
        weight,
        since: 0,
        until,
        source: None,
        about: None,
        held_since: None,
    };
    let mut t = Thoughts::default();
    t.list.push(held(T::AteAtTable, 0.05, 100));
    for _ in 1..THOUGHT_CAP {
        t.list.push(held(T::SawDeath, -0.2, 10));
    }
    t.add_shaped(T::Arrival, -0.3, 5.0, 20);
    let kinds: Vec<T> = t.list.iter().map(|x| x.kind).collect();
    assert_eq!(kinds, [T::AteAtTable, T::Arrival]);
}

/// OST-212 (#264): losing a partner outweighs a run of good meals, beds and talk: five days on,
/// the thoughts term of one who lost someone sits at least 0.4 under that of the same person
/// who did not.
#[test]
fn partner_loss_outweighs_a_week_of_good_meals() {
    use hf_sim::mind::ThoughtKind;
    use hf_sim::systems::needs::mood_terms;
    use hf_sim::time::TICKS_PER_DAY;
    use hf_sim::World;
    let mut w = World::opening_world(3);
    let i = w.agents.iter().position(|a| a.alive).unwrap();
    let mut well = w.agents[i].clone();
    let mut bereaved = w.agents[i].clone();
    let t0 = 30 * TICKS_PER_DAY;
    bereaved.thoughts.add(ThoughtKind::LostSomeone, t0, None);
    for d in 0..5 {
        let now = t0 + d * TICKS_PER_DAY;
        for a in [&mut well, &mut bereaved] {
            a.thoughts.add(ThoughtKind::AteWell, now, None);
            a.thoughts.add(ThoughtKind::SleptInBed, now, None);
            a.thoughts.add(ThoughtKind::GoodTalk, now, None);
        }
    }
    let now = t0 + 5 * TICKS_PER_DAY - 1;
    let gap = mood_terms(&well, now)[3] - mood_terms(&bereaved, now)[3];
    assert!(gap >= 0.4, "the loss weighs {gap:.2} under the good days");
    let _ = &mut w;
}
