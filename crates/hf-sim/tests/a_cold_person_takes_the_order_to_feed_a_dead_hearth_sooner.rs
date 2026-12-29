//! FROZE-1: three young people froze on one seed with the camp's one hearth unlit, doing
//! the day's chores at warmth nothing for nine hours. Somebody cold now weighs the order to
//! feed a dead hearth the more, the colder they are; somebody warm does not.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemKind,
    mind::Known,
    policy::DecisionPolicy,
    structures::StructureKind,
    systems::{decide, settlement},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    why::Cycle,
    work::DesignationKind,
    world::{gen::GenParams, Material},
    World,
};

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn camp(warmth: f32) -> World {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = -5.0;
    w.ensure_nav();
    let me = w.spawn_agent(Species::Person, at(30));
    let a = &mut w.agents[0];
    assert_eq!(a.id, me);
    a.traits.list.clear();
    a.skills = Default::default();
    a.techniques = Default::default();
    a.thoughts = Default::default();
    a.needs.rest = 1.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = warmth;
    w.place_structure(StructureKind::Hearth, at(34), Material::AIR, false);
    let hs = w.structures.last_mut().unwrap();
    hs.progress = 1.0;
    let (hid, hpos) = (hs.id, hs.pos);
    w.agents[0].knowledge.note(
        Known::Structure(hid),
        hpos,
        w.meta.tick,
        StructureKind::Hearth as u16,
    );
    w.drop_item(ItemKind::Firewood, 1, at(36));
    let mut d = settlement::make(&mut w, DesignationKind::FuelHearth(hid), hpos, 6);
    d.community = w.agents[0].community;
    w.designations.push(d);
    w.trace_why(Some(me));
    w
}

fn work_score(w: &mut World) -> f32 {
    decide::step(w);
    let c: Cycle = w.why.as_ref().unwrap().latest().unwrap().clone();
    c.options
        .iter()
        .filter(|o| o.cycle == "work")
        .map(|o| o.score)
        .fold(0.0, f32::max)
}

#[test]
fn a_colder_person_weighs_the_dead_hearth_more_and_a_warm_one_does_not() {
    let warm = work_score(&mut camp(1.0));
    let cool = work_score(&mut camp(0.3));
    let frozen = work_score(&mut camp(0.0));
    assert!(warm > 0.0, "the order is on offer at all: {warm}");
    assert!(cool > warm * 1.5, "cooler leans in: {cool} against {warm}");
    assert!(
        frozen > cool,
        "colder still leans in more: {frozen} against {cool}"
    );
    assert!(frozen > warm * 3.0, "{frozen} against {warm}");
    let _ = TICKS_PER_HOUR;
}
