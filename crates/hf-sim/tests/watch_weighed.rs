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
