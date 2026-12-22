//! #1720: someone left on a ledge a storey up climbs down only if they are awake and able to; a
//! sleeper waits to wake; a small child, or someone whose legs or hands are gone, is lifted down by
//! another of their community who can, and it is the one who lifted them whose choice is on record.
//! (#447 and the stranded-party case keep their rescue: tests/rescue.rs.)

use hf_sim::body::{Part, PartState};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Tile;
use hf_sim::World;

/// A party of `n` on flat ground with a three-by-three ledge at 3 that nothing joins to the
/// ground, and the first of them standing on its edge. Returns the world and their ids.
fn ledge(seed: u64, n: usize) -> (World, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(24, 24, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    for y in 40..=42 {
        for x in 40..=42 {
            w.grid.set(
                TilePos::new(x, y, 2),
                Tile::solid(hf_sim::world::Material::SOIL),
            );
        }
    }
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let up = TilePos::new(40, 41, 3);
    let i = at(&w, ids[0]);
    w.agents[i].pos = up;
    w.agents[i].from = up;
    w.agents[i].path.clear();
    w.ensure_nav();
    let home = w.communities[0].home;
    assert!(
        !w.nav.as_ref().unwrap().reach(up, home),
        "the ledge is cut off"
    );
    (w, ids)
}

fn at(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// The hour's rescue step, `k` hours on from eight in the morning.
fn rescue(w: &mut World, k: u64) {
    w.meta.tick = (8 + k) * TICKS_PER_HOUR + 900;
    hf_sim::systems::rescue::step(w);
}

fn chose(w: &World) -> Vec<(AgentId, String)> {
    w.events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Chose { agent, what, .. } => Some((*agent, what.clone())),
            _ => None,
        })
        .collect()
}

fn down(w: &World, id: AgentId) -> bool {
    let a = &w.agents[at(w, id)];
    a.pos.z == 2 && w.nav.as_ref().unwrap().reach(a.pos, w.communities[0].home)
}

fn lose_all_limbs(w: &mut World, id: AgentId) {
    let i = at(w, id);
    for p in [Part::ARM_L, Part::ARM_R, Part::LEG_L, Part::LEG_R] {
        w.agents[i].body.parts.insert(p, PartState::Lost);
    }
}

#[test]
fn an_awake_able_adult_still_climbs_down_and_it_is_their_choice() {
    let (mut w, ids) = ledge(7419, 3);
    rescue(&mut w, 0);
    assert!(down(&w, ids[0]));
    assert_eq!(chose(&w), vec![(ids[0], "climbed down".to_string())]);
}

#[test]
fn a_sleeper_waits_for_the_morning_and_keeps_their_sleep() {
    let (mut w, ids) = ledge(7419, 3);
    let i = at(&w, ids[0]);
    let until = w.meta.tick + 6 * TICKS_PER_HOUR;
    w.agents[i].activity = Activity::Sleeping { bed: None, until };
    rescue(&mut w, 0);
    assert_eq!(w.agents[i].pos.z, 3, "still on the ledge");
    assert!(
        matches!(w.agents[i].activity, Activity::Sleeping { until: u, .. } if u == until),
        "their sleep is not lost to a climb nobody saw"
    );
    assert!(chose(&w).is_empty(), "no choice on record");
    // Awake, the next hour they climb down as ever.
    w.agents[i].activity = Activity::Idle;
    rescue(&mut w, 1);
    assert!(down(&w, ids[0]));
    assert_eq!(chose(&w), vec![(ids[0], "climbed down".to_string())]);
}

#[test]
fn an_infant_is_lifted_down_by_one_who_can_and_that_is_whose_choice_it_is() {
    let (mut w, ids) = ledge(7419, 3);
    let i = at(&w, ids[0]);
    w.agents[i].born = w.meta.tick as i64;
    let name = w.agents[i].name.clone();
    rescue(&mut w, 0);
    assert!(down(&w, ids[0]), "down off the ledge");
    let on_record = chose(&w);
    assert_eq!(on_record.len(), 1, "{on_record:?}");
    assert_ne!(on_record[0].0, ids[0], "the infant chose nothing");
    assert!(
        on_record[0].1 == format!("lifted {name} down"),
        "{}",
        on_record[0].1
    );
    assert!(!on_record.iter().any(|(_, what)| what == "climbed down"));
}

#[test]
fn an_adult_with_neither_legs_nor_hands_is_lifted_down_too() {
    let (mut w, ids) = ledge(7419, 3);
    lose_all_limbs(&mut w, ids[0]);
    rescue(&mut w, 0);
    assert!(down(&w, ids[0]));
    let on_record = chose(&w);
    assert_eq!(on_record.len(), 1, "{on_record:?}");
    assert_ne!(on_record[0].0, ids[0]);
    assert!(on_record[0].1.starts_with("lifted "), "{}", on_record[0].1);
}

#[test]
fn with_nobody_able_to_lift_them_they_wait_and_no_choice_is_made_up() {
    let (mut w, ids) = ledge(7419, 3);
    let i = at(&w, ids[0]);
    w.agents[i].born = w.meta.tick as i64;
    // The others are asleep: nobody to lift.
    for id in &ids[1..] {
        let j = at(&w, *id);
        let until = w.meta.tick + 6 * TICKS_PER_HOUR;
        w.agents[j].activity = Activity::Sleeping { bed: None, until };
    }
    rescue(&mut w, 0);
    assert_eq!(w.agents[i].pos.z, 3, "still on the ledge");
    assert!(chose(&w).is_empty(), "nobody chose anything");
    // Someone wakes: the next hour they are lifted down.
    let j = at(&w, ids[1]);
    w.agents[j].activity = Activity::Idle;
    rescue(&mut w, 1);
    assert!(down(&w, ids[0]));
    assert_eq!(chose(&w).len(), 1);
}

#[test]
fn a_stranded_party_with_an_infant_climbs_down_and_the_infant_is_lifted_after() {
    let (mut w, ids) = ledge(5231, 3);
    let up = w.agents[at(&w, ids[0])].pos;
    for id in &ids {
        let j = at(&w, *id);
        w.agents[j].pos = up;
        w.agents[j].from = up;
        w.agents[j].path.clear();
    }
    let infant = at(&w, ids[2]);
    w.agents[infant].born = w.meta.tick as i64;
    w.ensure_nav();
    rescue(&mut w, 0);
    rescue(&mut w, 1);
    for id in &ids {
        assert!(down(&w, *id), "{id:?} is down");
    }
    let on_record = chose(&w);
    assert_eq!(
        on_record
            .iter()
            .filter(|(_, what)| what == "climbed down")
            .count(),
        2,
        "the two who could"
    );
    assert!(on_record
        .iter()
        .any(|(by, what)| *by != ids[2] && what.starts_with("lifted ")));
    assert!(!on_record
        .iter()
        .any(|(by, what)| *by == ids[2] && what == "climbed down"));
}

#[test]
fn someone_already_able_to_reach_home_is_untouched() {
    let (mut w, ids) = ledge(7419, 3);
    let i = at(&w, ids[1]);
    let before = w.agents[i].pos;
    w.agents[i].born = w.meta.tick as i64;
    rescue(&mut w, 0);
    assert_eq!(w.agents[i].pos, before);
    assert!(chose(&w).iter().all(|(by, _)| *by != ids[1]));
}
