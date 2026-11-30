//! OST-452: a lesson does not die with the one who learned it: a neighbour who saw the ice take
//! someone keeps the lesson, and tells it in the talk that follows.

use hf_sim::ids::TilePos;
use hf_sim::mind::{Lesson, ObservationKind, OutcomeKind};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn party(n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(2952, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    (w, idx)
}

fn ice_lesson(at: TilePos) -> Lesson {
    Lesson {
        cue: ObservationKind::WaterDepth,
        outcome: OutcomeKind::Death,
        pos: Some(at),
        confidence: 0.55,
        formed: 0,
        last_tested: 0,
        confirmations: 1,
        contradictions: 0,
        origins: vec![],
    }
}

#[test]
fn a_friend_tells_the_lesson_and_a_rival_tells_it_a_tile_off() {
    let (mut w, p) = party(3);
    let at = TilePos::new(20, 20, 2);
    let (t, friend, rival) = (p[0], p[1], p[2]);
    w.agents[t].learning.lessons.push(ice_lesson(at));
    let (fid, rid, tid) = (w.agents[friend].id, w.agents[rival].id, w.agents[t].id);
    w.agents[t].relate(fid, 0.5, 0.5, 1);
    w.agents[t].relate(rid, -0.9, 0.5, 1);
    w.agents[friend].relate(tid, 0.5, 0.5, 1);
    hf_sim::systems::beliefs::share(&mut w, t, friend, 100);
    hf_sim::systems::beliefs::share(&mut w, t, rival, 100);
    let heard = &w.agents[friend].learning.lessons;
    assert_eq!(heard.len(), 1);
    assert_eq!(heard[0].pos, Some(at));
    assert!(heard[0].confidence > 0.3 && heard[0].confidence < 0.55);
    assert!(heard[0].origins.is_empty(), "heard, not lived");
    let off = &w.agents[rival].learning.lessons;
    assert_eq!(off.len(), 1);
    assert_eq!(off[0].pos, Some(TilePos::new(21, 20, 2)));
}

#[test]
fn nothing_is_told_below_a_hunch() {
    let (mut w, p) = party(2);
    let mut l = ice_lesson(TilePos::new(20, 20, 2));
    l.confidence = 0.3;
    w.agents[p[0]].learning.lessons.push(l);
    hf_sim::systems::beliefs::share(&mut w, p[0], p[1], 100);
    assert!(w.agents[p[1]].learning.lessons.is_empty());
}
