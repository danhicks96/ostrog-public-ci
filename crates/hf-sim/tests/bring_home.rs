//! W852-J: someone who picked food for the store and still holds it takes it to the store,
//! weighed with their other chores. Guards of what is offered and what it weighs.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::structures::StructureKind;
use hf_sim::systems::bring::{offer, weight};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::Step;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

fn camp(stockpile: bool) -> (World, usize) {
    let mut w = World::generate(4830, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.items.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.clear(); // the founders' own supplies, berries among them
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].pos = TilePos::new(30, 20, 2);
    if stockpile {
        let at = TilePos::new(22, 20, 2);
        w.place_structure(StructureKind::Stockpile, at, Material::AIR, false);
        let tick = w.meta.tick;
        let mut sid = None;
        for s in w.structures.iter_mut().filter(|s| s.pos == at) {
            s.progress = 1.0;
            sid = Some(s.id);
        }
        w.agents[i]
            .knowledge
            .note(Known::Structure(sid.unwrap()), at, tick, 0);
    }
    w.rebuild_caches();
    w.ensure_nav();
    (w, i)
}

fn hold(w: &mut World, i: usize, kind: ItemKind, n: u32) -> hf_sim::ids::ItemId {
    let who = w.agents[i].id;
    w.create_item(kind, n, ItemPlace::Carried(who), 0.5, "test")
}

#[test]
fn a_held_pick_is_offered_with_the_store() {
    let (mut w, i) = camp(true);
    let id = hold(&mut w, i, ItemKind::Berries, 3);
    let got = offer(&w, &w.agents[i]);
    assert_eq!(got.map(|g| g.0), Some(id));
}

#[test]
fn nothing_is_offered_with_nothing_in_hand() {
    let (w, i) = camp(true);
    assert!(offer(&w, &w.agents[i]).is_none());
}

#[test]
fn nothing_is_offered_without_a_finished_store() {
    let (mut w, i) = camp(false);
    hold(&mut w, i, ItemKind::Berries, 3);
    assert!(offer(&w, &w.agents[i]).is_none());
}

#[test]
fn food_gone_off_is_not_taken_to_the_store() {
    let (mut w, i) = camp(true);
    let id = hold(&mut w, i, ItemKind::Berries, 3);
    w.items.iter_mut().find(|it| it.id == id).unwrap().rot = 0.7;
    assert!(offer(&w, &w.agents[i]).is_none());
}

#[test]
fn what_goes_off_weighs_more() {
    let (mut w, i) = camp(true);
    let id = hold(&mut w, i, ItemKind::Berries, 3);
    let fresh = weight(&w, &w.agents[i], id);
    w.items.iter_mut().find(|it| it.id == id).unwrap().rot = 0.5;
    assert!(weight(&w, &w.agents[i], id) > fresh);
}

const STORE: TilePos = TilePos { x: 22, y: 20, z: 2 };

/// Somebody fed, rested and orderly with nothing else to do, `back` ticks before eleven in the
/// morning, when the planner next runs.
fn at_leisure(w: &mut World, i: usize, back: u64) {
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 11 - back;
    let a = &mut w.agents[i];
    a.from = a.pos;
    a.activity = Activity::Idle;
    a.needs.hunger = 0.9;
    a.needs.rest = 0.9;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.needs.thirst = 1.0;
    a.traits.list.clear();
    a.dispositions = Some(Dispositions {
        order: 1.0,
        industry: 1.0,
        ..Dispositions::default()
    });
}

fn berries_at(w: &World, p: TilePos) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Berries && it.place == ItemPlace::Ground(p))
        .map(|it| it.count)
        .sum()
}

/// Played: a fed, rested, orderly person holding a pick, nothing else to do, with a store in
/// their knowledge. Within three hours it lies on the store's tile.
#[test]
fn a_held_pick_reaches_the_store() {
    let (mut w, i) = camp(true);
    w.meta.autoplan = false;
    at_leisure(&mut w, i, TICKS_PER_HOUR);
    let full = w.agents[i].load(ItemKind::Berries);
    hold(&mut w, i, ItemKind::Berries, full);
    let at_store = (0..TICKS_PER_HOUR * 3).any(|_| {
        w.step();
        berries_at(&w, STORE) == full
    });
    assert!(at_store, "the pick did not reach the store");
}

/// On the way to the store when the hour strikes and the planner lets go of hauls with nothing at
/// their source: the trip goes on.
#[test]
fn the_planner_leaves_a_trip_to_the_store_alone() {
    let (mut w, i) = camp(true);
    w.agents[i].pos = TilePos::new(50, 20, 2);
    at_leisure(&mut w, i, 0);
    let full = w.agents[i].load(ItemKind::Berries);
    let id = hold(&mut w, i, ItemKind::Berries, full);
    w.ensure_nav();
    w.meta.tick -= 40;
    let mut on_the_way = false;
    while w.meta.tick < TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 11 + 5 {
        w.step();
        on_the_way |= heading_there(&w, i, id);
    }
    assert!(on_the_way, "they never set out");
    assert!(
        heading_there(&w, i, id) || berries_at(&w, STORE) == full,
        "the hour called them off: {:?}",
        w.agents[i].activity
    );
}

fn heading_there(w: &World, i: usize, id: hf_sim::ids::ItemId) -> bool {
    matches!(&w.agents[i].activity, Activity::Working { plan }
        if matches!(plan.steps.first(), Some(Step::PickUp { item, .. }) if *item == id))
}

/// Two bushes picked are one armful: worth more of a walk than either, and put down together.
#[test]
fn two_picks_go_to_the_store_together() {
    let (mut w, i) = camp(true);
    w.meta.autoplan = false;
    at_leisure(&mut w, i, TICKS_PER_HOUR);
    let half = w.agents[i].load(ItemKind::Berries) / 2;
    let first = hold(&mut w, i, ItemKind::Berries, half);
    let one = weight(&w, &w.agents[i], first);
    hold(&mut w, i, ItemKind::Berries, half);
    assert!(weight(&w, &w.agents[i], first) > one);
    assert_eq!(offer(&w, &w.agents[i]), Some((first, STORE)));
    let together = (0..TICKS_PER_HOUR * 3).any(|_| {
        w.step();
        berries_at(&w, STORE) == 2 * half
    });
    assert!(together, "{} of {}", berries_at(&w, STORE), 2 * half);
}

/// With two kinds in hand, the one they hold most of goes first.
#[test]
fn of_two_kinds_the_bigger_load_goes_first() {
    let (mut w, i) = camp(true);
    hold(&mut w, i, ItemKind::Root, 2);
    let berries = hold(&mut w, i, ItemKind::Berries, 9);
    assert_eq!(offer(&w, &w.agents[i]).map(|o| o.0), Some(berries));
}

#[test]
fn a_full_hand_weighs_more_than_one_berry() {
    let (mut w, i) = camp(true);
    let snack = hold(&mut w, i, ItemKind::Berries, 1);
    let light = weight(&w, &w.agents[i], snack);
    w.items.iter_mut().find(|it| it.id == snack).unwrap().count = 12;
    assert!(weight(&w, &w.agents[i], snack) > light);
}

const CLOSER: TilePos = TilePos::new(29, 20, 2);

fn add_store(w: &mut World, at: TilePos) -> Known {
    w.place_structure(StructureKind::Stockpile, at, Material::AIR, false);
    Known::Structure(w.structures.last().unwrap().id)
}

fn learn_store(w: &mut World, i: usize, key: Known, pos: TilePos) {
    w.agents[i]
        .knowledge
        .note(key, pos, w.meta.tick, StructureKind::Stockpile as u16);
}

#[test]
fn an_unseen_nearer_store_cannot_cancel_a_known_trip() {
    let (mut w, i) = camp(true);
    let lot = hold(&mut w, i, ItemKind::Berries, 3);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, STORE)));
    let key = add_store(&mut w, CLOSER);
    assert!(w.agents[i].knowledge.get(key).is_none());
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, STORE)));
    learn_store(&mut w, i, key, CLOSER);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
    w.agents[i].knowledge.forget(key);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, STORE)));
}

#[test]
fn a_store_beyond_home_cannot_hide_one_within_reach() {
    let (mut w, i) = camp(true);
    let lot = hold(&mut w, i, ItemKind::Berries, 3);
    let cid = w.agents[i].community.unwrap();
    let home = TilePos::new(10, 20, 2);
    w.communities.iter_mut().find(|c| c.id == cid).unwrap().home = home;
    w.agents[i].pos = home.offset(46, 0, 0);
    for (distance, expected) in [(46, STORE), (45, home.offset(45, 0, 0))] {
        let at = home.offset(distance, 0, 0);
        let key = add_store(&mut w, at);
        learn_store(&mut w, i, key, at);
        assert_eq!(offer(&w, &w.agents[i]), Some((lot, expected)));
    }
}

#[test]
fn knowing_an_id_does_not_reveal_its_present_location() {
    let (mut w, i) = camp(true);
    let lot = hold(&mut w, i, ItemKind::Berries, 3);
    let key = add_store(&mut w, CLOSER);
    learn_store(&mut w, i, key, TilePos::new(3, 3, 2));
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, STORE)));
    w.agents[i].knowledge.note(
        key,
        CLOSER,
        w.meta.tick + 1,
        StructureKind::Stockpile as u16,
    );
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, STORE)));
    learn_store(&mut w, i, key, CLOSER);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
}

#[test]
fn the_trip_starts_and_finishes_at_the_store_the_person_knew() {
    use hf_sim::work::ResKey;
    let (mut w, i) = camp(true);
    w.meta.autoplan = false;
    at_leisure(&mut w, i, TICKS_PER_HOUR);
    let who = w.agents[i].id;
    let full = w.agents[i].load(ItemKind::Berries);
    let lot = hold(&mut w, i, ItemKind::Berries, full);
    let key = add_store(&mut w, CLOSER);
    // Decide before another look. Later discovery does not redirect this lease.
    assert!(w.agents[i].knowledge.get(key).is_none());
    hf_sim::systems::decide::step(&mut w);
    assert!(heading_there(&w, i, lot), "{:?}", w.agents[i].activity);
    assert_eq!(w.reservations.holder(ResKey::Tile(STORE)), Some(who));
    assert_eq!(w.reservations.holder(ResKey::Tile(CLOSER)), None);
    assert!((0..TICKS_PER_HOUR * 3).any(|_| {
        w.step();
        berries_at(&w, STORE) == full
    }));
    assert!(w
        .items
        .iter()
        .any(|it| it.id == lot && it.place == ItemPlace::Ground(STORE) && it.count == full));
    assert_eq!(berries_at(&w, CLOSER), 0);
    assert_eq!(w.reservations.holder(ResKey::Tile(STORE)), None);
}

fn carrying_home() -> (
    World,
    usize,
    hf_sim::ids::ItemId,
    hf_sim::work::DesignationId,
) {
    let (mut w, i) = camp(true);
    w.meta.autoplan = false;
    at_leisure(&mut w, i, TICKS_PER_HOUR);
    let full = w.agents[i].load(ItemKind::Berries);
    let lot = hold(&mut w, i, ItemKind::Berries, full);
    hf_sim::systems::decide::step(&mut w);
    assert!(heading_there(&w, i, lot));
    let Activity::Working { plan } = &w.agents[i].activity else {
        unreachable!()
    };
    let order = plan.designation;
    assert!(w
        .designations
        .iter()
        .any(|d| d.id == order && d.owner == Some(w.agents[i].id)));
    (w, i, lot, order)
}

#[test]
fn a_completed_personal_delivery_leaves_no_open_haul() {
    let (mut w, i, lot, order) = carrying_home();
    assert!((0..3 * TICKS_PER_HOUR).any(|_| {
        w.step();
        !heading_there(&w, i, lot)
    }));
    assert!(berries_at(&w, STORE) > 0);
    assert!(
        !w.designations.iter().any(|d| d.id == order && !d.done),
        "the person finished, but the order remained available"
    );
}

#[test]
fn a_personal_delivery_losing_its_lease_keeps_the_lot_in_hand() {
    use hf_sim::work::ResKey;
    let (mut w, i, lot, order) = carrying_home();
    let who = w.agents[i].id;
    let other = hf_sim::ids::AgentId(777);
    let key = ResKey::Tile(STORE);
    w.reservations.release(who, key);
    assert!(w
        .reservations
        .acquire_all(other, &[key], w.meta.tick + TICKS_PER_HOUR));
    // Drive only this job, so no unrelated holder is swept from the fixture.
    for _ in 0..TICKS_PER_HOUR {
        if hf_sim::systems::work::run(&mut w, i) {
            break;
        }
        hf_sim::systems::movement::step(&mut w);
        w.meta.tick += 1;
    }
    assert!(!heading_there(&w, i, lot));
    assert_eq!(berries_at(&w, STORE), 0);
    assert!(w
        .items
        .iter()
        .any(|it| it.id == lot && it.place == ItemPlace::Carried(who)));
    assert!(!w.events.pending.iter().any(|e| matches!(e.kind,
        hf_sim::events::EventKind::Hauled { item, .. } if item == lot)));
    assert_eq!(w.reservations.holder(key), Some(other));
    assert!(!w.designations.iter().any(|d| d.id == order && !d.done));
}

#[test]
fn matching_contents_gain_preference_only_when_remembered() {
    let (mut w, i) = camp(true);
    let lot = hold(&mut w, i, ItemKind::Berries, 2);
    let beyond = CLOSER.offset(-1, 0, 0);
    for p in [CLOSER, beyond] {
        let key = add_store(&mut w, p);
        learn_store(&mut w, i, key, p);
    }
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
    let stack = w.create_item(ItemKind::Berries, 1, ItemPlace::Ground(beyond), 0.5, "test");
    assert!(w.agents[i].knowledge.get(Known::Item(stack)).is_none());
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
    w.agents[i].knowledge.note(
        Known::Item(stack),
        beyond,
        w.meta.tick,
        ItemKind::Berries as u16,
    );
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, beyond)));
    let key = hf_sim::work::ResKey::Tile(beyond);
    let other = hf_sim::ids::AgentId(992);
    assert!(w.reservations.acquire_all(other, &[key], w.meta.tick + 40));
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
    assert_eq!(w.reservations.holder(key), Some(other));
    w.reservations.release(other, key);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, beyond)));
}

#[test]
fn a_replacement_marker_cannot_inherit_the_personal_trip() {
    let (mut w, i, lot, order) = carrying_home();
    let who = w.agents[i].id;
    w.structures.retain(|s| s.pos != STORE);
    let replacement = add_store(&mut w, STORE);
    learn_store(&mut w, i, replacement, STORE);
    for _ in 0..TICKS_PER_HOUR {
        if hf_sim::systems::work::run(&mut w, i) {
            break;
        }
        hf_sim::systems::movement::step(&mut w);
        w.meta.tick += 1;
    }
    assert_eq!(berries_at(&w, STORE), 0);
    assert!(w
        .items
        .iter()
        .any(|it| it.id == lot && it.place == ItemPlace::Carried(who)));
    assert!(!w.designations.iter().any(|d| d.id == order && !d.done));
    assert!(w.reservations.held_by(who).is_empty());
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, STORE)));
}

fn two_remembered_stores() -> (World, usize, hf_sim::ids::ItemId) {
    let (mut w, i) = camp(true);
    w.meta.autoplan = false;
    at_leisure(&mut w, i, TICKS_PER_HOUR);
    let full = w.agents[i].load(ItemKind::Berries);
    let lot = hold(&mut w, i, ItemKind::Berries, full);
    let key = add_store(&mut w, CLOSER);
    learn_store(&mut w, i, key, CLOSER);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
    (w, i, lot)
}

fn verify_trip(w: &mut World, i: usize, lot: hf_sim::ids::ItemId, at: TilePos) {
    use hf_sim::work::ResKey;
    hf_sim::systems::decide::step(w);
    assert!(heading_there(w, i, lot), "{:?}", w.agents[i].activity);
    assert_eq!(
        w.reservations.holder(ResKey::Tile(at)),
        Some(w.agents[i].id)
    );
    let other = if at == STORE { CLOSER } else { STORE };
    assert_eq!(w.reservations.holder(ResKey::Tile(other)), None);
}

#[test]
fn a_recent_failure_rules_out_only_that_store() {
    use hf_sim::systems::decide::no_way_key;
    for (delay, expected) in [(0, CLOSER), (1, STORE)] {
        let (mut w, i, lot) = two_remembered_stores();
        w.agents[i]
            .work_cooldowns
            .insert(no_way_key(CLOSER), w.meta.tick + delay);
        verify_trip(&mut w, i, lot, expected);
    }
}

#[test]
fn flood_danger_by_one_store_does_not_rule_out_the_other() {
    use hf_sim::systems::hazards;
    let (mut w, i, lot) = two_remembered_stores();
    w.waters
        .full
        .insert(CLOSER.offset(-hazards::FLOOD_WARY, 0, 0));
    assert!(hazards::in_floods_way(&w, CLOSER));
    assert!(!hazards::in_floods_way(&w, STORE));
    assert!(!hazards::in_floods_way(&w, w.agents[i].pos));
    verify_trip(&mut w, i, lot, STORE);
}

#[test]
fn a_bed_with_an_ambiguous_tag_is_no_place_to_deliver() {
    let (mut w, i, lot) = two_remembered_stores();
    let s = w.structures.iter_mut().find(|s| s.pos == CLOSER).unwrap();
    let key = Known::Structure(s.id);
    w.agents[i].knowledge.note(key, CLOSER, w.meta.tick, 0);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
    s_kind(&mut w, StructureKind::Bed);
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, STORE)));
    verify_trip(&mut w, i, lot, STORE);
}

fn s_kind(w: &mut World, kind: StructureKind) {
    w.structures
        .iter_mut()
        .find(|s| s.pos == CLOSER)
        .unwrap()
        .kind = kind;
}

fn rejected_arrival(
    mut w: World,
    i: usize,
    lot: hf_sim::ids::ItemId,
    order: hf_sim::work::DesignationId,
) {
    let who = w.agents[i].id;
    for _ in 0..TICKS_PER_HOUR {
        if hf_sim::systems::work::run(&mut w, i) {
            break;
        }
        hf_sim::systems::movement::step(&mut w);
        w.meta.tick += 1;
    }
    assert!(!heading_there(&w, i, lot));
    assert_eq!(berries_at(&w, STORE), 0);
    assert!(w
        .items
        .iter()
        .any(|it| it.id == lot && it.place == ItemPlace::Carried(who)));
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind,hf_sim::events::EventKind::Hauled{ item,.. } if item==lot)));
    assert!(!w.designations.iter().any(|d| d.id == order && !d.done));
    assert!(w.reservations.held_by(who).is_empty());
}

#[test]
fn a_new_wall_at_the_last_step_cannot_receive_the_load() {
    use hf_sim::world::Tile;
    let (mut w, i, lot, order) = carrying_home();
    let mut approached = false;
    for _ in 0..TICKS_PER_HOUR {
        if w.agents[i].pos.dist(STORE) == 1 {
            approached = true;
            break;
        }
        assert!(!hf_sim::systems::work::run(&mut w, i));
        hf_sim::systems::movement::step(&mut w);
        w.meta.tick += 1;
    }
    assert!(approached);
    w.grid.set(STORE, Tile::solid(Material::STONE_BLOCK));
    assert!(!w.grid.walkable(STORE));
    rejected_arrival(w, i, lot, order);
}

#[test]
fn another_station_lease_for_the_same_carrier_is_not_this_order() {
    use hf_sim::work::ResKey;
    let (mut w, i, lot, order) = carrying_home();
    let who = w.agents[i].id;
    let marker = w.structures.iter().find(|s| s.pos == STORE).unwrap().id;
    w.structures.retain(|s| s.id != marker);
    let Known::Structure(new) = add_store(&mut w, STORE) else {
        unreachable!()
    };
    w.reservations.release(who, ResKey::Station(marker));
    assert!(w
        .reservations
        .acquire_all(who, &[ResKey::Station(new)], w.meta.tick + TICKS_PER_HOUR));
    rejected_arrival(w, i, lot, order);
}

#[test]
fn a_wall_up_at_handoff_cannot_receive_the_food() {
    use hf_sim::world::Tile;
    let (mut w, i, lot, order) = carrying_home();
    for _ in 0..TICKS_PER_HOUR {
        if matches!(&w.agents[i].activity, Activity::Working {plan}
            if matches!(plan.current(), Some(Step::DropAt { .. })))
        {
            assert_eq!(w.agents[i].pos, STORE);
            w.grid.set(STORE, Tile::solid(Material::STONE_BLOCK));
            rejected_arrival(w, i, lot, order);
            return;
        }
        assert!(!hf_sim::systems::work::run(&mut w, i));
        hf_sim::systems::movement::step(&mut w);
        w.meta.tick += 1;
    }
    panic!("did not reach the drop");
}

#[test]
fn an_oversized_saved_memory_never_becomes_a_partial_shortlist() {
    use hf_sim::ids::StructureId;
    use hf_sim::mind::knowledge::CAP;
    use hf_sim::save::{self, snapshot::Snapshot};
    let (mut w, i, lot) = two_remembered_stores();
    let template = *w.agents[i]
        .knowledge
        .map
        .values()
        .find(|b| b.pos == CLOSER)
        .unwrap();
    for id in 1000.. {
        if w.agents[i].knowledge.map.len() == CAP {
            break;
        }
        w.agents[i]
            .knowledge
            .map
            .insert(Known::Structure(StructureId(id)), template);
    }
    assert_eq!(offer(&w, &w.agents[i]), Some((lot, CLOSER)));
    for id in 2000..2600 {
        w.agents[i]
            .knowledge
            .map
            .insert(Known::Structure(StructureId(id)), template);
    }
    let saved = save::encode(&Snapshot::capture(&w)).unwrap();
    let mut restored = save::decode(&saved).unwrap().restore();
    restored.ensure_nav();
    assert!(restored.agents[i].knowledge.map.len() > CAP);
    assert_eq!(offer(&restored, &restored.agents[i]), None);
    assert!(restored
        .reservations
        .held_by(restored.agents[i].id)
        .is_empty());
}

fn leave_trip(death: bool) {
    let (mut w, i, lot, order) = carrying_home();
    let who = w.agents[i].id;
    let here = w.agents[i].pos;
    let expected = if death {
        hf_sim::systems::life::die(&mut w, who, "illness".into());
        assert!(!w.agents[i].alive);
        ItemPlace::Ground(here)
    } else {
        let at = here.offset(-3, 1, 0);
        let child = w.spawn_agent(hf_sim::agents::Species::Person, at);
        w.agents[i].children.push(child);
        w.agents[i].heard_cry = Some(hf_sim::agents::HeardCry {
            who: child,
            at,
            tick: w.meta.tick,
            pull: 20.0,
        });
        hf_sim::systems::decide::step(&mut w);
        assert!(
            matches!(w.agents[i].activity, Activity::Going { to, .. } if to == at),
            "actual response was {:?}",
            w.agents[i].activity
        );
        ItemPlace::Carried(who)
    };
    assert!(!heading_there(&w, i, lot));
    assert!(w
        .items
        .iter()
        .any(|it| it.id == lot && it.place == expected));
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, hf_sim::events::EventKind::Hauled { item, .. } if item == lot)));
    assert!(!w
        .reservations
        .held_by(who)
        .iter()
        .any(|key| matches!(key, hf_sim::work::ResKey::Designation(id) if *id == order)));
    assert!(
        !w.designations.iter().any(|d| d.id == order && !d.done),
        "personal order survived the end of its trip"
    );
}

#[test]
fn death_ends_the_personal_trip_without_delivery() {
    leave_trip(true);
}

#[test]
fn an_answered_cry_ends_the_personal_trip_without_delivery() {
    leave_trip(false);
}

fn stop_store_trip(retired: Option<bool>) {
    use hf_sim::work::ResKey;
    let (mut w, i, lot, order) = carrying_home();
    let who = w.agents[i].id;
    let held = w.reservations.held_by(who);
    assert_eq!(held.len(), 4);
    assert!(held
        .iter()
        .any(|key| matches!(key,ResKey::Delivery(d,_,l) if *d==order && *l==lot)));
    if let Some(remove) = retired {
        if remove {
            w.designations.retain(|d| d.id != order);
        } else {
            w.designations
                .iter_mut()
                .find(|d| d.id == order)
                .unwrap()
                .done = true;
        }
    }
    let other = ResKey::Plant(STORE);
    assert!(w.reservations.acquire_all(who, &[other], w.meta.tick + 100));
    hf_sim::systems::decide::commit(&mut w, i, Activity::Idle);
    assert!(w
        .items
        .iter()
        .any(|it| it.id == lot && it.place == ItemPlace::Carried(who)));
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind,hf_sim::events::EventKind::Hauled{item,..} if item==lot)));
    assert_eq!(w.reservations.held_by(who), vec![other]);
    assert!(!w.designations.iter().any(|d| d.id == order && !d.done));
    let tile = ResKey::Tile(STORE);
    assert!(w.reservations.acquire_all(who, &[tile], w.meta.tick + 100));
    hf_sim::systems::decide::commit(&mut w, i, Activity::Idle);
    assert_eq!(w.reservations.holder(tile), Some(who));
}

#[test]
fn stop_store_trip_while_order_is_live() {
    stop_store_trip(None);
}
#[test]
fn stop_store_trip_after_order_was_retired() {
    stop_store_trip(Some(false));
}
#[test]
fn stop_store_trip_after_order_was_removed() {
    stop_store_trip(Some(true));
}
