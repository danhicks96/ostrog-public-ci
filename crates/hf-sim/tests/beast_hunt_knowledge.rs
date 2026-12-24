//! #1818: a settler goes after a beast that has hurt people only where they themselves have seen
//! it (in sight now, or where they last saw it), not by the tally of hurts the world keeps or the
//! beast's live position. Each case is the real deliberation step with its control.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::mind::activity::Activity;
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::mind::knowledge::Known;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A flat territory with one awake, fed resident who holds that force settles things (`ids[0]`,
/// returned), the rest of the party asleep far off, and a wolf `dx` tiles east and `dy` tiles
/// south of the resident that the world's tally says has hurt `hurt` people. A wall of bare
/// granite one tile across stands four tiles east of the resident from eight tiles north to
/// eight tiles south of them when `walled`. It is midday.
fn staged(seed: u64, walled: bool, dx: i32, dy: i32, hurt: u32) -> (World, AgentId, AgentId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let at = TilePos::new(24, 30, 2);
    w.meta.founding_site = at;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let home = w.communities[0].home;
    w.drop_item(hf_sim::items::ItemKind::Meal, 120, home.offset(3, 3, 0));
    for (k, id) in ids.iter().enumerate() {
        let i = idx(&w, *id);
        if k == 0 {
            w.agents[i].pos = w.grid.surface(at.x, at.y);
            w.agents[i].activity = Activity::Idle;
            w.agents[i].idle_ticks = 0;
            w.agents[i]
                .beliefs
                .hold(Topic::Violence, 0.7, 0.9, Source::Event(EventId(0)), 0);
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
    let wolf = w.spawn_agent(Species::Wolf, w.grid.surface(me.x + dx, me.y + dy));
    for _ in 0..hurt {
        hf_sim::creatures::note_wound(&mut w, wolf);
    }
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.events.drain();
    (w, ids[0], wolf)
}

/// A round of deliberation; whether the settler chose to go after the wolf, and the tile the
/// hunt order was given at if there is one.
fn goes_after(w: &mut World, who: AgentId, wolf: AgentId) -> (bool, Option<TilePos>) {
    hf_sim::systems::decide::step(w);
    let went = w.events.pending.iter().any(|e| {
        matches!(&e.kind, EventKind::Chose { agent, what, .. }
            if *agent == who && what.starts_with("went after"))
    });
    let at = w
        .designations
        .iter()
        .find(|d| matches!(d.kind, DesignationKind::Hunt(t) if t == wolf))
        .map(|d| d.pos);
    (went, at)
}

#[test]
fn a_beast_in_plain_sight_that_has_hurt_people_is_gone_after() {
    // The control: nothing between them, eight tiles apart.
    let (mut w, me, wolf) = staged(2911, false, 8, 0, 2);
    let there = w.agents[idx(&w, wolf)].pos;
    let (went, at) = goes_after(&mut w, me, wolf);
    assert!(went, "a beast in plain sight that has hurt two people");
    assert_eq!(at, Some(there));
}

#[test]
fn a_beast_that_has_hurt_nobody_is_left_alone_in_plain_sight() {
    // The control that the tally still counts: in sight, but it has hurt no one.
    let (mut w, me, wolf) = staged(2912, false, 8, 0, 0);
    assert!(!goes_after(&mut w, me, wolf).0);
}

#[test]
fn a_beast_the_settler_has_no_sight_or_word_of_is_not_gone_after() {
    // Eight tiles away behind a wall, two hurts on the world's tally, nothing seen or heard.
    let (mut w, me, wolf) = staged(2913, true, 8, 0, 2);
    let here = w.agents[idx(&w, me)].pos;
    let there = w.agents[idx(&w, wolf)].pos;
    assert!(!hf_sim::mind::perception::can_see(&w.grid, here, there));
    assert!(w.agents[idx(&w, me)]
        .knowledge
        .get(Known::Agent(wolf))
        .is_none());
    let (went, at) = goes_after(&mut w, me, wolf);
    assert!(!went, "went after a beast it had no word of");
    assert_eq!(at, None);
}

#[test]
fn a_beast_that_moved_after_it_was_seen_is_looked_for_where_it_was_seen() {
    // Seen a minute ago on the near side of the wall, since gone to another tile behind it.
    let (mut w, me, wolf) = staged(2914, true, 8, 5, 2);
    let here = w.agents[idx(&w, me)].pos;
    let seen_at = w.grid.surface(here.x + 8, here.y);
    let now = w.agents[idx(&w, wolf)].pos;
    assert!(!hf_sim::mind::perception::can_see(&w.grid, here, now));
    let tick = w.meta.tick;
    let i = idx(&w, me);
    w.agents[i]
        .knowledge
        .note(Known::Agent(wolf), seen_at, tick - TICKS_PER_MINUTE, 0);
    let (went, at) = goes_after(&mut w, me, wolf);
    assert!(went, "a beast seen a minute ago is looked for");
    assert_eq!(
        at,
        Some(seen_at),
        "at the place it was seen, not where it is"
    );
}

#[test]
fn a_sighting_from_long_ago_no_longer_sends_anyone_after_the_beast() {
    // The hunt follows a beast only by a sighting this fresh; a place seen hours ago is not one.
    let (mut w, me, wolf) = staged(2915, true, 8, 0, 2);
    let there = w.agents[idx(&w, wolf)].pos;
    let tick = w.meta.tick;
    let i = idx(&w, me);
    w.agents[i]
        .knowledge
        .note(Known::Agent(wolf), there, tick - 4 * TICKS_PER_HOUR, 0);
    assert!(!goes_after(&mut w, me, wolf).0);
}
