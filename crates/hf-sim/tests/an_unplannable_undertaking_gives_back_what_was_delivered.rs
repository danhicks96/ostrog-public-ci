//! #2024: a person who tries to start an undertaking of their own and cannot plan it gives it up
//! (`decide::start_work` takes it out of the orders), and under the baseline policy it did so
//! without handing back what had been delivered to it. A delivery is its own plan and comes
//! before the build attempt, so the log or planks the order had taken in were gone from the
//! world: the ledger booked them as delivered and nothing ever lay at the site again. Every
//! other way an order leaves the list returns first (`World::give_back`); this one now does
//! too. An undertaking that is kept (a project under the enhanced policy, one the owner can
//! reach, one that is not theirs) is not touched, and one with nothing delivered gives back
//! nothing.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::Activity;
use hf_sim::policy::DecisionPolicy;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{decide, settlement};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{DesignationId, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);
const SITE: TilePos = TilePos::new(40, 30, 2);

/// How the order is staged.
#[derive(Clone, Copy)]
struct Stage {
    /// What is being built: a support (one log), a workbench (four logs), a ward stone (nothing
    /// is hauled to it).
    kind: StructureKind,
    policy: DecisionPolicy,
    /// The worker stands in a granite block with only their own tile open, so the site cannot be
    /// planned.
    sealed: bool,
    /// The order is the worker's own undertaking.
    owned: bool,
    /// Units already in the order's first requirement.
    delivered: u32,
}

fn stage(policy: DecisionPolicy, sealed: bool, owned: bool, delivered: u32) -> Stage {
    Stage {
        kind: StructureKind::Support,
        policy,
        sealed,
        owned,
        delivered,
    }
}

/// One able, fed, rested worker in a meadow at mid-morning with nothing else to do, and a
/// support (it takes one log) at `SITE` with `delivered` of the log's requirement already in it.
fn bench(s: Stage) -> (World, usize, DesignationId) {
    let mut w = World::generate(2024, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_HOUR * 8 + 30 * TICKS_PER_DAY;
    w.meta.autoplan = false;
    w.rebuild_caches();
    w.policy = s.policy;
    let worker = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == worker).unwrap();
    w.designations.clear();
    w.items.clear();
    {
        let a = &mut w.agents[i];
        a.pos = HOME;
        a.needs.hunger = 0.95;
        a.needs.rest = 0.9;
        a.needs.thirst = 1.0;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.dispositions.as_mut().unwrap().industry = 1.0;
    }
    if s.sealed {
        for z in 2..=4 {
            for dx in -2i32..=2 {
                for dy in -2i32..=2 {
                    if dx != 0 || dy != 0 {
                        w.grid.set(
                            TilePos::new(HOME.x + dx, HOME.y + dy, z),
                            Tile::solid(Material::GRANITE),
                        );
                    }
                }
            }
        }
        w.rebuild_caches();
    }
    w.ensure_nav();
    let mut d = settlement::make(
        &mut w,
        DesignationKind::BuildStructure(s.kind, Material::WOOD),
        SITE,
        6,
    );
    if s.owned {
        d.owner = Some(worker);
    }
    if s.delivered > 0 {
        assert_eq!(d.requirements[0].kind, ItemKind::Log);
        assert!(s.delivered <= d.requirements[0].needed);
        d.requirements[0].delivered = s.delivered;
        d.requirements[0].material = Material::WOOD;
        d.requirements[0].quality = 0.6;
    }
    let id = d.id;
    w.designations.push(d);
    (w, i, id)
}

/// Let the worker decide for up to `n` ticks, stopping once the order is gone.
fn decide_for(w: &mut World, id: DesignationId, n: u64) {
    for _ in 0..n {
        decide::step(w);
        if !kept(w, id) {
            return;
        }
        w.meta.tick += 1;
    }
}

fn kept(w: &World, id: DesignationId) -> bool {
    w.designations.iter().any(|d| d.id == id)
}

fn delivered(w: &World, id: DesignationId) -> u32 {
    w.designations
        .iter()
        .find(|d| d.id == id)
        .map_or(0, |d| d.requirements[0].delivered)
}

/// The logs lying on the ground within three tiles of the site, and what they are made of.
fn logs_at_site(w: &World) -> Vec<(u32, Material)> {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Log)
        .filter(|it| matches!(it.place, ItemPlace::Ground(p) if p.dist(SITE) <= 3))
        .map(|it| (it.count, it.material))
        .collect()
}

/// What the ledger has booked as returned to a site so far.
fn booked_returned(w: &World) -> i64 {
    w.ledger.by_cause.get("+returned").copied().unwrap_or(0)
}

fn working_on(w: &World, i: usize, id: DesignationId) -> bool {
    matches!(&w.agents[i].activity, Activity::Working { plan } if plan.designation == id)
}

/// The fault: the order is given up with the log in it, and the log is gone.
#[test]
fn a_given_up_undertaking_gives_back_the_log_delivered_to_it() {
    let (mut w, _, id) = bench(stage(DecisionPolicy::baseline(), true, true, 1));
    assert!(logs_at_site(&w).is_empty(), "nothing lies at the site yet");
    let before = booked_returned(&w);
    decide_for(&mut w, id, 60);
    assert!(!kept(&w, id), "the order is given up");
    assert_eq!(
        logs_at_site(&w),
        vec![(1, Material::WOOD)],
        "and the log it had taken in lies at the site, of the wood it was"
    );
    assert_eq!(
        booked_returned(&w) - before,
        1,
        "the ledger books it returned"
    );
}

/// A delivery of more than one unit comes back whole: a workbench takes four logs.
#[test]
fn what_was_delivered_comes_back_whole() {
    let mut s = stage(DecisionPolicy::baseline(), true, true, 4);
    s.kind = StructureKind::Workbench;
    let (mut w, _, id) = bench(s);
    assert_eq!(w.designations[0].requirements[0].needed, 4);
    decide_for(&mut w, id, 60);
    assert!(!kept(&w, id), "the order is given up");
    let total: u32 = logs_at_site(&w).iter().map(|(n, _)| n).sum();
    assert_eq!(total, 4, "all four logs delivered to it lie at the site");
    assert_eq!(booked_returned(&w), 4);
}

/// Nothing hauled to it, nothing to give back: a ward stone is given up as it always was, and no
/// log or anything else appears.
#[test]
fn an_undertaking_with_nothing_delivered_gives_back_nothing() {
    let mut s = stage(DecisionPolicy::baseline(), true, true, 0);
    s.kind = StructureKind::WardStone;
    let (mut w, _, id) = bench(s);
    assert!(w.designations[0].requirements.is_empty());
    let before = booked_returned(&w);
    decide_for(&mut w, id, 60);
    assert!(!kept(&w, id), "the order is still given up");
    assert!(w.items.is_empty(), "nothing is made up");
    assert_eq!(booked_returned(&w), before, "and the ledger books nothing");
}

/// Control: the same order with its owner able to walk to the site is not given up. They take
/// it, with the log still in it, and nothing is returned.
#[test]
fn an_owner_who_can_reach_the_site_keeps_the_order_and_its_log() {
    let (mut w, i, id) = bench(stage(DecisionPolicy::baseline(), false, true, 1));
    let before = booked_returned(&w);
    decide_for(&mut w, id, 60);
    assert!(kept(&w, id), "the order stands");
    assert!(working_on(&w, i, id), "and its owner has taken it up");
    assert_eq!(delivered(&w, id), 1, "with the log still in it");
    assert!(logs_at_site(&w).is_empty());
    assert_eq!(booked_returned(&w), before);
}

/// Control: under the enhanced policy a project is kept through the failed attempt, its delivered
/// count intact, and nothing is returned (the project guard holds it).
#[test]
fn a_project_under_the_enhanced_policy_is_kept_with_its_log() {
    let (mut w, _, id) = bench(stage(DecisionPolicy::enhanced(), true, true, 1));
    let before = booked_returned(&w);
    decide_for(&mut w, id, 60);
    assert!(kept(&w, id), "the project survives the failed attempt");
    assert_eq!(delivered(&w, id), 1, "its delivered count intact");
    assert!(logs_at_site(&w).is_empty(), "nothing is set down");
    assert_eq!(booked_returned(&w), before);
}

/// Control: an order that is not the worker's own is not theirs to give up, sealed or not, and
/// nothing is returned for it.
#[test]
fn an_order_that_is_not_theirs_is_not_given_up() {
    let (mut w, _, id) = bench(stage(DecisionPolicy::baseline(), true, false, 1));
    let before = booked_returned(&w);
    decide_for(&mut w, id, 60);
    assert!(kept(&w, id), "the order stands");
    assert_eq!(delivered(&w, id), 1);
    assert!(logs_at_site(&w).is_empty());
    assert_eq!(booked_returned(&w), before);
}
