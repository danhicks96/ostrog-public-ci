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
        rations: Vec::new(),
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

/// The settler remembers the raider at a place eight tiles east of them, behind the wall, and
/// has set out for it; returns that place. The band's pursuits are stepped on the thirteenth
/// tick from the staged one (`run(12)` then `step()`), and movement runs later in that tick, so a
/// raider put in place just before that step is read where it was put.
fn set_out_for_report(w: &mut World, me: AgentId, r: AgentId) -> TilePos {
    let i = idx(w, me);
    let here = w.agents[i].pos;
    let report = w.grid.surface(here.x + 8, here.y);
    let tick = w.tick();
    w.agents[i].knowledge.note(Known::Agent(r), report, tick, 0);
    assert_eq!(goes_after(w, me), Some(report));
    report
}

fn pursuing(w: &World, who: AgentId) -> bool {
    w.bands
        .iter()
        .find(|b| b.id == BAND)
        .unwrap()
        .pursuits
        .iter()
        .any(|p| p.0 == who)
}

/// The raider is behind the wall `dy` tiles off the line the settler was told of; one arm of
/// the issue's guard (#1866), so that each reports its own result.
fn hidden_arm(dy: i32) {
    let (mut w, me, r) = staged(2903, true, 8, dy);
    let report = set_out_for_report(&mut w, me, r);
    w.run(12);
    let hidden = w.agents[idx(&w, r)].pos;
    assert!(!hf_sim::mind::perception::can_see(
        &w.grid,
        w.agents[idx(&w, me)].pos,
        hidden
    ));
    w.step();
    let a = &w.agents[idx(&w, me)];
    assert_eq!(a.knowledge.get(Known::Agent(r)).unwrap().pos, report);
    assert!(
        !matches!(a.activity, Activity::Going { to, .. } if to == hidden),
        "tracked the hidden raider to {hidden}"
    );
}

#[test]
fn a_pursuit_does_not_reveal_an_unseen_move_five_tiles_one_way() {
    hidden_arm(5);
}

#[test]
fn a_pursuit_does_not_reveal_an_unseen_move_five_tiles_the_other() {
    hidden_arm(-5);
}

#[test]
fn the_walk_to_the_reported_place_is_kept_while_the_raider_stays_hidden() {
    // Following the report: the settler is still walking to the place they were told of, and
    // still means to confront whoever is there, not waiting on a raider they cannot see.
    let (mut w, me, r) = staged(2903, true, 8, 5);
    let report = set_out_for_report(&mut w, me, r);
    w.run(12);
    w.step();
    assert!(pursuing(&w, me), "gave up the search early");
    match &w.agents[idx(&w, me)].activity {
        Activity::Going { to, then } => {
            assert_eq!(*to, report);
            assert!(matches!(
                **then,
                Activity::Staying {
                    why: Stay::Confronting,
                    ..
                }
            ));
        }
        other => panic!("not walking to the report: {}", other.name()),
    }
}

#[test]
fn a_search_that_finds_nobody_at_the_reported_place_ends() {
    // The report is a few tiles away in plain view and nobody is there; the raider is behind
    // the wall. Once the settler has reached the place, the search is over: they do not walk
    // on to where the raider really is.
    let (mut w, me, r) = staged(2906, true, 8, 5);
    let i = idx(&w, me);
    let here = w.agents[i].pos;
    let report = w.grid.surface(here.x + 2, here.y);
    let hidden = w.agents[idx(&w, r)].pos;
    let tick = w.tick();
    w.agents[i].knowledge.note(Known::Agent(r), report, tick, 0);
    assert_eq!(goes_after(&mut w, me), Some(report));
    for _ in 0..200 {
        w.step();
        let a = &w.agents[idx(&w, me)];
        assert!(
            !matches!(a.activity, Activity::Going { to, .. } if to == hidden),
            "went on to the hidden raider at {hidden}"
        );
    }
    assert!(!pursuing(&w, me), "still pursuing after reaching the place");
}

#[test]
fn a_pursuit_follows_a_raider_it_can_see_as_it_moves() {
    // The control: nothing between them, so the raider's move is in plain sight and the settler
    // goes where they now stand.
    let (mut w, me, r) = staged(2907, false, 8, 0);
    let there = w.agents[idx(&w, r)].pos;
    assert_eq!(goes_after(&mut w, me), Some(there));
    w.run(12);
    let ri = idx(&w, r);
    let here = w.agents[idx(&w, me)].pos;
    let moved = w.grid.surface(here.x + 8, here.y + 4);
    w.agents[ri].pos = moved;
    w.agents[ri].from = moved;
    assert!(hf_sim::mind::perception::can_see(&w.grid, here, moved));
    w.step();
    match &w.agents[idx(&w, me)].activity {
        Activity::Going { to, .. } => assert_eq!(*to, moved),
        other => panic!("not following the raider: {}", other.name()),
    }
}

#[test]
fn a_pursuit_that_gets_sight_of_the_raider_again_goes_for_them() {
    // Reacquired sight is a cue: hidden at first, then in view on the settler's side of the
    // wall, and the settler goes for the tile they now see them on.
    let (mut w, me, r) = staged(2903, true, 8, 5);
    set_out_for_report(&mut w, me, r);
    w.run(12);
    let here = w.agents[idx(&w, me)].pos;
    let seen_at = w.grid.surface(here.x - 3, here.y);
    let ri = idx(&w, r);
    w.agents[ri].pos = seen_at;
    w.agents[ri].from = seen_at;
    assert!(hf_sim::mind::perception::can_see(&w.grid, here, seen_at));
    w.step();
    match &w.agents[idx(&w, me)].activity {
        Activity::Going { to, .. } => assert_eq!(*to, seen_at),
        other => panic!("not going for the raider: {}", other.name()),
    }
}

#[test]
fn a_raider_beside_the_settler_is_met_at_contact() {
    // Adjacent contact is unchanged: the pursuit comes to a head there, as it always did.
    let (mut w, me, r) = staged(2908, false, 8, 0);
    assert!(goes_after(&mut w, me).is_some());
    w.run(12);
    let i = idx(&w, me);
    let ri = idx(&w, r);
    let beside = w.agents[i].pos.offset(1, 0, 0);
    w.agents[ri].pos = beside;
    w.agents[ri].from = beside;
    w.step();
    assert!(!pursuing(&w, me), "the pursuit was not resolved at contact");
}
