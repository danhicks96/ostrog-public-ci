//! #1692: One deer kill feeds wolves that are nowhere near it.
//!
//! A local pack can bring down a deer, but the reward loop stamped every living wolf as fed
//! and gave it a two-day hunting cooldown. A distant wolf neither participated nor accessed
//! the carcass. Only the wolves at the kill — the same pack `brings_down` counted, within two
//! tiles of the deer — now feed. `dist` carries a vertical penalty, so a wolf on another
//! level is nowhere near the carcass either.
//!
//! The staging holds the deer beside the pack every tick (a wary deer would otherwise run
//! before the pack's roll comes up) and scans seeds for the first pack whose roll lands, so
//! the kill itself is the sim's own, not a forced state. The meadow is a full 64x64 valley,
//! so the unrelated wolf can stand a full sixty tiles from the kill. The wolves are tracked
//! by id: the one above the kill falls to the level below during the killing step, which is
//! movement after the feed decision, and does not change who fed.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const STRIPE: u64 = 40;
/// The pack's two-day rest, the same key the reward loop writes.
const FED_KEY: u32 = 0x6000_0001;

/// A flat empty meadow over the whole valley, no people, no animals, no plants, at dawn.
fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 5;
    w.rebuild_caches();
    w
}

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A grown animal of `species` at `p`, so its mass is an adult's and the pack maths is the
/// steady-state one.
fn beast(w: &mut World, species: Species, p: TilePos) -> AgentId {
    let id = w.spawn_agent(species, p);
    let i = idx(w, id);
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 3) as i64;
    id
}

/// Holds every agent at its post: a wary deer would otherwise run before the pack's roll
/// comes up, and a wanderer would leave its post.
fn hold(w: &mut World, posts: &[(AgentId, TilePos)]) {
    for &(id, p) in posts {
        let i = idx(w, id);
        w.agents[i].pos = p;
        w.agents[i].from = p;
        w.agents[i].path.clear();
        w.agents[i].move_ticks = 0;
    }
}

/// The first seed whose pack brings its deer down within `ticks` steps, with the staging in
/// place: the world at the kill, the pack, the wolf sixty tiles off, the wolf one level
/// above, and the tick the killing step ran on. None if no seed does.
fn staged_kill(
    seed_start: u64,
    ticks: u64,
) -> Option<(World, Vec<AgentId>, AgentId, AgentId, u64)> {
    for seed in seed_start..seed_start + 64 {
        let mut w = meadow(seed);
        let deer = beast(&mut w, Species::Deer, at(2, 30));
        let pack_a = beast(&mut w, Species::Wolf, at(1, 30));
        let pack_b = beast(&mut w, Species::Wolf, at(3, 30));
        let distant = beast(&mut w, Species::Wolf, at(62, 30));
        let above = beast(&mut w, Species::Wolf, TilePos::new(2, 30, 3));
        let posts = vec![
            (deer, at(2, 30)),
            (pack_a, at(1, 30)),
            (pack_b, at(3, 30)),
            (distant, at(62, 30)),
            (above, TilePos::new(2, 30, 3)),
        ];
        for _ in 0..ticks {
            hold(&mut w, &posts);
            w.step();
            if !w.agents[idx(&w, deer)].alive {
                // The tick the killing step ran on: the world's tick moves at the start of
                // the step, so this is the tick the animals system read.
                let kill_tick = w.meta.tick;
                return Some((w, vec![pack_a, pack_b], distant, above, kill_tick));
            }
        }
    }
    None
}

#[test]
fn one_deer_kill_feeds_only_the_wolves_at_it() {
    let (w, pack, distant, above, kill_tick) =
        staged_kill(1000, 3 * STRIPE).expect("a seed where the pack brings the deer down");

    // The pack that took the deer feeds and rests two days.
    for id in &pack {
        let a = &w.agents[idx(&w, *id)];
        assert!(
            a.work_cooldowns
                .get(&FED_KEY)
                .is_some_and(|t| *t == kill_tick + 2 * TICKS_PER_DAY),
            "{id:?} took part but carries no two-day rest"
        );
        assert_eq!(a.fed, kill_tick, "{id:?} took part but was not fed");
    }

    // The wolf sixty tiles off neither participated nor reached the carcass.
    let d = &w.agents[idx(&w, distant)];
    assert!(
        !d.work_cooldowns.contains_key(&FED_KEY),
        "a wolf sixty tiles from the kill was given the pack's rest"
    );
    assert_ne!(d.fed, kill_tick, "a wolf sixty tiles from the kill was fed");

    // The wolf one level above the kill: nowhere near the carcass, so it does not feed.
    let a = &w.agents[idx(&w, above)];
    assert!(
        !a.work_cooldowns.contains_key(&FED_KEY),
        "a wolf one level above the kill was given the pack's rest"
    );
    assert_ne!(a.fed, kill_tick, "a wolf one level above the kill was fed");

    // The deer is down, by the wolves' own doing.
    let deer = w
        .agents
        .iter()
        .find(|a| a.species == Species::Deer)
        .unwrap();
    assert!(!deer.alive, "the staged deer did not fall");
    assert_eq!(
        deer.death.as_deref(),
        Some("brought down by wolves"),
        "the deer fell to something else"
    );
}
