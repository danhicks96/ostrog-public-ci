//! #1714: how a community is faring counts those alive and expected back from the road as still
//! its people, so a journey is not a population loss. The dead, the captive and those gone for
//! good still are, and the food in store is still shared among those who are here.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Eight people of one community, a peak of eight on record at the evening of day 11 while there
/// was plenty, then `meals` in store, the events cleared.
fn staged(meals: u32) -> (World, Vec<AgentId>) {
    let mut w = World::generate(3531, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(8);
    w.meta.autoplan = false;
    w.items.clear();
    let home = w.communities[0].home;
    w.drop_item(ItemKind::Meal, 200, home.offset(3, 3, 0));
    evening(&mut w, 11);
    assert_eq!(w.communities[0].peak, 8);
    assert_eq!(w.communities[0].fate, 0, "thriving to begin with");
    // Then the store is what the case wants.
    w.items.clear();
    w.drop_item(ItemKind::Meal, meals, home.offset(3, 3, 0));
    w.events.pending.clear();
    (w, ids)
}

fn evening(w: &mut World, day: u64) {
    w.meta.tick = day * TICKS_PER_DAY + 20 * TICKS_PER_HOUR + 7;
    hf_sim::fate::step(w);
}

/// Off the map as every departure leaves them; on a journey of their own if `journey`.
fn send_away(w: &mut World, who: &[AgentId], journey: bool) {
    for id in who {
        let i = w.agents.iter().position(|a| a.id == *id).unwrap();
        let mut a = w.agents.remove(i);
        a.activity = hf_sim::mind::activity::Activity::Idle;
        a.path.clear();
        if journey {
            a.journey = Some((
                w.meta.tick + 10 * TICKS_PER_DAY,
                "Greywater".to_string(),
                "trade".to_string(),
            ));
        }
        w.overworld.away.push(a);
    }
}

/// What the evening's fate step said of the community: its stage and every `Faring` account.
fn faring(w: &World) -> (u8, Vec<(String, String)>) {
    let said = w
        .events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Faring { now, why, .. } => Some((now.clone(), why.clone())),
            _ => None,
        })
        .collect();
    (w.communities[0].fate, said)
}

fn last_ones(w: &World) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::LastOne { .. }))
        .count()
}

#[test]
fn people_on_a_journey_are_not_a_population_loss() {
    let (mut w, ids) = staged(200);
    send_away(&mut w, &ids[..5], true);
    evening(&mut w, 12);
    assert_eq!(faring(&w), (0, vec![]), "five on the road, nobody gone");
    // And back again.
    let back: Vec<_> = w.overworld.away.drain(..).collect();
    for mut a in back {
        a.journey = None;
        w.agents.push(a);
    }
    evening(&mut w, 13);
    assert_eq!(faring(&w), (0, vec![]));
}

#[test]
fn an_all_present_community_stays_thriving() {
    let (mut w, _) = staged(200);
    evening(&mut w, 12);
    assert_eq!(faring(&w), (0, vec![]));
}

#[test]
fn five_dead_are_still_a_population_loss() {
    let (mut w, ids) = staged(200);
    for id in &ids[..5] {
        hf_sim::systems::life::die(&mut w, *id, "starvation".into());
    }
    w.events.pending.clear();
    evening(&mut w, 12);
    assert_eq!(
        faring(&w),
        (2, vec![("failing".to_string(), "3 left of 8".to_string())])
    );
}

#[test]
fn people_off_the_map_with_no_journey_are_still_a_loss() {
    // The captive, or one gone for good, is not expected back.
    let (mut w, ids) = staged(200);
    send_away(&mut w, &ids[..5], false);
    evening(&mut w, 12);
    assert_eq!(
        faring(&w),
        (2, vec![("failing".to_string(), "3 left of 8".to_string())])
    );
}

#[test]
fn the_dead_do_not_come_back_with_the_travellers() {
    // Two dead and three on the road of eight: three here, two gone: a loss of the dead only,
    // which is not yet enough to fail.
    let (mut w, ids) = staged(200);
    for id in &ids[..2] {
        hf_sim::systems::life::die(&mut w, *id, "starvation".into());
    }
    send_away(&mut w, &ids[2..5], true);
    w.events.pending.clear();
    evening(&mut w, 12);
    assert_eq!(faring(&w), (0, vec![]));
}

#[test]
fn the_store_is_still_shared_among_those_who_are_here() {
    // Three here with two meals between them is nothing to eat, however many are on the road.
    let (mut w, ids) = staged(2);
    send_away(&mut w, &ids[..5], true);
    w.events.pending.clear();
    evening(&mut w, 12);
    assert_eq!(
        faring(&w),
        (
            2,
            vec![(
                "failing".to_string(),
                "almost nothing left to eat".to_string()
            )]
        ),
        "the food, not the headcount"
    );
}

#[test]
fn the_last_one_is_not_the_last_while_the_rest_are_on_the_road() {
    let (mut w, ids) = staged(200);
    send_away(&mut w, &ids[..7], true);
    evening(&mut w, 12);
    assert_eq!(last_ones(&w), 0, "seven are on the road");
    // Control: the same with the seven dead.
    let (mut w, ids) = staged(200);
    for id in &ids[..7] {
        hf_sim::systems::life::die(&mut w, *id, "starvation".into());
    }
    w.events.pending.clear();
    evening(&mut w, 12);
    assert_eq!(last_ones(&w), 1);
}
