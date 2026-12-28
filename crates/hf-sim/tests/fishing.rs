//! #299: the waters hold fish, fished down and coming back. OST-606: where the ice gave way.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::systems::settlement::food_days;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::work::DesignationKind;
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

/// A valley with a pond near its landing (`fish::spot`) and the day's weather as it would be,
/// but with the cold held at `c` C or colder before every step (`hold_weather`).
fn pond_valley() -> (World, TilePos) {
    for seed in 0..20u64 {
        let w = World::opening_world(seed);
        let home = w.communities[0].home;
        if let Some(spot) = hf_sim::fish::spot(&w, home) {
            return (w, spot);
        }
    }
    panic!("no pond near a landing in twenty seeds");
}

/// The weather as it would be, no warmer than `c` C when `cold`, no colder than `c` C when not,
/// re-forced before each step (the weather system writes it every step).
fn hold_weather(w: &mut World, c: f32, cold: bool) {
    w.force_weather = None;
    let mut wx = hf_sim::systems::weather::current(w);
    wx.temperature_c = if cold {
        wx.temperature_c.min(c)
    } else {
        wx.temperature_c.max(c)
    };
    w.force_weather = Some(wx);
    w.weather = wx;
}

/// The community's larder reset to `days` of eating: every food stack counted to nothing and
/// meals on the ground at home put in their place (a meal is six hours of eating; a day is
/// eighteen). What the people gathered in the hour is gone, so the stores stay short of the
/// hunting line and above the starving one.
fn reset_larder_to(w: &mut World, days: f32) {
    empty_the_larder(w);
    let home = w.communities[0].home;
    let people = w.communities[0].members.len().max(1) as f32;
    let meals = (days * people * 3.0).ceil() as u32;
    w.create_item(ItemKind::Meal, meals, ItemPlace::Ground(home), 1.0, "meal");
}

/// Nothing in the larder: every food stack counted to nothing.
fn empty_the_larder(w: &mut World) {
    for it in w.items.iter_mut().filter(|it| it.kind.is_food()) {
        it.count = 0;
    }
}

/// Run `days` days with the weather held and the larder reset to `food` days of eating each hour
/// (None: left as it is), and say where the planner posted Fish orders.
fn fish_orders_posted(
    w: &mut World,
    cold: Option<bool>,
    food: Option<f32>,
    days: u64,
) -> Vec<TilePos> {
    let mut at: Vec<TilePos> = Vec::new();
    for t in 0..days * TICKS_PER_DAY {
        if let Some(c) = cold {
            hold_weather(w, if c { -8.0 } else { 15.0 }, c);
        }
        // Kept at `f` days of eating for the headcount of the moment: newcomers who join
        // mid-hour must not turn "two days in hand" into one for the planner's pass (W852-J
        // changed who joins when; the larder was sized once an hour for the earlier headcount).
        if let (Some(f), true) = (food, t % 100 == 0) {
            reset_larder_to(w, f);
        }
        w.step();
        for d in w
            .designations
            .iter()
            .filter(|d| matches!(d.kind, DesignationKind::Fish))
        {
            if !at.contains(&d.pos) {
                at.push(d.pos);
            }
        }
    }
    at
}

/// A valley short of food but with a day and a fifth of it in hand: in summer, with open water,
/// the planner still sends someone to the bank.
#[test]
fn the_planner_still_orders_fishing_in_summer_when_food_runs_short() {
    let (mut w, spot) = pond_valley();
    hold_weather(&mut w, 15.0, false);
    assert!(!hf_sim::fish::is_ice(&w, spot), "open water in summer");
    assert_eq!(
        hf_sim::fish::open_spot(&w, w.communities[0].home),
        Some(spot)
    );
    let at = fish_orders_posted(&mut w, Some(false), Some(1.5), 2);
    assert!(!at.is_empty(), "a Fish order was posted");
    assert!(at.iter().all(|p| w.grid.get(*p).is_water()));
}

/// #120, #161: with the pond frozen over and the larder short (under the hunting line) but
/// holding more than a day, no order goes out onto the ice.
#[test]
fn nobody_is_ordered_onto_the_ice_while_there_is_a_day_of_food() {
    let (mut w, spot) = pond_valley();
    hold_weather(&mut w, -8.0, true);
    assert!(
        hf_sim::fish::is_ice(&w, spot),
        "ice at {:.1} C",
        w.temp_at(spot)
    );
    let home = w.communities[0].home;
    assert_eq!(
        hf_sim::fish::open_spot(&w, home),
        None,
        "no open water in the hard cold"
    );
    let at = fish_orders_posted(&mut w, Some(true), Some(2.0), 3);
    assert!(
        at.is_empty(),
        "two days of food in hand and an order went out: {at:?}"
    );
}

/// The same frozen pond, the larder under a day: the order goes out onto the ice as it did.
#[test]
fn the_starving_are_still_ordered_onto_the_ice() {
    let (mut w, spot) = pond_valley();
    hold_weather(&mut w, -8.0, true);
    assert!(hf_sim::fish::is_ice(&w, spot));
    empty_the_larder(&mut w);
    let cid = w.communities[0].id;
    assert!(food_days(&w, cid) < 1.0, "nothing in the larder");
    let at = fish_orders_posted(&mut w, Some(true), None, 1);
    assert!(
        at.iter().any(|p| hf_sim::fish::is_ice(&w, *p)),
        "an order went out onto the ice: {at:?}"
    );
}

/// #1925: the block inspector says what fish the water holds now, not what the last snapshot
/// said. Never-fished water reads full, a regrown stretch reads its regrowth, a stretch fished
/// to nothing reads bare, and looking does not write a record.
#[test]
fn the_block_panel_reads_the_fish_that_are_there() {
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
    let water = |w: &World| hf_sim::view::block::inspect(w, spot).water;
    let key = (spot.x / 16, spot.y / 16);
    w.fish.remove(&key);
    assert!(
        water(&w).contains("holds fish"),
        "never fished: {}",
        water(&w)
    );
    assert!(!w.fish.contains_key(&key), "looking writes no record");
    // Fished to nothing a moment ago: bare.
    w.fish.insert(key, (0.0, w.meta.tick));
    assert!(!water(&w).contains("fish"), "depleted: {}", water(&w));
    // A day on, 0.6 has come back: a few; ten days on (6.0) it holds fish again.
    w.meta.tick += TICKS_PER_DAY;
    assert!(water(&w).contains("a few fish"), "a day on: {}", water(&w));
    w.meta.tick += 9 * TICKS_PER_DAY;
    assert!(
        water(&w).contains("holds fish"),
        "ten days on: {}",
        water(&w)
    );
    // A few: stock between 0.5 and 3 from regrowth alone (three days, 1.8).
    w.fish.insert(key, (0.0, w.meta.tick));
    w.meta.tick += 3 * TICKS_PER_DAY;
    assert!(water(&w).contains("a few fish"), "{}", water(&w));
}

/// #168: new ice gives way and midwinter ice holds.
#[test]
fn thin_ice_gives_way_thick_ice_holds() {
    assert!((hf_sim::fish::break_chance(-3.0) - 0.03).abs() < 1e-9);
    assert!(hf_sim::fish::break_chance(-8.0) < 0.03);
    assert_eq!(hf_sim::fish::break_chance(-20.0), 0.0);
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
    let i = w
        .agents
        .iter()
        .position(|a| a.alive && a.community.is_some())
        .unwrap();
    let deaths_at = |w: &mut World, c: f32| {
        let mut deaths = 0;
        for _ in 0..1000 {
            w.weather.temperature_c = c;
            w.agents[i].alive = true;
            w.meta.tick += 1;
            hf_sim::fish::caught(w, i, spot);
            if !w.agents[i].alive {
                deaths += 1;
            }
        }
        deaths
    };
    w.weather.temperature_c = -3.0;
    let thin = deaths_at(&mut w, -3.0 - 1.0);
    let thick = deaths_at(&mut w, -25.0);
    assert!((10..=60).contains(&thin), "{thin} deaths on thin ice");
    assert_eq!(thick, 0, "{thick} deaths on thick ice");
}
