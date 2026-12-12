//! OST-547: knowledge of places moves by telling (design rule 3). A warm talk passes on where
//! the teller last saw a fruiting food plant or found good water; a cold one passes nothing.

use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::{Activity, Skill};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat meadow with two people at (20, 20) on day 30 at ten in the morning, nothing growing
/// and no food lying about.
fn meadow() -> (World, usize, usize) {
    let mut w = World::generate(5470, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    w.items.retain(|it| !it.kind.is_food());
    w.ensure_nav();
    let idx = |id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let (a, b) = (idx(ids[0]), idx(ids[1]));
    for k in [a, b] {
        let x = &mut w.agents[k];
        x.needs.hunger = 0.95;
        x.needs.thirst = 1.0;
        x.needs.rest = 0.9;
        x.needs.social = 0.9;
        x.needs.warmth = 1.0;
        x.mood = 0.5;
        x.activity = Activity::Idle;
        x.idle_ticks = 0;
    }
    (w, a, b)
}

/// One talk between `a` and `b` that ends this tick, its warmth set by their social skill.
fn talk(w: &mut World, a: usize, b: usize, social: f32) {
    let t = w.meta.tick;
    let (ia, ib) = (w.agents[a].id, w.agents[b].id);
    w.agents[a].pos = w.agents[b].pos;
    for (x, other) in [(a, ib), (b, ia)] {
        w.agents[x].relate(other, 0.9, 0.5, t);
        w.agents[x].skills.states[Skill::Social as usize].level = social;
    }
    w.agents[a].activity = Activity::Talking {
        with: ib,
        ticks_left: 1,
    };
    w.agents[b].activity = Activity::Talking {
        with: ia,
        ticks_left: 1,
    };
    hf_sim::systems::act::step(w);
    assert!(
        w.events
            .pending
            .iter()
            .any(|e| matches!(e.kind, hf_sim::events::EventKind::Talked { .. })),
        "the talk finished as a talk, not a quarrel"
    );
}

#[test]
fn a_friend_tells_where_the_berries_are() {
    let run = |social: f32| {
        let (mut w, a, b) = meadow();
        let home = w.agents[b].pos;
        let bush = TilePos::new(home.x + 25, home.y, home.z);
        w.plants
            .push(Plant::new(bush, PlantKind::BerryBush, 1.0, 1));
        // A saw it fruiting an hour and a half ago; B never has.
        let seen = w.meta.tick - 3 * TICKS_PER_HOUR / 2;
        w.agents[a].knowledge.note(
            Known::FoodPlant(bush),
            bush,
            seen,
            PlantKind::BerryBush as u16,
        );
        assert!(w.agents[b].knowledge.get(Known::FoodPlant(bush)).is_none());
        talk(&mut w, a, b, social);
        let heard = w.agents[b].knowledge.get(Known::FoodPlant(bush)).copied();
        // B, hungry and idle, back where they were, decides what to do next.
        w.agents[b].pos = home;
        w.agents[b].activity = Activity::Idle;
        w.agents[b].idle_ticks = 0;
        w.agents[b].needs.hunger = 0.3;
        hf_sim::systems::decide::step(&mut w);
        let goes = matches!(
            &w.agents[b].activity,
            Activity::Going { then, .. }
                if matches!(**then, Activity::Foraging { plant, .. } if plant == bush)
        );
        (heard, seen, goes)
    };
    // Warm (0.5 + 12/40 = 0.8): B is told, holds it as old as A's sighting, trusts it less.
    let (heard, seen, goes) = run(12.0);
    let h = heard.expect("a warm talk tells where the berries are");
    assert_eq!(
        h.seen_tick, seen,
        "the news is as old as the teller's sighting"
    );
    assert!((h.confidence - 0.6).abs() < 1e-6, "{}", h.confidence);
    assert_eq!(h.tag, PlantKind::BerryBush as u16);
    assert!(goes, "B's next forage goes to the bush they were told of");
    // Cold (0.5 + 0/40 = 0.5): nothing is passed, and B has nowhere to go for food.
    let (heard, _, goes) = run(0.0);
    assert!(heard.is_none(), "a cold talk passes nothing");
    assert!(!goes);
}

#[test]
fn a_friend_tells_of_good_water_but_not_salt() {
    let (mut w, a, b) = meadow();
    let home = w.agents[b].pos;
    let t = w.meta.tick;
    let fresh = TilePos::new(home.x + 20, home.y, home.z);
    let salt = TilePos::new(home.x, home.y + 20, home.z);
    let far = TilePos::new(home.x + 50, home.y, home.z);
    let tell = &mut w.agents[a].knowledge;
    tell.note(
        Known::Water(salt),
        salt,
        t - 10,
        hf_sim::floods::TAG_WATER_SALT,
    );
    tell.note(
        Known::Water(far),
        far,
        t - 5,
        hf_sim::floods::TAG_WATER_FRESH,
    );
    tell.note(
        Known::Water(fresh),
        fresh,
        t - 100,
        hf_sim::floods::TAG_WATER_FRESH,
    );
    talk(&mut w, a, b, 12.0);
    let mind = &w.agents[b].knowledge;
    let got = mind.get(Known::Water(fresh)).expect("fresh water told");
    assert_eq!(got.seen_tick, t - 100);
    assert!(
        mind.get(Known::Water(salt)).is_none(),
        "salt water is not told"
    );
    assert!(
        mind.get(Known::Water(far)).is_none(),
        "water 50 tiles off is not worth the telling"
    );
}

#[test]
fn nobody_is_told_of_a_bush_they_have_picked_since() {
    let (mut w, a, b) = meadow();
    let home = w.agents[b].pos;
    let bush = TilePos::new(home.x + 25, home.y, home.z);
    let t = w.meta.tick;
    w.agents[a].knowledge.note(
        Known::FoodPlant(bush),
        bush,
        t - 3 * TICKS_PER_HOUR / 2,
        PlantKind::BerryBush as u16,
    );
    // B picked it bare an hour ago: a harvest is forgotten from the map, remembered as a meal.
    w.agents[b].remember(
        t - TICKS_PER_HOUR,
        hf_sim::mind::MemKind::Meal,
        hf_sim::mind::Subject::Place(bush),
        0.3,
        0.3,
        None,
    );
    talk(&mut w, a, b, 12.0);
    assert!(
        w.agents[b].knowledge.get(Known::FoodPlant(bush)).is_none(),
        "old news of a bush B has picked since is not taken"
    );
}

#[test]
fn word_of_a_bush_seen_hours_ago_is_not_passed_on() {
    let (mut w, a, b) = meadow();
    let home = w.agents[b].pos;
    let bush = TilePos::new(home.x + 25, home.y, home.z);
    let t = w.meta.tick;
    w.agents[a].knowledge.note(
        Known::FoodPlant(bush),
        bush,
        t - 3 * TICKS_PER_HOUR,
        PlantKind::BerryBush as u16,
    );
    talk(&mut w, a, b, 12.0);
    assert!(
        w.agents[b].knowledge.get(Known::FoodPlant(bush)).is_none(),
        "fruit seen three hours ago is not news"
    );
}
