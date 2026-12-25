//! #1904: a grave visit and a sweep of a room are offered only for a marker or dirt the person
//! can see with their own eyes as they are just now (blindness, a lost eye or dusk shorten how far
//! those reach), on top of the same level and an unblocked line. A marker they remember or a
//! placed order stays a path of its own. Each case is the real deliberation step, staged twice:
//! the sighted noon arm that is offered, and the arm with only the eyes or the hour changed.

use hf_sim::body::{Part, PartState};
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::activity::Activity;
use hf_sim::mind::bereavement::{Bereavement, Tie};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::Dispositions;
use hf_sim::society::HousePlan;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// How many of a person's eyes are gone.
fn lose_eyes(w: &mut World, i: usize, eyes: u8) {
    for part in [Part::EYE_L, Part::EYE_R].into_iter().take(eyes as usize) {
        w.agents[i].body.parts.insert(part, PartState::Lost);
    }
}

fn reach(w: &World, i: usize) -> i32 {
    hf_sim::systems::perceive::sight_radius(w, &w.agents[i], w.meta.tick)
}

/// A clear sky for the staged hour, on purpose: these tests are about the eyes and the hour, not
/// the weather. Since #1741 the sky shortens sight above ground, and the seed's own can be
/// overcast at noon.
fn clear_sky(w: &mut World) {
    w.force_weather = Some(hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: if hf_sim::time::Calendar::is_night(w.meta.tick) {
            0.0
        } else {
            1.0
        },
        ..Default::default()
    });
}

// ---- the grave ----

/// A flat valley with a widow, fed and rested, at (24, 30) and a grave for her partner `dx`
/// tiles east of her, its marker standing there, at `hour` of the fifth day after founding with
/// `eyes` of her eyes lost. Nothing is in her knowledge.
fn staged_grave(seed: u64, dx: i32, hour: u64, eyes: u8) -> (World, AgentId, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let at = TilePos::new(24, 30, 2);
    w.meta.founding_site = at;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let (dead, wid) = (ids[0], ids[1]);
    let home = w.communities[0].home;
    w.drop_item(ItemKind::Meal, 120, home.offset(3, 3, 0));
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + hour * TICKS_PER_HOUR;
    clear_sky(&mut w);
    let tick = w.meta.tick;
    let me = w.grid.surface(at.x, at.y);
    let wi = w.agents.iter().position(|a| a.id == wid).unwrap();
    w.agents[wi].pos = me;
    w.agents[wi].activity = Activity::Idle;
    w.agents[wi].idle_ticks = 0;
    w.agents[wi].needs.hunger = 1.0;
    w.agents[wi].needs.thirst = 1.0;
    w.agents[wi].needs.rest = 1.0;
    w.agents[wi].bereaved.push(Bereavement {
        who: dead,
        tie: Tie::Partner,
        bond: 0.9,
        since: tick - 2 * TICKS_PER_DAY,
    });
    lose_eyes(&mut w, wi, eyes);
    let di = w.agents.iter().position(|a| a.id == dead).unwrap();
    w.agents[di].alive = false;
    w.agents[di].pos = w.grid.surface(at.x, at.y + 20);
    let grave = w.grid.surface(me.x + dx, me.y);
    let ev = w.events.push(
        tick,
        None,
        Severity::Major,
        EventKind::Died {
            agent: dead,
            cause: "fever".into(),
        },
    );
    w.place_structure(StructureKind::Grave, grave, Material::SOIL, false);
    w.graves.push(hf_sim::accounts::Grave {
        pos: grave,
        dead,
        death: ev,
        rite: ev,
        laid: tick,
        words: None,
    });
    w.rebuild_caches();
    w.ensure_nav();
    w.events.drain();
    (w, wid, grave)
}

/// One round of deliberation for the widow with her decisions traced: whether a grave to stand
/// at was among her options.
fn grave_offered(w: &mut World, wid: AgentId) -> bool {
    w.trace_why(Some(wid));
    hf_sim::systems::decide::step(w);
    w.why
        .as_ref()
        .and_then(|t| t.cycles.back())
        .is_some_and(|c| c.options.iter().any(|o| o.what.contains("grave")))
}

/// Stage the widow with the given eyes at the given hour, and measure how far she sees there.
fn widow_reach(seed: u64, hour: u64, eyes: u8) -> i32 {
    let (w, wid, _) = staged_grave(seed, 1, hour, eyes);
    let i = w.agents.iter().position(|a| a.id == wid).unwrap();
    reach(&w, i)
}

#[test]
fn a_grave_at_the_edge_of_a_sighted_noon_is_offered() {
    // The control: twelve tiles off in daylight with two eyes, nothing between.
    let (mut w, wid, grave) = staged_grave(2921, 12, 12, 0);
    let i = w.agents.iter().position(|a| a.id == wid).unwrap();
    assert_eq!(reach(&w, i), 12);
    assert!(hf_sim::mind::perception::can_see(
        &w.grid,
        w.agents[i].pos,
        grave
    ));
    assert!(grave_offered(&mut w, wid));
}

#[test]
fn a_blind_widow_is_offered_no_grave_she_cannot_see() {
    for dx in [12, 2] {
        let (mut w, wid, grave) = staged_grave(2921, dx, 12, 2);
        let i = w.agents.iter().position(|a| a.id == wid).unwrap();
        assert_eq!(reach(&w, i), 0);
        // The line is clear and the grave stands in the fixed radius: only her eyes differ.
        assert!(hf_sim::mind::perception::can_see(
            &w.grid,
            w.agents[i].pos,
            grave
        ));
        assert!(!grave_offered(&mut w, wid), "dx {dx}");
    }
}

#[test]
fn one_eye_carries_less_far_and_the_grave_beyond_it_is_not_offered() {
    let r = widow_reach(2921, 12, 1);
    assert!(0 < r && r < 12, "{r}");
    let (mut w, wid, _) = staged_grave(2921, 12, 12, 1);
    assert!(!grave_offered(&mut w, wid), "12 tiles with a reach of {r}");
    // Just inside her own reach the same grave is offered: the reach, not the eye, decides.
    let (mut w, wid, _) = staged_grave(2921, r, 12, 1);
    assert!(grave_offered(&mut w, wid), "{r} tiles with a reach of {r}");
    let (mut w, wid, _) = staged_grave(2921, r + 1, 12, 1);
    assert!(
        !grave_offered(&mut w, wid),
        "{} tiles with a reach of {r}",
        r + 1
    );
}

#[test]
fn at_night_the_grave_must_lie_within_what_the_dark_lets_her_see() {
    let r = widow_reach(2921, 22, 0);
    assert!(0 < r && r < 12, "{r}");
    let (mut w, wid, _) = staged_grave(2921, 12, 22, 0);
    assert!(!grave_offered(&mut w, wid), "12 tiles with a reach of {r}");
    let (mut w, wid, _) = staged_grave(2921, r, 22, 0);
    assert!(grave_offered(&mut w, wid), "{r} tiles with a reach of {r}");
}

#[test]
fn a_blind_widow_still_goes_to_a_grave_she_remembers() {
    // The independent path: the marker was noticed once, so it is known whatever her eyes do.
    let (mut w, wid, grave) = staged_grave(2921, 12, 12, 2);
    let sid = w
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::Grave && s.pos == grave)
        .unwrap()
        .id;
    let tick = w.meta.tick;
    let i = w.agents.iter().position(|a| a.id == wid).unwrap();
    w.agents[i]
        .knowledge
        .note(Known::Structure(sid), grave, tick - TICKS_PER_DAY, 0);
    assert!(grave_offered(&mut w, wid));
}

#[test]
fn a_sleeping_widow_is_offered_no_grave_even_in_sight() {
    let (mut w, wid, _) = staged_grave(2921, 8, 12, 0);
    let i = w.agents.iter().position(|a| a.id == wid).unwrap();
    let until = w.meta.tick + 4 * TICKS_PER_HOUR;
    w.agents[i].activity = Activity::Sleeping { bed: None, until };
    assert!(!grave_offered(&mut w, wid));
}

// ---- the sweep ----

/// A secure day on day 30 at `hour`: one fed, rested, orderly, late-sleeping resident at (20, 20)
/// with `eyes` of their eyes lost, meals in store, and a house of their community whose floor is the twelve
/// tiles from `dx` - 1 to `dx` + 2 east of them, y 19..22, with 0.7 of dirt walked in over the
/// one tile `dx` tiles east of them. Nothing is in their way.
fn staged_dirt(seed: u64, dx: i32, hour: u64, eyes: u8) -> (World, usize) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * hour;
    clear_sky(&mut w);
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    {
        let a = &mut w.agents[i];
        a.pos = TilePos::new(20, 20, 2);
        a.from = a.pos;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.needs.hunger = 0.95;
        a.needs.rest = 0.9;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
        a.needs.thirst = 1.0;
        a.mood = 0.0;
        a.stress = 0.0;
        a.knowledge.map.clear();
        a.traits.list.clear();
        // A late sleeper, so that ten at night is still an hour they are up, in the dark.
        a.rhythm = Some(hf_sim::genetics::Rhythm {
            offset_h: 1.5,
            need_h: 8.0,
            light: 0.5,
        });
        a.dispositions = Some(Dispositions {
            order: 0.9,
            ..Dispositions::default()
        });
    }
    lose_eyes(&mut w, i, eyes);
    w.drop_item(ItemKind::Meal, 30, TilePos::new(22, 18, 2));
    let mut floor = Vec::new();
    for y in 19..22 {
        for x in (20 + dx - 1)..(20 + dx + 3) {
            floor.push(TilePos::new(x, y, 2));
        }
    }
    let cid = w.agents[i].community.expect("the party has a community");
    {
        let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        c.house_sites.push(floor[0]);
        c.house_stage.push(3);
        c.house_plans.push(HousePlan {
            floor: floor.clone(),
            ..HousePlan::default()
        });
    }
    w.floor_dirt.insert(TilePos::new(20 + dx, 20, 2), 0.7);
    w.rebuild_caches();
    w.ensure_nav();
    w.events.drain();
    (w, i)
}

fn sweep_offered(w: &mut World, i: usize) -> bool {
    let id = w.agents[i].id;
    w.trace_why(Some(id));
    hf_sim::systems::decide::step(w);
    w.why
        .as_ref()
        .and_then(|t| t.cycles.back())
        .is_some_and(|c| c.options.iter().any(|o| o.what.contains("sweep the floor")))
}

fn resident_reach(seed: u64, hour: u64, eyes: u8) -> i32 {
    let (w, i) = staged_dirt(seed, 1, hour, eyes);
    reach(&w, i)
}

#[test]
fn dirt_at_the_edge_of_a_sighted_noon_offers_the_sweeping() {
    // The control: twelve tiles off in daylight with two eyes, nothing between.
    let (mut w, i) = staged_dirt(2931, 12, 12, 0);
    assert_eq!(reach(&w, i), 12);
    assert!(hf_sim::mind::perception::can_see(
        &w.grid,
        w.agents[i].pos,
        TilePos::new(32, 20, 2)
    ));
    assert!(sweep_offered(&mut w, i));
}

#[test]
fn a_blind_resident_is_offered_no_sweeping_of_dirt_they_cannot_see() {
    for dx in [12, 2] {
        let (mut w, i) = staged_dirt(2931, dx, 12, 2);
        assert_eq!(reach(&w, i), 0);
        assert!(
            hf_sim::mind::perception::can_see(
                &w.grid,
                w.agents[i].pos,
                TilePos::new(20 + dx, 20, 2)
            ),
            "the line is clear and the dirt is in the fixed radius"
        );
        assert!(!sweep_offered(&mut w, i), "dx {dx}");
    }
}

#[test]
fn one_eye_carries_less_far_and_the_dirt_beyond_it_is_not_offered() {
    let r = resident_reach(2931, 12, 1);
    assert!(0 < r && r < 12, "{r}");
    let (mut w, i) = staged_dirt(2931, 12, 12, 1);
    assert!(!sweep_offered(&mut w, i), "12 tiles with a reach of {r}");
    let (mut w, i) = staged_dirt(2931, r, 12, 1);
    assert!(sweep_offered(&mut w, i), "{r} tiles with a reach of {r}");
    let (mut w, i) = staged_dirt(2931, r + 1, 12, 1);
    assert!(
        !sweep_offered(&mut w, i),
        "{} tiles with a reach of {r}",
        r + 1
    );
}

#[test]
fn at_night_the_dirt_must_lie_within_what_the_dark_lets_them_see() {
    let r = resident_reach(2931, 22, 0);
    assert!(0 < r && r < 12, "{r}");
    let (mut w, i) = staged_dirt(2931, 12, 22, 0);
    assert!(!sweep_offered(&mut w, i), "12 tiles with a reach of {r}");
    let (mut w, i) = staged_dirt(2931, r, 22, 0);
    assert!(sweep_offered(&mut w, i), "{r} tiles with a reach of {r}");
}

#[test]
fn a_blind_resident_still_takes_up_a_placed_order_to_sweep() {
    // The independent path: a placed order is known work and does not wait on seeing the room.
    let (mut w, i) = staged_dirt(2931, 12, 12, 2);
    let cid = w.agents[i].community.expect("the party has a community");
    let floor = w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .house_plans[0]
        .floor
        .clone();
    let heart = hf_sim::houses::heart(&floor).expect("a floor has a heart");
    let mut d = hf_sim::systems::settlement::make(
        &mut w,
        hf_sim::work::DesignationKind::Sweep(heart),
        heart,
        5,
    );
    d.community = Some(cid);
    let did = d.id;
    w.designations.push(d);
    hf_sim::systems::decide::step(&mut w);
    match &w.agents[i].activity {
        Activity::Working { plan } => assert_eq!(plan.designation, did),
        other => panic!("they did not take up the order: {}", other.name()),
    }
}

#[test]
fn a_sleeping_resident_is_offered_no_sweeping_even_in_sight() {
    let (mut w, i) = staged_dirt(2931, 8, 12, 0);
    let until = w.meta.tick + 4 * TICKS_PER_HOUR;
    w.agents[i].activity = Activity::Sleeping { bed: None, until };
    assert!(!sweep_offered(&mut w, i));
}

// ---- keen eyes ----

/// Give person `i` the keen eyes some peoples have: they carry past the fixed twelve tiles.
fn keen_eyed(w: &mut World, i: usize) {
    let mut definition = w.agents[i].species_def().clone();
    definition.senses.sight = 3;
    w.agents[i].kind = Some(Box::leak(Box::new(definition)));
}

#[test]
fn a_keen_eyed_widow_is_offered_a_grave_as_far_as_she_sees() {
    for dx in [12, 13, 14] {
        let (mut w, wid, grave) = staged_grave(2921, dx, 12, 0);
        let i = w.agents.iter().position(|a| a.id == wid).unwrap();
        keen_eyed(&mut w, i);
        assert_eq!(reach(&w, i), 14);
        assert_eq!(
            hf_sim::mind::perception::can_see(&w.grid, w.agents[i].pos, grave),
            dx <= 12,
            "dx {dx}: past the fixed twelve only her own eyes reach it"
        );
        assert!(grave_offered(&mut w, wid), "dx {dx}");
    }
}

#[test]
fn a_keen_eyed_widow_is_offered_no_grave_past_her_own_reach() {
    let (mut w, wid, _) = staged_grave(2921, 15, 12, 0);
    let i = w.agents.iter().position(|a| a.id == wid).unwrap();
    keen_eyed(&mut w, i);
    assert_eq!(reach(&w, i), 14);
    assert!(!grave_offered(&mut w, wid), "15 tiles with a reach of 14");
}

#[test]
fn a_keen_eyed_resident_is_offered_the_sweeping_of_dirt_as_far_as_they_see() {
    for dx in [12, 13, 14] {
        let (mut w, i) = staged_dirt(2931, dx, 12, 0);
        keen_eyed(&mut w, i);
        assert_eq!(reach(&w, i), 14);
        assert!(sweep_offered(&mut w, i), "dx {dx}");
    }
}

#[test]
fn a_keen_eyed_resident_is_offered_no_sweeping_of_dirt_past_their_own_reach() {
    let (mut w, i) = staged_dirt(2931, 15, 12, 0);
    keen_eyed(&mut w, i);
    assert_eq!(reach(&w, i), 14);
    assert!(!sweep_offered(&mut w, i), "15 tiles with a reach of 14");
}
