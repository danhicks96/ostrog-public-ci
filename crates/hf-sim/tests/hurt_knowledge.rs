//! #148: nobody goes to tend a hurt they have not seen, been told of, or (as kin) had contact
//! with since it began.

use hf_sim::agents::Species;
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::TilePos;
use hf_sim::mind::Known;
use hf_sim::systems::decide::knows_hurt;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Healer at x=15, a hurt neighbour at x=40 (past sight, inside the 25-tile search of the
/// healer? no: 25 tiles apart is the edge), a third person standing by the hurt one.
fn scene() -> World {
    let mut w = World::generate(148, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.clear();
    w.meta.tick = 30 * TICKS_PER_HOUR;
    for x in [15, 38, 36] {
        w.spawn_agent(Species::Person, TilePos::new(x, 30, 2));
    }
    w.rebuild_caches();
    w.ensure_nav();
    // Agent 1 is hurt (the first agent spawned has id 0 here).
    let hurt = w.agents[1].id;
    hf_sim::systems::health::wound(
        &mut w,
        hurt.0 as usize,
        hf_sim::body::Part::LEG_L,
        hf_sim::body::WoundKind::Cut,
        0.6,
        0.,
        "test",
        None,
    );
    w
}

fn hurt_index(w: &World) -> usize {
    w.agents
        .iter()
        .position(|a| a.body.needs_tending())
        .expect("one is hurt")
}

#[test]
fn nobody_tends_a_hurt_they_never_saw_or_heard_of() {
    let mut w = scene();
    let (h, p) = (0usize, hurt_index(&w));
    let pa = w.agents[p].clone();
    assert!(!knows_hurt(&w, h, &pa, false), "far off and never seen");
    assert!(
        !knows_hurt(&w, h, &pa, true),
        "kin who have not been in touch do not know either"
    );
    // Seen lately, after it began.
    let now = w.meta.tick;
    w.agents[h]
        .knowledge
        .note(Known::Agent(pa.id), pa.pos, now, 0);
    assert!(knows_hurt(&w, h, &pa, false), "a recent sighting is enough");
}

#[test]
fn kin_know_after_contact_since_it_began() {
    let mut w = scene();
    let (h, p) = (0usize, hurt_index(&w));
    let pa = w.agents[p].clone();
    let hid = w.agents[h].id;
    w.agents[p].mother = Some(hid);
    let t = w.meta.tick;
    w.agents[h].relate(pa.id, 0.3, 0.2, t + 100);
    assert!(knows_hurt(&w, h, &pa, true), "contact since the wound");
}

#[test]
fn word_of_a_hurt_passes_in_talk() {
    let mut w = scene();
    let p = hurt_index(&w);
    let (healer, teller) = (0usize, 2usize);
    let pa = w.agents[p].clone();
    for a in w.agents.iter_mut() {
        a.community = None;
    }
    let cid = hf_sim::ids::CommunityId(0);
    for a in w.agents.iter_mut() {
        a.community = Some(cid);
    }
    let now = w.meta.tick;
    w.agents[teller]
        .knowledge
        .note(Known::Agent(pa.id), pa.pos, now, 0);
    assert!(!knows_hurt(&w, healer, &pa, false));
    let (hid, tid) = (w.agents[healer].id, w.agents[teller].id);
    let id = w.events.push(
        now,
        None,
        Severity::Minor,
        EventKind::Talked {
            a: tid,
            b: hid,
            warmth: 0.5,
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
    hf_sim::social::observe(&mut w);
    assert!(
        knows_hurt(&w, healer, &pa, false),
        "told by someone who saw them"
    );
}
