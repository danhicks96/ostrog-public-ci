//! D142. A cold hearth cannot pay for an hour of heat with an empty yard.
use hf_sim::{
    ids::TilePos,
    structures::StructureKind,
    time::TICKS_PER_HOUR,
    world::{gen::GenParams, Material},
    World,
};

#[test]
fn a_hearth_cannot_stay_lit_for_a_day_with_no_fuel() {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let fire = TilePos::new(30, 29, 2);
    w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
    w.rebuild_caches();
    assert!(w.items.is_empty());
    for _ in 0..24 * TICKS_PER_HOUR {
        w.step();
    }
    let s = w.structures.iter().find(|s| s.pos == fire).unwrap();
    assert!(!s.active, "still lit after a day without fuel");
}

use hf_sim::{
    agents::Species,
    items::{ItemKind, ItemPlace},
    mind::{Activity, Known},
    systems::{fuel, movement, settlement, work},
    work::{planner, DesignationKind, ResKey},
};

fn yard(known: bool) -> World {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    w.meta.tick = 9601;
    let start = TilePos::new(30, 29, 2);
    let fire = TilePos::new(36, 29, 2);
    w.spawn_agent(Species::Person, start);
    w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, false);
    let sid = w.structures.last().unwrap().id;
    for k in [ItemKind::Log, ItemKind::Firewood] {
        let lot = w.create_item(k, 2, ItemPlace::Ground(start), 0.6, "fuel store");
        if known || k == ItemKind::Log {
            w.agents[0]
                .knowledge
                .note(Known::Item(lot), start, w.meta.tick, k as u16);
        }
    }
    let job = settlement::make(&mut w, DesignationKind::FuelHearth(sid), fire, 6);
    w.designations.push(job);
    w.rebuild_caches();
    w.ensure_nav();
    w
}
fn begin(w: &mut World) {
    let who = w.agents[0].id;
    let job = planner::plan_for(w, who, &w.designations[0]).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 2000));
    w.agents[0].activity = Activity::Working { plan: job.plan };
}
fn carry(w: &mut World) {
    for _ in 0..2000 {
        if work::run(w, 0) {
            assert!(w.reservations.held_by(w.agents[0].id).is_empty());
            return;
        }
        movement::step(w);
        w.meta.tick += 1;
    }
    panic!("delivery stalled");
}
fn count(w: &World, k: ItemKind) -> u32 {
    w.items
        .iter()
        .filter(|i| i.kind == k)
        .map(|i| i.count)
        .sum()
}

#[test]
fn known_split_wood_first_whole_log_only_as_fallback() {
    for (known, hours) in [(true, 3), (false, 8)] {
        let mut w = yard(known);
        begin(&mut w);
        carry(&mut w);
        assert!(w.structures[0].active);
        assert_eq!(count(&w, ItemKind::Log), if known { 2 } else { 1 });
        assert_eq!(count(&w, ItemKind::Firewood), if known { 1 } else { 2 });
        assert_eq!(w.ledger.expected(), hf_sim::economy::live_counts(&w.items));
        let until = w.meta.tick + hours * TICKS_PER_HOUR;
        w.meta.tick = until - 1;
        let data = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
        let mut resumed = hf_sim::save::decode(&data).unwrap().restore();
        for v in [&mut w, &mut resumed] {
            fuel::step(v);
            assert!(v.structures[0].active);
            v.meta.tick += 1;
            fuel::step(v);
            assert!(!v.structures[0].active);
            assert!(v.hearth_until.is_empty());
        }
        assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&resumed));
    }
}

#[test]
fn a_replacement_hearth_cannot_take_the_old_order() {
    let mut w = yard(true);
    begin(&mut w);
    let at = w.structures.remove(0).pos;
    w.place_structure(StructureKind::Hearth, at, Material::STONE_BLOCK, false);
    carry(&mut w);
    assert_eq!(count(&w, ItemKind::Firewood), 2);
    assert!(!w.structures[0].active);
    assert!(w.hearth_until.is_empty());
}

#[test]
fn a_claimed_stack_cannot_be_burned() {
    let mut w = yard(true);
    let other = hf_sim::ids::AgentId(999);
    let key = ResKey::Item(
        w.items
            .iter()
            .find(|it| it.kind == ItemKind::Firewood)
            .unwrap()
            .id,
    );
    assert!(w
        .reservations
        .acquire_all(other, &[key], w.meta.tick + 2000));
    begin(&mut w);
    carry(&mut w);
    assert_eq!(count(&w, ItemKind::Firewood), 2);
    assert_eq!(count(&w, ItemKind::Log), 1);
}

#[test]
fn neighbours_offer_one_job_for_a_cold_hearth_and_none_for_a_paid_fire() {
    let mut w = yard(true);
    w.designations.clear();
    let pos = w.agents[0].pos;
    w.spawn_agent(Species::Person, pos.offset(1, 0, 0));
    let cid = w.found_community(pos);
    for a in &mut w.agents {
        a.community = Some(cid);
        w.communities[0].members.push(a.id);
    }
    w.meta.autoplan = true;
    let kind = DesignationKind::FuelHearth(w.structures[0].id);
    for hour in 9..=10 {
        w.meta.tick = hour * TICKS_PER_HOUR;
        settlement::step(&mut w);
        assert_eq!(
            w.designations
                .iter()
                .filter(|d| d.kind == kind && d.community == Some(cid))
                .count(),
            1
        );
    }
    w.ensure_nav();
    let d = w.designations.iter().find(|d| d.kind == kind).unwrap();
    let who = w.agents[0].id;
    let job = planner::plan_for(&w, who, d).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 2000));
    w.agents[0].activity = Activity::Working { plan: job.plan };
    carry(&mut w);
    assert!(w.structures[0].active);
    w.meta.tick = 11 * TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert!(!w.designations.iter().any(|d| d.kind == kind));
}

#[test]
fn workers_split_and_burn_wood_in_an_ordinary_yard() {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    let home = TilePos::new(30, 30, 2);
    w.meta.founding_site = home;
    w.meta.autoplan = true;
    w.meta.tick = TICKS_PER_HOUR * 8 - 1;
    let cid = w.found_community(home);
    w.arrive_party(6, home, Some(cid));
    w.place_structure(
        StructureKind::Hearth,
        home.offset(2, 0, 0),
        Material::STONE_BLOCK,
        false,
    );
    w.place_structure(
        StructureKind::Workbench,
        home.offset(-2, 0, 0),
        Material::WOOD,
        false,
    );
    w.drop_item(ItemKind::Log, 16, home);
    w.drop_item(ItemKind::Meal, 18, home.offset(0, 1, 0));
    w.rebuild_caches();
    let hearth = w
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::Hearth)
        .unwrap()
        .id;
    for _ in 0..48 * TICKS_PER_HOUR {
        let prior = w.hearth_until.get(&hearth).copied();
        let before = count(&w, ItemKind::Firewood);
        w.step();
        let end = w.hearth_until.get(&hearth).copied();
        // Three hours remaining on an old log cannot count as a new delivery.
        if end != prior && end == Some(w.meta.tick + 3 * TICKS_PER_HOUR) {
            assert!(w.ledger.created.get("Firewood").is_some_and(|&n| n >= 4));
            assert_eq!(count(&w, ItemKind::Firewood) + 1, before);
            assert!(w.ledger.destroyed.get("Firewood").is_some_and(|&n| n > 0));
            let mut expected = w.ledger.expected();
            expected.retain(|_, n| *n != 0);
            assert_eq!(expected, hf_sim::economy::live_counts(&w.items));
            return;
        }
    }
    panic!(
        "no split fuel burned, made {:?}, used {:?}, pending {:?}",
        w.ledger.created,
        w.ledger.destroyed,
        w.designations.iter().map(|d| d.kind).collect::<Vec<_>>()
    );
}

#[test]
fn a_snapshot_without_a_fuel_clock_keeps_no_perpetual_flame() {
    let mut w = yard(true);
    w.structures[0].active = true;
    let bytes = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
    assert!(!bytes
        .windows(b"hearth_until".len())
        .any(|k| k == b"hearth_until"));
    let mut restored = hf_sim::save::decode(&bytes).unwrap().restore();
    assert_eq!(
        hf_sim::digest::digest(&w),
        hf_sim::digest::digest(&restored)
    );
    restored.meta.tick = 9 * TICKS_PER_HOUR;
    fuel::step(&mut restored);
    assert!(!restored.structures[0].active);
    assert_eq!(count(&restored, ItemKind::Log), 2);
    assert_eq!(count(&restored, ItemKind::Firewood), 2);
}

#[test]
fn high_water_at_handoff_costs_no_fuel() {
    let mut w = yard(true);
    begin(&mut w);
    let at = w.structures[0].pos;
    let mut tile = w.grid.get(at);
    tile.flags.0 |= hf_sim::world::TileFlags::WATER | hf_sim::world::TileFlags::FULL;
    w.grid.set(at, tile);
    assert!(w.grid.over_head(at));
    carry(&mut w);
    assert!(!w.structures[0].active);
    assert_eq!(count(&w, ItemKind::Firewood), 2);
    assert!(w.hearth_until.is_empty());
}

#[test]
fn a_spent_fire_stops_lighting_the_cave_between_hourly_surveys() {
    let mut w = yard(true);
    let cave = TilePos::new(30, 29, 0);
    assert!(hf_sim::underground::below(&w, cave));
    w.place_structure(StructureKind::Hearth, cave, Material::STONE_BLOCK, true);
    let id = w.structures.last().unwrap().id;
    w.hearth_until.insert(id, w.meta.tick + 1);
    hf_sim::underground::rebuild_lights(&mut w);
    assert_eq!(hf_sim::underground::firelight_at(&w, cave), 1.0);
    w.meta.tick += 1;
    fuel::step(&mut w);
    assert_eq!(hf_sim::underground::firelight_at(&w, cave), 0.0);
}
