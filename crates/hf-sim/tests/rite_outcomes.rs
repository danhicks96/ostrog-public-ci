//! #338: a rite for the dead is fitting, plain or marred, and a marred one leaves them unrested.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn rites_go_well_and_badly_and_a_marred_one_leaves_the_dead_unrested() {
    let (mut fit, mut mar) = (0, 0);
    for seed in 0..60u64 {
        let mut w = World::generate(3380 + seed, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.founding_site = TilePos::new(30, 30, 2);
        w.meta.tick = TICKS_PER_HOUR * 10;
        w.rebuild_caches();
        let ids = w.found_party(5);
        w.meta.autoplan = false;
        let cid = w.communities[0].id;
        // Rain on half of them.
        if seed % 2 == 0 {
            let mut wx = hf_sim::systems::weather::current(&w);
            wx.sky = hf_sim::systems::weather::Sky::Rain;
            w.weather = wx;
        }
        hf_sim::systems::life::die(&mut w, ids[0], "a test".into());
        w.events.pending.clear();
        assert!(hf_sim::systems::rites::lay_to_rest(
            &mut w, ids[0], cid, None, false
        ));
        for e in &w.events.pending {
            if let EventKind::RiteOutcome { outcome, agent, .. } = &e.kind {
                let d = w.agents.iter().find(|a| a.id == *agent).unwrap();
                let unrested = d
                    .conditions
                    .iter()
                    .any(|c| c.kind == hf_sim::conditions::ConditionKind::Unrested);
                if outcome == "marred" {
                    mar += 1;
                    assert!(unrested, "a marred rite: the dead do not rest");
                } else {
                    fit += 1;
                    assert!(!unrested);
                    assert!(w.agents.iter().any(|a| a.alive
                        && a.thoughts
                            .list
                            .iter()
                            .any(|t| t.kind == hf_sim::mind::ThoughtKind::FittingRite)));
                }
            }
        }
    }
    assert!(fit > 0 && mar > 0, "fitting {fit}, marred {mar}");
}

// #1725: who is sent to lay the dead to rest.

use hf_sim::ids::AgentId;
use hf_sim::time::TICKS_PER_YEAR;

/// Four of a camp on flat ground, all keeping one rite and all awake: `dead` lies at (30, 30)
/// and has just died, the rest are `(partner, stranger, child)`. `partnered` says whether the
/// dead had a partner (the first of them) when they died; `child_years` is the child's age.
/// Returns the world with the rite due and `(dead, partner, stranger, child)` as indices.
fn camp(seed: u64, partnered: bool, child_years: u64) -> (World, [usize; 4]) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_YEAR * 40 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let at = |w: &World, id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let ix = [
        at(&w, ids[0]),
        at(&w, ids[1]),
        at(&w, ids[2]),
        at(&w, ids[3]),
    ];
    let rite = w.agents[ix[0]].rite;
    let tick = w.meta.tick;
    for &i in &ix {
        w.agents[i].rite = rite;
        w.agents[i].born = tick as i64 - 25 * TICKS_PER_YEAR as i64;
        w.agents[i].path.clear();
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
        w.agents[i].children.clear();
        w.agents[i].partner = None;
    }
    w.agents[ix[3]].born = tick as i64 - child_years as i64 * TICKS_PER_YEAR as i64;
    if partnered {
        let (d, p) = (w.agents[ix[0]].id, w.agents[ix[1]].id);
        w.agents[ix[0]].partner = Some(p);
        w.agents[ix[1]].partner = Some(d);
    }
    w.ensure_nav();
    (w, ix)
}

/// Put the person at `i` at the surface of (x, y).
fn stand(w: &mut World, i: usize, x: i32, y: i32) {
    let p = w.grid.surface(x, y);
    w.agents[i].pos = p;
    w.agents[i].from = p;
}

/// The dead dies; an hour later the rite step names who is to give it: the one it has sent
/// walking to the body, or if they stood beside it already, the one who gave the rite.
fn doer_after_death(w: &mut World, dead: usize) -> Option<AgentId> {
    let id = w.agents[dead].id;
    hf_sim::systems::life::die(w, id, "a test".into());
    w.events.pending.clear();
    w.meta.tick += TICKS_PER_HOUR + 1;
    hf_sim::systems::rites::step(w);
    let laid = w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::LaidToRest { by, .. } => Some(*by),
        _ => None,
    });
    laid.or_else(|| {
        w.rites_due
            .iter()
            .find(|r| r.dead == id)
            .and_then(|r| r.doer)
    })
}

#[test]
fn a_small_child_is_not_sent_to_bury_when_an_adult_can_come() {
    let (mut w, [dead, partner, stranger, child]) = camp(1725, true, 2);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_ne!(
        doer,
        Some(w.agents[child].id),
        "a two-year-old is nobody's gravedigger"
    );
    assert_eq!(
        doer,
        Some(w.agents[partner].id),
        "the widowed partner is kin still, eight tiles off"
    );
}

#[test]
fn the_partner_the_death_parted_is_kin_for_the_rite() {
    // No child: the partner, eight tiles off, is chosen over the stranger three tiles off.
    let (mut w, [dead, partner, stranger, child]) = camp(1726, true, 25);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    stand(&mut w, child, 24, 30);
    w.agents[child].activity = hf_sim::mind::Activity::Idle;
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(w.agents[partner].id));
    // Without that pairing the same camp sends the nearest: the stranger.
    let (mut w, [dead, partner, stranger, child]) = camp(1726, false, 25);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    stand(&mut w, child, 24, 30);
    w.agents[child].children.clear();
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(
        doer,
        Some(w.agents[stranger].id),
        "the nearest of the unrelated"
    );
}

#[test]
fn a_small_child_of_the_dead_does_not_take_the_rite_from_an_adult() {
    let (mut w, [dead, partner, stranger, child]) = camp(1727, false, 3);
    let (d, c) = (w.agents[dead].id, w.agents[child].id);
    w.agents[child].mother = Some(d);
    w.agents[dead].children.push(c);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 34, 30);
    stand(&mut w, partner, 40, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(w.agents[stranger].id));
}

#[test]
fn an_older_child_of_the_dead_still_gives_the_rite() {
    // Control: ten years old, the dead's own child, one tile off: kin and old enough.
    let (mut w, [dead, partner, stranger, child]) = camp(1728, false, 10);
    let (d, c) = (w.agents[dead].id, w.agents[child].id);
    w.agents[child].mother = Some(d);
    w.agents[dead].children.push(c);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 40, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(c));
}

#[test]
fn a_small_child_alone_is_still_sent_when_nobody_else_can_come() {
    // Control, and the ruling left open: the adults are asleep, so the child is all there is.
    let (mut w, [dead, partner, stranger, child]) = camp(1729, true, 2);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    for i in [partner, stranger] {
        w.agents[i].activity = hf_sim::mind::Activity::Sleeping {
            bed: None,
            until: w.meta.tick + TICKS_PER_HOUR * 20,
        };
    }
    assert!(w.agents[stranger].activity.is_asleep());
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(w.agents[child].id));
}

#[test]
fn an_adult_in_the_childs_place_is_sent_as_before() {
    // Control: the nearest awake adult who keeps the rite, with nobody kin.
    let (mut w, [dead, partner, stranger, child]) = camp(1730, false, 25);
    stand(&mut w, dead, 30, 30);
    stand(&mut w, child, 31, 30);
    stand(&mut w, stranger, 33, 30);
    stand(&mut w, partner, 38, 30);
    let doer = doer_after_death(&mut w, dead);
    assert_eq!(doer, Some(w.agents[child].id), "the nearest grown one");
}
