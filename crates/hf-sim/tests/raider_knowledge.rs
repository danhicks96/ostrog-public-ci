//! #1817: a settler goes after a raider among the stores only where they themselves saw the
//! raider, or remember (or were told of) one. Someone else's glance at the band, or the raider
//! simply being close, does not hand them the raider's exact tile. Each case is the real
//! deliberation step with its control.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, ItemId, TilePos};
use hf_sim::justice::Domain;
use hf_sim::mind::activity::{Activity, Stay};
use hf_sim::mind::knowledge::Known;
use hf_sim::threat::{Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const BAND: u32 = 77;

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A flat valley with one awake, fed resident (`ids[0]`) standing at the first tile of the
/// founding spot, the rest of the party asleep far off, and a camped, already sighted band whose
/// only member is a raider (returned) standing `dx` tiles east and `dy` tiles south of the
/// resident. A wall of bare granite one tile across stands four tiles east of the resident from
/// eight tiles north to eight tiles south of them when `walled`.
fn staged(seed: u64, walled: bool, dx: i32, dy: i32) -> (World, AgentId, AgentId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let at = TilePos::new(24, 30, 2);
    w.meta.founding_site = at;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    w.communities[0].leaders[Domain::Spirit as usize] = Some(ids[0]);
    let home = w.communities[0].home;
    w.drop_item(hf_sim::items::ItemKind::Meal, 120, home.offset(3, 3, 0));
    for (k, id) in ids.iter().enumerate() {
        let i = idx(&w, *id);
        if k == 0 {
            w.agents[i].pos = w.grid.surface(at.x, at.y);
            w.agents[i].activity = Activity::Idle;
            w.agents[i].idle_ticks = 0;
        } else {
            w.agents[i].pos = w.grid.surface(52, 52 + k as i32);
            w.agents[i].activity = Activity::Sleeping {
                bed: None,
                until: 99_999_999,
            };
        }
    }
    let me = w.agents[idx(&w, ids[0])].pos;
    if walled {
        for y in -8..=8 {
            w.grid
                .set(me.offset(4, y, 0), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    let r = w.spawn_agent(Species::Person, w.grid.surface(me.x + dx, me.y + dy));
    let ri = idx(&w, r);
    w.agents[ri].band = Some(BAND);
    w.bands.push(Band {
        id: BAND,
        site: 0,
        site_name: "the test band".to_string(),
        members: vec![r],
        size: 1,
        camp: w.grid.surface(me.x + 20, me.y),
        state: BandState::Camped(0),
        formed: 0,
        want: 6,
        taken: 0,
        lost: 0,
        sighted: true,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![(r, ItemId(0))],
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        captives: vec![],
        heard: vec![],
        host: false,
    });
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.events.drain();
    (w, ids[0], r)
}

/// Where the settler is walking after a round of deliberation, if they have set out to go after
/// the raider: `Some(tile)` when they are walking to confront and the band lists them among
/// those going after one of its members.
fn goes_after(w: &mut World, who: AgentId) -> Option<TilePos> {
    hf_sim::systems::decide::step(w);
    let pursuing = w
        .bands
        .iter()
        .find(|b| b.id == BAND)
        .unwrap()
        .pursuits
        .iter()
        .any(|p| p.0 == who);
    match &w.agents[idx(w, who)].activity {
        Activity::Going { to, then }
            if matches!(
                **then,
                Activity::Staying {
                    why: Stay::Confronting,
                    ..
                }
            ) =>
        {
            assert!(
                pursuing,
                "walking out to confront, but the band has no pursuer"
            );
            Some(*to)
        }
        _ => {
            assert!(!pursuing, "listed as a pursuer without walking out");
            None
        }
    }
}

#[test]
fn a_raider_in_plain_sight_is_gone_after_where_they_stand() {
    // The control: nothing between them, eight tiles apart.
    let (mut w, me, r) = staged(2901, false, 8, 0);
    let there = w.agents[idx(&w, r)].pos;
    assert_eq!(goes_after(&mut w, me), Some(there));
}

#[test]
fn a_raider_only_someone_else_has_seen_is_not_gone_after() {
    // Eight tiles away behind a wall, no glimpse, no memory, no word: the band is sighted
    // because someone else saw it, which is not a place to walk to.
    let (mut w, me, r) = staged(2902, true, 8, 0);
    let here = w.agents[idx(&w, me)].pos;
    let there = w.agents[idx(&w, r)].pos;
    assert!(!hf_sim::mind::perception::can_see(&w.grid, here, there));
    assert!(w.agents[idx(&w, me)]
        .knowledge
        .get(Known::Agent(r))
        .is_none());
    assert_eq!(goes_after(&mut w, me), None);
}

#[test]
fn moving_an_unseen_raider_does_not_move_the_settlers_target() {
    // They remember the raider here; the raider has since gone to a different tile behind the
    // wall. The walk is to the place they remember, not to where the raider now stands.
    let (mut w, me, r) = staged(2903, true, 8, 5);
    let here = w.agents[idx(&w, me)].pos;
    let remembered = w.grid.surface(here.x + 8, here.y);
    let now = w.agents[idx(&w, r)].pos;
    assert!(!hf_sim::mind::perception::can_see(&w.grid, here, now));
    let tick = w.meta.tick;
    let i = idx(&w, me);
    w.agents[i]
        .knowledge
        .note(Known::Agent(r), remembered, tick, 0);
    assert_eq!(goes_after(&mut w, me), Some(remembered));
}

#[test]
fn a_remembered_raider_is_searched_for_where_it_was_reported() {
    // Told, or remembered, of a raider who has not moved: the settler goes to that place even
    // though they cannot see it from here.
    let (mut w, me, r) = staged(2904, true, 8, 0);
    let there = w.agents[idx(&w, r)].pos;
    let tick = w.meta.tick;
    let i = idx(&w, me);
    w.agents[i].knowledge.note(Known::Agent(r), there, tick, 0);
    assert_eq!(goes_after(&mut w, me), Some(there));
}

#[test]
fn a_raider_close_by_but_remembered_far_off_is_not_gone_after() {
    // The raider stands eight tiles off behind the wall, but the only place the settler has for
    // them is twenty tiles west: out of the fourteen-tile reach, so no one is sent after a
    // tile the settler knows nothing about.
    let (mut w, me, r) = staged(2905, true, 8, 0);
    let here = w.agents[idx(&w, me)].pos;
    let far = w.grid.surface(here.x - 20, here.y);
    let tick = w.meta.tick;
    let i = idx(&w, me);
    w.agents[i].knowledge.note(Known::Agent(r), far, tick, 0);
    assert_eq!(goes_after(&mut w, me), None);
}
