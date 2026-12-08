//! #299: the waters hold fish, fished down and coming back. OST-606: where the ice gave way.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

#[test]
fn a_bank_is_found_fish_are_caught_and_the_water_fills_again() {
    // A valley with water near its people.
    let mut found = None;
    for seed in 0..20u64 {
        let w = World::opening_world(seed);
        let home = w.communities[0].home;
        if let Some(spot) = hf_sim::fish::spot(&w, home) {
            found = Some((w, spot));
            break;
        }
    }
    let (mut w, spot) = found.expect("water near a landing in twenty seeds");
    assert!(w.grid.get(spot).is_water());
    let i = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some())
        .unwrap();
    let before = hf_sim::fish::stock(&w, spot);
    let meat = |w: &World| -> u32 {
        w.items
            .iter()
            .filter(|it| it.kind == hf_sim::items::ItemKind::RawMeat)
            .map(|it| it.count)
            .sum()
    };
    let m0 = meat(&w);
    for k in 0..6u64 {
        w.meta.tick += 1 + k;
        hf_sim::fish::caught(&mut w, i, spot);
    }
    assert!(meat(&w) > m0, "fish brought back");
    let after = hf_sim::fish::stock(&w, spot);
    assert!(after < before, "fished down: {before} -> {after}");
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Fished { .. })));
    w.meta.tick += 20 * TICKS_PER_DAY;
    assert!(
        hf_sim::fish::stock(&w, spot) > after,
        "and the water fills again"
    );
    let _ = TilePos::new(0, 0, 0);
}

/// OST-606 (#158): a fisher who goes through the ice leaves a row naming the water tile, pushed
/// before the death, so witnesses, lessons and fears can point at that ice.
#[test]
fn an_ice_death_is_recorded_at_the_water() {
    let mut found = None;
    for seed in 0..20u64 {
        let w = World::opening_world(seed);
        let home = w.communities[0].home;
        if let Some(spot) = hf_sim::fish::spot(&w, home) {
            found = Some((w, spot));
            break;
        }
    }
    let (mut w, spot) = found.expect("water near a landing in twenty seeds");
    // A forced winter: the pond is frozen over.
    w.weather.temperature_c = -8.0;
    assert!(w.temp_at(spot) < -2.0, "ice at {:.1} C", w.temp_at(spot));
    let i = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some())
        .unwrap();
    let who = w.agents[i].id;
    // Morning after morning (a new tick, a new roll) until the 1% roll takes them.
    let mut mornings = 0;
    while w.agents[i].alive {
        mornings += 1;
        assert!(mornings < 5_000, "the ice never gave way");
        w.meta.tick += 1;
        hf_sim::fish::caught(&mut w, i, spot);
    }
    // The row is placed at the water and kept (Notable), so the feed and the chronicle show it.
    let row = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::WentThroughIce { .. }))
        .expect("a WentThroughIce row");
    assert_eq!(row.at, Some(spot));
    assert_eq!(row.severity, hf_sim::events::Severity::Notable);
    let rows: Vec<&EventKind> = w
        .events
        .pending
        .iter()
        .map(|e| &e.kind)
        .filter(|k| matches!(k, EventKind::WentThroughIce { agent, .. } | EventKind::Died { agent, .. } if *agent == who))
        .collect();
    assert!(
        matches!(rows.as_slice(), [EventKind::WentThroughIce { at, survived: false, .. }, EventKind::Died { cause, .. }] if *at == spot && cause.contains("through the ice")),
        "rows for the fisher: {rows:?}"
    );
}
