//! #1682: a crafting order is taken up, and finished, only at a station that is built, not
//! ruined and not under water; the cook already refuses the same hearth. Whether it is lit is
//! the recipe's own matter and is not asked: a cold hearth still makes a poultice.
use hf_sim::{
    agents::Species,
    events::EventKind,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::{knowledge::Known, Activity},
    structures::StructureKind,
    systems::{settlement, work},
    view::waiting,
    work::{planner, recipes, DesignationKind, Step},
    world::{gen::GenParams, Material, TileFlags},
    World,
};

const FIRE: TilePos = TilePos::new(30, 30, 2);
const STAND: TilePos = TilePos::new(30, 31, 2);

/// A hearth, a person who knows herb lore standing beside it, two roots to hand, and an order
/// for a poultice at the hearth.
fn bench() -> World {
    let mut w = World::generate(1682, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.tick = hf_sim::time::TICKS_PER_HOUR * 8 + 1;
    w.place_structure(StructureKind::Hearth, FIRE, Material::STONE_BLOCK, false);
    let who = w.spawn_agent(Species::Person, STAND);
    w.spawn_agent(Species::Person, STAND.offset(1, 0, 0));
    let cid = w.found_community(STAND);
    for person in &mut w.agents {
        person.community = Some(cid);
        w.communities[0].members.push(person.id);
    }
    let roots = w.create_item(ItemKind::Root, 2, ItemPlace::Ground(STAND), 0.6, "test");
    w.agents[0].knowledge.note(
        Known::Item(roots),
        STAND,
        w.meta.tick,
        ItemKind::Root as u16,
    );
    let craft = recipes::craft_of(recipes::POULTICE).unwrap();
    w.agents[0]
        .techniques
        .learn(craft, hf_sim::mind::techniques::Learned::Past, 0.6, 0);
    let mut d = settlement::make(&mut w, DesignationKind::Craft(recipes::POULTICE), FIRE, 7);
    d.work_left = 1;
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    assert_eq!(who, w.agents[0].id);
    w
}

fn wet(w: &mut World) {
    let mut t = w.grid.get(FIRE);
    t.flags.0 |= TileFlags::WATER | TileFlags::FULL;
    w.grid.set(FIRE, t);
    w.ensure_nav();
    assert!(w.grid.over_head(FIRE));
    assert!(w.grid.walkable(STAND) && !w.grid.get(STAND).is_water());
}

fn plan(w: &World) -> Option<planner::Planned> {
    planner::plan_for(w, w.agents[0].id, &w.designations[0])
}

/// Carry the order up to the last tick of work, standing dry: first the trip that brings the
/// roots to the station, then the work itself.
fn ready_to_finish(w: &mut World) {
    let who = w.agents[0].id;
    for _ in 0..3 {
        let mut job = plan(w).expect("admit the sound station");
        for step in &mut job.plan.steps {
            if let Step::GoTo { to, .. } = step {
                *to = STAND;
            }
        }
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.meta.tick + job.estimate as u64));
        w.agents[0].activity = Activity::Working { plan: job.plan };
        for _ in 0..20 {
            if matches!(&w.agents[0].activity, Activity::Working { plan } if matches!(plan.current(), Some(Step::Work { .. })))
            {
                return;
            }
            if work::run(w, 0) {
                break;
            }
            w.meta.tick += 1;
        }
        w.meta.tick += 1;
    }
    panic!("never reached the work step: {:?}", w.agents[0].activity);
}

fn finish(w: &mut World) -> (usize, Vec<String>) {
    work::run(w, 0);
    w.last_events = w.events.drain();
    let made = w
        .last_events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Crafted { .. }))
        .count();
    let failed = w
        .last_events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::PlanFailed { reason, .. } => Some(reason.clone()),
            _ => None,
        })
        .collect();
    (made, failed)
}

#[test]
fn a_sound_station_is_taken_up_lit_or_not() {
    let mut w = bench();
    assert!(!w.structures[0].active);
    assert!(plan(&w).is_some(), "a cold, sound hearth makes a poultice");
    w.structures[0].active = true;
    assert!(plan(&w).is_some());
}

#[test]
fn a_ruined_station_is_not_taken_up_and_the_order_says_why() {
    for lit in [false, true] {
        let mut w = bench();
        w.structures[0].active = lit;
        w.structures[0].condition = 0.0;
        assert!(plan(&w).is_none(), "ruined, lit={lit}");
        let why = waiting::reason(&w, &w.designations[0]);
        assert!(why.contains("ruined"), "{why}");
    }
}

#[test]
fn a_submerged_station_is_not_taken_up_and_the_order_says_why() {
    let mut w = bench();
    wet(&mut w);
    assert!(plan(&w).is_none());
    let why = waiting::reason(&w, &w.designations[0]);
    assert!(why.contains("under water"), "{why}");
    assert!(w.reservations.holders().is_empty());
}

#[test]
fn an_unfinished_station_is_still_not_taken_up() {
    let mut w = bench();
    w.structures[0].progress = 0.5;
    assert!(plan(&w).is_none());
}

#[test]
fn the_same_station_is_taken_up_again_when_the_water_goes() {
    let mut w = bench();
    let dry = w.grid.get(FIRE);
    wet(&mut w);
    assert!(plan(&w).is_none());
    w.grid.set(FIRE, dry);
    assert!(plan(&w).is_some());
}

#[test]
fn a_sound_station_finishes_the_poultice() {
    let mut w = bench();
    ready_to_finish(&mut w);
    let (made, failed) = finish(&mut w);
    assert_eq!((made, failed.len()), (1, 0), "{failed:?}");
    assert!(w.designations[0].done);
}

#[test]
fn a_station_ruined_on_the_last_tick_does_not_finish_the_poultice() {
    let mut w = bench();
    ready_to_finish(&mut w);
    w.structures[0].condition = 0.0;
    let (made, failed) = finish(&mut w);
    assert_eq!(made, 0);
    assert!(failed.iter().any(|r| r.contains("ruined")), "{failed:?}");
    assert!(!w.designations[0].done);
}

#[test]
fn a_station_flooded_on_the_last_tick_does_not_finish_the_poultice() {
    let mut w = bench();
    ready_to_finish(&mut w);
    wet(&mut w);
    let (made, failed) = finish(&mut w);
    assert_eq!(made, 0);
    assert!(
        failed.iter().any(|r| r.contains("under water")),
        "{failed:?}"
    );
    assert!(!w.designations[0].done);
}
