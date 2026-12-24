//! OST-805: a lasting change of the core is kept as a record, announced by `Changed`, and
//! capped per axis. Losing one's own is the first thing that causes one.

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::core_shift::{drift, Axis, CAP, GRIEF_SOCIABILITY};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn party() -> (World, Vec<AgentId>) {
    let mut w = World::generate(1801, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    (w, ids)
}

fn ix(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn changed(w: &World) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Changed { .. }))
        .count()
}

#[test]
fn a_drift_moves_the_core_keeps_a_record_and_says_so() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    w.agents[i].dispositions = Some(hf_sim::mind::Dispositions::default());
    let before = w.agents[i].dispositions.unwrap().caution;
    assert!(drift(&mut w, i, Axis::Caution, 0.05, None));
    let after = w.agents[i].dispositions.unwrap().caution;
    assert!((after - before - 0.05).abs() < 1e-5);
    assert_eq!(w.agents[i].core_shifts.len(), 1);
    assert_eq!(changed(&w), 1);
    let e = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Changed { .. }))
        .unwrap();
    let line = hf_sim::view::narrate::line(&w, e);
    assert!(line.contains("warier"), "{line}");
}

#[test]
fn the_drift_on_an_axis_is_capped_either_way() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    w.agents[i].dispositions = Some(hf_sim::mind::Dispositions::default());
    let start = w.agents[i].dispositions.unwrap().warmth;
    for _ in 0..40 {
        drift(&mut w, i, Axis::Warmth, -0.04, None);
    }
    let low = w.agents[i].dispositions.unwrap().warmth;
    assert!((start - low - CAP).abs() < 1e-4, "fell by the cap, no more");
    assert!(!drift(&mut w, i, Axis::Warmth, -0.04, None), "no room left");
    assert!(
        drift(&mut w, i, Axis::Warmth, 0.04, None),
        "the other way is open"
    );
    assert!(w.agents[i].core_shifts.len() <= hf_sim::mind::core_shift::KEPT);
}

#[test]
fn someone_with_no_saved_core_is_not_moved() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    w.agents[i].dispositions = None;
    assert!(!drift(&mut w, i, Axis::Order, 0.05, None));
    assert!(w.agents[i].core_shifts.is_empty());
    assert_eq!(changed(&w), 0);
}

fn lose(opinion: f32) -> f32 {
    let (mut w, ids) = party();
    let (dead, wid) = (ids[0], ids[1]);
    for a in w.agents.iter_mut() {
        if a.id == dead {
            a.partner = Some(wid);
        }
        if a.id == wid {
            a.partner = Some(dead);
            a.relationships.entry(dead).or_default().opinion = opinion;
        }
    }
    let k = ix(&w, wid);
    let before = w.agents[k].dispositions.unwrap().sociability;
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        None,
        Severity::Major,
        EventKind::Died {
            agent: dead,
            cause: "fever".into(),
        },
    );
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::systems::strain::observe(&mut w);
    let after = w.agents[k].dispositions.unwrap().sociability;
    let moved = after - before;
    let shift = w.agents[k].core_shifts.last().unwrap();
    assert_eq!(shift.axis, Axis::Sociability);
    assert_eq!(shift.cause, Some(id), "the record names the death");
    // Someone the dead one was not tied to is untouched.
    let other = ids.iter().find(|x| **x != dead && **x != wid);
    assert!(other.is_none() || w.agents[ix(&w, *other.unwrap())].core_shifts.is_empty());
    moved
}

#[test]
fn losing_a_partner_quiets_the_widow_a_little_for_good() {
    let moved = lose(0.9);
    assert!(
        moved < 0.0 && moved >= GRIEF_SOCIABILITY * 1.5 - 1e-5,
        "{moved}"
    );
}

#[test]
fn a_close_loss_changes_someone_more_than_a_distant_one() {
    let (close, distant) = (lose(0.95), lose(0.1));
    assert!(close < distant, "close {close}, distant {distant}");
}
