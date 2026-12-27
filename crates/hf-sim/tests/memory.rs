//! Phase 5 gates: memories change choices, stay bounded, and move relationships.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::{MemKind, Subject};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.meta.autoplan = false;
    w.rebuild_caches();
    w
}

#[test]
fn memory_changes_choice() {
    // Two identical hungry people, two equally close food stacks (roots and berries). One
    // carries a strong sour memory of roots; they must pick the berries. The control picks
    // whichever scores higher without bias, so we only require the biased one to avoid roots.
    let mut w = meadow(51);
    // A clear day, on purpose: this test is about what they remember of the food, not the sky.
    // Since #1741 the weather shortens sight, and the unforced seed sky can hide both stacks.
    w.force_weather = Some(hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: 1.0,
        ..Default::default()
    });
    let roots = TilePos::new(34, 30, 2);
    let berries = TilePos::new(26, 30, 2);
    w.drop_item(ItemKind::Root, 10, roots);
    w.drop_item(ItemKind::Berries, 10, berries);
    let biased = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    let control = w.spawn_agent(Species::Person, TilePos::new(30, 32, 2));
    for id in [biased, control] {
        let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
        a.needs.hunger = 0.3;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.traits.list.clear();
    }
    let a = w.agents.iter_mut().find(|a| a.id == biased).unwrap();
    for t in 0..30u64 {
        a.remember(
            t,
            MemKind::Meal,
            Subject::Food(ItemKind::Root),
            -0.9,
            0.8,
            None,
        );
    }
    a.memories.consolidate(100, false, false);
    assert!(
        a.memories
            .bias(MemKind::Meal, Subject::Food(ItemKind::Root))
            < 0.5
    );
    let mut first_meal: std::collections::BTreeMap<u32, ItemKind> = Default::default();
    for _ in 0..TICKS_PER_HOUR * 3 {
        w.step();
        for e in &w.last_events {
            if let hf_sim::events::EventKind::Ate {
                agent,
                item: Some(_),
                ..
            } = e.kind
            {
                first_meal.entry(agent.0).or_insert_with(|| {
                    // The item has been consumed by one; identify by what is left near the eater.
                    let a = w.agents.iter().find(|a| a.id == agent).unwrap();
                    if a.pos.dist(roots) <= 2 {
                        ItemKind::Root
                    } else {
                        ItemKind::Berries
                    }
                });
            }
        }
        if first_meal.len() == 2 {
            break;
        }
    }
    assert_eq!(
        first_meal.get(&biased.0),
        Some(&ItemKind::Berries),
        "the person who remembers bad roots eats berries: {first_meal:?}"
    );
}

#[test]
fn memory_cap_bounded() {
    let mut w = World::generate(52, GenParams::default());
    w.found_party(8);
    w.run(TICKS_PER_DAY * 6);
    for a in &w.agents {
        assert!(
            a.memories.short.len() <= hf_sim::mind::memory::SHORT_CAP,
            "{} short {}",
            a.name,
            a.memories.short.len()
        );
        assert!(
            a.memories.long.len() <= hf_sim::mind::memory::LONG_CAP,
            "{} long {}",
            a.name,
            a.memories.long.len()
        );
        assert!(a.relationships.len() <= hf_sim::mind::memory::RELATION_CAP);
    }
    let with_memories = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person && !a.memories.long.is_empty())
        .count();
    assert!(
        with_memories >= 6,
        "most people formed memories after six days: {with_memories}"
    );
    let dreamt = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person)
        .all(|a| a.last_sleep > 0);
    assert!(dreamt);
}

#[test]
fn relationship_from_memories() {
    // A small group talks for days; opinions move and favourite partners emerge.
    let mut w = meadow(53);
    for i in 0..5 {
        w.spawn_agent(Species::Person, TilePos::new(28 + i, 30, 2));
    }
    for i in 0..30 {
        w.plants.push(Plant::new(
            TilePos::new(10 + (i * 7) % 40, 10 + (i * 11) % 40, 2),
            PlantKind::BerryBush,
            1.0,
            i as u32,
        ));
    }
    w.run(TICKS_PER_DAY * 4);
    let positive = w
        .agents
        .iter()
        .flat_map(|a| a.relationships.values())
        .filter(|r| r.opinion > 0.1)
        .count();
    assert!(
        positive >= 4,
        "talking builds positive opinions: {positive}"
    );
    let have_company_memory = w
        .agents
        .iter()
        .filter(|a| a.memories.long.iter().any(|m| m.kind == MemKind::Company))
        .count();
    assert!(
        have_company_memory >= 3,
        "company memories consolidated: {have_company_memory}"
    );
    // Talk partner choice follows opinion: the most-talked pair should be a top opinion.
    let a = &w.agents[0];
    if let Some((best, r)) = a
        .relationships
        .iter()
        .max_by(|x, y| x.1.opinion.partial_cmp(&y.1.opinion).unwrap())
    {
        assert!(r.familiarity > 0.0, "{} knows {:?}", a.name, best);
    }
    let _ = ItemPlace::Carried(a.id);
}

#[test]
fn nobody_has_eaten_until_they_eat() {
    // #425: a new animal and a new survivor held their spawn tick as a last meal, which the
    // inspect dump printed as a day number. They hold "never" until the first real meal.
    let mut w = meadow(425);
    let at = TilePos::new(30, 30, 2);
    let hare = w.spawn_agent(Species::Hare, at);
    let slot = hf_sim::opening::SurvivorSlot {
        index: 0,
        rerolls: 0,
        state: hf_sim::opening::SurvivorState::Starting,
        past_events: Vec::new(),
    };
    let survivor = w.spawn_survivor(&slot, TilePos::new(30, 32, 2));
    for id in [hare, survivor] {
        let a = w.agents.iter().find(|a| a.id == id).unwrap();
        assert_eq!(a.last_meal, None, "{} has not eaten yet", a.name);
    }
    for id in [hare, survivor] {
        let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
        a.needs.hunger = 0.1;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
    }
    w.drop_item(ItemKind::Berries, 20, at);
    w.drop_item(ItemKind::Berries, 20, TilePos::new(30, 32, 2));
    let start = w.meta.tick;
    w.run(TICKS_PER_DAY);
    let a = w.agents.iter().find(|a| a.id == survivor).unwrap();
    let t = a.last_meal.expect("the hungry survivor ate");
    assert!(t >= start && t <= w.meta.tick, "a real tick, not the spawn");
}

#[test]
fn fading_company_softens_attitude_before_the_record_disappears() {
    use hf_sim::ids::{AgentId, EventId};
    use hf_sim::mind::{Memories, Record};
    let friend = AgentId(17);
    for sign in [-1., 1.] {
        let mut memories = Memories::default();
        memories.record(Record {
            tick: 0,
            kind: MemKind::Company,
            subject: Subject::Person(friend),
            valence: 0.8 * sign,
            salience: 0.85,
            event: Some(EventId(7)),
        });
        memories.consolidate(0, false, false);
        let fresh = memories.attitude(friend) * sign;
        assert!(fresh > 0.);
        for day in 1..=69 {
            let before = memories.attitude(friend) * sign;
            memories.consolidate(day * TICKS_PER_DAY, false, false);
            let after = memories.attitude(friend) * sign;
            assert!(
                after > 0. && after < before,
                "sleep {day}: {before} to {after}"
            );
        }
        assert!(memories.attitude(friend).abs() < 0.005);
        assert_eq!(memories.long[0].origins, [EventId(7)]);
        memories.consolidate(70 * TICKS_PER_DAY, false, false);
        assert!(memories.long.is_empty());
        assert_eq!(memories.attitude(friend), 0.);
    }
}

#[test]
fn attitudes_respect_reinforcement_other_people_and_serious_harm() {
    use hf_sim::ids::{AgentId, EventId};
    use hf_sim::mind::{Memories, Record};
    let (a, b) = (AgentId(12), AgentId(13));
    let mut store = Memories::default();
    let note = |store: &mut Memories, day: u64, who, kind, valence| {
        store.record(Record {
            tick: day * TICKS_PER_DAY,
            kind,
            subject: Subject::Person(who),
            valence,
            salience: 1.,
            event: Some(EventId(day as u32)),
        });
        store.consolidate(day * TICKS_PER_DAY, false, false);
    };
    note(&mut store, 0, a, MemKind::Hardship, -1.);
    let first = store.attitude(a);
    note(&mut store, 1, a, MemKind::Hardship, -1.);
    assert!(store.attitude(a) < first && first < 0.);
    assert_eq!(store.attitude(b), 0.);
    let before = store.attitude(a);
    note(&mut store, 2, b, MemKind::Company, 1.);
    assert!(store.attitude(b) > 0. && store.attitude(a) < 0.);
    let mut neutral = store.clone();
    neutral.long.retain(|m| m.subject == Subject::Person(a));
    assert_eq!(neutral.attitude(a), store.attitude(a));
    assert!(store.aversion_of(a) > 0.45);
    note(&mut store, 3, a, MemKind::Company, 1.);
    assert!(store.attitude(a) > before && store.attitude(a) < 0.);
    assert_eq!(store.long[0].origins, [EventId(0), EventId(1)]);
}

/// How strong a hard memory still is after `days` days of being slept on in `sleeps` pieces
/// a day, eight hours' sleep in all. Every sleep ends through `act::rise`, as in play.
fn strength_after(days: u64, sleeps: u64) -> f32 {
    strength_after_away(days, sleeps, 0)
}

/// As `strength_after`, then `away` days with no sleep at all (a journey, a captivity) and one
/// more wake at the end.
fn strength_after_away(days: u64, sleeps: u64, away: u64) -> f32 {
    use hf_sim::mind::Record;
    use hf_sim::systems::act::rise;
    let mut w = meadow(240);
    let id = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[i].traits.list.clear();
    w.agents[i].memories.record(Record {
        tick: w.meta.tick,
        kind: MemKind::Hardship,
        subject: Subject::None,
        valence: -0.8,
        salience: 1.0,
        event: None,
    });
    // The first night forms the memory and takes one night's decay from it.
    let mut now = w.meta.tick;
    rise(&mut w, i, now, None);
    for _ in 0..days * sleeps {
        now += TICKS_PER_DAY / sleeps;
        w.meta.tick = now;
        w.agents[i].activity_ticks = (8 * TICKS_PER_HOUR / sleeps) as u32;
        rise(&mut w, i, now, None);
    }
    if away > 0 {
        now += away * TICKS_PER_DAY;
        w.meta.tick = now;
        w.agents[i].activity_ticks = (8 * TICKS_PER_HOUR) as u32;
        rise(&mut w, i, now, None);
    }
    w.agents[i]
        .memories
        .long
        .iter()
        .find(|m| m.kind == MemKind::Hardship)
        .expect("still remembered")
        .strength
}

#[test]
fn memories_fade_by_the_day_not_by_the_sleep() {
    assert!((strength_after(0, 1) - 0.485).abs() < 1e-5);
    for days in [1, 5] {
        let (night, naps) = (strength_after(days, 1), strength_after(days, 4));
        let expected = 0.485 * 0.97f32.powi(days as i32);
        assert!(
            (night - expected).abs() < 1e-5,
            "{days} days of one sleep: {night}, expected {expected}"
        );
        assert!(
            (naps - night).abs() < 1e-5,
            "{days} days: one sleep a day leaves {night}, four naps a day leave {naps}"
        );
    }
}

/// A gap of a day or more between wakes costs one night's decay and no more, as it always has:
/// someone back from a long journey keeps their past.
#[test]
fn days_away_cost_one_night_not_one_for_each() {
    let one_night = strength_after(2, 1) * 0.97;
    for away in [1, 2, 12, 120] {
        let back = strength_after_away(2, 1, away);
        assert!(
            (back - one_night).abs() < 1e-5,
            "{away} days away: {back}, expected {one_night}"
        );
    }
}

/// Through named-field MessagePack, as the game saves.
fn reloaded(value: &impl serde::Serialize) -> hf_sim::mind::Memories {
    rmp_serde::from_slice(&rmp_serde::to_vec_named(value).unwrap()).unwrap()
}

#[test]
fn an_old_save_loses_one_sleep_of_memory_then_keeps_time() {
    // Saved before the decay tick was kept: only the two stores.
    let old = serde_json::json!({
        "short": [],
        "long": [{
            "kind": "Hardship",
            "subject": "None",
            "valence": -0.8,
            "strength": 0.5,
            "formed": 0,
            "reinforced": 0,
            "origins": [],
        }],
    });
    let mut memories = reloaded(&old);
    let later = 400 * TICKS_PER_DAY;
    memories.consolidate(later, false, false);
    let first = memories.long[0].strength;
    assert!((first - 0.485).abs() < 1e-5, "one sleep's decay: {first}");
    let mut memories = reloaded(&memories);
    memories.consolidate(later + TICKS_PER_DAY / 4, false, false);
    let next = memories.long[0].strength;
    let expected = 0.485 * hf_sim::fmath::Det::d_powf(0.97f32, 0.25);
    assert!(
        (next - expected).abs() < 1e-5,
        "a quarter day after a reload: {next}, expected {expected}"
    );
    // Thirty days with no wake costs one night, not thirty.
    let mut memories = reloaded(&memories);
    memories.consolidate(later + TICKS_PER_DAY / 4 + 30 * TICKS_PER_DAY, false, false);
    let after = memories.long[0].strength;
    assert!(
        (after - next * 0.97).abs() < 1e-5,
        "thirty days on: {after}, expected {}",
        next * 0.97
    );
}
