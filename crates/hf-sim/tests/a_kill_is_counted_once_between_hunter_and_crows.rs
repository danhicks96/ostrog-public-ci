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
    // The whole beast is there for the crows: nobody harvested it.
    assert_eq!(w.creatures.carrion_left, vec![whole]);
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
