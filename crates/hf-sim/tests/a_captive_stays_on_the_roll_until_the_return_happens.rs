//! #2002: a siege captive let go on a day the way home is shut lost their record. The daily
//! release took the entry off the place's captive roll the moment the day's roll fired, and only
//! then looked for the road: when no edge tile of that place could be reached from home the return
//! was skipped but the record was already gone, so the person stayed in the away list for ever,
//! on no roll, with nothing to age, retry, or end them. A traveller whose way is shut is kept and
//! tried again (`journeys::back`); the captive is now kept the same way.
//!
//! Each case holds one of the valley (nine days carried off, so the release roll applies) on the
//! roll of the first peopled place, and drives `siege::daily` once a day. A way shut is a stone
//! ring round the home that no one inside can cross.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::siege;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);
const GRUDGE: u32 = 3;
const DAYS: u64 = 60;

fn wall() -> Tile {
    Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    }
}

/// Six founded on flat ground, a nav ready, and the first peopled place holding `GRUDGE`.
/// Returns the world, the place's id, and the person set aside to be a captive (not yet away).
fn fixture() -> (World, u32, AgentId) {
    let mut w = World::generate(2002, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_YEAR * 40;
    w.rebuild_caches();
    w.found_party(6);
    w.meta.autoplan = false;
    w.ensure_nav();
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("a peopled place");
    s.grudge = GRUDGE;
    s.captives.clear();
    let sid = s.id;
    let cid = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .rev()
        .find(|a| a.alive && a.community == Some(cid))
        .map(|a| a.id)
        .expect("one of the valley");
    (w, sid, who)
}

/// Carry `who` off to the place nine days ago: out of the valley's people, into the away list,
/// onto the place's roll. Returns the day they were taken.
fn carry_off(w: &mut World, sid: u32, who: AgentId, days_held: u64) -> u64 {
    let at = w.agents.iter().position(|a| a.id == who).unwrap();
    let mut a = w.agents.remove(at);
    a.caravan = None;
    w.overworld.away.push(a);
    w.rebuild_caches();
    // Caches rebuilt, the nav is built again as the running game keeps it.
    w.ensure_nav();
    let since = w.meta.tick - days_held * TICKS_PER_DAY;
    let s = w.overworld.sites.iter_mut().find(|s| s.id == sid).unwrap();
    s.captives.push((who, since));
    since
}

/// Stone two tiles thick round the home, so nobody within can walk out of it.
fn seal(w: &mut World) {
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            if dx.abs().max(dy.abs()) >= 2 {
                w.grid.set(HOME.offset(dx, dy, 0), wall());
            }
        }
    }
    w.nav = None;
    w.ensure_nav();
}

fn unseal(w: &mut World) {
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            if dx.abs().max(dy.abs()) >= 2 {
                w.grid.set(HOME.offset(dx, dy, 0), Tile::AIR);
            }
        }
    }
    w.nav = None;
    w.ensure_nav();
}

fn on_the_roll(w: &World, sid: u32, who: AgentId) -> Option<u64> {
    w.overworld
        .sites
        .iter()
        .find(|s| s.id == sid)
        .unwrap()
        .captives
        .iter()
        .find(|c| c.0 == who)
        .map(|c| c.1)
}

fn grudge(w: &World, sid: u32) -> u32 {
    w.overworld
        .sites
        .iter()
        .find(|s| s.id == sid)
        .unwrap()
        .grudge
}

fn away(w: &World, who: AgentId) -> bool {
    w.overworld.away.iter().any(|a| a.id == who)
}

fn home_again(w: &World, who: AgentId) -> bool {
    w.agents.iter().any(|a| a.id == who)
}

fn returned_row(w: &World, who: AgentId) -> bool {
    w.events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Returned { agent, .. } if agent == who))
}

/// Drive `siege::daily` once a day for up to `days` days, stopping the day the person is home.
fn days_pass(w: &mut World, days: u64, who: AgentId) {
    let start = w.meta.tick;
    for d in 1..=days {
        w.meta.tick = start + d * TICKS_PER_DAY;
        siege::daily(w);
        if home_again(w, who) {
            break;
        }
    }
}

#[test]
fn a_captive_let_go_with_the_way_open_comes_home_and_the_grudge_eases() {
    let (mut w, sid, who) = fixture();
    carry_off(&mut w, sid, who, 9);
    days_pass(&mut w, DAYS, who);
    assert!(home_again(&w, who), "let go within two months");
    assert!(!away(&w, who), "no longer in the away list");
    assert_eq!(on_the_roll(&w, sid, who), None, "off the roll");
    assert!(returned_row(&w, who), "a Returned event named them");
    assert_eq!(grudge(&w, sid), GRUDGE - 1, "the place's grudge eased");
}

#[test]
fn a_captive_stays_on_the_roll_while_the_way_home_is_shut() {
    let (mut w, sid, who) = fixture();
    let since = carry_off(&mut w, sid, who, 9);
    seal(&mut w);
    assert!(
        !w.nav.as_ref().unwrap().reach(HOME, HOME.offset(10, 0, 0)),
        "nobody from home can walk out"
    );
    days_pass(&mut w, DAYS, who);
    assert!(!home_again(&w, who), "they cannot come home");
    assert!(away(&w, who), "still away");
    assert_eq!(
        on_the_roll(&w, sid, who),
        Some(since),
        "still on the roll, carried off the day they were"
    );
    assert!(!returned_row(&w, who), "no return was recorded");
}

#[test]
fn a_shut_road_eases_no_grudge() {
    let (mut w, sid, who) = fixture();
    carry_off(&mut w, sid, who, 9);
    seal(&mut w);
    days_pass(&mut w, DAYS, who);
    assert_eq!(
        grudge(&w, sid),
        GRUDGE,
        "nobody went home, so none was eased"
    );
}

#[test]
fn a_captive_kept_while_the_road_was_shut_comes_home_once_it_opens() {
    let (mut w, sid, who) = fixture();
    carry_off(&mut w, sid, who, 9);
    seal(&mut w);
    days_pass(&mut w, DAYS, who);
    assert!(on_the_roll(&w, sid, who).is_some(), "kept the whole time");
    unseal(&mut w);
    assert!(
        w.nav.as_ref().unwrap().reach(HOME, HOME.offset(10, 0, 0)),
        "the way is open again"
    );
    days_pass(&mut w, DAYS, who);
    assert!(home_again(&w, who), "let go once the way opened");
    assert!(!away(&w, who));
    assert_eq!(on_the_roll(&w, sid, who), None, "off the roll");
    assert!(returned_row(&w, who), "a Returned event named them");
    assert_eq!(grudge(&w, sid), GRUDGE - 1, "eased on the actual return");
}

#[test]
fn two_captives_both_stay_while_the_way_is_shut() {
    let (mut w, sid, first) = fixture();
    let cid = w.communities[0].id;
    let second = w
        .agents
        .iter()
        .find(|a| a.alive && a.community == Some(cid) && a.id != first)
        .map(|a| a.id)
        .unwrap();
    let (s1, s2) = (
        carry_off(&mut w, sid, first, 9),
        carry_off(&mut w, sid, second, 12),
    );
    seal(&mut w);
    days_pass(&mut w, DAYS, first);
    assert_eq!(on_the_roll(&w, sid, first), Some(s1));
    assert_eq!(on_the_roll(&w, sid, second), Some(s2));
    assert!(away(&w, first) && away(&w, second));
}

#[test]
fn a_captive_of_under_eight_days_is_not_let_go_by_the_daily_roll() {
    // The release needs eight days held; a captive just taken is not on the roll's reach even with
    // the way open.
    let (mut w, sid, who) = fixture();
    carry_off(&mut w, sid, who, 0);
    let start = w.meta.tick;
    for d in 1..=7 {
        w.meta.tick = start + d * TICKS_PER_DAY - 1;
        siege::daily(&mut w);
    }
    assert!(on_the_roll(&w, sid, who).is_some(), "still held");
    assert!(away(&w, who) && !home_again(&w, who));
}

#[test]
fn a_record_for_someone_not_away_is_dropped_and_not_kept_for_ever() {
    // A roll entry for a person who is not in the away list has nobody to hold: it ends when the
    // day's roll fires, with the road open or shut.
    let (mut w, sid, who) = fixture();
    let since = w.meta.tick - 9 * TICKS_PER_DAY;
    let s = w.overworld.sites.iter_mut().find(|s| s.id == sid).unwrap();
    s.captives.push((who, since));
    days_pass(&mut w, DAYS, AgentId(u32::MAX));
    assert_eq!(on_the_roll(&w, sid, who), None, "the stray record is gone");
    assert!(home_again(&w, who), "they were never away");
}
