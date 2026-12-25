//! W578 (S2-8): the night watch is weighed like any other choice. A named watcher keeps the post
//! when the duty, their fear for the settlement and the regard they are held in outweigh how
//! tired, thirsty, hungry and cold they are, and leaves it when they do not.

use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::{Activity, Stay};
use hf_sim::threat::{watch_pull, Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat site, three founders at home, and strangers camped `camp_at` tiles east, at 03:00.
fn night(camp_at: i32) -> (World, Vec<hf_sim::ids::AgentId>) {
    let mut p = GenParams::small();
    p.width = 64;
    p.height = 64;
    let mut w = World::generate(578, p);
    w.flatten(2, 2, 60, 60, 1);
    let home = TilePos::new(30, 30, 2);
    w.meta.founding_site = home;
    w.meta.tick = 2 * TICKS_PER_DAY + 3 * TICKS_PER_HOUR + 28;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.ensure_nav();
    for id in &ids {
        let a = w.agents.iter_mut().find(|a| a.id == *id).unwrap();
        a.pos = home;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        a.needs.rest = 1.0;
        a.activity = Activity::Idle;
    }
    let camp = home.offset(camp_at, 0, 0);
    let raider = w.spawn_agent(Species::Person, camp);
    w.bands.push(Band {
        id: 1,
        site: 0,
        site_name: "test camp".into(),
        members: vec![raider],
        size: 1,
        camp,
        state: BandState::Camped(w.meta.tick),
        formed: w.meta.tick,
        want: 12,
        taken: 0,
        lost: 0,
        sighted: true,
        welcomed: false,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        envoys: Vec::new(),
        eaten: 0,
        night: (w.meta.tick + 2 * TICKS_PER_HOUR) / TICKS_PER_DAY,
        night_taken: 3,
        remembered: false,
        seen: Vec::new(),
        heard: Vec::new(),
        host: false,
        captives: Vec::new(),
    });
    (w, ids)
}

fn pull(w: &World, id: hf_sim::ids::AgentId) -> f32 {
    watch_pull(w, w.agents.iter().find(|a| a.id == id).unwrap())
}

#[test]
fn a_fed_rested_person_with_strangers_near_holds_the_post() {
    let (w, ids) = night(10);
    assert!(pull(&w, ids[0]) > 0.5);
}

#[test]
fn the_same_tiredness_is_weighed_against_how_great_the_danger_is() {
    let (mut near, ids) = night(5);
    let (mut far, ids_far) = night(39);
    for (w, id) in [(&mut near, ids[0]), (&mut far, ids_far[0])] {
        w.agents.iter_mut().find(|a| a.id == id).unwrap().needs.rest = 0.4;
    }
    assert!(pull(&near, ids[0]) > 0.0, "fear holds a tired watcher");
    assert!(
        pull(&far, ids_far[0]) < 0.0,
        "with little to fear they leave"
    );
}

#[test]
fn a_worn_out_thirsty_watcher_leaves_even_with_strangers_close() {
    let (mut w, ids) = night(5);
    let a = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
    a.needs.rest = 0.05;
    a.needs.thirst = 0.2;
    assert!(pull(&w, ids[0]) < 0.0);
}

#[test]
fn a_named_watcher_who_weighs_the_post_keeps_it_and_one_who_does_not_leaves() {
    let step = |w: &mut World| {
        w.meta.tick += 1;
        hf_sim::systems::decide::step(w);
        hf_sim::systems::act::step(w);
        hf_sim::systems::movement::step(w);
    };
    for (rest, keeps) in [(1.0, true), (0.05, false)] {
        let (mut w, ids) = night(10);
        let until = w.meta.tick + 2 * TICKS_PER_HOUR;
        w.communities[0].watch = Some((ids[0], until));
        {
            let a = w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap();
            a.needs.rest = rest;
            a.needs.thirst = if keeps { 1.0 } else { 0.2 };
        }
        let post = hf_sim::threat::watch_post(
            &w,
            w.agents.iter().find(|a| a.id == ids[0]).unwrap(),
            w.meta.tick,
        )
        .unwrap();
        w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap().pos = post;
        for _ in 0..400 {
            step(&mut w);
            let a = w.agents.iter().find(|a| a.id == ids[0]).unwrap();
            if !matches!(a.activity, Activity::Idle | Activity::Going { .. }) {
                break;
            }
        }
        let on = matches!(
            w.agents.iter().find(|a| a.id == ids[0]).unwrap().activity,
            Activity::Staying {
                why: Stay::KeepingWatch,
                ..
            }
        );
        let act = format!(
            "{:?}",
            w.agents.iter().find(|a| a.id == ids[0]).unwrap().activity
        );
        assert_eq!(on, keeps, "rest {rest}: {act}");
    }
}

/// Where the two rules differ: rest 0.3 and otherwise well, strangers 39 tiles off. The old
/// bars (rest at least 0.15, water above 0.3) kept such a watcher; weighed, there is little to
/// fear and the night is hard, so they are not named and a named one leaves.
#[test]
fn someone_who_would_only_leave_the_post_is_not_named_to_it() {
    let (mut w, ids) = night(39);
    for id in &ids {
        w.agents
            .iter_mut()
            .find(|a| a.id == *id)
            .unwrap()
            .needs
            .rest = 0.3;
    }
    let cid = w.communities[0].id;
    let named = hf_sim::threat::watch_candidates(&w, cid, 22, None);
    assert!(
        named.is_empty(),
        "named though they would only leave: {named:?}"
    );
    // Strangers close: the same tiredness is worth bearing, and they are named.
    let (mut near, ids) = night(5);
    for id in &ids {
        near.agents
            .iter_mut()
            .find(|a| a.id == *id)
            .unwrap()
            .needs
            .rest = 0.4;
    }
    let cid = near.communities[0].id;
    assert!(!hf_sim::threat::watch_candidates(&near, cid, 22, None).is_empty());
}

#[test]
fn a_named_watcher_at_rest_point_three_with_a_far_camp_leaves_the_post() {
    let (mut w, ids) = night(39);
    let until = w.meta.tick + 2 * TICKS_PER_HOUR;
    w.communities[0].watch = Some((ids[0], until));
    w.agents
        .iter_mut()
        .find(|a| a.id == ids[0])
        .unwrap()
        .needs
        .rest = 0.3;
    let post = hf_sim::threat::watch_post(
        &w,
        w.agents.iter().find(|a| a.id == ids[0]).unwrap(),
        w.meta.tick,
    )
    .unwrap();
    w.agents.iter_mut().find(|a| a.id == ids[0]).unwrap().pos = post;
    for _ in 0..400 {
        w.meta.tick += 1;
        hf_sim::systems::decide::step(&mut w);
        hf_sim::systems::act::step(&mut w);
        hf_sim::systems::movement::step(&mut w);
    }
    let a = w.agents.iter().find(|a| a.id == ids[0]).unwrap();
    assert!(
        !matches!(
            a.activity,
            Activity::Staying {
                why: Stay::KeepingWatch,
                ..
            }
        ),
        "{:?}",
        a.activity
    );
}

#[test]
fn strangers_who_have_already_taken_from_the_stores_weigh_more_than_ones_who_only_arrived() {
    // The same far camp and the same tired person: the camp that has taken food is a danger they
    // know of, so they weigh the post more heavily than for one that has only arrived.
    let (mut arrived, ids) = night(35);
    let (mut thieves, ids_t) = night(35);
    for (w, id) in [(&mut arrived, ids[0]), (&mut thieves, ids_t[0])] {
        w.agents.iter_mut().find(|a| a.id == id).unwrap().needs.rest = 0.5;
    }
    thieves.bands[0].taken = 6;
    let a = pull(&arrived, ids[0]);
    let t = pull(&thieves, ids_t[0]);
    assert!(t > a, "taken {t} arrived {a}");
    // And nothing taken adds nothing: the arrived camp is weighed as before.
    thieves.bands[0].taken = 0;
    assert_eq!(pull(&thieves, ids_t[0]), a);
}
