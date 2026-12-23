//! #1645: a crafting order finishes nothing at a station that has gone (burned, pulled down). The
//! work makes no progress and no output once nothing of the kind stands where it is worked, no
//! success is told for the attempt, and the order waits for a station to stand there again. A
//! sound station still finishes it. (A station that is there but ruined or flooded is #1682's.)
use hf_sim::{
    agents::Species,
    events::EventKind,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::{knowledge::Known, Activity},
    structures::StructureKind,
    systems::{settlement, work},
    work::{planner, recipes, DesignationKind, Step},
    world::{gen::GenParams, Material},
    World,
};

const FIRE: TilePos = TilePos::new(30, 30, 2);
const STAND: TilePos = TilePos::new(30, 31, 2);

/// A hearth, a person who knows herb lore standing beside it, two roots to hand, and an order
/// for a poultice at the hearth with `work` ticks of work in it.
fn bench(work: u32) -> World {
    let mut w = World::generate(1645, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.tick = hf_sim::time::TICKS_PER_HOUR * 8 + 1;
    w.place_structure(StructureKind::Hearth, FIRE, Material::STONE_BLOCK, false);
    w.spawn_agent(Species::Person, STAND);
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
    d.work_left = work;
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn plan(w: &World) -> Option<planner::Planned> {
    planner::plan_for(w, w.agents[0].id, &w.designations[0])
}

/// What a fire does to a station: it is taken off the tile.
fn burn_down(w: &mut World) {
    w.structures
        .retain(|s| !(s.pos == FIRE && s.kind == StructureKind::Hearth));
    w.rebuild_caches();
    w.ensure_nav();
}

/// Carry the order up to its work step, standing dry: first the trip that brings the roots to
/// the station, then the work itself.
fn at_the_work(w: &mut World) {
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

/// Run the person's work for `ticks` ticks; what was made, and why any attempt failed.
fn run(w: &mut World, ticks: usize) -> (usize, Vec<String>) {
    let (mut made, mut failed) = (0, Vec::new());
    for _ in 0..ticks {
        work::run(w, 0);
        w.meta.tick += 1;
        w.last_events = w.events.drain();
        made += w
            .last_events
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Crafted { .. }))
            .count();
        failed.extend(w.last_events.iter().filter_map(|e| match &e.kind {
            EventKind::PlanFailed { reason, .. } => Some(reason.clone()),
            _ => None,
        }));
    }
    (made, failed)
}

#[test]
fn a_standing_station_finishes_the_poultice() {
    let mut w = bench(1);
    at_the_work(&mut w);
    let (made, failed) = run(&mut w, 1);
    assert_eq!((made, failed.len()), (1, 0), "{failed:?}");
    assert!(w.designations[0].done);
}

#[test]
fn a_station_burned_on_the_last_tick_finishes_nothing() {
    let mut w = bench(1);
    at_the_work(&mut w);
    burn_down(&mut w);
    let (made, failed) = run(&mut w, 1);
    assert_eq!(made, 0);
    assert!(failed.iter().any(|r| r.contains("gone")), "{failed:?}");
    assert!(!w.designations[0].done);
}

#[test]
fn a_station_burned_between_the_plan_and_the_work_finishes_nothing() {
    // Planned and under way with the hearth standing, gone before the work is reached.
    let mut w = bench(1);
    let who = w.agents[0].id;
    let mut job = plan(&w).expect("admit the sound station");
    for step in &mut job.plan.steps {
        if let Step::GoTo { to, .. } = step {
            *to = STAND;
        }
    }
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + job.estimate as u64));
    w.agents[0].activity = Activity::Working { plan: job.plan };
    burn_down(&mut w);
    let (made, _) = run(&mut w, 40);
    assert_eq!(made, 0);
    assert!(!w.designations[0].done);
    assert_eq!(w.designations[0].work_left, 1, "work was done without it");
}

#[test]
fn a_station_burned_mid_work_takes_no_more_of_it() {
    let mut w = bench(30);
    at_the_work(&mut w);
    let (made, _) = run(&mut w, 4);
    assert_eq!(made, 0);
    let left = w.designations[0].work_left;
    assert!(left < 30, "no progress was made while it stood: {left}");
    burn_down(&mut w);
    let (made, failed) = run(&mut w, 12);
    assert_eq!(made, 0);
    assert!(failed.iter().any(|r| r.contains("gone")), "{failed:?}");
    assert_eq!(
        w.designations[0].work_left, left,
        "progress after it burned"
    );
    assert!(!w.designations[0].done);
}

#[test]
fn the_order_waits_and_is_taken_up_again_when_a_station_stands() {
    let mut w = bench(1);
    at_the_work(&mut w);
    burn_down(&mut w);
    let (made, _) = run(&mut w, 1);
    assert_eq!(made, 0);
    assert!(plan(&w).is_none(), "planned at a station that is gone");
    w.place_structure(StructureKind::Hearth, FIRE, Material::STONE_BLOCK, false);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(plan(&w).is_some(), "not taken up when a station stands");
}
