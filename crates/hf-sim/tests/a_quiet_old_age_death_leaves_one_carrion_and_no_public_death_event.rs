//! #1694: natural wildlife deaths skip carrion creation.
//!
//! An old-age death in animals.rs's breed_and_age deliberately emits no Died event
//! (old age stays out of the public feed), and creatures::step only makes carrion from
//! Died/Hunted events — so a beast that died quietly in the grass left no carcass: no
//! crows, no greening, the matter simply gone. The fix registers the carcass on the
//! actual death, with the same shape and day of decay as the event path.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// The snare test's meadow, with the valley's own game cleared out: only the staged hare.
fn meadow() -> World {
    let mut w = World::generate(3161, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(2);
    w.meta.autoplan = false;
    for a in w.agents.iter_mut().filter(|a| a.species != Species::Person) {
        a.alive = false;
    }
    w
}

#[test]
fn a_quiet_old_age_death_leaves_one_carrion_and_no_public_death_event() {
    let mut w = meadow();
    let at = w.grid.surface(46, 45);
    let hare = w.spawn_agent(Species::Hare, at);
    let hi = w.agents.iter().position(|a| a.id == hare).unwrap();
    // Old enough to die of it: forty years back, against a hare's four.
    w.agents[hi].born = w.meta.tick as i64 - (TICKS_PER_YEAR * 40) as i64;

    // Run dawns until the old-age roll takes it (15% a day, seeded). The death must leave
    // a carcass where the beast lies.
    let mut died_on = None;
    for d in 1..90u64 {
        w.meta.tick = d * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
        w.agents[hi].pos = at;
        hf_sim::systems::animals::step(&mut w);
        if !w.agents[hi].alive {
            died_on = Some(d);
            break;
        }
    }
    let d = died_on.expect("the old-age roll takes it within 90 dawns");

    // The body is carrion: one entry, at the hare, a day of decay like every other death.
    assert_eq!(w.creatures.carrion.len(), 1, "{:?}", w.creatures.carrion);
    assert_eq!(w.creatures.carrion[0].0, at);
    assert_eq!(
        w.creatures.carrion[0].1,
        d * TICKS_PER_DAY + 4 * TICKS_PER_HOUR + TICKS_PER_DAY
    );

    // Old age stays out of the feed: no Died event for the hare.
    let in_feed = w
        .events
        .pending
        .iter()
        .filter(|e| matches!(&e.kind, EventKind::Died { agent, .. } if *agent == hare))
        .count();
    assert_eq!(in_feed, 0, "old age stays out of the public feed");

    // The death is recorded on the beast, as every other death is.
    assert_eq!(w.agents[hi].death.as_deref(), Some("old age"));
}
