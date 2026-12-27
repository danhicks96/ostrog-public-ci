//! #1694's acceptance asks for a comparison: a staged natural death beside a death that already
//! creates carrion, each leaving at most one set of remains, with the scavenger and decay
//! controls kept. `a_quiet_old_age_death_leaves_one_carrion_and_no_public_death_event.rs` holds
//! the quiet death on its own; this file sets it beside a snared hare, whose `Died` event is the
//! path that always made carrion (`creatures::step` reads events only), in one world.
//!
//! The two are staged in turn in one meadow: a hare forty years old, held where it stands until
//! the daily old-age roll takes it, and then a young hare held beside a snare until the snare
//! takes it. The tick's events are then flushed and the creatures read them, as the pipeline does.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat meadow with the valley's own game cleared out, a founder to set a snare, nobody else.
fn meadow() -> (World, usize) {
    let mut w = World::generate(3161, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    for a in w.agents.iter_mut().filter(|a| a.species != Species::Person) {
        a.alive = false;
    }
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    (w, i)
}

fn index_of(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A forty-year-old hare at `at`, held there at each dawn until the old-age roll takes it.
/// Returns the hare, and the tick it died on.
fn old_age_death(w: &mut World, at: TilePos) -> (AgentId, u64) {
    let hare = w.spawn_agent(Species::Hare, at);
    let hi = index_of(w, hare);
    w.agents[hi].born = w.meta.tick as i64 - (TICKS_PER_YEAR * 40) as i64;
    for d in 1..90u64 {
        w.meta.tick = d * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
        w.agents[hi].pos = at;
        hf_sim::systems::animals::step(w);
        if !w.agents[hi].alive {
            return (hare, w.meta.tick);
        }
    }
    panic!("the old-age roll takes it within 90 dawns");
}

/// A young hare held beside a snare at `trap`, until the snare takes it. Starts the days after
/// `after_day`. Returns the hare, and the tick it died on.
fn snared_death(w: &mut World, i: usize, trap: TilePos, after_day: u64) -> (AgentId, u64) {
    hf_sim::traps::set(w, i, trap);
    let beside = w.grid.surface(trap.x + 1, trap.y);
    let hare = w.spawn_agent(Species::Hare, beside);
    for d in (after_day + 1)..(after_day + 60) {
        w.meta.tick = d * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 333;
        let h = index_of(w, hare);
        if !w.agents[h].alive {
            return (hare, w.meta.tick);
        }
        w.agents[h].pos = beside;
        hf_sim::traps::step(w);
        if !w.agents[h].alive {
            return (hare, w.meta.tick);
        }
    }
    panic!("the snare takes it within 60 days");
}

/// The tick's events are flushed and the creatures read them, as in the pipeline.
fn flush_and_read(w: &mut World) {
    hf_sim::systems::flush::step(w);
    hf_sim::creatures::step(w);
}

fn died_events(w: &World, who: AgentId) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(&e.kind, EventKind::Died { agent, .. } if *agent == who))
        .count()
}

#[test]
fn a_quiet_death_and_a_snared_death_each_leave_one_set_of_remains() {
    let (mut w, i) = meadow();
    let quiet_at = w.grid.surface(52, 45);
    let trap = w.grid.surface(45, 45);
    let (old, quiet_tick) = old_age_death(&mut w, quiet_at);
    let day = quiet_tick / TICKS_PER_DAY;
    let (snared, snare_tick) = snared_death(&mut w, i, trap, day);

    // The quiet death sends no event; the snared one does, and that is the path that leaves a
    // carcass in the feed's own way. Old age stays out of the feed.
    assert_eq!(died_events(&w, old), 0, "old age stays out of the feed");
    assert_eq!(died_events(&w, snared), 1, "the snare's death is recorded");

    flush_and_read(&mut w);

    // One set of remains each, no more: where each beast lies, a day of decay from its own death.
    let carrion = w.creatures.carrion.clone();
    assert_eq!(carrion.len(), 2, "{carrion:?}");
    let quiet: Vec<_> = carrion.iter().filter(|c| c.0 == quiet_at).collect();
    let snare: Vec<_> = carrion.iter().filter(|c| c.0 == trap).collect();
    assert_eq!(
        quiet.len(),
        1,
        "one carcass for the old-age death: {carrion:?}"
    );
    assert_eq!(
        snare.len(),
        1,
        "one carcass for the snared death: {carrion:?}"
    );
    assert_eq!(quiet[0].1, quiet_tick + TICKS_PER_DAY);
    assert_eq!(snare[0].1, snare_tick + TICKS_PER_DAY);
    // The same shape: neither has been picked over yet.
    assert_eq!(quiet[0].2, snare[0].2);
}

#[test]
fn reading_the_tick_again_adds_nothing_for_a_quiet_death() {
    // At most one set: the quiet death made its carcass on the death itself, and no event of
    // its own can make a second one when the tick's events are flushed and read.
    let (mut w, _i) = meadow();
    let quiet_at = w.grid.surface(52, 45);
    let (_old, quiet_tick) = old_age_death(&mut w, quiet_at);
    assert_eq!(w.creatures.carrion.len(), 1, "{:?}", w.creatures.carrion);
    flush_and_read(&mut w);
    flush_and_read(&mut w);
    assert_eq!(w.creatures.carrion.len(), 1, "{:?}", w.creatures.carrion);
    assert_eq!(w.creatures.carrion[0].1, quiet_tick + TICKS_PER_DAY);
}

#[test]
fn both_carcasses_decay_the_same_way() {
    // The decay control: a day later each is picked over and gone, by the hour, the same for
    // the quiet death as for the one that came with an event.
    let (mut w, i) = meadow();
    let quiet_at = w.grid.surface(52, 45);
    let trap = w.grid.surface(45, 45);
    let (_old, quiet_tick) = old_age_death(&mut w, quiet_at);
    let (_snared, snare_tick) = snared_death(&mut w, i, trap, quiet_tick / TICKS_PER_DAY);
    flush_and_read(&mut w);
    assert_eq!(w.creatures.carrion.len(), 2);

    // The hour the quiet death's day is out: it is gone, the later death's remains are not.
    w.meta.tick = quiet_tick + TICKS_PER_DAY;
    flush_and_read(&mut w);
    assert!(
        w.creatures.carrion.iter().all(|c| c.0 != quiet_at),
        "the quiet death's carcass is spent: {:?}",
        w.creatures.carrion
    );
    assert!(
        w.creatures.carrion.iter().any(|c| c.0 == trap),
        "the snared hare's carcass still lies: {:?}",
        w.creatures.carrion
    );

    // The first hour after the snared death's day is out: it is gone too.
    w.meta.tick = (snare_tick + TICKS_PER_DAY).div_ceil(TICKS_PER_HOUR) * TICKS_PER_HOUR;
    flush_and_read(&mut w);
    assert!(w.creatures.carrion.is_empty(), "{:?}", w.creatures.carrion);
}

#[test]
fn a_crow_is_drawn_to_the_quiet_death_while_it_lies_and_not_after() {
    // The scavenger control: the carcass is something a crow can find and walk to, as it can
    // for any other, and nothing once it is spent.
    let (mut w, _i) = meadow();
    let quiet_at = w.grid.surface(52, 45);
    let (_old, quiet_tick) = old_age_death(&mut w, quiet_at);
    w.ensure_nav();
    let crow_at = w.grid.surface(46, 45);
    assert_eq!(
        hf_sim::creatures::carrion_near(&w, crow_at, 40),
        Some(quiet_at),
        "a crow six tiles off finds it"
    );
    w.meta.tick = quiet_tick + TICKS_PER_DAY;
    flush_and_read(&mut w);
    assert_eq!(
        hf_sim::creatures::carrion_near(&w, crow_at, 40),
        None,
        "nothing to find once it is spent"
    );
}
