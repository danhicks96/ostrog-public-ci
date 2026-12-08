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

/// OST-448 (#155): those who saw a neighbour go through the ice hold a lesson about that water.
/// Three grown people by a frozen pond: the fisher on the bank, a watcher in sight, and one
/// within eight tiles but walled in. After a forced fall, only the watcher learns it.
#[test]
fn those_who_saw_the_ice_give_way_learn_it() {
    use hf_sim::mind::perception::{line_of_sight, witnesses};
    use hf_sim::mind::{Evidence, ObservationKind, OutcomeKind};
    use hf_sim::world::{Material, Tile};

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
    let tick = w.meta.tick;
    let grown: Vec<usize> = (0..w.agents.len())
        .filter(|&i| {
            let a = &w.agents[i];
            a.alive && a.community.is_some() && !a.is_child(tick)
        })
        .collect();
    assert!(grown.len() >= 3, "three grown people in the party");
    let (fisher, watcher, walled) = (grown[0], grown[1], grown[2]);
    for &i in &[fisher, watcher, walled] {
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }

    // Ground a person can stand on at the pond's level.
    let dry = |w: &World, p: TilePos| w.grid.walkable(p) && !w.grid.get(p).is_water();
    let bank = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .iter()
        .map(|(x, y)| spot.offset(*x, *y, 0))
        .find(|p| dry(&w, *p))
        .expect("a bank beside the water");
    w.agents[fisher].pos = bank;
    let near = |w: &World, lo: i32, hi: i32| -> Vec<TilePos> {
        let mut out = Vec::new();
        for dy in -hi..=hi {
            for dx in -hi..=hi {
                let p = bank.offset(dx, dy, 0);
                let d = p.dist(bank).min(p.dist(spot));
                if d >= lo && p.dist(bank).max(p.dist(spot)) <= hi && dry(w, p) {
                    out.push(p);
                }
            }
        }
        out
    };

    // The walled one: within eight tiles, shut in on every side by stone at their level.
    let shut = near(&w, 4, 6)
        .into_iter()
        .find(|p| line_of_sight(&w.grid, *p, bank))
        .expect("open ground for the walled one");
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                w.grid
                    .set(shut.offset(dx, dy, 0), Tile::solid(Material::STONE_BLOCK));
            }
        }
    }
    w.agents[walled].pos = shut;
    // The watcher: in plain sight of the fisher and the water.
    let open = near(&w, 2, 6)
        .into_iter()
        .find(|p| {
            p.dist(shut) > 1 && line_of_sight(&w.grid, *p, bank) && line_of_sight(&w.grid, *p, spot)
        })
        .expect("open ground in sight for the watcher");
    w.agents[watcher].pos = open;
    let seen = witnesses(&w, bank, 8, true);
    assert!(seen.contains(&watcher), "set up: the watcher sees the bank");
    assert!(!seen.contains(&walled), "set up: the wall hides the bank");

    // Morning after morning (a new tick, a new roll) until the 1% roll takes the fisher.
    let fell = w.agents[fisher].id;
    let mut mornings = 0;
    while w.agents[fisher].alive {
        mornings += 1;
        assert!(mornings < 5_000, "the ice never gave way");
        w.meta.tick += 1;
        hf_sim::fish::caught(&mut w, fisher, spot);
    }
    let row = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::WentThroughIce { agent, .. } if agent == fell))
        .map(|e| (e.id, e.tick))
        .expect("a WentThroughIce row");
    // One tick of the world: the rows are flushed and the outcome hooks read them.
    w.step();

    let lesson = |w: &World, i: usize| {
        w.agents[i]
            .learning
            .lesson(ObservationKind::Cold, OutcomeKind::Death, Some(spot))
            .cloned()
    };
    assert!(!w.agents[fisher].alive, "the fisher is gone");
    assert!(lesson(&w, fisher).is_none(), "the dead learn nothing");
    let l = lesson(&w, watcher).expect("the watcher learned that the ice kills");
    assert_eq!(l.formed, row.1);
    assert!(l.origins.contains(&row.0), "the lesson names the fall");
    assert!(w.agents[watcher].learning.observations.iter().any(|o| {
        o.kind == ObservationKind::Cold
            && o.pos == spot
            && o.evidence == Evidence::Direct
            && o.event == Some(row.0)
    }));
    // Still awake, on the bank's level and within 8 after the step, so only the wall kept them
    // from being a witness.
    let wa = &w.agents[walled];
    assert!(
        wa.alive && !wa.activity.is_asleep() && wa.pos.z == bank.z && wa.pos.dist(bank) <= 8,
        "the walled one is still an awake neighbour in range: {:?}",
        wa.pos
    );
    assert!(
        lesson(&w, walled).is_none(),
        "the one behind the wall saw nothing"
    );
    assert!(!w.agents[walled]
        .learning
        .observations
        .iter()
        .any(|o| o.kind == ObservationKind::Cold));
}
