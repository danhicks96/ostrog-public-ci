//! #2005: a siege captive let go was walked to the first standing community's home, whoever
//! they belonged to. The daily release found the home by list order (`find(|c| !c.dissolved)`) and
//! never read the captive's own community, so in a valley of two standing communities someone
//! of the second was set down at an edge tile chosen for the first one's home and sent there,
//! among strangers, while their own community stood. Their own standing community is now the
//! one they go to; only when it has dissolved, or they have none, is it the first standing one.
//!
//! Each case holds one person on the roll of the first peopled place (nine days carried off, so
//! the release roll applies) and drives `siege::daily` once a day. A way shut is a stone ring
//! round a home that no one inside can cross.

use hf_sim::ids::{AgentId, CommunityId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::siege;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// The first community's home and the second's, well apart on the same flat ground.
const FIRST: TilePos = TilePos::new(14, 14, 2);
const SECOND: TilePos = TilePos::new(48, 48, 2);
const DAYS: u64 = 60;

fn wall() -> Tile {
    Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    }
}

/// Six founded at `FIRST`, a second standing community founded at `SECOND`, the first peopled
/// place's roll empty. Returns the world, the place's id, the second community and one person
/// of the first set aside to be carried off (not yet away).
fn fixture() -> (World, u32, CommunityId, AgentId) {
    let mut w = World::generate(2005, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = FIRST;
    w.meta.tick = TICKS_PER_YEAR * 40;
    w.rebuild_caches();
    w.found_party(6);
    w.meta.autoplan = false;
    let second = w.found_community(SECOND);
    w.ensure_nav();
    let s = w
        .overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .expect("a peopled place");
    s.grudge = 3;
    s.captives.clear();
    let sid = s.id;
    let first = w.communities[0].id;
    let who = w
        .agents
        .iter()
        .rev()
        .find(|a| a.alive && a.community == Some(first))
        .map(|a| a.id)
        .expect("one of the first community");
    (w, sid, second, who)
}

/// Carry `who` off nine days ago, as the host leaves them: out of the people, into the away list
/// belonging to `community`, onto the place's roll.
fn carry_off(w: &mut World, sid: u32, who: AgentId, community: Option<CommunityId>) {
    let at = w.agents.iter().position(|a| a.id == who).unwrap();
    let mut a = w.agents.remove(at);
    a.caravan = None;
    a.community = community;
    w.overworld.away.push(a);
    w.rebuild_caches();
    w.ensure_nav();
    let since = w.meta.tick - 9 * TICKS_PER_DAY;
    let s = w.overworld.sites.iter_mut().find(|s| s.id == sid).unwrap();
    s.captives.push((who, since));
}

/// Stone two tiles thick round `home`, so nobody within can walk out of it.
fn seal(w: &mut World, home: TilePos) {
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            if dx.abs().max(dy.abs()) >= 2 {
                w.grid.set(home.offset(dx, dy, 0), wall());
            }
        }
    }
    w.nav = None;
    w.ensure_nav();
}

fn on_the_roll(w: &World, sid: u32, who: AgentId) -> bool {
    w.overworld
        .sites
        .iter()
        .find(|s| s.id == sid)
        .unwrap()
        .captives
        .iter()
        .any(|c| c.0 == who)
}

fn home_again(w: &World, who: AgentId) -> bool {
    w.agents.iter().any(|a| a.id == who)
}

/// Drive `siege::daily` once a day for up to `DAYS` days, stopping the day the person is home.
fn days_pass(w: &mut World, who: AgentId) {
    let start = w.meta.tick;
    for d in 1..=DAYS {
        w.meta.tick = start + d * TICKS_PER_DAY;
        siege::daily(w);
        if home_again(w, who) {
            break;
        }
    }
}

/// Where the person who is home again has been sent.
fn sent_to(w: &World, who: AgentId) -> Option<TilePos> {
    let a = w.agents.iter().find(|a| a.id == who)?;
    match &a.activity {
        Activity::Going { to, .. } => Some(*to),
        _ => None,
    }
}

#[test]
fn a_captive_of_the_second_community_is_walked_to_the_second_communitys_home() {
    let (mut w, sid, second, who) = fixture();
    carry_off(&mut w, sid, who, Some(second));
    days_pass(&mut w, who);
    assert!(home_again(&w, who), "let go within {DAYS} days");
    assert_eq!(sent_to(&w, who), Some(SECOND), "to their own home");
}

#[test]
fn a_captive_of_the_second_community_is_not_kept_back_by_the_first_ones_sealed_home() {
    let (mut w, sid, second, who) = fixture();
    carry_off(&mut w, sid, who, Some(second));
    seal(&mut w, FIRST);
    days_pass(&mut w, who);
    assert!(home_again(&w, who), "their own way stood open");
    assert!(!on_the_roll(&w, sid, who));
    assert_eq!(sent_to(&w, who), Some(SECOND));
}

#[test]
fn a_captive_of_the_second_community_is_not_saved_by_the_first_ones_open_home() {
    let (mut w, sid, second, who) = fixture();
    carry_off(&mut w, sid, who, Some(second));
    seal(&mut w, SECOND);
    days_pass(&mut w, who);
    assert!(
        !home_again(&w, who),
        "their own way is shut: no stranger's open road brings them home"
    );
    assert!(on_the_roll(&w, sid, who), "kept on the roll, tried again");
}

// ---- controls: what the choice of home must leave alone ----------------------------------

#[test]
fn a_captive_of_the_first_community_is_walked_to_the_first_communitys_home() {
    let (mut w, sid, _second, who) = fixture();
    let first = w.communities[0].id;
    carry_off(&mut w, sid, who, Some(first));
    days_pass(&mut w, who);
    assert!(home_again(&w, who));
    assert_eq!(sent_to(&w, who), Some(FIRST));
}

#[test]
fn a_captive_whose_own_community_has_dissolved_goes_to_the_first_standing_one() {
    let (mut w, sid, second, who) = fixture();
    carry_off(&mut w, sid, who, Some(second));
    w.communities
        .iter_mut()
        .find(|c| c.id == second)
        .unwrap()
        .dissolved = true;
    days_pass(&mut w, who);
    assert!(home_again(&w, who));
    assert_eq!(sent_to(&w, who), Some(FIRST), "the first standing one");
}

#[test]
fn a_captive_with_no_community_goes_to_the_first_standing_one() {
    let (mut w, sid, _second, who) = fixture();
    carry_off(&mut w, sid, who, None);
    days_pass(&mut w, who);
    assert!(home_again(&w, who));
    assert_eq!(sent_to(&w, who), Some(FIRST));
}

#[test]
fn a_captive_of_the_second_community_whose_home_is_sealed_is_kept_on_the_roll_not_lost() {
    let (mut w, sid, second, who) = fixture();
    carry_off(&mut w, sid, who, Some(second));
    seal(&mut w, SECOND);
    seal(&mut w, FIRST);
    days_pass(&mut w, who);
    assert!(!home_again(&w, who));
    assert!(
        on_the_roll(&w, sid, who),
        "both ways shut: still held, not erased"
    );
}
