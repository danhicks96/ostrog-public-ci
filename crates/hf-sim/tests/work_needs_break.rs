//! A safe break from ordinary work keeps its progress and releases its leases.

use hf_sim::floods::{self, TAG_WATER_FRESH};
use hf_sim::ids::{AgentId, ItemId, StructureId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::{knowledge::Known, Activity};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::structures::StructureKind;
use hf_sim::systems::{act, decide, movement};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::{
    recipes, Designation, DesignationId, DesignationKind, Plan, Requirement, ResKey, Step,
};
use hf_sim::world::{gen::GenParams, Material, Shape, Tile, TileFlags};
use hf_sim::World;

struct Fixture {
    world: World,
    i: usize,
    who: AgentId,
    task: DesignationId,
    station: StructureId,
    food: ItemId,
    water: TilePos,
}

fn at_work() -> Fixture {
    let mut w = World::generate(9391, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.autoplan = false;
    w.rebuild_caches();
    let who = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    let pos = w.agents[i].pos;
    let tick = TICKS_PER_HOUR * 9 + u64::from(who.0 % decide::RETHINK_TICKS);
    w.meta.tick = tick;
    let water = pos.offset(0, -4, 0);
    w.grid.set(
        water,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
    w.rebuild_caches();
    floods::survey(&mut w);
    w.weather.temperature_c = 15.0;
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    let food_pos = pos.offset(3, 0, 0);
    let food = w.create_item(
        ItemKind::Meal,
        3,
        ItemPlace::Ground(food_pos),
        0.6,
        "work break fixture",
    );
    w.place_structure(StructureKind::Workbench, pos, Material::WOOD, false);
    let station = w
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::Workbench)
        .unwrap()
        .id;
    let task = w.alloc_designation_id();
    w.designations.push(Designation {
        id: task,
        kind: DesignationKind::Craft(recipes::LEATHER),
        pos,
        requirements: vec![Requirement {
            kind: ItemKind::Hide,
            needed: 1,
            lots: Vec::new(),
            delivered: 1,
            material: Material::AIR,
            want: None,
            quality: 0.6,
        }],
        work_left: 3000,
        work_total: 4800,
        max_workers: 1,
        priority: 7,
        created: tick,
        failures: 0,
        done: false,
        community: w.agents[i].community,
        owner: None,
    });
    assert!(w.reservations.acquire_all(
        who,
        &[ResKey::Designation(task), ResKey::Station(station)],
        tick + 600
    ));
    w.ensure_nav();
    let a = &mut w.agents[i];
    a.activity = Activity::Working {
        plan: Plan {
            designation: task,
            steps: vec![Step::Work {
                designation: task,
                station: Some(station),
            }],
            cursor: 0,
            label: "making leather".into(),
        },
    };
    a.activity_ticks = 1500;
    a.needs.hunger = 0.05;
    a.needs.thirst = 1.0;
    a.needs.rest = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.knowledge
        .note(Known::Item(food), food_pos, tick, ItemKind::Meal as u16);
    a.knowledge
        .note(Known::Water(water), water, tick, TAG_WATER_FRESH);
    Fixture {
        world: w,
        i,
        who,
        task,
        station,
        food,
        water,
    }
}

fn still_working(f: &Fixture) {
    assert!(matches!(
        f.world.agents[f.i].activity,
        Activity::Working { .. }
    ));
    assert_eq!(
        f.world.reservations.holder(ResKey::Designation(f.task)),
        Some(f.who)
    );
    assert_eq!(
        f.world.reservations.holder(ResKey::Station(f.station)),
        Some(f.who)
    );
}

fn progress_and_leases(f: &Fixture) {
    assert_eq!(
        f.world.reservations.holder(ResKey::Designation(f.task)),
        None
    );
    assert_eq!(
        f.world.reservations.holder(ResKey::Station(f.station)),
        None
    );
    let d = f
        .world
        .designations
        .iter()
        .find(|d| d.id == f.task)
        .unwrap();
    assert_eq!(d.work_left, 3000);
    assert_eq!(d.requirements[0].delivered, 1);
    assert_eq!(d.failures, 0);
    assert!(!d.done);
}

#[test]
fn a_hungry_worker_takes_a_known_meal_and_releases_the_partly_finished_job() {
    let mut f = at_work();
    decide::step(&mut f.world);
    assert!(
        matches!(&f.world.agents[f.i].activity, Activity::Going {then, ..}
        if matches!(**then,Activity::Eating { item,.. } if item==f.food)),
        "{:?}",
        f.world.agents[f.i].activity
    );
    progress_and_leases(&f);
    let before = f.world.agents[f.i].needs.hunger;
    for _ in 0..750 {
        f.world.meta.tick += 1;
        movement::step(&mut f.world);
        act::step(&mut f.world);
    }
    assert!(f.world.agents[f.i].needs.hunger > before);
    progress_and_leases(&f);
}

#[test]
fn a_parched_worker_takes_a_break_for_the_selected_source() {
    let mut f = at_work();
    f.world.agents[f.i].needs.hunger = 1.0;
    f.world.agents[f.i].needs.thirst = 0.07;
    decide::step(&mut f.world);
    assert!(
        matches!(&f.world.agents[f.i].activity, Activity::Going {then, ..}
        if matches!(**then,Activity::Drinking {source: Some(source),..} if source==hf_sim::water::DrinkSource::OpenWater(f.water))),
        "{:?}",
        f.world.agents[f.i].activity
    );
    progress_and_leases(&f);
}

#[test]
fn a_break_does_not_wait_for_the_next_regular_rethink_interval() {
    let mut f = at_work();
    // Two game minutes after the normal 200-tick check. A real tanning replay
    // fell from the critical line to starvation before that longer interval.
    f.world.meta.tick += 2 * hf_sim::time::TICKS_PER_MINUTE;
    f.world.agents[f.i].needs.hunger = 0.075;
    decide::step(&mut f.world);
    assert!(
        matches!(&f.world.agents[f.i].activity, Activity::Going {then, ..}
        if matches!(**then,Activity::Eating { item,.. } if item==f.food))
    );
    progress_and_leases(&f);
}

#[test]
fn emergency_work_or_no_known_food_or_no_urgent_need_keeps_the_work() {
    let mut unknown = at_work();
    unknown.world.agents[unknown.i]
        .knowledge
        .forget(Known::Item(unknown.food));
    decide::step(&mut unknown.world);
    still_working(&unknown);

    let mut picked_bare = at_work();
    let at = picked_bare.world.agents[picked_bare.i].pos.offset(2, 0, 0);
    let tick = picked_bare.world.tick();
    picked_bare.world.agents[picked_bare.i]
        .knowledge
        .forget(Known::Item(picked_bare.food));
    picked_bare
        .world
        .plants
        .push(Plant::new(at, PlantKind::BerryBush, 0.1, 0));
    picked_bare.world.agents[picked_bare.i]
        .knowledge
        .note(Known::FoodPlant(at), at, tick, 0);
    decide::step(&mut picked_bare.world);
    still_working(&picked_bare);

    let mut emergency = at_work();
    emergency.world.designations[0].kind = DesignationKind::Douse;
    decide::step(&mut emergency.world);
    still_working(&emergency);

    let mut ordinary = at_work();
    ordinary.world.agents[ordinary.i].needs.hunger = 0.46;
    decide::step(&mut ordinary.world);
    still_working(&ordinary);
}

#[test]
fn a_hungry_worker_sets_down_materials_even_if_they_decline_a_cry() {
    let mut f = at_work();
    let worker = f.world.agents[f.i].id;
    let pos = f.world.agents[f.i].pos;
    let at = pos.offset(4, 1, 0);
    let who = f.world.spawn_agent(hf_sim::agents::Species::Person, at);
    f.world.agents[f.i].heard_cry = Some(hf_sim::agents::HeardCry {
        who,
        at,
        tick: f.world.tick(),
        pull: 0.05,
    });
    let stone = f.world.create_item(
        ItemKind::StoneBlock,
        1,
        ItemPlace::Carried(worker),
        0.5,
        "test",
    );
    decide::step(&mut f.world);
    assert!(
        matches!(&f.world.agents[f.i].activity, Activity::Going {then, ..}
        if matches!(**then,Activity::Eating { item,.. } if item==f.food)),
        "{:?}",
        f.world.agents[f.i].activity
    );
    let place = f
        .world
        .items
        .iter()
        .find(|it| it.id == stone)
        .unwrap()
        .place;
    assert_eq!(place, ItemPlace::Ground(pos));
    progress_and_leases(&f);
}
