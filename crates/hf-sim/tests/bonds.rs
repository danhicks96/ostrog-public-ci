//! OST-444: bonds stack within a bound, fade by kind, and drop below the floor.

use hf_sim::ids::AgentId;
use hf_sim::mind::bonds::{BondKind, Bonds, CAP, MAX_BONDS};

#[test]
fn bonds_stack_within_the_cap_and_fade_away() {
    let mut b = Bonds::default();
    let x = AgentId(1);
    b.add(BondKind::Inherited, x, 0.4, 0);
    b.add(BondKind::Inherited, x, 0.4, 0);
    assert!((b.of(BondKind::Inherited, x) - CAP).abs() < 1e-6);
    b.add(BondKind::Wronged, x, -0.3, 0);
    assert!((b.toward(x) - 0.2).abs() < 1e-5);
    for _ in 0..40 {
        b.fade_day();
    }
    // Inherited fades faster than Wronged.
    assert!(b.of(BondKind::Inherited, x) < 0.2);
    assert!(b.of(BondKind::Wronged, x) < -0.19);
    for _ in 0..400 {
        b.fade_day();
    }
    assert!(b.list.is_empty());
}

#[test]
fn the_weakest_bond_gives_way_when_full() {
    let mut b = Bonds::default();
    for i in 0..MAX_BONDS as u32 {
        b.add(BondKind::Inherited, AgentId(i), 0.1 + i as f32 * 0.01, 0);
    }
    assert_eq!(b.list.len(), MAX_BONDS);
    b.add(BondKind::Inherited, AgentId(99), 0.05, 0);
    assert!(
        b.of(BondKind::Inherited, AgentId(99)) == 0.0,
        "weaker than all: refused"
    );
    b.add(BondKind::Inherited, AgentId(98), 0.4, 0);
    assert!(b.of(BondKind::Inherited, AgentId(98)) > 0.0);
    assert_eq!(b.list.len(), MAX_BONDS);
    assert!(
        b.of(BondKind::Inherited, AgentId(0)) == 0.0,
        "the weakest left"
    );
}
