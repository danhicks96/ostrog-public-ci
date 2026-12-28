//! OST-574, W601: an exile may come back, drawn by whom they miss and held back by the anger they
//! expect (what they know, not what people really feel); coming back is not being trusted, and
//! nobody's mind about them changes until they meet.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::systems::society::{
    exiles_return, pull_home, returned_meet, LOVE_ENOUGH, RETURNED_DOUBT, RETURNED_LOVED,
};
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

/// People at home who knew the exile have an opinion of them from before.
fn known_by(w: &mut World, ids: &[AgentId], ex: AgentId, o: f32) {
    for id in ids {
        opine(w, *id, ex, o);
    }
}

fn returned(w: &World) -> bool {
    w.events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::ExileReturned { .. }))
}

#[test]
fn an_exile_who_misses_someone_comes_back_in_time() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ex, ids[1], 0.8); // they miss them
    assert!(wait(&mut w, 20 * 400).is_some(), "returns, in time");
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
fn an_exile_who_misses_nobody_stays_away_whatever_people_at_home_feel() {
    let (mut w, ids) = party();
    exile(&mut w, ids[0]);
    opine(&mut w, ids[0], ids[1], LOVE_ENOUGH - 0.1);
    // Everyone at home loves them; they do not know it, and miss nobody.
    known_by(&mut w, &ids[1..], ids[0], 0.9);
    assert!(wait(&mut w, 20 * 400).is_none());
    assert!(!w.agents[ix(&w, ids[0])].alive);
}

#[test]
fn someone_who_left_of_their_own_accord_is_not_an_exile_returning() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    w.agents[i].alive = false;
    opine(&mut w, ids[0], ids[1], 0.9);
    assert!(wait(&mut w, 20 * 400).is_none());
}

#[test]
fn anger_expected_fades_with_the_years_and_there_is_no_minimum_time() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ex, ids[1], 0.8);
    opine(&mut w, ex, ids[2], -0.7);
    opine(&mut w, ex, ids[3], -0.7);
    let soon = pull_home(&w, ex, 30.0, 2);
    let later = pull_home(&w, ex, 30.0 * 400.0, 2);
    assert!(soon > 0.0, "an early return is possible: {soon}");
    assert!(later > soon, "years bring them closer: {soon} then {later}");
    // A heavier deed (more grudges to outlast) fades slower.
    let (mut w2, ids2) = party();
    exile(&mut w2, ids2[0]);
    opine(&mut w2, ids2[0], ids2[1], 0.8);
    opine(&mut w2, ids2[0], ids2[2], -0.7);
    let light = pull_home(&w2, ids2[0], 400.0, 2);
    let heavy = pull_home(&w, ex, 400.0, 2);
    assert!(light > heavy, "light {light}, heavy {heavy}");
}

#[test]
fn nobody_s_mind_changes_until_they_meet_and_a_grudge_stays() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ex, ids[1], 0.9);
    known_by(&mut w, &[ids[1]], ex, 0.9); // loves them
    known_by(&mut w, &[ids[2]], ex, 0.2);
    known_by(&mut w, &[ids[3]], ex, -0.7); // holds a grudge
    assert!(wait(&mut w, 20 * 400).is_some());
    let o = |w: &World, k: usize| w.agents[ix(w, ids[k])].opinion_of(ex);
    assert!(
        (o(&w, 1) - 0.9).abs() < 1e-5,
        "unchanged before any meeting"
    );
    assert!((o(&w, 2) - 0.2).abs() < 1e-5);
    // They are seen: the exile stands among them.
    let at = w.agents[ix(&w, ids[1])].pos;
    let i = ix(&w, ex);
    w.agents[i].pos = at;
    while w.meta.tick % hf_sim::time::TICKS_PER_HOUR != 600 {
        w.meta.tick += 1;
    }
    returned_meet(&mut w);
    assert!(
        o(&w, 1) <= RETURNED_LOVED + 1e-5,
        "even the one who loves them is guarded"
    );
    assert!(o(&w, 2) <= RETURNED_DOUBT + 1e-5, "the rest start in doubt");
    assert!((o(&w, 3) + 0.7).abs() < 1e-5, "a grudge is not softened");
}

#[test]
fn the_place_that_took_them_in_loses_the_head_not_the_nearest() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ex, ids[1], 0.8);
    // Two inhabited places; they went to the farther one.
    let mut sites: Vec<_> = w
        .overworld
        .sites
        .iter_mut()
        .filter(|s| s.people > 0)
        .collect();
    sites.sort_by_key(|s| (s.days, s.id));
    if sites.len() < 2 {
        return;
    }
    let far = sites.last_mut().unwrap();
    far.people += 1;
    let (id, before) = (far.id, far.people);
    let k = ix(&w, ex);
    w.agents[k].exile_note.went_to = Some(id);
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
fn an_old_save_with_no_place_noted_falls_back_to_the_nearest() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ex, ids[1], 0.8);
    // An old save had none of the note: it loads with the default.
    let json = serde_json::to_value(&w.agents[ix(&w, ex)].exile_note).unwrap();
    let mut old = json.as_object().unwrap().clone();
    old.clear();
    let note: hf_sim::agents::ExileNote = serde_json::from_value(old.into()).unwrap();
    assert_eq!(note, hf_sim::agents::ExileNote::default());
    let k = ix(&w, ex);
    w.agents[k].exile_note = note;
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
    assert_eq!(
        w.overworld
            .sites
            .iter()
            .find(|s| s.id == id)
            .unwrap()
            .people,
        before - 1
    );
}

#[test]
fn only_those_who_knew_them_hold_a_doubt_of_the_returned() {
    let (mut w, ids) = party();
    let ex = ids[0];
    exile(&mut w, ex);
    opine(&mut w, ex, ids[1], 0.9);
    known_by(&mut w, &[ids[1]], ex, 0.9);
    assert!(wait(&mut w, 20 * 400).is_some());
    assert!(returned(&w));
    assert_eq!(w.agents[ix(&w, ex)].exile_note.unmet, vec![ids[1]]);
}
