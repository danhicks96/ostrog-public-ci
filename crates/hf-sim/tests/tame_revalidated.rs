//! #1938: taming is revalidated when the work completes. A goat that has been kept by another
//! settlement since the order was given stays theirs: the tamer neither overwrites the keeper nor
//! is credited a taming or skill, and the spent order is not tried again. A wild goat still
//! tames normally, and so do all the other cases the order was posted for.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, CommunityId, TilePos};
use hf_sim::mind::{Activity, Skill};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

struct Scene {
    w: World,
    /// The tamer's index, their settlement, the other settlement, and the goat's index and id.
    i: usize,
    mine: CommunityId,
    other: CommunityId,
    g: usize,
    goat: AgentId,
}

/// A flat meadow with a founder who has a wild goat a couple of tiles off, and a second
/// settlement far away. Nothing else is going on.
fn scene(seed: u64) -> Scene {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + 10 * TICKS_PER_HOUR;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    let theirs = TilePos::new(54, 54, 2);
    w.found_community(theirs);
    let other = w
        .communities
        .iter()
        .find(|c| c.home == theirs)
        .map(|c| c.id)
        .unwrap();
    let mine = w.communities[0].id;
    w.ensure_nav();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let at = w.grid.surface(20, 20);
    {
        let a = &mut w.agents[i];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Idle;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
    }
    let spot = w.grid.surface(22, 20);
    let goat = w.spawn_agent(Species::Goat, spot);
    let g = w.agents.iter().position(|a| a.id == goat).unwrap();
    assert!(w.agents[g].kept.is_none(), "the goat is wild");
    Scene {
        w,
        i,
        mine,
        other,
        g,
        goat,
    }
}

/// Post the order to tame the goat and put the tamer to it.
fn order(s: &mut Scene) -> hf_sim::work::DesignationId {
    let at = s.w.agents[s.g].pos;
    let mut d = hf_sim::systems::settlement::make(&mut s.w, DesignationKind::Tame(s.goat), at, 5);
    d.requirements = vec![];
    let did = d.id;
    s.w.designations.push(d);
    let who = s.w.agents[s.i].id;
    let planned = {
        let d = s.w.designations.iter().find(|d| d.id == did).unwrap();
        hf_sim::work::planner::plan_for(&s.w, who, d).expect("taming is planned")
    };
    s.w.agents[s.i].activity = Activity::Working { plan: planned.plan };
    did
}

/// Run until the order is spent or two hours pass; whether a `Tamed` event for the tamer was
/// seen.
fn run(s: &mut Scene, did: hf_sim::work::DesignationId) -> bool {
    let who = s.w.agents[s.i].id;
    let mut tamed = false;
    for _ in 0..2 * TICKS_PER_HOUR {
        s.w.step();
        for e in &s.w.last_events {
            if matches!(&e.kind, EventKind::Tamed { agent, .. } if *agent == who) {
                tamed = true;
            }
        }
        let open = s.w.designations.iter().any(|d| d.id == did && !d.done);
        if tamed || !open {
            break;
        }
    }
    tamed
}

fn animals(s: &Scene) -> f32 {
    s.w.agents[s.i].skills.level(Skill::Animals)
}

#[test]
fn a_wild_goat_still_tames_normally() {
    // The control: nothing changes under the order.
    let mut s = scene(2951);
    let before = animals(&s);
    let did = order(&mut s);
    assert!(run(&mut s, did), "the goat is tamed");
    assert_eq!(s.w.agents[s.g].kept, Some(s.mine));
    assert!(animals(&s) > before, "and the tamer learns from it");
}

#[test]
fn a_goat_another_settlement_kept_meanwhile_stays_theirs() {
    let mut s = scene(2951);
    let did = order(&mut s);
    // Before the work completes the goat is taken by the other settlement.
    s.w.agents[s.g].kept = Some(s.other);
    assert!(!run(&mut s, did), "no taming is reported");
    assert_eq!(s.w.agents[s.g].kept, Some(s.other), "still theirs");
    assert!(
        !s.w.last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Tamed { .. })),
        "and no Tamed event"
    );
    assert!(
        s.w.designations
            .iter()
            .find(|d| d.id == did)
            .is_none_or(|d| d.done),
        "the spent order is not tried again"
    );
}

#[test]
fn a_rejected_taming_earns_no_taming_skill() {
    // The same staging twice: the skill gained is the work's own in both, and the taming's own
    // credit is the difference between them.
    let mut a = scene(2951);
    let (before_a, did_a) = (animals(&a), order(&mut a));
    assert!(run(&mut a, did_a));
    let gained_tamed = animals(&a) - before_a;

    let mut b = scene(2951);
    let (before_b, did_b) = (animals(&b), order(&mut b));
    b.w.agents[b.g].kept = Some(b.other);
    assert!(!run(&mut b, did_b));
    let gained_rejected = animals(&b) - before_b;
    assert!(
        gained_rejected < gained_tamed,
        "rejected {gained_rejected} against tamed {gained_tamed}"
    );
}

#[test]
fn a_goat_the_same_settlement_kept_meanwhile_is_not_tamed_again() {
    let mut s = scene(2951);
    let did = order(&mut s);
    s.w.agents[s.g].kept = Some(s.mine);
    assert!(!run(&mut s, did), "already theirs, so nothing to report");
    assert_eq!(s.w.agents[s.g].kept, Some(s.mine));
}

#[test]
fn taming_directly_hands_over_nothing_that_is_kept_dead_or_the_tamer_s_settlement_gone() {
    // The call itself, for each way the taming is void, against the same wild goat as control.
    let mut s = scene(2951);
    assert!(
        hf_sim::livestock::tamed(&mut s.w, s.i, s.goat),
        "wild: tamed"
    );
    assert_eq!(s.w.agents[s.g].kept, Some(s.mine));

    // Kept by the other settlement: refused, and not overwritten.
    let mut s = scene(2951);
    s.w.agents[s.g].kept = Some(s.other);
    assert!(!hf_sim::livestock::tamed(&mut s.w, s.i, s.goat));
    assert_eq!(s.w.agents[s.g].kept, Some(s.other));

    // Dead: refused, and no event.
    let mut s = scene(2951);
    s.w.agents[s.g].alive = false;
    s.w.events.drain();
    assert!(!hf_sim::livestock::tamed(&mut s.w, s.i, s.goat));
    assert!(s.w.agents[s.g].kept.is_none());
    assert!(!s
        .w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Tamed { .. })));

    // The tamer's settlement is gone: refused, and the goat stays wild.
    let mut s = scene(2951);
    s.w.communities
        .iter_mut()
        .find(|c| c.id == s.mine)
        .unwrap()
        .dissolved = true;
    assert!(!hf_sim::livestock::tamed(&mut s.w, s.i, s.goat));
    assert!(s.w.agents[s.g].kept.is_none());
}
