//! D142. Sample the surface lamp through a full day in an empty yard.
use hf_sim::{
    ids::TilePos,
    structures::StructureKind,
    time::TICKS_PER_HOUR,
    world::{gen::GenParams, Material},
    World,
};
#[test]
fn a_lamp_without_supplies_does_not_shine_at_noon_or_the_following_night() {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let at = TilePos::new(30, 29, 2);
    w.place_structure(StructureKind::Lamp, at, Material::WOOD, true);
    w.rebuild_caches();
    assert!(w.agents.is_empty() && w.items.is_empty());
    let mut lit = Vec::new();
    for hour in 1..=24 {
        w.run(TICKS_PER_HOUR);
        let lamp = w.structures.iter().find(|s| s.pos == at).unwrap();
        if lamp.active_on(&w.grid) {
            lit.push(hour);
        }
    }
    assert!(lit.is_empty(), "unpaid light at hours {lit:?}");
}

use hf_sim::{
    agents::Species,
    items::{ItemKind, ItemPlace},
    mind::{Activity, Known},
    systems::{fuel, movement, settlement, work},
    work::{planner, DesignationKind},
};

fn yard(hour: u64, kind: ItemKind) -> World {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = hour * TICKS_PER_HOUR;
    let home = TilePos::new(30, 29, 2);
    let at = home.offset(4, 0, 0);
    w.place_structure(StructureKind::Lamp, at, Material::WOOD, false);
    let sid = w.structures[0].id;
    w.spawn_agent(Species::Person, home);
    let item = w.create_item(kind, 2, ItemPlace::Ground(home), 0.6, "yard");
    w.agents[0]
        .knowledge
        .note(Known::Item(item), home, w.meta.tick, kind as u16);
    let d = settlement::make(&mut w, DesignationKind::FuelLamp(sid), at, 6);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn tend(w: &mut World) {
    let who = w.agents[0].id;
    let job = planner::plan_for(w, who, w.designations.last().unwrap()).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 2000));
    w.agents[0].activity = Activity::Working { plan: job.plan };
    for _ in 0..2000 {
        if work::run(w, 0) {
            assert!(w.reservations.held_by(who).is_empty());
            return;
        }
        movement::step(w);
        w.meta.tick += 1;
        fuel::step(w);
    }
    panic!("lamp order stalled");
}
fn elapse(w: &mut World, n: u64) {
    for _ in 0..n {
        w.meta.tick += 1;
        fuel::step(w);
    }
}

#[test]
fn no_whole_log_in_a_lamp() {
    let w = yard(22, ItemKind::Log);
    assert!(planner::plan_for(&w, w.agents[0].id, &w.designations[0]).is_none());
}

#[test]
fn a_person_lights_the_loaded_lamp_at_dark_for_exactly_six_hours() {
    let mut w = yard(12, ItemKind::Firewood);
    tend(&mut w);
    let id = w.structures[0].id;
    let at = w.structures[0].pos;
    assert!(!w.structures[0].active);
    assert_eq!(w.lamp_ticks[&id], 6 * TICKS_PER_HOUR);
    let until = 22 * TICKS_PER_HOUR - w.meta.tick;
    elapse(&mut w, until);
    assert!(!w.structures[0].active);
    let d = settlement::make(&mut w, DesignationKind::FuelLamp(id), at, 6);
    w.designations.push(d);
    tend(&mut w);
    assert!(w.structures[0].active);
    elapse(&mut w, 6 * TICKS_PER_HOUR - 1);
    assert!(w.structures[0].active);
    assert_eq!(w.lamp_ticks[&id], 1);
    elapse(&mut w, 1);
    assert!(!w.structures[0].active);
    assert!(w.lamp_ticks.is_empty());
    assert_eq!(w.ledger.destroyed["Firewood"], 1);
}

#[test]
fn dawn_keeps_unspent_fuel_through_reload() {
    let mut w = yard(5, ItemKind::Firewood);
    tend(&mut w);
    assert!(w.structures[0].active);
    let until = 6 * TICKS_PER_HOUR - w.meta.tick;
    elapse(&mut w, until);
    assert!(!w.structures[0].active);
    let remaining = 6 * TICKS_PER_HOUR - until;
    let data = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
    let mut again = hf_sim::save::decode(&data).unwrap().restore();
    for v in [&mut w, &mut again] {
        elapse(v, 16 * TICKS_PER_HOUR);
        assert!(!v.structures[0].active);
        assert_eq!(v.lamp_ticks[&v.structures[0].id], remaining);
    }
    assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&again));
}

#[test]
fn even_a_loaded_lamp_waits_for_a_real_visit() {
    // Two hours before dark: given a whole afternoon the party raises a hearth, which burns the
    // yard's two pieces before the lamp is due (#1857).
    let mut w = yard(20, ItemKind::Firewood);
    w.designations.clear();
    let home = w.agents[0].pos;
    let at = w.structures[0].pos;
    let id = w.structures[0].id;
    let cid = w.found_community(home);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(w.agents[0].id);
    w.arrive_party(5, home, Some(cid));
    let night_worker = w.agents[1].id;
    hf_sim::species::give(
        &mut w,
        night_worker,
        hf_sim::species::by_key("grisk").unwrap(),
        None,
    );
    w.drop_item(ItemKind::Meal, 30, home.offset(1, 0, 0));
    w.meta.autoplan = true;
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    w.meta.tick -= 1;
    w.rebuild_caches();
    for _ in 0..18 * TICKS_PER_HOUR {
        w.step();
        if w.structures.iter().any(|s| s.id == id && s.active) {
            assert!(hf_sim::time::Calendar::is_night(w.meta.tick));
            assert_eq!(w.lamp_ticks[&id], 6 * TICKS_PER_HOUR);
            assert_eq!(w.ledger.destroyed["Firewood"], 1);
            assert!(w.agents.iter().any(|a| a.alive
                && a.species == Species::Person
                && a.pos.z == at.z
                && (a.pos.x - at.x).abs() <= 1
                && (a.pos.y - at.y).abs() <= 1));
            return;
        }
    }
    panic!(
        "no light, fuel {:?}, jobs {:?}",
        w.lamp_ticks,
        w.designations.iter().map(|d| d.kind).collect::<Vec<_>>()
    );
}

#[test]
fn the_yard_requests_a_trip_when_the_porter_can_light_the_lamp() {
    let mut w = yard(12, ItemKind::Firewood);
    w.designations.clear();
    let home = w.agents[0].pos;
    let cid = w.found_community(home);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(w.agents[0].id);
    w.meta.autoplan = true;
    w.rebuild_caches();
    let job = DesignationKind::FuelLamp(w.structures[0].id);
    for (hour, expected) in [(12, 0), (22, 1), (23, 1)] {
        w.meta.tick = hour * TICKS_PER_HOUR;
        settlement::step(&mut w);
        let count = w
            .designations
            .iter()
            .filter(|d| !d.done && d.kind == job)
            .count();
        assert_eq!(count, expected, "hour {hour}");
    }
}

#[test]
fn a_charged_lamp_needs_a_visit_but_no_more_splitting() {
    for (hour, charged, split) in [(12, false, false), (22, true, false), (22, false, true)] {
        let mut w = yard(hour, ItemKind::Log);
        w.designations.clear();
        let home = w.agents[0].pos;
        let id = w.structures[0].id;
        if charged {
            w.lamp_ticks.insert(id, TICKS_PER_HOUR);
        }
        w.place_structure(
            StructureKind::Workbench,
            home.offset(1, 0, 0),
            Material::WOOD,
            false,
        );
        let cid = w.found_community(home);
        w.agents[0].community = Some(cid);
        w.communities[0].members.push(w.agents[0].id);
        w.meta.autoplan = true;
        w.rebuild_caches();
        settlement::step(&mut w);
        let batch = DesignationKind::Craft(hf_sim::work::recipes::SPLIT_FIREWOOD);
        assert_eq!(
            w.designations.iter().any(|d| d.kind == batch && !d.done),
            split,
            "hour {hour}, charged {charged}"
        );
        if charged {
            assert!(w
                .designations
                .iter()
                .any(|d| d.kind == DesignationKind::FuelLamp(id) && !d.done));
        }
    }
}

/// A dark lamp with logs known to the one settler, a bench, and a settlement round them; no
/// firewood anywhere. The lamp stands four tiles east of `home`.
fn dark_yard(home: TilePos) -> World {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = 22 * TICKS_PER_HOUR;
    w.place_structure(
        StructureKind::Lamp,
        home.offset(4, 0, 0),
        Material::WOOD,
        false,
    );
    w.spawn_agent(Species::Person, home);
    let logs = w.create_item(ItemKind::Log, 2, ItemPlace::Ground(home), 0.6, "yard");
    w.agents[0]
        .knowledge
        .note(Known::Item(logs), home, w.meta.tick, ItemKind::Log as u16);
    w.place_structure(
        StructureKind::Workbench,
        home.offset(1, 0, 0),
        Material::WOOD,
        false,
    );
    let cid = w.found_community(home);
    w.agents[0].community = Some(cid);
    w.communities[0].members.push(w.agents[0].id);
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.ensure_nav();
    w
}

/// A stick of firewood on the ground at `at`; `known` puts it in the settler's mind.
fn stick(w: &mut World, at: TilePos, known: bool) -> hf_sim::ids::ItemId {
    let id = w.create_item(ItemKind::Firewood, 1, ItemPlace::Ground(at), 0.6, "stick");
    if known {
        w.agents[0]
            .knowledge
            .note(Known::Item(id), at, w.meta.tick, ItemKind::Firewood as u16);
    }
    id
}

fn splits(w: &World) -> usize {
    let batch = DesignationKind::Craft(hf_sim::work::recipes::SPLIT_FIREWOOD);
    w.designations
        .iter()
        .filter(|d| d.kind == batch && !d.done)
        .count()
}

fn lamp_order(w: &World) -> &hf_sim::work::Designation {
    w.designations
        .iter()
        .find(|d| matches!(d.kind, DesignationKind::FuelLamp(_)) && !d.done)
        .expect("a fuel order for the dark lamp")
}

/// #1794: with no firewood at all one split is ordered, once however often it is planned.
#[test]
fn a_dark_lamp_and_no_firewood_orders_one_split() {
    let mut w = dark_yard(TilePos::new(30, 29, 2));
    for _ in 0..3 {
        settlement::step(&mut w);
    }
    assert_eq!(splits(&w), 1);
}

/// #1794: a stick that nobody has seen is no reserve; the lamp's worker cannot be sent for it
/// and is given no knowledge of it, so a split is ordered.
#[test]
fn firewood_nobody_knows_of_does_not_stand_in_for_a_split() {
    let mut w = dark_yard(TilePos::new(30, 29, 2));
    let at = TilePos::new(45, 29, 2);
    stick(&mut w, at, false);
    assert!(w.nav.as_ref().unwrap().reach(w.agents[0].pos, at));
    settlement::step(&mut w);
    assert_eq!(splits(&w), 1, "the unknown stick is no reserve");
    let who = w.agents[0].id;
    assert!(
        planner::plan_for(&w, who, lamp_order(&w)).is_none(),
        "and the worker is not told of it"
    );
}

/// #1794: a stick the settler knows of but cannot walk to is no reserve either.
#[test]
fn firewood_shut_in_rock_does_not_stand_in_for_a_split() {
    let mut w = dark_yard(TilePos::new(30, 29, 2));
    let at = TilePos::new(45, 29, 2);
    stick(&mut w, at, true);
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                for dz in 0..=1 {
                    w.grid.set(
                        at.offset(dx, dy, dz),
                        hf_sim::world::tile::Tile::solid(Material::GRANITE),
                    );
                }
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!w.nav.as_ref().unwrap().reach(w.agents[0].pos, at));
    settlement::step(&mut w);
    assert_eq!(splits(&w), 1, "the walled-in stick is no reserve");
}

/// The control: a stick that is known and can be reached is a reserve. No split is ordered,
/// and the lamp's worker has a plan for it.
#[test]
fn known_firewood_within_reach_still_spares_a_split() {
    let mut w = dark_yard(TilePos::new(30, 29, 2));
    stick(&mut w, TilePos::new(45, 29, 2), true);
    settlement::step(&mut w);
    assert_eq!(splits(&w), 0, "no splitting while there is wood to hand");
    let who = w.agents[0].id;
    assert!(planner::plan_for(&w, who, lamp_order(&w)).is_some());
}

/// The control: a known stick beyond the 45 tiles the settlement's ground reaches is not its
/// stock, so a split is ordered.
#[test]
fn a_known_stick_beyond_the_settlements_ground_does_not_stand_in_for_a_split() {
    let mut w = dark_yard(TilePos::new(4, 29, 2));
    let at = TilePos::new(52, 29, 2);
    stick(&mut w, at, true);
    assert!(at.dist(w.communities[0].home) > 45);
    settlement::step(&mut w);
    assert_eq!(splits(&w), 1);
}
