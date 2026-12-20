//! OST-872. A staged sow order still has to use a real unit of the crop.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemPlace,
    mind::{Activity, Known},
    plants::Gives,
    systems::{movement, plants, settlement, work},
    work::{planner, DesignationKind},
    world::gen::GenParams,
    World,
};
#[derive(Clone, Copy, PartialEq)]
enum Condition {
    Normal,
    Occupied,
    Unknown,
    Reserved,
    Lost,
}
fn field(units: u32, condition: Condition) -> (bool, u32) {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let at = home.offset(4, 0, 0);
    let who = w.spawn_agent(Species::Person, home);
    w.meta.tick = 9601;
    let crop = plants::crop_for(&w, at);
    let Gives::Crop(kind, _) = crop.lore().gives else {
        panic!("expected a food crop")
    };
    if units > 0 {
        let id = w.create_item(kind, units, ItemPlace::Ground(home), 0.6, "seed lot");
        if condition == Condition::Reserved {
            assert!(w.reservations.acquire_all(
                hf_sim::ids::AgentId(99),
                &[hf_sim::work::ResKey::Item(id)],
                w.meta.tick + 2000
            ));
        }
        if condition != Condition::Unknown {
            w.agents[0]
                .knowledge
                .note(Known::Item(id), home, w.meta.tick, kind as u16);
        }
    }
    let d = settlement::make(&mut w, DesignationKind::Sow, at, 3);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    if let Some(job) = planner::plan_for(&w, who, &w.designations[0]) {
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.meta.tick + 2000));
        w.agents[0].activity = Activity::Working { plan: job.plan };
        for _ in 0..2000 {
            if work::run(&mut w, 0) {
                break;
            }
            if condition == Condition::Lost {
                if let Some(lot) = w
                    .items
                    .iter()
                    .find(|it| it.place == ItemPlace::Carried(who))
                    .map(|it| it.id)
                {
                    w.consume_item(lot, 1, "eaten");
                }
            }
            if condition == Condition::Occupied
                && w.plants.is_empty()
                && w.items.iter().any(|it| it.place == ItemPlace::Carried(who))
            {
                w.plants.push(hf_sim::plants::Plant::new(
                    at,
                    hf_sim::plants::PlantKind::BerryBush,
                    0.3,
                    0,
                ));
            }
            movement::step(&mut w);
            w.meta.tick += 1;
        }
    }
    assert!(w.reservations.held_by(who).is_empty());
    let made = w
        .plants
        .iter()
        .any(|p| p.alive && p.pos == at && p.kind == crop);
    let left = w
        .items
        .iter()
        .filter(|it| it.kind == kind)
        .map(|it| it.count)
        .sum();
    eprintln!(
        "seed=433 crop={crop:?} source={kind:?} initial={units} remaining={left} grown={made}"
    );
    (made, left)
}
#[test]
fn sowing_needs_a_real_unit() {
    let empty = field(0, Condition::Normal);
    let supplied = field(2, Condition::Normal);
    assert_eq!((empty, supplied), ((false, 0), (true, 1)));
}

#[test]
fn a_new_plant_at_the_plot_keeps_the_seed_unspent() {
    assert_eq!(field(2, Condition::Occupied), (false, 2));
}

#[test]
fn unknown_or_reserved_seed_is_not_available() {
    assert_eq!(field(2, Condition::Unknown), (false, 2));
    assert_eq!(field(2, Condition::Reserved), (false, 2));
}

#[test]
fn losing_the_carried_split_does_not_plant_its_source_stack() {
    assert_eq!(field(2, Condition::Lost), (false, 1));
}

/// Nobody is assigned a job. The settlement lays out the field and the
/// workers discover and use the sheaves. Six roots cannot stand in for grain.
#[test]
fn a_short_store_plants_only_as_many_grain_tiles_as_it_can_pay_for() {
    use hf_sim::{items::ItemKind as K, time::TICKS_PER_HOUR};
    for stock in [K::Root, K::GrainSheaf] {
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
        w.drop_item(K::Meal, 18, home);
        w.drop_item(stock, 6, home);
        w.rebuild_caches();
        w.ensure_nav();
        w.step();
        assert!(w
            .designations
            .iter()
            .any(|d| d.kind == DesignationKind::Sow));
        w.run(TICKS_PER_HOUR);
        let paid = w.ledger.by_cause.get("-sown").copied().unwrap_or_default();
        let planted = w
            .plants
            .iter()
            .filter(|p| p.alive && p.kind.is_crop())
            .count() as i64;
        assert_eq!(planted, paid);
        if stock == K::Root {
            assert_eq!(paid, 0);
        } else {
            assert!(paid > 0 && paid <= 6);
        }
    }
}
