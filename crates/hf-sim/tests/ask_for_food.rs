//! #362: a hungry person asks the one they are talking to for food, from their own need. The
//! helper gives one portion they carry (an item moved, none made) when they are fed and like
//! the asker or owe them, and not in a feud; a helper who could and will not cools the asker
//! a little. Nobody asks with food on them, and nobody asks twice in a day.

use hf_sim::agents::Species;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

struct Scene {
    w: World,
    asker: AgentId,
    helper: AgentId,
}

fn scene(asker_hunger: f32, helper_hunger: f32, opinion: f32) -> Scene {
    let mut w = World::generate(362, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.retain(|a| a.species != Species::Person);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let asker = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    let helper = w.spawn_agent(Species::Person, TilePos::new(31, 30, 2));
    for (id, hunger) in [(asker, asker_hunger), (helper, helper_hunger)] {
        w.agents
            .iter_mut()
            .find(|a| a.id == id)
            .unwrap()
            .needs
            .hunger = hunger;
    }
    let tick = w.meta.tick;
    w.agents
        .iter_mut()
        .find(|a| a.id == helper)
        .unwrap()
        .relate(asker, opinion, 0.5, tick);
    w.create_item(ItemKind::Meal, 3, ItemPlace::Carried(helper), 0.6, "test");
    Scene { w, asker, helper }
}

fn carried(w: &World, who: AgentId) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Meal && it.place == ItemPlace::Carried(who))
        .map(|it| it.count)
        .sum()
}

/// They talk; the social weave reads it.
fn talk(s: &mut Scene) {
    let tick = s.w.meta.tick;
    s.w.last_events = vec![Event {
        id: EventId(1),
        tick,
        at: None,
        severity: Severity::Trace,
        kind: EventKind::Talked {
            a: s.asker,
            b: s.helper,
            warmth: 0.3,
        },
    }];
    hf_sim::social::observe(&mut s.w);
}

fn gifts(w: &World, by: AgentId, to: AgentId) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::GaveFood { by: b, to: t } if b == by && t == to))
        .count()
}

#[test]
fn a_hungry_person_asks_a_friend_and_one_real_portion_moves() {
    let mut s = scene(0.1, 0.9, 0.5);
    let total = carried(&s.w, s.helper);
    talk(&mut s);
    assert_eq!(
        carried(&s.w, s.helper),
        total - 1,
        "the helper's stack fell by one"
    );
    assert_eq!(carried(&s.w, s.asker), 1, "the asker holds the portion");
    assert_eq!(gifts(&s.w, s.helper, s.asker), 1);
}

#[test]
fn a_feud_or_ill_will_refuses_and_cools_the_asker() {
    let mut s = scene(0.1, 0.9, -0.6);
    let before =
        s.w.agents
            .iter()
            .find(|a| a.id == s.asker)
            .unwrap()
            .opinion_of(s.helper);
    talk(&mut s);
    assert_eq!(carried(&s.w, s.asker), 0, "ill will gives nothing");
    let after =
        s.w.agents
            .iter()
            .find(|a| a.id == s.asker)
            .unwrap()
            .opinion_of(s.helper);
    assert!(
        after < before,
        "the refusal cooled the asker: {before} -> {after}"
    );
}

#[test]
fn a_hungry_helper_or_a_fed_asker_or_an_asker_with_food_does_not_ask() {
    let mut hungry_helper = scene(0.1, 0.3, 0.5);
    talk(&mut hungry_helper);
    assert_eq!(carried(&hungry_helper.w, hungry_helper.asker), 0);

    let mut fed_asker = scene(0.9, 0.9, 0.5);
    talk(&mut fed_asker);
    assert_eq!(carried(&fed_asker.w, fed_asker.asker), 0);

    let mut has_food = scene(0.1, 0.9, 0.5);
    let asker = has_food.asker;
    has_food
        .w
        .create_item(ItemKind::Meal, 1, ItemPlace::Carried(asker), 0.6, "test");
    talk(&mut has_food);
    assert_eq!(carried(&has_food.w, has_food.helper), 3, "nothing moved");
}

#[test]
fn nobody_asks_twice_in_a_day_or_from_far_away() {
    let mut s = scene(0.1, 0.9, 0.5);
    talk(&mut s);
    // The portion is eaten; still hungry the same day: no second ask.
    s.w.items
        .retain(|it| it.place != ItemPlace::Carried(s.asker));
    talk(&mut s);
    assert_eq!(carried(&s.w, s.asker), 0, "once a day");

    let mut far = scene(0.1, 0.9, 0.5);
    let helper = far.helper;
    far.w
        .agents
        .iter_mut()
        .find(|a| a.id == helper)
        .unwrap()
        .pos = TilePos::new(45, 30, 2);
    talk(&mut far);
    assert_eq!(carried(&far.w, far.asker), 0, "out of reach");
}

#[test]
fn a_helper_never_gives_away_their_last_portion() {
    let mut s = scene(0.1, 0.9, 0.5);
    // Leave the helper exactly one portion.
    let helper = s.helper;
    s.w.items
        .retain(|it| it.place != ItemPlace::Carried(helper));
    s.w.create_item(ItemKind::Meal, 1, ItemPlace::Carried(helper), 0.6, "test");
    talk(&mut s);
    assert_eq!(carried(&s.w, s.asker), 0, "the last portion stays");
    assert_eq!(carried(&s.w, s.helper), 1);
}
