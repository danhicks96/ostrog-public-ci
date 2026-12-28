//! #2026: a watcher's call, and a raider's step among the houses, wake only the sleepers who can
//! hear them.
//!
//! The hearing pass prices a sound's path: a share of its reach from the hearer's ears (one ear
//! lost 0.75, both lost 0.0), the same level only, and `WALL_COST` tiles of reach for each solid
//! tile on the line from it. The raid alarm (`threat::alarm`) and the second wake in
//! `threat::raids` ("a raider moving among the houses at night may wake someone") did none of it:
//! every sleeping community member on the level within fifteen tiles of the raider, or the first
//! within four, was woken through any wall and with no ears. Both now ask `hears_call`, which
//! uses the hearing pass's own terms; the fifteen and four tiles are the reach in the open.

use hf_sim::agents::Species;
use hf_sim::body::{Part, PartState};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::Activity;
use hf_sim::threat::{Band, BandState, BAND_STEP};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

struct Raid {
    w: World,
    /// Where the raider stands, and the watcher with them.
    at: TilePos,
    community: hf_sim::ids::CommunityId,
}

/// A camped band whose one member is a raider with food in hand at the settlers' home, and a
/// named watcher awake beside them (the staging of `threats.rs`'s watch tests). No sleeper yet.
fn raid(watch: bool) -> Raid {
    let mut w = World::generate(868, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let camp = TilePos::new(30, 30, 2);
    let tick = 12 * TICKS_PER_HOUR;
    w.meta.tick = tick;
    for y in 20..25 {
        for x in 20..25 {
            w.grid.set(
                TilePos::new(x, y, 2),
                Tile {
                    material: Material::WATER,
                    shape: Shape::Floor,
                    flags: TileFlags(TileFlags::WATER),
                },
            );
        }
    }
    w.rebuild_caches();
    hf_sim::floods::survey(&mut w);
    let member = w.spawn_agent(Species::Person, camp.offset(0, 4, 0));
    w.agents[0].band = Some(1);
    w.bands.push(Band {
        id: 1,
        site: 0,
        site_name: "the test band".into(),
        members: vec![member],
        size: 1,
        camp,
        state: BandState::Camped(tick),
        formed: tick,
        want: 6,
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![],
        rations: vec![],
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        host: false,
        captives: vec![],
        heard: vec![],
    });
    w.ensure_nav();
    let people = w.found_party(3);
    let home = camp.offset(20, 0, 0);
    w.communities[0].home = home;
    for a in w.agents.iter_mut().filter(|a| people.contains(&a.id)) {
        a.pos = home;
        a.from = home;
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
        a.needs.thirst = 1.0;
    }
    let community = w.communities[0].id;
    // The camp has already been noticed and the watcher is awake by the food.
    w.meta.tick = 22 * TICKS_PER_HOUR + 13;
    assert_eq!(
        w.meta.tick % BAND_STEP,
        13,
        "a tick the bands are stepped on"
    );
    if watch {
        w.communities[0].watch = Some((people[0], 26 * TICKS_PER_HOUR));
    }
    w.agents.iter_mut().find(|a| a.id == member).unwrap().pos = home;
    let food = w.create_item(ItemKind::Root, 1, ItemPlace::Carried(member), 0.6, "test");
    w.bands[0].raiders.push((member, food));
    Raid {
        w,
        at: home,
        community,
    }
}

/// A person of the community asleep `dx` tiles west of the raider.
fn sleeper(r: &mut Raid, dx: i32) -> AgentId {
    let at = r.at.offset(-dx, 0, 0);
    let id = r.w.spawn_agent(Species::Person, at);
    let a = r.w.agents.iter_mut().find(|a| a.id == id).unwrap();
    a.community = Some(r.community);
    a.activity = Activity::Sleeping {
        bed: None,
        until: 30 * TICKS_PER_HOUR,
    };
    id
}

fn asleep(w: &World, id: AgentId) -> bool {
    w.agents
        .iter()
        .find(|a| a.id == id)
        .unwrap()
        .activity
        .is_asleep()
}

fn lose_ears(w: &mut World, id: AgentId, both: bool) {
    let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
    a.body.parts.insert(Part::EAR_L, PartState::Lost);
    if both {
        a.body.parts.insert(Part::EAR_R, PartState::Lost);
    }
}

/// A wall of granite two tiles high, across the way `dx` tiles west of the raider and five
/// tiles long about the line.
fn wall(r: &mut Raid, dx: i32, from_dy: i32, to_dy: i32) {
    for dy in from_dy..=to_dy {
        for dz in 0..=1 {
            r.w.grid
                .set(r.at.offset(-dx, dy, dz), Tile::solid(Material::GRANITE));
        }
    }
}

/// One band step at the stepped tick: the alarm, if a watcher stands by, and the raider's step.
fn step_once(w: &mut World) {
    hf_sim::threat::step(w);
}

fn alarm_raised(w: &World) -> bool {
    w.events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::RaisedAlarm { .. }))
}

// ---- the watcher's call ----

#[test]
fn the_call_is_raised_and_wakes_a_whole_eared_sleeper_close_by() {
    // Fixture and control: the alarm is called, and a sleeper six tiles off in the open wakes.
    let mut r = raid(true);
    let s = sleeper(&mut r, 6);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w), "the watcher did not call out");
    assert!(
        !asleep(&r.w, s),
        "a sleeper six tiles off in the open stayed asleep"
    );
}

#[test]
fn a_whole_eared_sleeper_fourteen_tiles_off_in_the_open_is_woken() {
    // Control: the reach in the open is unchanged for whole ears.
    let mut r = raid(true);
    let s = sleeper(&mut r, 14);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w));
    assert!(!asleep(&r.w, s));
}

#[test]
fn a_sleeper_sixteen_tiles_off_stays_asleep() {
    // Control: past the fifteen tiles nobody is woken, as before.
    let mut r = raid(true);
    let s = sleeper(&mut r, 16);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w));
    assert!(asleep(&r.w, s));
}

#[test]
fn a_sleeper_fourteen_tiles_off_behind_a_wall_is_not_woken() {
    // A wall on the line costs six tiles of reach: fourteen and six is twenty, past fifteen.
    let mut r = raid(true);
    let s = sleeper(&mut r, 14);
    wall(&mut r, 7, -2, 2);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w), "the watcher did not call out");
    assert!(asleep(&r.w, s), "the call woke a sleeper behind a wall");
}

#[test]
fn a_wall_that_is_not_on_the_line_changes_nothing() {
    // Control: the same wall, off to one side of the line from the raider to the sleeper.
    let mut r = raid(true);
    let s = sleeper(&mut r, 14);
    wall(&mut r, 7, 3, 7);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w));
    assert!(!asleep(&r.w, s));
}

#[test]
fn a_sleeper_with_both_ears_lost_is_not_woken() {
    let mut r = raid(true);
    let s = sleeper(&mut r, 6);
    lose_ears(&mut r.w, s, true);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w), "the watcher did not call out");
    assert!(asleep(&r.w, s), "the call woke someone with no ears");
}

#[test]
fn a_sleeper_with_one_ear_lost_hears_three_quarters_as_far() {
    // Fifteen tiles of reach at three quarters is eleven: heard at ten, not at twelve.
    let mut r = raid(true);
    let near = sleeper(&mut r, 10);
    lose_ears(&mut r.w, near, false);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w));
    assert!(!asleep(&r.w, near), "one ear lost, ten tiles: not heard");

    let mut r = raid(true);
    let far = sleeper(&mut r, 12);
    lose_ears(&mut r.w, far, false);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w));
    assert!(
        asleep(&r.w, far),
        "one ear lost, twelve tiles: heard past its reach"
    );
}

/// The raider shut in a store walled all round, and the watcher `out` tiles west of them.
fn raider_in_a_store(r: &mut Raid, out: i32) {
    for dx in -1..=1 {
        for dy in -1..=1 {
            for dz in 0..=1 {
                if (dx, dy) != (0, 0) {
                    r.w.grid
                        .set(r.at.offset(dx, dy, dz), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    let by = r.w.communities[0].watch.unwrap().0;
    let at = r.at.offset(-out, 0, 0);
    let a = r.w.agents.iter_mut().find(|a| a.id == by).unwrap();
    a.pos = at;
    a.from = at;
}

#[test]
fn the_call_is_heard_from_the_watcher_not_from_the_raider() {
    // The store's wall stands between the raider and the sleeper, none between the watcher and
    // the sleeper, who is nine tiles from them in the open.
    let mut r = raid(true);
    let s = sleeper(&mut r, 14);
    raider_in_a_store(&mut r, 5);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w), "the watcher did not call out");
    assert!(
        !asleep(&r.w, s),
        "nine tiles from the watcher in the open, and slept through the call"
    );
}

#[test]
fn a_wall_between_the_watcher_and_the_sleeper_still_shuts_the_call_out() {
    // Control: the same store and watcher, two walls between the watcher and the sleeper.
    let mut r = raid(true);
    let s = sleeper(&mut r, 14);
    raider_in_a_store(&mut r, 5);
    wall(&mut r, 8, -2, 2);
    wall(&mut r, 10, -2, 2);
    step_once(&mut r.w);
    assert!(alarm_raised(&r.w), "the watcher did not call out");
    assert!(asleep(&r.w, s), "the call went through two walls");
}

// ---- the raider's step among the houses ----

/// How many band steps are tried for a step to rouse a sleeper in earshot (each is a one-in-four
/// chance when someone is in range, so forty make a miss a one in a hundred thousand).
const STEPS: u64 = 40;

fn steps_until_woken(r: &mut Raid, s: AgentId) -> bool {
    let first = r.w.meta.tick;
    for n in 0..STEPS {
        r.w.meta.tick = first + n * BAND_STEP;
        step_once(&mut r.w);
        if !asleep(&r.w, s) {
            return true;
        }
    }
    false
}

#[test]
fn a_raiders_step_wakes_a_sleeper_in_earshot_in_the_open() {
    // Fixture and control: no watcher; a sleeper three tiles off with nothing between.
    let mut r = raid(false);
    let s = sleeper(&mut r, 3);
    assert!(
        steps_until_woken(&mut r, s),
        "no step ever woke a sleeper three tiles off"
    );
    assert!(!alarm_raised(&r.w), "there was a watcher");
}

#[test]
fn a_raiders_step_does_not_wake_a_sleeper_through_a_wall() {
    // A wall between costs six tiles of a four-tile reach: nothing is heard.
    let mut r = raid(false);
    let s = sleeper(&mut r, 3);
    wall(&mut r, 1, -2, 2);
    assert!(
        !steps_until_woken(&mut r, s),
        "a step woke a sleeper behind a wall"
    );
}

#[test]
fn a_raiders_step_does_not_wake_someone_with_no_ears() {
    let mut r = raid(false);
    let s = sleeper(&mut r, 3);
    lose_ears(&mut r.w, s, true);
    assert!(
        !steps_until_woken(&mut r, s),
        "a step woke someone with no ears"
    );
}

#[test]
fn a_raiders_step_skips_the_unhearing_sleeper_for_one_who_can_hear() {
    // The raider's step used to roll once for the first sleeper in range whether or not they
    // could hear it. A sleeper with no ears who stands first in the roster must not shadow one
    // behind them who can.
    let mut r = raid(false);
    let deaf = sleeper(&mut r, 2);
    lose_ears(&mut r.w, deaf, true);
    let hearing = sleeper(&mut r, 3);
    assert!(
        steps_until_woken(&mut r, hearing),
        "the one who could hear was never woken"
    );
    assert!(asleep(&r.w, deaf));
}
