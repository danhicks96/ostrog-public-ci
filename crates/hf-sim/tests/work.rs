//! Phase 4 gates: prerequisite chains, contention without deadlock, lease expiry,
//! interrupted plans, vanished targets, and a zero-drift ledger.

use hf_sim::agents::Species;
use hf_sim::economy::live_counts;
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::Activity;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{Designation, DesignationKind, Requirement, ResKey};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    // Start mid-morning: nobody takes up work at night.
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.meta.autoplan = false;
    w.rebuild_caches();
    for i in 0..40 {
        w.plants.push(Plant::new(
            TilePos::new(6 + (i * 7) % 50, 6 + (i * 11) % 50, 2),
            PlantKind::BerryBush,
            1.0,
            i as u32,
        ));
    }
    w
}

fn post(
    w: &mut World,
    kind: DesignationKind,
    pos: TilePos,
    reqs: Vec<(ItemKind, u32)>,
    work: u32,
) -> hf_sim::work::DesignationId {
    let id = w.alloc_designation_id();
    w.designations.push(Designation {
        id,
        kind,
        pos,
        requirements: reqs
            .into_iter()
            .map(|(kind, needed)| Requirement {
                kind,
                needed,
                lots: Vec::new(),
                delivered: 0,
                material: Material::AIR,
                want: None,
                quality: 0.0,
            })
            .collect(),
        work_left: work,
        work_total: work,
        max_workers: 1,
        priority: 9,
        created: w.tick(),
        failures: 0,
        done: false,
        community: None,
        owner: None,
    });
    id
}

fn ledger_ok(w: &World) -> Vec<String> {
    let live = live_counts(&w.items);
    w.ledger
        .expected()
        .iter()
        .filter(|(k, v)| live.get(*k).copied().unwrap_or(0) != **v)
        .map(|(k, v)| {
            format!(
                "{k}: live {} expected {v}",
                live.get(k).copied().unwrap_or(0)
            )
        })
        .collect()
}

#[test]
fn low_spirits_work_slower() {
    // #946: mood and stress never touched work speed, so a grieving or breaking-down
    // person built exactly as fast as a contented one.
    let miserable = hf_sim::systems::work::spirit(-0.8, 0.6);
    let content = hf_sim::systems::work::spirit(0.8, 0.0);
    assert!(
        content >= miserable * 1.25,
        "the contented one works at least 1.25x the speed: content {content}, miserable {miserable}"
    );
}

#[test]
fn prereq_chain_cook_from_harvest() {
    // Grain in a field + a hearth: people must harvest, haul, and cook before meals exist.
    let mut w = meadow(31);
    w.meta.autoplan = true; // the community planner posts harvest, haul and cook orders
    let cid = w.found_community(TilePos::new(30, 30, 2));
    w.arrive_party(6, TilePos::new(30, 28, 2), Some(cid));
    for i in 0..6 {
        w.place_structure(
            StructureKind::Stockpile,
            TilePos::new(34 + i, 34, 2),
            Material::SOIL,
            false,
        );
    }
    w.place_structure(
        StructureKind::Hearth,
        TilePos::new(30, 26, 2),
        Material::STONE_BLOCK,
        true,
    );
    // Supply fuel for the harvest. The hearth must still be tended.
    w.drop_item(ItemKind::Log, 8, TilePos::new(30, 28, 2));
    w.communities[0].field_site = Some(TilePos::new(38, 28, 2));
    for y in 0..4 {
        for x in 0..6 {
            w.plants.push(Plant::new(
                TilePos::new(38 + x, 28 + y, 2),
                PlantKind::Grain,
                1.0,
                1,
            ));
        }
    }
    let mut cooked = 0;
    let mut harvested = 0;
    for _ in 0..TICKS_PER_DAY * 2 {
        w.step();
        for e in &w.last_events {
            match e.kind {
                hf_sim::events::EventKind::Cooked { .. } => cooked += 1,
                hf_sim::events::EventKind::Harvested { .. } => harvested += 1,
                _ => {}
            }
        }
    }
    assert!(harvested >= 6, "crops harvested: {harvested}");
    assert!(cooked >= 3, "meals cooked from the harvest: {cooked}");
    assert!(w.items.iter().any(|it| it.kind == ItemKind::Meal) || cooked > 0);
    assert!(ledger_ok(&w).is_empty(), "ledger drift {:?}", ledger_ok(&w));
}

#[test]
fn cook_turns_raw_meat_into_meals() {
    // Issue #91: the planner sent the cook for meat first, but the cooking itself only took
    // berries, roots and grain, so the meat was carried forever and no meal came of it.
    let mut w = meadow(35);
    let hearth = TilePos::new(30, 26, 2);
    w.place_structure(StructureKind::Hearth, hearth, Material::STONE_BLOCK, true);
    let cook = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    w.drop_item(ItemKind::RawMeat, 4, TilePos::new(32, 30, 2));
    for _ in 0..2 {
        post(&mut w, DesignationKind::Cook, hearth, vec![], 200);
    }
    let mut cooked = 0;
    for _ in 0..TICKS_PER_HOUR * 6 {
        // Fed, so the meat is for cooking, not for eating raw.
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == cook) {
            a.needs.hunger = 1.0;
        }
        w.step();
        cooked += w
            .last_events
            .iter()
            .filter(|e| matches!(e.kind, hf_sim::events::EventKind::Cooked { .. }))
            .count();
    }
    assert!(cooked >= 2, "meals cooked from meat: {cooked}");
    assert!(w.items.iter().any(|it| it.kind == ItemKind::Meal));
    let carried: u32 = w
        .items
        .iter()
        .filter(|it| it.kind == ItemKind::RawMeat && it.place == ItemPlace::Carried(cook))
        .map(|it| it.count)
        .sum();
    assert_eq!(carried, 0, "the cook is not left carrying meat");
    assert!(ledger_ok(&w).is_empty(), "ledger drift {:?}", ledger_ok(&w));
}

#[test]
fn contention_no_deadlock() {
    // 50 people, 5 log stacks, 30 wall sites: everyone competes for the same few logs.
    let mut w = meadow(32);
    for i in 0..50 {
        let p = TilePos::new(10 + (i % 25), 10 + (i / 25) * 2, 2);
        w.spawn_agent(Species::Person, p);
    }
    for i in 0..5 {
        w.drop_item(ItemKind::Log, 6, TilePos::new(20 + i * 2, 20, 2));
    }
    for i in 0..30 {
        post(
            &mut w,
            DesignationKind::BuildWall(Material::WOOD),
            TilePos::new(10 + i, 40, 2),
            vec![(ItemKind::Log, 1)],
            20 * 20,
        );
    }
    // Make sure everyone knows about the logs (they are in sight anyway).
    w.run(TICKS_PER_HOUR * 6);
    let built = w.designations.iter().filter(|d| d.done).count()
        + (10..40)
            .filter(|x| w.grid.get(TilePos::new(*x, 40, 2)).is_solid())
            .count();
    assert!(built >= 20, "most walls get built from 30 logs: {built}");
    let stalled = w
        .agents
        .iter()
        .filter(|a| {
            matches!(a.activity, Activity::Working { .. }) && a.activity_ticks > 20 * 60 * 2
        })
        .count();
    assert_eq!(stalled, 0, "nobody stuck in a plan for two hours");
    // No lease is held by someone who is not working.
    for (k, l) in &w.reservations.leases {
        let a = w.agents.iter().find(|a| a.id == l.holder).unwrap();
        assert!(
            matches!(a.activity, Activity::Working { .. }),
            "{:?} held by idle {}",
            k,
            a.name
        );
    }
    assert!(ledger_ok(&w).is_empty(), "ledger drift {:?}", ledger_ok(&w));
}

#[test]
fn lease_expiry_sweep() {
    let mut w = meadow(33);
    let id = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    let did = post(
        &mut w,
        DesignationKind::Chop,
        TilePos::new(40, 40, 2),
        vec![],
        100,
    );
    // A stale lease from a phantom holder expires and is swept.
    let phantom = hf_sim::ids::AgentId(999);
    assert!(w
        .reservations
        .acquire_all(phantom, &[ResKey::Designation(did)], w.tick() + 100));
    w.run(200);
    assert!(
        w.reservations.holder(ResKey::Designation(did)) != Some(phantom),
        "phantom lease swept"
    );
    assert!(w.reservations.expired_total >= 1);
    let _ = id;
}

#[test]
fn interrupted_plan_releases_and_keeps_items() {
    let mut w = meadow(34);
    let id = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    let idx = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[idx].needs.hunger = 1.0;
    w.agents[idx].needs.rest = 1.0;
    w.drop_item(ItemKind::Log, 3, TilePos::new(32, 30, 2));
    post(
        &mut w,
        DesignationKind::BuildWall(Material::WOOD),
        TilePos::new(45, 30, 2),
        vec![(ItemKind::Log, 1)],
        20 * 20,
    );
    // Let them pick the log up and start walking.
    let mut carrying_seen = false;
    for _ in 0..20 * 60 {
        w.step();
        if w.items.iter().any(|it| it.place == ItemPlace::Carried(id)) {
            carrying_seen = true;
            break;
        }
    }
    assert!(carrying_seen, "picked up a log");
    // Wall off the site so the path breaks.
    for y in 25..36 {
        w.grid.set(
            TilePos::new(40, y, 2),
            hf_sim::world::Tile::solid(Material::STONE_BLOCK),
        );
    }
    w.run(20 * 60 * 2);
    assert!(
        w.reservations.held_by(id).is_empty()
            || matches!(w.agents[idx].activity, Activity::Working { .. }),
        "no leases held after aborting"
    );
    let logs: u32 = w
        .items
        .iter()
        .filter(|it| it.kind == ItemKind::Log)
        .map(|it| it.count)
        .sum();
    let delivered: u32 = w
        .designations
        .iter()
        .flat_map(|d| d.requirements.iter())
        .map(|r| r.delivered)
        .sum();
    // A wall that stands used its log (C62, #162: a finished order keeps no delivered count).
    let built = (w.grid.get(TilePos::new(45, 30, 2)).shape == hf_sim::world::Shape::Wall) as u32;
    assert_eq!(
        logs + delivered + built,
        3,
        "no log vanished when the plan was abandoned (live {logs}, delivered {delivered}, built {built})"
    );
    assert!(ledger_ok(&w).is_empty(), "ledger drift {:?}", ledger_ok(&w));
}

#[test]
fn target_vanishes_recovers() {
    let mut w = meadow(35);
    let id = w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    let idx = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[idx].needs.hunger = 1.0;
    w.agents[idx].needs.rest = 1.0;
    let tree = TilePos::new(44, 30, 2);
    w.plants.push(Plant::new(tree, PlantKind::Tree, 1.0, 1));
    post(&mut w, DesignationKind::Chop, tree, vec![], 25 * 20);
    for _ in 0..200 {
        w.step();
        if matches!(w.agents[idx].activity, Activity::Working { .. }) {
            break;
        }
    }
    assert!(
        matches!(w.agents[idx].activity, Activity::Working { .. }),
        "went to fell the tree"
    );
    // The tree is gone before they arrive.
    w.plants.retain(|p| p.pos != tree);
    w.run(20 * 60 * 2);
    assert!(
        !matches!(w.agents[idx].activity, Activity::Working { .. })
            || w.agents[idx].activity_ticks < 20 * 60,
        "did not stay stuck on a vanished tree"
    );
    assert!(
        w.reservations.held_by(id).is_empty() || !matches!(w.agents[idx].activity, Activity::Idle)
    );
}

#[test]
fn ledger_zero_drift_default_world() {
    let mut w = World::generate(5, GenParams::default());
    w.found_party(8);
    w.run(TICKS_PER_DAY * 3);
    let drift = ledger_ok(&w);
    assert!(drift.is_empty(), "ledger drift after three days: {drift:?}");
}

#[test]
fn a_busy_or_unplannable_cook_order_is_a_wait() {
    use hf_sim::{
        mind::{Known, Stay},
        systems::{act, decide},
        view::day_shape::DayShape,
    };
    // Same cook, supply and job. Change only the lease or the knowledge of the meat.
    for reason in [None, Some("work busy"), Some("work not planned")] {
        let mut w = meadow(1534);
        let ids = w.found_party(2);
        w.designations.clear();
        w.items.retain(|it| !it.kind.is_food());
        let cook = ids[0];
        let i = w.agents.iter().position(|a| a.id == cook).unwrap();
        let at = TilePos::new(30, 30, 2);
        let hearth = at.offset(0, -2, 0);
        w.place_structure(StructureKind::Hearth, hearth, Material::STONE_BLOCK, true);
        let station = ResKey::Station(w.structures.last().unwrap().id);
        let raw = at.offset(-1, 0, 0);
        w.drop_item(ItemKind::RawMeat, 1, raw);
        let item = w.items.last().unwrap().id;
        let did = post(&mut w, DesignationKind::Cook, hearth, vec![], 200);
        let now = w.tick();
        let a = &mut w.agents[i];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Idle;
        a.idle_ticks = 0;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        if reason != Some("work not planned") {
            a.knowledge
                .note(Known::Item(item), raw, now, ItemKind::RawMeat as u16);
        }
        let other = w.agents.iter_mut().find(|a| a.id == ids[1]).unwrap();
        other.activity = Activity::Loitering { ticks_left: 500 };
        if reason == Some("work busy") {
            assert!(w.reservations.acquire_all(ids[1], &[station], now + 500));
        }
        w.ensure_nav();
        assert_eq!(
            decide::takeable(&w, i),
            if reason.is_none() { vec![did] } else { vec![] }
        );
        decide::step(&mut w);
        let Some(reason) = reason else {
            assert!(
                matches!(&w.agents[i].activity, Activity::Working { plan } if plan.designation == did),
                "{:?}",
                w.agents[i].activity
            );
            assert_eq!(w.reservations.holder(station), Some(cook));
            continue;
        };
        let busy = reason == "work busy";
        assert_eq!(w.reservations.holder(station), busy.then_some(ids[1]));
        assert!(w.reservations.held_by(cook).is_empty());
        assert_eq!(w.designations[0].failures, u32::from(!busy));
        assert_eq!(
            w.agents[i].work_cooldowns.get(&did.0),
            Some(&(now + TICKS_PER_HOUR / 4))
        );
        assert_eq!(
            w.agents[i].activity,
            Activity::Staying {
                why: Stay::Waiting,
                ticks_left: 40
            },
            "{reason}"
        );
        let mut day = DayShape::new();
        day.observe_failure(cook, reason);
        for _ in 0..40 {
            act::step(&mut w);
            day.observe_tick(&w);
            w.meta.tick += 1;
        }
        assert_eq!(w.agents[i].activity, Activity::Idle);
        let report = day.report();
        let ticks =
            |name| (report.after_failure(reason, name) * TICKS_PER_HOUR as f64).round() as u32;
        assert_eq!(
            (
                ticks("waiting"),
                ticks("idle"),
                ticks("loitering"),
                ticks("blocked")
            ),
            (39, 1, 0, 0)
        );
    }
}

#[test]
fn takeable_matches_the_work_loop() {
    use hf_sim::ids::{AgentId, CommunityId};
    use hf_sim::systems::decide;

    let mut w = meadow(432);
    w.meta.tick += 30 * TICKS_PER_DAY;
    let worker = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == worker).unwrap();
    w.designations.clear();
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    let a = &mut w.agents[i];
    a.needs.hunger = 0.95;
    a.needs.rest = 0.9;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.dispositions.as_mut().unwrap().industry = 1.0;
    w.ensure_nav();
    let ids: Vec<_> = (0..5)
        .map(|k| {
            let pos = TilePos::new(31 + k, 30, 2);
            w.plants
                .push(Plant::new(pos, PlantKind::Tree, 1.0, k as u32));
            post(&mut w, DesignationKind::Chop, pos, vec![], 100)
        })
        .collect();
    let until = w.tick() + TICKS_PER_HOUR;
    assert!(w
        .reservations
        .acquire_all(AgentId(999), &[ResKey::Designation(ids[0])], until));
    w.designations[1].community = Some(CommunityId(999));
    w.agents[i].work_cooldowns.insert(ids[2].0, until);
    let before = hf_sim::digest::digest(&w);
    assert_eq!(decide::takeable(&w, i), ids[3..]);
    assert_eq!(hf_sim::digest::digest(&w), before);
    // A free designation can still need a leased plant, or have no
    // reachable work tile even beside the target.
    let mut busy = w.clone();
    let site = busy.designations[4].pos;
    assert!(busy
        .reservations
        .acquire_all(AgentId(999), &[ResKey::Plant(site)], until));
    assert_eq!(decide::takeable(&busy, i), [ids[3]]);
    let mut sealed = w.clone();
    for x in -2i32..=2 {
        for y in -2i32..=2 {
            if x.abs().max(y.abs()) == 2 {
                sealed.grid.set(
                    site.offset(x, y, 0),
                    hf_sim::world::Tile::solid(Material::STONE_BLOCK),
                );
            }
        }
    }
    sealed.rebuild_caches();
    sealed.ensure_nav();
    assert!(!decide::takeable(&sealed, i).contains(&ids[4]));
    for keep in [3, 4] {
        let mut arm = w.clone();
        arm.designations[7 - keep].done = true;
        assert_eq!(decide::takeable(&arm, i), [ids[keep]]);
        decide::step(&mut arm);
        assert!(
            matches!(&arm.agents[i].activity,Activity::Working{plan} if plan.designation==ids[keep]),
            "{:?}",
            arm.agents[i].activity
        );
    }
    // The hourly open-order count still sees this job, even after its last
    // required material disappears. It should no longer reach the scorer.
    w.designations[3].requirements.push(Requirement {
        kind: ItemKind::Log,
        needed: 1,
        delivered: 0,
        material: Material::AIR,
        want: None,
        quality: 0.0,
        lots: vec![],
    });
    assert_eq!(decide::takeable(&w, i), [ids[4]]);
}

#[test]
fn a_seedling_nettle_is_not_cut_for_fibre() {
    // #1923: a wild fibre plant cut at any growth paid its full yield. A seedling is left
    // standing and pays nothing; a grown nettle beside it is cut as before.
    let mut w = meadow(61);
    let (seedling, grown) = (TilePos::new(32, 30, 2), TilePos::new(28, 30, 2));
    w.plants
        .push(Plant::new(seedling, PlantKind::Nettle, 0.01, 1));
    w.plants.push(Plant::new(grown, PlantKind::Nettle, 1.0, 2));
    w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
    post(&mut w, DesignationKind::Harvest, seedling, vec![], 3);
    post(&mut w, DesignationKind::Harvest, grown, vec![], 3);
    let mut cut = 0;
    for _ in 0..TICKS_PER_HOUR * 6 {
        for a in w.agents.iter_mut().filter(|a| a.species == Species::Person) {
            a.needs.hunger = 1.0;
        }
        w.step();
        cut += w
            .last_events
            .iter()
            .filter(|e| matches!(e.kind, hf_sim::events::EventKind::Harvested { .. }))
            .count();
    }
    assert_eq!(cut, 1, "only the grown nettle is cut");
    assert!(
        w.plants.iter().any(|p| p.pos == seedling && p.alive),
        "the seedling still stands"
    );
}
