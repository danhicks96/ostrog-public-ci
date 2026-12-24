//! #1917: a lot hauled to a stockpile is set down there, credited and recorded as hauled only if
//! the stockpile can still take it when the porter arrives. If it flooded, was taken down or
//! filled up on the walk, the haul fails cleanly: no credit to the porter, no `Hauled` event, and
//! the lot is set down where the porter stands on dry ground, not into standing water or onto a
//! tile that cannot take it. An intact stockpile still takes it as before.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, ItemId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::vocation::{self, Trade};
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile, TileFlags};
use hf_sim::World;

const SRC: TilePos = TilePos::new(24, 20, 2);
const DST: TilePos = TilePos::new(32, 20, 2);

struct Scene {
    w: World,
    i: usize,
    who: AgentId,
    lot: ItemId,
}

/// A meadow with one porter, three planks lying at `SRC`, and a finished stockpile tile at
/// `DST`; the haul is planned and the porter put to it.
fn scene() -> Scene {
    let mut w = World::generate(1917, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + 10 * TICKS_PER_HOUR;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    // Credits are kept only where lives are recorded. A porter's drops are counted six to a
    // credit, so five are on file already and the next credited drop shows as one.
    w.meta.lives = Some(Default::default());
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    for _ in 0..5 {
        vocation::credit(&mut w, i, Trade::Porter);
    }
    let at = w.grid.surface(20, 20);
    {
        let a = &mut w.agents[i];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Idle;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
    }
    w.place_structure(StructureKind::Stockpile, DST, Material::AIR, false);
    let lot = w.create_item(ItemKind::Plank, 3, ItemPlace::Ground(SRC), 0.6, "test");
    let now = w.meta.tick;
    w.agents[i]
        .knowledge
        .note(Known::Item(lot), SRC, now, ItemKind::Plank as u16);
    w.rebuild_caches();
    w.ensure_nav();
    let who = w.agents[i].id;
    let mut order = settlement::make(&mut w, DesignationKind::Haul, SRC, 4);
    order.requirements = vec![];
    let planned = planner::plan_for(&w, who, &order).expect("the haul is planned");
    // Taken as the planner's plans are, with the leases on the lot and the tile.
    assert!(w.reservations.acquire_all(who, &planned.keys, u64::MAX));
    w.designations.push(order);
    w.agents[i].activity = Activity::Working { plan: planned.plan };
    Scene { w, i, who, lot }
}

fn holding(s: &Scene) -> bool {
    s.w.items
        .iter()
        .any(|it| it.id == s.lot && !matches!(it.place, ItemPlace::Ground(_)))
}

fn working(s: &Scene) -> bool {
    matches!(s.w.agents[s.i].activity, Activity::Working { .. })
}

/// Work and walk the porter for up to `max` ticks, until `stop` holds.
fn run(s: &mut Scene, max: usize, stop: impl Fn(&Scene) -> bool) {
    for _ in 0..max {
        if stop(s) {
            return;
        }
        work::run(&mut s.w, s.i);
        movement::step(&mut s.w);
        s.w.meta.tick += 1;
    }
}

/// Take the porter as far as having the lot in hand and on the walk to the stockpile.
fn on_the_walk() -> Scene {
    let mut s = scene();
    run(&mut s, 600, holding);
    assert!(holding(&s), "the lot is picked up");
    assert!(
        s.w.agents[s.i].pos.dist(DST) > 2,
        "and the stockpile is some way off"
    );
    s
}

fn hauled_to_dst(s: &Scene) -> usize {
    s.w.events
        .pending
        .iter()
        .filter(|e| matches!(&e.kind, EventKind::Hauled { to, .. } if *to == DST))
        .count()
}

/// How many porter credits the person has been given: one drop short of it before the haul.
fn deliveries(s: &Scene) -> u64 {
    s.w.meta
        .lives
        .as_ref()
        .unwrap()
        .careers
        .get(&s.who)
        .and_then(|c| c.work.get(&Trade::Porter))
        .copied()
        .unwrap_or(0)
}

fn lot_place(s: &Scene) -> ItemPlace {
    s.w.items.iter().find(|it| it.id == s.lot).unwrap().place
}

/// Let the rest of the plan run out, then what must hold when the haul has failed: no credit, no
/// event, and the lot set down on dry ground: on the tile it was bound for if that is dry (as
/// every put-down is), else beside the porter.
fn fails_cleanly(mut s: Scene) {
    let flooded = s.w.grid.get(DST).is_water();
    run(&mut s, 1500, |s| !working(s));
    assert!(!working(&s), "the porter's work is over");
    assert_eq!(hauled_to_dst(&s), 0, "no Hauled event");
    assert_eq!(deliveries(&s), 0, "no porter credit");
    match lot_place(&s) {
        ItemPlace::Ground(p) => {
            assert!(
                !s.w.grid.get(p).is_water(),
                "not set down in standing water: {p:?}"
            );
            assert_eq!(
                p == DST,
                !flooded,
                "set down on the dry tile it was bound for, else beside"
            );
        }
        other => panic!("the lot was left {other:?}"),
    }
}

#[test]
fn an_intact_stockpile_still_takes_the_lot_and_credits_the_porter() {
    let mut s = on_the_walk();
    run(&mut s, 1500, |s| !working(s));
    assert_eq!(hauled_to_dst(&s), 1, "hauled");
    assert_eq!(deliveries(&s), 1, "credited");
    assert_eq!(
        lot_place(&s),
        ItemPlace::Ground(DST),
        "down on the stockpile"
    );
}

#[test]
fn a_stockpile_that_flooded_on_the_walk_takes_nothing() {
    let mut s = on_the_walk();
    s.w.grid.set(
        DST,
        Tile {
            material: Material::WATER,
            shape: hf_sim::world::Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
    s.w.rebuild_caches();
    assert!(s.w.grid.get(DST).is_water());
    fails_cleanly(s);
}

#[test]
fn a_stockpile_taken_down_on_the_walk_takes_nothing() {
    let mut s = on_the_walk();
    s.w.structures
        .retain(|st| !(st.kind == StructureKind::Stockpile && st.pos == DST));
    fails_cleanly(s);
}

#[test]
fn a_stockpile_not_yet_finished_takes_nothing() {
    let mut s = on_the_walk();
    for st in s.w.structures.iter_mut() {
        if st.kind == StructureKind::Stockpile && st.pos == DST {
            st.progress = 0.4;
        }
    }
    fails_cleanly(s);
}

#[test]
fn a_stockpile_filled_to_the_stack_on_the_walk_takes_nothing() {
    let mut s = on_the_walk();
    let full = ItemKind::Plank.max_stack();
    s.w.create_item(ItemKind::Plank, full, ItemPlace::Ground(DST), 0.6, "test");
    fails_cleanly(s);
}

#[test]
fn a_stockpile_taken_by_another_kind_on_the_walk_takes_nothing() {
    let mut s = on_the_walk();
    s.w.create_item(ItemKind::StoneBlock, 2, ItemPlace::Ground(DST), 0.6, "test");
    fails_cleanly(s);
}

#[test]
fn a_stockpile_holding_part_of_a_stack_of_the_same_kind_still_takes_the_lot() {
    // The control for the room rule: the same kind with room on the tile is still delivered to.
    let mut s = on_the_walk();
    s.w.create_item(ItemKind::Plank, 4, ItemPlace::Ground(DST), 0.6, "test");
    run(&mut s, 1500, |s| !working(s));
    assert_eq!(hauled_to_dst(&s), 1, "hauled");
    assert_eq!(deliveries(&s), 1, "credited");
}

#[test]
fn a_plan_put_together_by_hand_drops_where_it_says() {
    // The legacy control: with no lease on the tile (the plan was not made by the planner), a
    // tile that is not a stockpile at all is dropped on as before, credit and event included.
    let mut s = on_the_walk();
    s.w.reservations.release_all(s.who);
    s.w.structures
        .retain(|st| !(st.kind == StructureKind::Stockpile && st.pos == DST));
    run(&mut s, 1500, |s| !working(s));
    assert_eq!(hauled_to_dst(&s), 1, "hauled");
    assert_eq!(deliveries(&s), 1, "credited");
    assert_eq!(lot_place(&s), ItemPlace::Ground(DST), "down where it said");
}
