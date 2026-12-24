//! OST-108 and OST-833: courting is the stage before partners.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::ThoughtKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn pair() -> (World, AgentId, AgentId) {
    let mut w = World::generate(8331, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = hf_sim::time::TICKS_PER_YEAR * 30;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    (w, ids[0], ids[1])
}

fn at(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn on_the_stripe(w: &mut World, days_on: u64) {
    w.meta.tick = w.meta.tick - w.meta.tick % TICKS_PER_DAY
        + days_on * TICKS_PER_DAY
        + 12 * hf_sim::time::TICKS_PER_HOUR
        + 41;
}

#[test]
fn courting_is_announced_and_lapses_untended() {
    let (mut w, a, b) = pair();
    let t = w.meta.tick;
    for (p, q) in [(a, b), (b, a)] {
        let i = at(&w, p);
        let r = w.agents[i].relationships.entry(q).or_default();
        r.romance = 0.5;
        r.met = t;
    }
    on_the_stripe(&mut w, 1);
    hf_sim::courting::step(&mut w);
    let courting = |w: &World| {
        w.events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Courting { .. }))
            .count()
    };
    assert_eq!(courting(&w), 1);
    assert!(w.agents[at(&w, a)].relationships[&b].has(hf_sim::mind::memory::TieKind::Lover));
    // Said once.
    on_the_stripe(&mut w, 1);
    hf_sim::courting::step(&mut w);
    assert_eq!(courting(&w), 1);
    // Thirty days apart ends it.
    for _ in 0..32 {
        on_the_stripe(&mut w, 1);
        hf_sim::courting::step(&mut w);
    }
    assert!(!w.agents[at(&w, a)].relationships[&b].has(hf_sim::mind::memory::TieKind::Lover));
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::CourtshipEnded { .. })));
}

#[test]
fn courting_builds_romance_only_when_welcome() {
    let (mut w, a, b) = pair();
    for (p, q) in [(a, b), (b, a)] {
        let i = at(&w, p);
        w.agents[i].relationships.entry(q).or_default().attraction = Some(0.9);
    }
    for _ in 0..10 {
        assert!(hf_sim::courting::court(&mut w, a, b));
    }
    assert!(w.agents[at(&w, a)].relationships[&b].romance > 0.5);
    assert!(w.agents[at(&w, b)].relationships[&a].romance > 0.5);

    // The receiver is not drawn: told no, and the one who asked holds Rebuffed.
    let (mut w, a, b) = pair();
    let bi = at(&w, b);
    w.agents[bi].relationships.entry(a).or_default().attraction = Some(0.1);
    for _ in 0..10 {
        hf_sim::courting::court(&mut w, a, b);
    }
    let ai = at(&w, a);
    assert!(w.agents[ai].relationships[&b].romance < 0.1);
    assert!(w.agents[bi].relationships[&a].romance < 0.1);
    assert!(w.agents[ai].thoughts.has(ThoughtKind::Rebuffed));
}
