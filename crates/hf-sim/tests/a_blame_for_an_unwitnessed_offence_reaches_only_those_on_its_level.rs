//! #2011: an offence nobody saw is laid on the one the finder likes least among the community
//! within reach of the place, and the reach counts levels (`TilePos::dist` charges 4 a level), so
//! someone three levels down stood inside it. The witness search, the finder search and the
//! missing-food finder all stay on the offence's own level; the one blamed does too.

use hf_sim::ids::{AgentId, TilePos};
use hf_sim::justice;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A party of `n` on a flat meadow, awake, at the founding site. Index 0 did the deed; the
/// finder is index 1, standing next to the place.
fn staged(seed: u64, n: usize) -> (World, Vec<usize>, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    let at = w.grid.surface(30, 30);
    for (k, &i) in idx.iter().enumerate() {
        w.agents[i].pos = TilePos::new(at.x + k as i32, at.y, at.z);
        w.agents[i].activity = Activity::Idle;
    }
    (w, idx, at)
}

fn id(w: &World, i: usize) -> AgentId {
    w.agents[i].id
}

/// Make `finder` like `who` as little as `value` says (negative is dislike).
fn feel(w: &mut World, finder: usize, who: usize, value: f32) {
    let (to, tick) = (id(w, who), w.meta.tick);
    w.agents[finder].relate(to, value, 0.5, tick);
}

/// Everyone asleep, so nobody sees an offence.
fn all_asleep(w: &mut World, who: &[usize]) {
    for &i in who {
        w.agents[i].activity = Activity::Sleeping {
            bed: None,
            until: u64::MAX,
        };
    }
}

/// `keeper` stands at the chest and everyone in `others` well off it on the same level, so the
/// keeper is the only one `find_missing_food` can take for the finder (it takes the first awake
/// member within three tiles).
fn at_the_chest_alone(w: &mut World, keeper: usize, others: &[usize], at: TilePos) {
    w.agents[keeper].pos = at;
    for (k, &i) in others.iter().enumerate() {
        w.agents[i].pos = TilePos::new(at.x + 5 + k as i32, at.y, at.z);
    }
}

fn accused_of(w: &World) -> Vec<AgentId> {
    w.communities[0].accused.iter().map(|a| a.of).collect()
}

// ---- lay_blame directly -----------------------------------------------------------------

#[test]
fn someone_three_levels_below_is_not_blamed_even_when_least_liked() {
    let (mut w, p, at) = staged(2011, 5);
    let (off, finder, near_one, deep) = (p[0], p[1], p[2], p[3]);
    w.agents[deep].pos = TilePos::new(at.x, at.y, at.z - 3);
    assert_eq!(w.agents[deep].pos.dist(at), 12, "inside the 14-tile reach");
    feel(&mut w, finder, deep, -0.9);
    feel(&mut w, finder, near_one, -0.2);
    let truly = id(&w, off);
    let fid = id(&w, finder);
    let blamed = justice::lay_blame(&mut w, fid, truly, "setting a fire", at);
    assert_eq!(blamed, Some(id(&w, near_one)), "on the level, not below");
    assert_eq!(accused_of(&w), vec![id(&w, near_one)]);
}

#[test]
fn someone_one_level_above_is_not_blamed_even_when_least_liked() {
    let (mut w, p, at) = staged(2011, 5);
    let (off, finder, near_one, above) = (p[0], p[1], p[2], p[3]);
    w.agents[above].pos = TilePos::new(at.x, at.y, at.z + 1);
    assert_eq!(w.agents[above].pos.dist(at), 4);
    feel(&mut w, finder, above, -0.9);
    feel(&mut w, finder, near_one, -0.2);
    let truly = id(&w, off);
    let fid = id(&w, finder);
    let blamed = justice::lay_blame(&mut w, fid, truly, "setting a fire", at);
    assert_eq!(blamed, Some(id(&w, near_one)));
    assert_eq!(accused_of(&w), vec![id(&w, near_one)]);
}

#[test]
fn nobody_is_blamed_when_nobody_else_is_on_the_level() {
    let (mut w, p, at) = staged(2011, 4);
    let (off, finder) = (p[0], p[1]);
    // The one who did it has gone down the stair; everyone else is below too.
    for &i in &p[2..] {
        w.agents[i].pos = TilePos::new(at.x, at.y, at.z - 3);
    }
    w.agents[off].pos = TilePos::new(at.x, at.y, at.z - 3);
    let truly = id(&w, off);
    let fid = id(&w, finder);
    let blamed = justice::lay_blame(&mut w, fid, truly, "setting a fire", at);
    assert_eq!(blamed, None, "everyone else is below");
    assert!(accused_of(&w).is_empty(), "and no accusation is made");
}

// ---- controls: what the level check must leave alone ---------------------------------------

#[test]
fn the_least_liked_on_the_level_is_still_the_one_blamed() {
    let (mut w, p, at) = staged(2011, 5);
    let (off, finder, a, b, c) = (p[0], p[1], p[2], p[3], p[4]);
    feel(&mut w, finder, a, -0.1);
    feel(&mut w, finder, b, -0.8);
    feel(&mut w, finder, c, 0.4);
    let truly = id(&w, off);
    let fid = id(&w, finder);
    let blamed = justice::lay_blame(&mut w, fid, truly, "setting a fire", at);
    assert_eq!(blamed, Some(id(&w, b)));
}

#[test]
fn a_member_below_who_is_liked_does_not_change_who_is_blamed_on_the_level() {
    let (mut w, p, at) = staged(2011, 5);
    let (off, finder, near_one, deep) = (p[0], p[1], p[2], p[3]);
    w.agents[deep].pos = TilePos::new(at.x, at.y, at.z - 3);
    feel(&mut w, finder, deep, 0.9);
    feel(&mut w, finder, near_one, -0.2);
    let truly = id(&w, off);
    let fid = id(&w, finder);
    let blamed = justice::lay_blame(&mut w, fid, truly, "setting a fire", at);
    assert_eq!(blamed, Some(id(&w, near_one)));
}

#[test]
fn a_member_on_the_level_beyond_fourteen_tiles_is_still_not_blamed() {
    let (mut w, p, at) = staged(2011, 5);
    let (off, finder, near_one, far) = (p[0], p[1], p[2], p[3]);
    w.agents[far].pos = TilePos::new(at.x + 15, at.y, at.z);
    feel(&mut w, finder, far, -0.9);
    feel(&mut w, finder, near_one, -0.2);
    let truly = id(&w, off);
    let fid = id(&w, finder);
    let blamed = justice::lay_blame(&mut w, fid, truly, "setting a fire", at);
    assert_eq!(blamed, Some(id(&w, near_one)));
}

#[test]
fn a_member_on_the_level_fourteen_tiles_off_is_still_in_reach() {
    let (mut w, p, at) = staged(2011, 5);
    let (off, finder, near_one, edge) = (p[0], p[1], p[2], p[3]);
    w.agents[edge].pos = TilePos::new(at.x + 14, at.y, at.z);
    feel(&mut w, finder, edge, -0.9);
    feel(&mut w, finder, near_one, -0.2);
    let truly = id(&w, off);
    let fid = id(&w, finder);
    let blamed = justice::lay_blame(&mut w, fid, truly, "setting a fire", at);
    assert_eq!(blamed, Some(id(&w, edge)));
}

// ---- the callers -----------------------------------------------------------------------------

/// `offence`'s nobody-saw branch: someone who finds it lays it on the one they like least within
/// reach. Whether anything is laid at all is a matter of chance, so the offence is made on
/// successive ticks until it is.
#[test]
fn an_offence_nobody_saw_is_not_laid_on_someone_below() {
    let (mut w, p, at) = staged(2011, 5);
    let (off, finder, near_one, deep) = (p[0], p[1], p[2], p[3]);
    w.agents[deep].pos = TilePos::new(at.x, at.y, at.z - 3);
    feel(&mut w, finder, deep, -0.9);
    feel(&mut w, finder, near_one, -0.2);
    all_asleep(&mut w, &p);
    for k in 0..400 {
        w.meta.tick += k;
        justice::offence(&mut w, off, None, "setting a fire", at);
        if !accused_of(&w).is_empty() {
            break;
        }
    }
    let of = accused_of(&w);
    assert!(!of.is_empty(), "the offence was laid on someone");
    assert!(
        of.iter().all(|x| *x != id(&w, deep)),
        "never on the one below: {of:?}"
    );
}

/// The other caller: a household keeper finds the chest short and lays it by the same rule, from
/// the chest's level. The one blamed must be on that level too.
#[test]
fn missing_food_is_not_laid_on_someone_below_the_chest() {
    let (mut w, p, at) = staged(2011, 5);
    let (taker, keeper, near_one, deep) = (p[0], p[1], p[2], p[3]);
    at_the_chest_alone(&mut w, keeper, &[taker, near_one], at);
    w.agents[deep].pos = TilePos::new(at.x, at.y, at.z - 3);
    feel(&mut w, keeper, deep, -0.9);
    feel(&mut w, keeper, near_one, -0.2);
    let cid = w.agents[keeper].community.unwrap();
    let truly = id(&w, taker);
    justice::report_missing_food(&mut w, cid, truly, 2, at);
    w.meta.tick = 3 * TICKS_PER_DAY;
    justice::find_missing_food(&mut w);
    assert_eq!(
        accused_of(&w),
        vec![id(&w, near_one)],
        "laid on the one on the chest's level"
    );
}

#[test]
fn missing_food_is_still_laid_on_the_least_liked_on_the_chests_level() {
    let (mut w, p, at) = staged(2011, 5);
    let (taker, keeper, a, b) = (p[0], p[1], p[2], p[3]);
    at_the_chest_alone(&mut w, keeper, &[taker, a, b], at);
    feel(&mut w, keeper, a, -0.1);
    feel(&mut w, keeper, b, -0.8);
    let cid = w.agents[keeper].community.unwrap();
    let truly = id(&w, taker);
    justice::report_missing_food(&mut w, cid, truly, 2, at);
    w.meta.tick = 3 * TICKS_PER_DAY;
    justice::find_missing_food(&mut w);
    assert_eq!(accused_of(&w), vec![id(&w, b)]);
}
