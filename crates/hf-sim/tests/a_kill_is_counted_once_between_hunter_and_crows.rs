//! #1691: one beast, one accounting. A hunt pays the hunter out at the kill and the carrion
//! the death leaves must not hand the same beast to the crows as well: a kill harvested to
//! the bone leaves no edible stock, a beast that died on its own leaves the whole of it, and a
//! snare — which lays two meat at the snare before its `Died` — leaves the rest.

use hf_sim::agents::Species;
use hf_sim::creatures::meat_units;
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// The snare test's meadow: a founder to set things with, nobody else about.
fn meadow() -> (World, usize) {
    let mut w = World::generate(3161, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    (w, i)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A grown crow at `p`.
fn crow(w: &mut World, p: TilePos) -> AgentId {
    let id = w.spawn_agent(Species::Crow, p);
    let i = idx(w, id);
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 3) as i64;
    id
}

/// Leave a death event at `at` for `who`, flush it into this tick's events and run the
/// creature step, so the carrion the death leaves is laid with its accounting (#1691).
fn leave_a_death(w: &mut World, at: TilePos, kind: EventKind) {
    let tick = w.meta.tick;
    w.events.push(tick, Some(at), Severity::Notable, kind);
    hf_sim::systems::flush::step(w);
    hf_sim::creatures::step(w);
}

#[test]
fn a_harvested_kill_leaves_the_crows_nothing() {
    let (mut w, i) = meadow();
    // An hour tick, so the creature step also runs the crow round.
    w.meta.tick = 5 * TICKS_PER_DAY + 5 * TICKS_PER_HOUR;
    let at = w.grid.surface(46, 45);
    let hunter = w.agents[i].id;
    let cpos = w.grid.surface(47, 45);
    let c = crow(&mut w, cpos);
    let ci = idx(&w, c);
    let fed_before = w.agents[ci].fed;
    w.ensure_nav();

    // The hunter brought the beast down and took its meat: the kill is at the beast, the
    // payout was the hunter's.
    leave_a_death(
        &mut w,
        at,
        EventKind::Hunted {
            agent: hunter,
            prey: "deer".into(),
        },
    );

    assert_eq!(w.creatures.carrion.len(), 1, "{:?}", w.creatures.carrion);
    assert_eq!(w.creatures.carrion[0].0, at);
    // No stock: the hunter already counted this beast out.
    assert_eq!(w.creatures.carrion_left, vec![0]);
    // The crows are not drawn to it, and the one standing over it is not fed by it.
    assert_eq!(
        hf_sim::creatures::carrion_near(&w, w.grid.surface(47, 45), 40),
        None
    );
    assert_eq!(w.agents[ci].fed, fed_before);
}

#[test]
fn a_beast_that_died_on_its_own_leaves_its_whole() {
    let (mut w, _) = meadow();
    w.meta.tick = 5 * TICKS_PER_DAY + 5 * TICKS_PER_HOUR;
    let at = w.grid.surface(46, 45);
    let deer = w.spawn_agent(Species::Deer, at);
    let di = idx(&w, deer);
    let whole = meat_units(&w, di);
    assert!(whole > 2, "a deer carries more than a snare takes");
    let cpos = w.grid.surface(47, 45);
    let c = crow(&mut w, cpos);
    let ci = idx(&w, c);
    w.ensure_nav();

    leave_a_death(
        &mut w,
        at,
        EventKind::Died {
            agent: deer,
            cause: "old age".into(),
        },
    );

    assert_eq!(w.creatures.carrion.len(), 1);
    // The whole beast is there for the crows: nobody harvested it. The crow within reach feeds
    // off it in this same step, and each feeding takes one unit off the lot (#1691), so the
    // stock reads whole less that one meal.
    assert_eq!(w.creatures.carrion_left, vec![whole - 1]);
    // A crow within reach is drawn to it and fed by it.
    assert_eq!(
        hf_sim::creatures::carrion_near(&w, w.grid.surface(47, 45), 40),
        Some(at)
    );
    assert_eq!(w.agents[ci].fed, w.meta.tick);
}

#[test]
fn a_snare_takes_its_two_and_leaves_the_rest() {
    let (mut w, _) = meadow();
    w.meta.tick = 5 * TICKS_PER_DAY + 5 * TICKS_PER_HOUR;
    let at = w.grid.surface(46, 45);
    let deer = w.spawn_agent(Species::Deer, at);
    let di = idx(&w, deer);
    let whole = meat_units(&w, di);

    // The snare lays two meat at the snare and dies where it is (traps.rs, #2020): the
    // carrion accounts against the payout, so the two are not each counted in full.
    leave_a_death(
        &mut w,
        at,
        EventKind::Died {
            agent: deer,
            cause: "snared".into(),
        },
    );

    assert_eq!(w.creatures.carrion.len(), 1);
    assert_eq!(w.creatures.carrion_left, vec![whole - 2]);
}

#[test]
fn a_quiet_death_keeps_each_carcass_with_its_own_stock() {
    // A beast that dies of old age says nothing in the feed and lays its carcass itself (#1694).
    // Its stock goes down with it, or every later carcass reads the stock of the one before.
    let (mut w, i) = meadow();
    for a in w.agents.iter_mut().filter(|a| a.species != Species::Person) {
        a.alive = false;
    }
    let hunter = w.agents[i].id;
    let old_at = w.grid.surface(46, 45);
    let kill_at = w.grid.surface(20, 20);
    let hare = w.spawn_agent(Species::Hare, old_at);
    let hi = idx(&w, hare);
    w.agents[hi].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 40) as i64;
    let whole = meat_units(&w, hi);
    for d in 1..90u64 {
        w.meta.tick = d * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
        w.agents[hi].pos = old_at;
        hf_sim::systems::animals::step(&mut w);
        if !w.agents[hi].alive {
            break;
        }
    }
    assert!(!w.agents[hi].alive, "the old-age roll takes it");
    w.ensure_nav();
    leave_a_death(
        &mut w,
        kill_at,
        EventKind::Hunted {
            agent: hunter,
            prey: "deer".into(),
        },
    );
    let sites: Vec<TilePos> = w.creatures.carrion.iter().map(|c| c.0).collect();
    assert_eq!(sites, vec![old_at, kill_at]);
    assert_eq!(w.creatures.carrion_left, vec![whole, 0]);
    // The crows go to the hare that lies there whole, and not to the kill that was carried off.
    assert_eq!(hf_sim::creatures::carrion_near(&w, old_at, 3), Some(old_at));
    assert_eq!(hf_sim::creatures::carrion_near(&w, kill_at, 3), None);
}

#[test]
fn a_crows_pick_the_carcass_clean_and_it_stops_drawing_them() {
    // #1691 conservation: a feeding is a debit on the finite lot, not a minting. Crows eat a
    // carcass down to nothing, the stock falls with each meal, and a site picked clean stops
    // drawing crows -- the same beast is not handed to the crows twice over.
    let (mut w, _) = meadow();
    w.meta.tick = 5 * TICKS_PER_DAY + 5 * TICKS_PER_HOUR;
    let at = w.grid.surface(46, 45);
    let deer = w.spawn_agent(Species::Deer, at);
    let di = idx(&w, deer);
    let whole = meat_units(&w, di);
    assert!(whole >= 3, "the deer carries enough for more than one meal");
    // Three crows at the carcass: each hourly round they feed, and the lot falls by one a meal.
    let p1 = w.grid.surface(47, 45);
    let p2 = w.grid.surface(45, 46);
    let p3 = w.grid.surface(46, 44);
    let c1 = crow(&mut w, p1);
    let c2 = crow(&mut w, p2);
    let c3 = crow(&mut w, p3);
    let (i1, i2, i3) = (idx(&w, c1), idx(&w, c2), idx(&w, c3));
    w.ensure_nav();

    // The beast dies of itself and lays the whole of it. The first crow round feeds three and
    // the stock falls to whole - 3.
    leave_a_death(
        &mut w,
        at,
        EventKind::Died {
            agent: deer,
            cause: "old age".into(),
        },
    );
    // The death is laid and its carrion accounted; clear the event list so the manual rounds
    // below run the crow round without re-processing the Died event into a second carcass.
    w.last_events.clear();
    assert_eq!(
        w.creatures.carrion_left,
        vec![whole - 3],
        "three meals came off the lot"
    );
    assert_eq!(w.agents[i1].fed, w.meta.tick);
    assert_eq!(w.agents[i2].fed, w.meta.tick);
    assert_eq!(w.agents[i3].fed, w.meta.tick);

    // Two more rounds: three more meals each, while the lot lasts.
    for _ in 0..2 {
        w.meta.tick += TICKS_PER_HOUR;
        hf_sim::creatures::step(&mut w);
    }
    assert_eq!(
        w.creatures.carrion_left,
        vec![whole - 9],
        "six meals in all, one a crow a round"
    );

    // Pick it clean: the lot runs out and the crows that remain go hungry.
    for _ in 0..((whole - 9) / 3 + 1) {
        w.meta.tick += TICKS_PER_HOUR;
        hf_sim::creatures::step(&mut w);
    }
    assert_eq!(w.creatures.carrion_left, vec![0], "the lot is spent");
    // A site with nothing left draws no crow, however near.
    assert_eq!(
        hf_sim::creatures::carrion_near(&w, w.grid.surface(47, 45), 40),
        None,
        "a picked-clean carcass draws no crow"
    );
}

/// Every animal in the meadow but the people is put down, so what a test spawns is all there is.
fn only_people_left(w: &mut World) {
    for a in w.agents.iter_mut().filter(|a| a.species != Species::Person) {
        a.alive = false;
    }
}

#[test]
fn two_carcasses_on_one_tile_keep_each_its_own_stock() {
    // A stock is read by the carcass's own place in the list, never by its tile (#1691): with a
    // whole carcass and an emptied one on one tile, in either order, the whole one is found and
    // fed on, one meal comes off it alone, and the emptied one stays empty.
    for whole_first in [true, false] {
        let (mut w, _) = meadow();
        only_people_left(&mut w);
        w.meta.tick = 5 * TICKS_PER_DAY + 5 * TICKS_PER_HOUR;
        let at = w.grid.surface(46, 45);
        let deer = w.spawn_agent(Species::Deer, at);
        let whole = meat_units(&w, idx(&w, deer));
        assert!(whole >= 3, "the deer carries enough for more than one meal");
        let cpos = w.grid.surface(47, 45);
        let c = crow(&mut w, cpos);
        let ci = idx(&w, c);
        let fed_before = w.agents[ci].fed;
        w.ensure_nav();
        w.last_events.clear();

        let lasts = 2 * TICKS_PER_DAY;
        let (first, second) = if whole_first { (whole, 0) } else { (0, whole) };
        hf_sim::creatures::leave_carrion(&mut w, at, lasts, first);
        hf_sim::creatures::leave_carrion(&mut w, at, lasts, second);
        assert_eq!(w.creatures.carrion_left, vec![first, second]);

        // The whole one is found, whichever way round the two lie.
        assert_eq!(
            hf_sim::creatures::carrion_near(&w, cpos, 40),
            Some(at),
            "whole carcass {} the list",
            if whole_first { "first in" } else { "second in" }
        );

        // One crow, one round: one meal comes off the whole carcass and none off the empty one.
        hf_sim::creatures::step(&mut w);
        let expect = if whole_first {
            vec![whole - 1, 0]
        } else {
            vec![0, whole - 1]
        };
        assert_eq!(
            w.creatures.carrion_left, expect,
            "one meal off the whole carcass alone (whole first: {whole_first})"
        );
        assert_eq!(w.agents[ci].fed, w.meta.tick);
        assert_ne!(w.agents[ci].fed, fed_before);
    }
}

/// Days of the valley with a carcass kept on the ground, no crow anywhere: how many crows come
/// over the edge in `days`.
fn crows_over_the_edge(left: u32, days: u64) -> usize {
    let (mut w, _) = meadow();
    only_people_left(&mut w);
    let at = w.grid.surface(46, 45);
    for d in 1..=days {
        w.meta.tick = d * TICKS_PER_DAY + 4 * TICKS_PER_HOUR + 1;
        // The carcass is laid fresh each day, so it is there for every daily round.
        w.creatures.carrion.clear();
        w.creatures.carrion_left.clear();
        hf_sim::creatures::leave_carrion(&mut w, at, TICKS_PER_DAY, left);
        hf_sim::ecology::step(&mut w);
    }
    w.agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Crow)
        .count()
}

#[test]
fn an_emptied_carcass_brings_no_crow_over_the_edge_and_a_stocked_one_does() {
    // With no crow left, a kill the hunter emptied draws none in from over the hills in forty
    // days; the same carcass with meat on it does (#1691).
    assert_eq!(crows_over_the_edge(0, 40), 0, "an emptied carcass");
    assert!(
        crows_over_the_edge(8, 40) > 0,
        "a stocked carcass brings a crow within forty days"
    );
}
