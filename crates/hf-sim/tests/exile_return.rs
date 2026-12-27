//! OST-574: an exile may come back, rarely, and only if someone in the territory still loves them;
//! coming back is not being trusted.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::systems::society::{exiles_return, LOVE_ENOUGH, RETURNED_DOUBT, RETURNED_LOVED};
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn party() -> (World, Vec<AgentId>) {
    let mut w = World::generate(1803, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(4);
    (w, ids)
}

fn ix(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn exile(w: &mut World, id: AgentId) {
    let i = ix(w, id);
    w.agents[i].alive = false;
    w.agents[i].exiled = true;
    w.agents[i].community = None;
}

fn opine(w: &mut World, who: AgentId, of: AgentId, o: f32) {
    let i = ix(w, who);
    w.agents[i].relationships.entry(of).or_default().opinion = o;
}

/// Run the daily check for up to `days` days; the day it happened, if it did.
fn wait(w: &mut World, days: u64) -> Option<u64> {
    for d in 1..=days {
        w.meta.tick = d * TICKS_PER_DAY + 5_000;
        exiles_return(w);
        if w.events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::ExileReturned { .. }))
        {
            return Some(d);
        }
    }
    None
}

#[test]
fn an_exile_someone_still_loves_comes_back_in_time() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ids[1], ex, 0.8);
    assert!(
        wait(&mut w, 20 * 400).is_some(),
        "an exile someone loves returns, in time"
    );
    let a = &w.agents[ix(&w, ex)];
    assert!(a.alive && !a.exiled && a.community.is_none());
    let e = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::ExileReturned { .. }))
        .unwrap();
    let line = hf_sim::view::narrate::line(&w, e);
    assert!(line.contains("not trusted yet"), "{line}");
}

#[test]
fn an_exile_nobody_loves_stays_away() {
    let (mut w, ids) = party();
    exile(&mut w, ids[0]);
    opine(&mut w, ids[1], ids[0], LOVE_ENOUGH - 0.1);
    opine(&mut w, ids[2], ids[0], -0.6);
    assert!(wait(&mut w, 20 * 400).is_none());
    assert!(!w.agents[ix(&w, ids[0])].alive);
}

#[test]
fn someone_who_left_of_their_own_accord_is_not_an_exile_returning() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    w.agents[i].alive = false;
    opine(&mut w, ids[1], ids[0], 0.9);
    assert!(wait(&mut w, 20 * 400).is_none());
}

#[test]
fn a_return_is_not_trust_and_grudges_stay() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ids[1], ex, 0.9); // loves them
    opine(&mut w, ids[2], ex, 0.2); // knew them well enough
    opine(&mut w, ids[3], ex, -0.7); // holds a grudge
    assert!(wait(&mut w, 20 * 400).is_some());
    let o = |w: &World, k: usize| w.agents[ix(w, ids[k])].opinion_of(ex);
    assert!(
        o(&w, 1) <= RETURNED_LOVED + 1e-5,
        "even the one who loves them is guarded"
    );
    assert!(o(&w, 2) <= RETURNED_DOUBT + 1e-5, "the rest start in doubt");
    assert!(
        (o(&w, 3) + 0.7).abs() < 1e-5,
        "a grudge is not softened by the return"
    );
}

#[test]
fn the_place_that_took_them_in_loses_the_head_when_they_come_home() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ids[1], ex, 0.8);
    // justice.rs counted them at the nearest inhabited place when they were sent out.
    let host = w
        .overworld
        .sites
        .iter_mut()
        .filter(|s| s.people > 0)
        .min_by_key(|s| (s.days, s.id))
        .unwrap();
    host.people += 1;
    let (id, before) = (host.id, host.people);
    assert!(wait(&mut w, 20 * 400).is_some());
    let after = w
        .overworld
        .sites
        .iter()
        .find(|s| s.id == id)
        .unwrap()
        .people;
    assert_eq!(after, before - 1);
}

#[test]
fn only_those_who_knew_them_hold_a_doubt_of_the_returned() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ids[1], ex, 0.9);
    assert!(!w.agents[ix(&w, ids[2])].relationships.contains_key(&ex));
    assert!(wait(&mut w, 20 * 400).is_some());
    assert!(
        !w.agents[ix(&w, ids[2])].relationships.contains_key(&ex),
        "someone who never met them has no opinion made up for them"
    );
}
