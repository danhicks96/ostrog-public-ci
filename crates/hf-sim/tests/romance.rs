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
    assert!(w.agents[at(&w, a)].relationships[&b].lover);
    // Said once.
    on_the_stripe(&mut w, 1);
    hf_sim::courting::step(&mut w);
    assert_eq!(courting(&w), 1);
    // Thirty days apart ends it.
    for _ in 0..32 {
        on_the_stripe(&mut w, 1);
        hf_sim::courting::step(&mut w);
    }
    assert!(!w.agents[at(&w, a)].relationships[&b].lover);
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

#[test]
fn a_partner_told_of_a_courtship_is_jealous_at_half() {
    use hf_sim::mind::bonds::BondKind;
    let mut w = World::generate(8332, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = hf_sim::time::TICKS_PER_YEAR * 30;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let (a, b, c, d) = (ids[0], ids[1], ids[2], ids[3]);
    let spot = w.grid.surface(40, 40);
    for (k, id) in [a, b, c, d].into_iter().enumerate() {
        let i = at(&w, id);
        w.agents[i].pos = if id == d {
            spot.offset(5, 0, 0)
        } else if id == a {
            spot.offset(0, 4, 0)
        } else {
            spot.offset(k as i32 % 2, 0, 0)
        };
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    let (ai, bi) = (at(&w, a), at(&w, b));
    w.agents[ai].partner = Some(b);
    w.agents[bi].partner = Some(a);
    // A sleeps while C courts B; D watches from five tiles.
    w.agents[ai].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: w.meta.tick + 1000,
    };
    hf_sim::courting::court(&mut w, c, b);
    assert!(!w.agents[ai].thoughts.has(ThoughtKind::Jealous));
    assert_eq!(w.agents[ai].bonds.of(BondKind::Wronged, c), 0.0);
    assert_eq!(w.agents[at(&w, d)].seen_courting.len(), 1);
    // D and A talk: A is jealous at half the weight, wronged by C.
    let (di, ai) = (at(&w, d), at(&w, a));
    hf_sim::courting::on_talk(&mut w, di, ai);
    let t = w.meta.tick;
    let jealous = w.agents[ai].thoughts.sum_of(ThoughtKind::Jealous, t);
    let full = ThoughtKind::Jealous.shape().0;
    assert!(
        (jealous - full * 0.5).abs() < 1e-4,
        "{jealous} vs half of {full}"
    );
    assert!((w.agents[ai].bonds.of(BondKind::Wronged, c) + 0.2).abs() < 1e-4);
    assert!(w.agents[di].seen_courting.is_empty());
    // Told once: a second talk adds nothing.
    hf_sim::courting::on_talk(&mut w, di, ai);
    assert!((w.agents[ai].bonds.of(BondKind::Wronged, c) + 0.2).abs() < 1e-4);
}

#[test]
fn a_partner_who_sees_it_is_hurt_in_full() {
    use hf_sim::mind::bonds::BondKind;
    let (mut w, a, b) = pair();
    let c = w.found_party(1)[0];
    let spot = w.grid.surface(40, 40);
    for id in [a, b, c] {
        let i = at(&w, id);
        w.agents[i].pos = spot;
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    let (ai, bi) = (at(&w, a), at(&w, b));
    w.agents[ai].partner = Some(b);
    w.agents[bi].partner = Some(a);
    hf_sim::courting::court(&mut w, c, b);
    assert!((w.agents[ai].bonds.of(BondKind::Wronged, c) + 0.4).abs() < 1e-4);
    let t = w.meta.tick;
    assert!(w.agents[ai].thoughts.sum_of(ThoughtKind::Jealous, t) < -0.29);
}
