//! #1908: a haul order whose source holds nothing but rubbish at the midden is let go. Posting
//! and the planner both leave out rotten food at a midden (OST-541), so such an order had no plan
//! and no way to end, and counted against the limit on open hauls for good. The cleanup now
//! retires one no worker holds, at the current midden or a former one; a source with anything
//! else on it, an order a worker holds and a midden trip with its lot in hand are kept.

use hf_sim::agents::Species;
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::systems::settlement;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::{DesignationId, DesignationKind, Plan, ResKey, Step};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// A flat meadow with a settlement of three at (30, 30) and a finished stockpile beside home, so
/// that loose goods are hauled to it. Returns the world and the community.
fn camp(seed: u64) -> (World, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.retain(|a| a.species == Species::Person);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(3);
    w.agents.retain(|a| a.species == Species::Person);
    w.rebuild_caches();
    w.items.retain(|it| !it.kind.is_food());
    let stock = w.grid.surface(27, 30);
    w.place_structure(StructureKind::Stockpile, stock, Material::AIR, false);
    w.meta.autoplan = true;
    w.meta.tick = 8 * TICKS_PER_HOUR;
    w.rebuild_caches();
    w.ensure_nav();
    let cid = w.communities[0].id;
    (w, cid)
}

/// Where the midden is, on the current midden's tile.
fn midden_at(w: &mut World, at: TilePos) {
    w.communities[0].midden = Some(at);
}

/// A rotten lot lying at `at`: what the midden is for.
fn rubbish(w: &mut World, at: TilePos) {
    let id = w.create_lone_item(ItemKind::Berries, 5, ItemPlace::Ground(at), 0.8, "test");
    w.items.iter_mut().find(|it| it.id == id).unwrap().rot = 0.7;
}

/// A haul order for the stack at `at`, posted for the community as the planner would.
fn haul(w: &mut World, cid: CommunityId, at: TilePos) -> DesignationId {
    let mut d = settlement::make(w, DesignationKind::Haul, at, 4);
    d.community = Some(cid);
    let id = d.id;
    w.designations.push(d);
    id
}

fn open(w: &World, id: DesignationId) -> bool {
    w.designations.iter().any(|d| d.id == id && !d.done)
}

/// One planning pass at the next hour.
fn pass(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    settlement::step(w);
}

fn spot(w: &World) -> TilePos {
    w.grid.surface(36, 34)
}

#[test]
fn a_haul_for_rubbish_alone_at_the_midden_is_let_go() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    midden_at(&mut w, at);
    rubbish(&mut w, at);
    let order = haul(&mut w, cid, at);
    pass(&mut w);
    assert!(!open(&w, order), "the haul for rubbish was left standing");
    assert!(
        w.items.iter().any(|it| it.place == ItemPlace::Ground(at)),
        "the rubbish was not touched"
    );
}

#[test]
fn and_so_is_one_at_a_former_midden() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    let now = w.grid.surface(38, 34);
    midden_at(&mut w, now);
    w.communities[0].old_middens.push(at);
    rubbish(&mut w, at);
    let order = haul(&mut w, cid, at);
    pass(&mut w);
    assert!(!open(&w, order));
}

#[test]
fn a_haul_where_the_rubbish_is_not_at_a_midden_is_kept_and_posted_as_before() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    rubbish(&mut w, at);
    let order = haul(&mut w, cid, at);
    pass(&mut w);
    assert!(
        open(&w, order),
        "rotten food off the midden is still loose food"
    );
}

#[test]
fn a_source_with_other_goods_on_it_keeps_its_haul() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    midden_at(&mut w, at);
    rubbish(&mut w, at);
    w.drop_item(ItemKind::Log, 3, at);
    let order = haul(&mut w, cid, at);
    pass(&mut w);
    assert!(open(&w, order), "a haul with a log to carry was let go");
}

#[test]
fn a_fresh_lot_at_the_midden_keeps_its_haul() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    midden_at(&mut w, at);
    rubbish(&mut w, at);
    let fresh = w.create_lone_item(ItemKind::Berries, 2, ItemPlace::Ground(at), 0.9, "test");
    w.items.iter_mut().find(|it| it.id == fresh).unwrap().rot = 0.1;
    let order = haul(&mut w, cid, at);
    pass(&mut w);
    assert!(open(&w, order));
}

#[test]
fn a_haul_a_worker_holds_is_not_let_go() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    midden_at(&mut w, at);
    rubbish(&mut w, at);
    let order = haul(&mut w, cid, at);
    let who = w.agents[0].id;
    assert!(w.reservations.acquire_all(
        who,
        &[ResKey::Designation(order)],
        w.meta.tick + 4 * TICKS_PER_HOUR
    ));
    pass(&mut w);
    assert!(open(&w, order), "an order a worker holds was taken away");
}

#[test]
fn a_midden_trip_with_its_lot_in_hand_is_not_let_go() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    let to = w.grid.surface(40, 34);
    midden_at(&mut w, to);
    w.communities[0].old_middens.push(at);
    rubbish(&mut w, at);
    let order = haul(&mut w, cid, at);
    // The carrier owns the order and is on a plan that ends at the midden; nothing is leased,
    // so only the trip itself keeps it.
    let who = w.agents[0].id;
    let d = w.designations.iter_mut().find(|d| d.id == order).unwrap();
    d.owner = Some(who);
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: order,
            steps: vec![
                Step::GoTo {
                    to: at,
                    adjacent: false,
                },
                Step::GoTo {
                    to,
                    adjacent: false,
                },
                Step::Discard { to },
            ],
            cursor: 0,
            label: "carry spoiled food to the midden".into(),
        },
    };
    pass(&mut w);
    assert!(open(&w, order), "a midden trip was cut short");
}

#[test]
fn a_haul_for_a_source_that_has_gone_is_let_go_as_before() {
    let (mut w, cid) = camp(5);
    let at = spot(&w);
    let order = haul(&mut w, cid, at);
    pass(&mut w);
    assert!(!open(&w, order));
}

#[test]
fn rubbish_hauls_do_not_hold_the_slots_loose_goods_need() {
    let (mut w, cid) = camp(5);
    // Six old middens, each with a lot of rubbish and an order for it: the limit on open hauls
    // for three people.
    let mut orders = Vec::new();
    for k in 0..6 {
        let at = w.grid.surface(34 + k, 40);
        w.communities[0].old_middens.push(at);
        rubbish(&mut w, at);
        orders.push(haul(&mut w, cid, at));
    }
    // A log lying loose on the other side of home.
    let loose = w.grid.surface(30, 24);
    w.drop_item(ItemKind::Log, 3, loose);
    w.rebuild_caches();
    w.ensure_nav();
    pass(&mut w);
    assert!(
        orders.iter().all(|o| !open(&w, *o)),
        "an order for rubbish alone was left standing"
    );
    assert!(
        w.designations.iter().any(|d| !d.done
            && d.kind == DesignationKind::Haul
            && d.pos == loose
            && d.community == Some(cid)),
        "the loose log was not given the slot"
    );
}
