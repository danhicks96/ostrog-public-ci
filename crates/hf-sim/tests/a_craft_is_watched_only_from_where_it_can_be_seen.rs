//! #2064: a craft is picked up by watching only from where the work can be seen, under every
//! policy. The sight term in `learn::witnessed` was applied only when the policy carried
//! cooperation or succession, so under the baseline policy (`DecisionPolicy::default()`, the
//! command line's default and what a saved world on the first policy still carries) a learner
//! behind a wall took the craft as readily as one in the open.
//!
//! `witnessed` is called directly, as the work step calls it, with a fresh tick each time (the
//! chance is rolled from the tick) and every learner's knowledge cleared after each call, so
//! every call is a new trial.

use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::perception::line_of_sight;
use hf_sim::mind::techniques::Technique;
use hf_sim::mind::Activity;
use hf_sim::policy::DecisionPolicy;
use hf_sim::systems::learn;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const CALLS: u64 = 400;

fn wall() -> Tile {
    Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    }
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

struct Yard {
    w: World,
    teacher: usize,
    /// Three learners in the open, each within six tiles and in sight.
    open: Vec<usize>,
    /// Four learners within six tiles on the far side of a stone wall.
    walled: Vec<usize>,
}

/// One person at work at (30, 30), the open learners to the west and north, and a wall of
/// granite two tiles high along x = 33 with the walled learners beyond it.
fn yard(policy: DecisionPolicy) -> Yard {
    let mut w = World::generate(2064, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.policy = policy;
    w.rebuild_caches();
    let ids = w.found_party(8);
    w.meta.autoplan = false;
    let z = w.grid.surface(30, 30).z;
    for y in 26..=34 {
        for dz in 0..=1 {
            w.grid.set(TilePos::new(33, y, z + dz), wall());
        }
    }
    w.rebuild_caches();
    let spots = [
        (30, 30),
        (32, 28),
        (30, 33),
        (27, 30),
        (35, 29),
        (35, 31),
        (36, 30),
        (34, 30),
    ];
    for (id, (x, y)) in ids.iter().zip(spots) {
        let i = idx(&w, *id);
        w.agents[i].pos = TilePos::new(x, y, z);
        w.agents[i].from = w.agents[i].pos;
        w.agents[i].path.clear();
        w.agents[i].activity = Activity::Idle;
        w.agents[i].techniques.list.clear();
    }
    w.ensure_nav();
    let at: Vec<usize> = ids.iter().map(|id| idx(&w, *id)).collect();
    let me = w.agents[at[0]].pos;
    for (k, &i) in at.iter().enumerate().skip(1) {
        let a = &w.agents[i];
        assert!(a.alive && a.community.is_some(), "a settler");
        assert!(a.pos.dist(me) <= 6, "within six tiles");
        assert_eq!(
            line_of_sight(&w.grid, a.pos, me),
            k < 4,
            "ground truth: learner {k} in sight only when in the open"
        );
    }
    Yard {
        teacher: at[0],
        open: at[1..4].to_vec(),
        walled: at[4..].to_vec(),
        w,
    }
}

/// How many learners took the craft, in the open and behind the wall, over `CALLS` fresh trials.
fn learns(y: &mut Yard) -> (usize, usize) {
    let (mut open, mut walled) = (0, 0);
    let start = y.w.meta.tick;
    for k in 0..CALLS {
        y.w.meta.tick = start + k * 17;
        learn::witnessed(&mut y.w, y.teacher, Technique::Carpentry);
        for &i in &y.open {
            open += usize::from(y.w.agents[i].techniques.knows(Technique::Carpentry));
            y.w.agents[i].techniques.list.clear();
        }
        for &i in &y.walled {
            walled += usize::from(y.w.agents[i].techniques.knows(Technique::Carpentry));
            y.w.agents[i].techniques.list.clear();
        }
    }
    (open, walled)
}

#[test]
fn under_the_baseline_policy_no_one_behind_a_wall_picks_up_the_craft() {
    let mut y = yard(DecisionPolicy::default());
    assert_eq!(y.w.policy.version, 1, "staging: the baseline policy");
    assert!(!y.w.policy.cooperation && !y.w.policy.learning);
    let (open, walled) = learns(&mut y);
    assert_eq!(walled, 0, "behind the wall (in the open {open})");
}

#[test]
fn under_the_baseline_policy_those_in_the_open_still_pick_it_up() {
    let mut y = yard(DecisionPolicy::default());
    let (open, _) = learns(&mut y);
    assert!(open > 10, "in the open: {open} in {} trials", CALLS * 3);
}

#[test]
fn under_the_enhanced_policy_no_one_behind_a_wall_picks_up_the_craft() {
    let mut y = yard(DecisionPolicy::enhanced());
    let (open, walled) = learns(&mut y);
    assert_eq!(walled, 0, "behind the wall (in the open {open})");
}

#[test]
fn under_the_enhanced_policy_those_in_the_open_still_pick_it_up() {
    let mut y = yard(DecisionPolicy::enhanced());
    let (open, _) = learns(&mut y);
    assert!(open > 10, "in the open: {open} in {} trials", CALLS * 3);
}

#[test]
fn under_the_baseline_policy_the_wall_alone_is_what_stops_them() {
    // The same four learners, with the wall taken away, take the craft: nothing else keeps them
    // from it (distance, level, sleep and knowledge are as for the open learners).
    let mut y = yard(DecisionPolicy::default());
    let z = y.w.grid.surface(30, 30).z;
    for yy in 26..=34 {
        for dz in 0..=1 {
            y.w.grid.set(
                TilePos::new(33, yy, z + dz),
                y.w.grid.get(TilePos::new(31, yy, z + dz)),
            );
        }
    }
    y.w.rebuild_caches();
    y.w.ensure_nav();
    for &i in &y.walled {
        assert!(line_of_sight(
            &y.w.grid,
            y.w.agents[i].pos,
            y.w.agents[y.teacher].pos
        ));
    }
    let (_, walled) = learns(&mut y);
    assert!(walled > 10, "with the wall gone: {walled}");
}
