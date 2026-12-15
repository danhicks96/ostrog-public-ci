//! #1333. Hold the stance dry. Change only the station, even on the last work tick.
use hf_sim::{
    agents::Species,
    digest::digest,
    events::EventKind,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::{knowledge::Known, Activity},
    structures::StructureKind,
    systems::{settlement, work},
    view::{block, waiting},
    work::{planner, DesignationKind, Step},
    world::{gen::GenParams, Material, TileFlags},
    World,
};

const FIRE: TilePos = TilePos::new(30, 30, 2);
const STAND: TilePos = TilePos::new(30, 31, 2);

fn kitchen() -> World {
    let mut w = World::generate(1333, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.tick = hf_sim::time::TICKS_PER_HOUR * 8 + 1;
    w.place_structure(StructureKind::Hearth, FIRE, Material::STONE_BLOCK, true);
    let who = w.spawn_agent(Species::Person, STAND);
    w.spawn_agent(Species::Person, STAND.offset(1, 0, 0));
    let cid = w.found_community(STAND);
    for person in &mut w.agents {
        person.community = Some(cid);
        w.communities[0].members.push(person.id);
    }
    let raw = w.create_item(ItemKind::RawMeat, 2, ItemPlace::Ground(STAND), 0.6, "test");
    w.agents[0].knowledge.note(
        Known::Item(raw),
        STAND,
        w.meta.tick,
        ItemKind::RawMeat as u16,
    );
    let mut d = settlement::make(&mut w, DesignationKind::Cook, FIRE, 7);
    d.work_left = 1;
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    assert_eq!(who, w.agents[0].id);
    w
}

fn wet(w: &mut World, p: TilePos, full: bool) {
    let mut t = w.grid.get(p);
    t.flags.0 |= TileFlags::WATER;
    if full {
        t.flags.0 |= TileFlags::FULL;
    }
    w.grid.set(p, t);
    w.ensure_nav();
    assert!(w.grid.walkable(STAND) && !w.grid.get(STAND).is_water());
}

fn plan(w: &World) -> Option<planner::Planned> {
    planner::plan_for(w, w.agents[0].id, &w.designations[0])
}

fn ready_to_finish(w: &mut World) {
    let who = w.agents[0].id;
    let mut job = plan(w).expect("admit dry kitchen");
    // Fix the same legal dry stance in each run. Use real pickup, splitting and leases.
    for step in &mut job.plan.steps {
        if let Step::GoTo { to, .. } = step {
            *to = STAND;
        }
    }
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + job.estimate as u64));
    w.agents[0].activity = Activity::Working { plan: job.plan };
    for _ in 0..3 {
        assert!(!work::run(w, 0));
        w.meta.tick += 1;
    }
    assert!(
        matches!(&w.agents[0].activity,Activity::Working{plan} if matches!(plan.current(),Some(Step::Work{..})))
    );
    assert_eq!(w.agents[0].pos, STAND);
}

fn finish(w: &mut World, cooked: bool) {
    let who = w.agents[0].id;
    let input = w
        .items
        .iter()
        .find(|it| it.place == ItemPlace::Carried(who))
        .unwrap()
        .id;
    let hunger = w.agents[0].needs.hunger;
    work::run(w, 0);
    w.last_events = w.events.drain();
    hf_sim::justice::observe(w);
    let events = &w.last_events;
    let meals = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Cooked { .. }))
        .count();
    eprintln!(
        "tick={} station={} at={} full={} active={} usable={} stance={} order={} done={} meals={} inventory={:?}",
        w.meta.tick,
        w.structures[0].id.0,
        FIRE,
        w.grid.over_head(FIRE),
        w.structures[0].active,
        w.structures[0].active_on(&w.grid),
        w.agents[0].pos,
        w.designations[0].id.0,
        w.designations[0].done,
        meals,
        w.items
            .iter()
            .map(|it| (it.id, it.kind, it.count, it.place))
            .collect::<Vec<_>>()
    );
    assert_eq!(meals, usize::from(cooked));
    // A real observer can give provision credit only for food that was made.
    assert_eq!(
        w.agents[1]
            .repute
            .iter()
            .any(|entry| entry.0 == who && entry.1 == hf_sim::justice::Domain::Provision as u8),
        cooked
    );
    assert_eq!(w.designations[0].done, cooked);
    assert!(w.reservations.held_by(who).is_empty());
    let counts = hf_sim::economy::live_counts(&w.items);
    assert_eq!(counts.get("Meal").copied().unwrap_or(0), i64::from(cooked));
    assert_eq!(counts["RawMeat"], 2 - i64::from(cooked));
    assert_eq!(w.ledger.expected(), counts);
    assert_eq!(w.agents[0].needs.hunger, hunger);
    assert_eq!(
        block::inspect(w, STAND)
            .items
            .iter()
            .any(|row| row.to_lowercase().contains("meal")),
        cooked
    );
    if !cooked {
        assert_eq!(w.designations[0].work_left, 1);
        assert!(w
            .items
            .iter()
            .any(|it| it.id == input && it.place == ItemPlace::Carried(who) && it.count == 1));
        assert!(events.iter().any(
            |e| matches!(&e.kind,EventKind::PlanFailed{reason,..} if reason.contains("hearth"))
        ));
    }
}

#[test]
fn dry_and_nearby_ponding_each_make_one_meal() {
    for pond in [false, true] {
        let mut w = kitchen();
        if pond {
            wet(&mut w, FIRE.offset(1, 0, 0), false);
        }
        ready_to_finish(&mut w);
        finish(&mut w, true);
    }
}

#[test]
fn submerged_hearth_blocks_admission_and_explains_why() {
    let mut w = kitchen();
    let dry = w.grid.get(FIRE);
    wet(&mut w, FIRE, true);
    assert!(plan(&w).is_none());
    assert!(waiting::reason(&w, &w.designations[0]).contains("under water"));
    assert!(block::inspect(&w, FIRE)
        .structures
        .iter()
        .any(|s| s.contains("under water")));
    assert!(w.reservations.holders().is_empty());
    w.grid.set(FIRE, dry);
    w.structures[0].active = false;
    assert!(plan(&w).is_none());
    w.structures[0].active = true;
    ready_to_finish(&mut w);
    finish(&mut w, true);
}

#[test]
fn final_tick_flood_with_and_without_reload() {
    let mut w = kitchen();
    ready_to_finish(&mut w);
    wet(&mut w, FIRE, true);
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("cook.hfsave");
    let mut history = hf_sim::chronicle::Chronicle::working().unwrap();
    hf_sim::save::write(&w, &mut history, &slot).unwrap();
    let (mut copy, _) = hf_sim::save::read(&slot).unwrap();
    assert_eq!(digest(&w), digest(&copy));
    finish(&mut w, false);
    hf_sim::debuglog::configure_recorder(dir.path().join("capture"), vec![]).unwrap();
    let view = block::inspect(&copy, FIRE);
    assert!(view.structures.iter().any(|s| s.contains("under water")));
    finish(&mut copy, false);
    hf_sim::debuglog::disable();
    let trace = std::fs::read_to_string(dir.path().join("capture/trace-0000000000.jsonl")).unwrap();
    assert!(trace.lines().any(|s| {
        let row: serde_json::Value = serde_json::from_str(s).unwrap();
        row["t"] == "work"
            && row["tick"] == w.meta.tick
            && row["order"] == w.designations[0].id.0
            && row["agent"] == w.agents[0].id.0
            && row["state"] == "failed"
            && row["reason"] == "the hearth is under water"
    }));
    assert_eq!(digest(&w), digest(&copy));
}

#[test]
fn cold_or_replaced_station_cannot_finish_the_old_job() {
    for replaced in [false, true] {
        let mut w = kitchen();
        ready_to_finish(&mut w);
        if replaced {
            w.structures.clear();
            w.place_structure(StructureKind::Hearth, FIRE, Material::STONE_BLOCK, true);
        } else {
            w.structures[0].active = false;
        }
        finish(&mut w, false);
    }
}

#[test]
fn orders_stranded_by_water_do_not_starve_a_second_dry_hearth() {
    let mut w = kitchen();
    wet(&mut w, FIRE, true);
    let other = FIRE.offset(3, 0, 0);
    w.place_structure(StructureKind::Hearth, other, Material::STONE_BLOCK, true);
    let cid = w.agents[0].community;
    let mut second = settlement::make(&mut w, DesignationKind::Cook, FIRE, 7);
    second.community = cid;
    w.designations[0].community = cid;
    w.designations.push(second);
    w.drop_item(ItemKind::RawMeat, 5, STAND);
    w.meta.autoplan = true;
    w.meta.tick += hf_sim::time::TICKS_PER_HOUR - 1;
    settlement::step(&mut w);
    assert!(w
        .designations
        .iter()
        .any(|d| d.kind == DesignationKind::Cook && d.pos == other));
}

#[test]
fn stacked_water_counts_only_when_it_reaches_the_fire() {
    let mut w = kitchen();
    // Only underground lights are retained in the simulation light cache.
    w.grid.set(
        FIRE.offset(0, 0, 2),
        hf_sim::world::Tile {
            material: Material::GRANITE,
            shape: hf_sim::world::Shape::Wall,
            flags: TileFlags::NONE,
        },
    );
    wet(&mut w, FIRE.offset(0, 0, 1), false);
    assert!(plan(&w).is_some());
    hf_sim::underground::rebuild_lights(&mut w);
    assert!(w.lights.iter().any(|(p, _, fire)| *p == FIRE && *fire));
    wet(&mut w, FIRE, false);
    assert!(w.grid.over_head(FIRE));
    assert!(plan(&w).is_none());
    hf_sim::underground::rebuild_lights(&mut w);
    assert!(!w.lights.iter().any(|(p, _, fire)| *p == FIRE && *fire));
}

#[test]
fn food_lost_between_pickup_and_work_cannot_earn_success() {
    let mut w = kitchen();
    ready_to_finish(&mut w);
    let who = w.agents[0].id;
    let input = w
        .items
        .iter()
        .find(|it| it.place == ItemPlace::Carried(who))
        .unwrap()
        .id;
    assert!(w.consume_item(input, 1, "spoiled"));
    assert!(work::run(&mut w, 0));
    assert!(!w.designations[0].done);
    assert!(w.reservations.held_by(who).is_empty());
    assert!(!w
        .events
        .drain()
        .iter()
        .any(|e| matches!(e.kind, EventKind::Cooked { .. })));
    assert!(!w.items.iter().any(|it| it.kind == ItemKind::Meal));
}

#[test]
fn a_rising_river_can_reach_the_hearth_before_the_cook() {
    use hf_sim::{
        floods,
        world::{Shape, Tile},
    };
    let mut w = kitchen();
    for y in 28..=29 {
        for x in 3..60 {
            w.grid.set(
                TilePos::new(x, y, 2),
                Tile {
                    shape: Shape::Floor,
                    material: Material::WATER,
                    flags: TileFlags(TileFlags::WATER),
                },
            );
        }
    }
    w.rebuild_caches();
    floods::survey(&mut w);
    w.ensure_nav();
    ready_to_finish(&mut w);
    // Stage the upstream level. Let the real flood choose the affected cells.
    let river = w
        .waters
        .bodies
        .iter_mut()
        .find(|b| b.tiles.contains(&FIRE.offset(0, -1, 0)))
        .unwrap();
    river.stage = floods::SPATE + 0.5;
    floods::hour(&mut w);
    assert!(w.flooded.contains(&FIRE) && w.grid.over_head(FIRE));
    assert!(!w.grid.get(STAND).is_water());
    finish(&mut w, false);
}

#[test]
fn loss_of_the_chosen_split_does_not_spend_another_food() {
    for spare in [ItemKind::Berries, ItemKind::RawMeat] {
        let mut w = kitchen();
        let who = w.agents[0].id;
        let other = w.create_lone_item(spare, 1, ItemPlace::Carried(who), 0.8, "test");
        ready_to_finish(&mut w);
        let selected = w
            .items
            .iter()
            .find(|it| it.place == ItemPlace::Carried(who) && it.id != other)
            .unwrap()
            .id;
        assert!(w.consume_item(selected, 1, "spoiled"));
        work::run(&mut w, 0);
        assert!(!w.designations[0].done);
        assert!(w.items.iter().any(|it| it.id == other && it.count == 1));
        assert!(!w.items.iter().any(|it| it.kind == ItemKind::Meal));
        assert!(w.reservations.held_by(who).is_empty());
    }
}

#[test]
fn a_carried_split_still_cooks_after_the_source_stack_is_lost_and_the_world_reloads() {
    let mut w = kitchen();
    let who = w.agents[0].id;
    let other = w.create_lone_item(ItemKind::Berries, 1, ItemPlace::Carried(who), 0.6, "test");
    let source = w.items[0].id;
    ready_to_finish(&mut w);
    assert!(w.consume_item(source, 1, "lost"));
    let mut restored = hf_sim::save::decode(
        &hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap(),
    )
    .unwrap()
    .restore();
    work::run(&mut restored, 0);
    assert!(restored.designations[0].done);
    assert!(restored
        .items
        .iter()
        .any(|it| it.id == other && it.count == 1));
    assert!(restored.items.iter().any(|it| it.kind == ItemKind::Meal
        && it.material == hf_sim::world::material::food_of(ItemKind::RawMeat)));
}

#[test]
fn an_older_split_plan_with_only_the_source_id_keeps_the_food_and_releases_the_order() {
    let mut w = kitchen();
    let who = w.agents[0].id;
    let source = w.items[0].id;
    ready_to_finish(&mut w);
    // A pre-change save still points at the stack left on the ground.
    let Activity::Working { plan } = &mut w.agents[0].activity else {
        unreachable!()
    };
    plan.steps[1] = Step::PickUp {
        item: source,
        count: 1,
    };
    let before = hf_sim::economy::live_counts(&w.items);
    assert!(work::run(&mut w, 0));
    assert_eq!(before, hf_sim::economy::live_counts(&w.items));
    assert!(w.reservations.held_by(who).is_empty());
    assert!(!w.designations[0].done);
}

#[test]
fn an_unusable_fire_cannot_outscore_a_dry_kitchen() {
    let mut w = kitchen();
    let other = STAND.offset(5, 0, 0);
    w.place_structure(StructureKind::Hearth, other, Material::STONE_BLOCK, true);
    let who = w.agents[0].id;
    w.designations[0].owner = Some(who);
    w.designations[0].priority = 10;
    let mut dry = settlement::make(&mut w, DesignationKind::Cook, other, 7);
    dry.owner = Some(who);
    let dry_id = dry.id;
    w.designations.push(dry);
    wet(&mut w, FIRE, true);
    w.rebuild_caches();
    w.ensure_nav();
    for policy in [
        hf_sim::policy::DecisionPolicy::baseline(),
        hf_sim::policy::DecisionPolicy::v3(),
        hf_sim::policy::DecisionPolicy::enhanced(),
    ] {
        let mut sim = w.clone();
        sim.policy = policy;
        sim.ensure_nav();
        let a = &mut sim.agents[0];
        a.needs.hunger = 1.;
        a.needs.thirst = 1.;
        a.needs.rest = 1.;
        a.needs.social = 1.;
        a.needs.warmth = 1.;
        sim.trace_why(Some(who));
        assert!(planner::plan_for(&sim, who, &sim.designations[1]).is_some());
        for _ in 0..50 {
            hf_sim::systems::decide::step(&mut sim);
            if sim.why.as_ref().unwrap().latest().is_some() {
                break;
            }
            sim.meta.tick += 1;
        }
        let cycle = sim.why.as_ref().unwrap().latest().unwrap();
        assert!(
            !cycle
                .options
                .iter()
                .any(|o| o.work_site == Some(FIRE) && o.chosen),
            "a flooded station won the decision"
        );
        assert!(
            cycle
                .options
                .iter()
                .any(|o| o.work_site == Some(other) && o.chosen),
            "{:?}",
            cycle
                .options
                .iter()
                .map(|o| (&o.what, o.work_site, o.rejected, o.score))
                .collect::<Vec<_>>()
        );
        assert!(
            matches!(&sim.agents[0].activity,Activity::Working{plan} if plan.designation==dry_id)
        );
        assert_eq!(sim.designations[0].failures, 0);
    }
}
