//! #1612: a fishing order cannot be completed once its water is gone. A flood that rose, drew
//! fish-seekers to its bank and receded leaves the order standing over dry ground; it is no
//! longer planned, dropped by the sweep, abandoned by a worker who finds the water gone, and
//! the catch itself makes no fish, takes no stock, writes no event and does not try the ice.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::mind::Activity;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::{gen::GenParams, TileFlags};
use hf_sim::World;

/// A flat valley with a 3x3 patch of water six tiles from a settler, a Fish order on its middle
/// tile, and a mild day. Returns the world, the order's tile and the settler's index.
fn pond() -> (World, TilePos, usize) {
    let mut w = World::generate(48317, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let spot = home.offset(6, 0, 0);
    let who = w.spawn_agent(Species::Person, home);
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    for dy in -1..=1 {
        for dx in -1..=1 {
            set_water(&mut w, spot.offset(dx, dy, 0), true);
        }
    }
    w.meta.tick = 9601;
    let d = settlement::make(&mut w, DesignationKind::Fish, spot, 7);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    w.weather.temperature_c = 15.0;
    assert!(w.grid.get(spot).is_water());
    assert!(!hf_sim::fish::is_ice(&w, spot));
    (w, spot, i)
}

fn set_water(w: &mut World, p: TilePos, wet: bool) {
    let mut t = w.grid.get(p);
    t.flags = if wet {
        t.flags.with(TileFlags::WATER)
    } else {
        t.flags.without(TileFlags::WATER | TileFlags::FULL)
    };
    w.grid.set(p, t);
}

/// The flood goes down, as recession does: the patch loses its water flag.
fn recede(w: &mut World, spot: TilePos) {
    for dy in -1..=1 {
        for dx in -1..=1 {
            set_water(w, spot.offset(dx, dy, 0), false);
        }
    }
    assert!(!w.grid.get(spot).is_water());
    w.rebuild_caches();
    w.ensure_nav();
}

fn meat(w: &World) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::RawMeat)
        .map(|it| it.count)
        .sum()
}

fn fished(w: &World) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Fished { .. }))
        .count()
}

fn went_through_ice(w: &World) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::WentThroughIce { .. }))
        .count()
}

fn order_at(w: &World, spot: TilePos) -> bool {
    w.designations
        .iter()
        .any(|d| d.kind == DesignationKind::Fish && d.pos == spot && !d.done)
}

/// When the water goes while a job is in hand.
#[derive(Clone, Copy, PartialEq)]
enum Dry {
    Never,
    /// As soon as the job is taken up: the settler has not left yet.
    OnTakingUp,
    /// Once the settler stands beside the water (within two tiles).
    OnTheBank,
}

/// Plans the order for person `i`, takes up the job and works it for up to 3000 ticks, with the
/// water going away as `dry` says. Returns whether the job was ever worked at the water.
fn fish_it(w: &mut World, i: usize, spot: TilePos, dry: Dry) {
    let who = w.agents[i].id;
    let job = planner::plan_for(w, who, &w.designations[w.designations.len() - 1])
        .expect("a job over water");
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 4000));
    w.agents[i].activity = Activity::Working { plan: job.plan };
    let mut dried = false;
    if dry == Dry::OnTakingUp {
        recede(w, spot);
        dried = true;
    }
    for _ in 0..3000 {
        if dry == Dry::OnTheBank && !dried && w.agents[i].pos.dist(spot) <= 2 {
            recede(w, spot);
            dried = true;
        }
        if work::run(w, i) {
            break;
        }
        movement::step(w);
        w.meta.tick += 1;
    }
    assert_eq!(dried, dry != Dry::Never, "the water went at the wrong time");
}

#[test]
fn a_pond_is_still_planned_kept_by_the_sweep_and_fished() {
    let (mut w, spot, i) = pond();
    let who = w.agents[i].id;
    assert!(planner::plan_for(&w, who, &w.designations[w.designations.len() - 1]).is_some());
    w.meta.autoplan = true;
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert!(order_at(&w, spot), "the sweep dropped an order over water");
    w.weather.temperature_c = 15.0;
    let (stock, m0) = (hf_sim::fish::stock(&w, spot), meat(&w));
    fish_it(&mut w, i, spot, Dry::Never);
    assert!(meat(&w) > m0, "no fish from a pond");
    assert!(hf_sim::fish::stock(&w, spot) < stock, "no stock taken");
    assert_eq!(fished(&w), 1);
    assert!(!order_at(&w, spot), "the order stands after its catch");
}

#[test]
fn water_gone_before_the_job_is_taken_up_gets_no_plan_and_the_sweep_drops_the_order() {
    let (mut w, spot, i) = pond();
    let who = w.agents[i].id;
    recede(&mut w, spot);
    assert!(
        planner::plan_for(&w, who, &w.designations[w.designations.len() - 1]).is_none(),
        "planned a job over dry ground"
    );
    assert!(order_at(&w, spot));
    w.meta.autoplan = true;
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert!(!order_at(&w, spot), "the order outlived its water");
    assert_eq!(meat(&w), 0);
    assert_eq!(fished(&w), 0);
}

#[test]
fn water_gone_when_the_job_is_taken_up_is_abandoned_with_nothing_caught() {
    let (mut w, spot, i) = pond();
    let (fish, m0) = (w.fish.clone(), meat(&w));
    fish_it(&mut w, i, spot, Dry::OnTakingUp);
    assert_eq!(meat(&w), m0, "fish from dry ground");
    assert_eq!(w.fish, fish, "stock taken from dry ground");
    assert_eq!(fished(&w), 0);
    assert_eq!(went_through_ice(&w), 0);
    assert!(w.reservations.held_by(w.agents[i].id).is_empty());
    assert!(!matches!(w.agents[i].activity, Activity::Working { .. }));
}

#[test]
fn water_gone_while_the_fisher_is_on_the_bank_is_abandoned_with_nothing_caught() {
    let (mut w, spot, i) = pond();
    let (fish, m0) = (w.fish.clone(), meat(&w));
    fish_it(&mut w, i, spot, Dry::OnTheBank);
    assert_eq!(meat(&w), m0, "fish from dry ground");
    assert_eq!(w.fish, fish, "stock taken from dry ground");
    assert_eq!(fished(&w), 0);
    assert_eq!(went_through_ice(&w), 0);
    assert!(w.reservations.held_by(w.agents[i].id).is_empty());
    assert!(!matches!(w.agents[i].activity, Activity::Working { .. }));
}

#[test]
fn the_catch_on_dry_ground_makes_no_fish_stock_event_or_ice_roll() {
    let (mut w, spot, i) = pond();
    recede(&mut w, spot);
    // The hard cold, where the ice roll would otherwise be tried on the tile.
    w.weather.temperature_c = -8.0;
    assert!(hf_sim::fish::is_ice(&w, spot), "no cold at the tile");
    let (fish, m0) = (w.fish.clone(), meat(&w));
    for _ in 0..5_000 {
        w.meta.tick += 1;
        hf_sim::fish::caught(&mut w, i, spot);
    }
    assert!(w.agents[i].alive, "drowned on dry ground");
    assert_eq!(went_through_ice(&w), 0);
    assert_eq!(fished(&w), 0);
    assert_eq!(meat(&w), m0);
    assert_eq!(w.fish, fish);
}

#[test]
fn the_ice_still_gives_way_over_frozen_water() {
    let (mut w, spot, i) = pond();
    w.weather.temperature_c = -8.0;
    assert!(hf_sim::fish::is_ice(&w, spot));
    let mut mornings = 0;
    while w.agents[i].alive {
        mornings += 1;
        assert!(mornings < 5_000, "the ice never gave way");
        w.meta.tick += 1;
        hf_sim::fish::caught(&mut w, i, spot);
    }
    assert_eq!(went_through_ice(&w), 1);
}
