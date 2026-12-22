//! #1907: a Sow or an Uproot order does not lock the goods that lie on its plot. The planner
//! counted a whole tile with such an order on it as committed, so planks, cloth and fibre lying
//! there were out of reach of every roof and craft, though a field job has no use for them.
//! A tile with a building order on it is still locked, a lot someone holds or does not know is
//! still not taken, and the field orders themselves are still planned.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::{knowledge::Known, techniques::Learned},
    plants::Gives,
    structures::StructureKind,
    systems::{plants, settlement},
    work::{planner, recipes, DesignationKind, ResKey},
    world::{gen::GenParams, Material},
    World,
};

const FIRE: TilePos = TilePos::new(30, 30, 2);
const STAND: TilePos = TilePos::new(30, 31, 2);
const LOT: TilePos = TilePos::new(34, 31, 2);

struct Bench {
    w: World,
    lot: hf_sim::ids::ItemId,
}

/// A hearth with an order for a poultice at it, two people who know herb lore, and two roots
/// lying at `LOT`, known to both, with `order` (if any) posted on that tile.
fn bench(order: Option<DesignationKind>, known: bool) -> Bench {
    let mut w = World::generate(1907, GenParams::small());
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
    let lot = w.create_item(ItemKind::Root, 2, ItemPlace::Ground(LOT), 0.6, "test");
    let craft = recipes::craft_of(recipes::POULTICE).unwrap();
    for i in 0..2 {
        if known {
            w.agents[i]
                .knowledge
                .note(Known::Item(lot), LOT, w.meta.tick, ItemKind::Root as u16);
        }
        w.agents[i].techniques.learn(craft, Learned::Past, 0.6, 0);
    }
    let mut d = settlement::make(&mut w, DesignationKind::Craft(recipes::POULTICE), FIRE, 7);
    d.work_left = 1;
    w.designations.push(d);
    if let Some(kind) = order {
        let d = settlement::make(&mut w, kind, LOT, 3);
        w.designations.push(d);
    }
    w.rebuild_caches();
    w.ensure_nav();
    Bench { w, lot }
}

/// Whether the poultice order has a plan for the first person.
fn planned(w: &World) -> bool {
    planner::plan_for(w, w.agents[0].id, &w.designations[0]).is_some()
}

#[test]
fn goods_on_a_bare_tile_are_taken() {
    let b = bench(None, true);
    assert!(planned(&b.w), "the staging has a plan to make");
}

#[test]
fn goods_on_a_plot_with_a_sow_order_are_taken() {
    let b = bench(Some(DesignationKind::Sow), true);
    assert!(planned(&b.w), "the roots under a sow order were locked");
}

#[test]
fn goods_on_a_plot_with_an_uproot_order_are_taken() {
    let b = bench(Some(DesignationKind::Uproot), true);
    assert!(planned(&b.w), "the roots under an uproot order were locked");
}

#[test]
fn goods_on_a_building_site_are_still_locked_to_it() {
    for kind in [
        DesignationKind::BuildWall(Material::WOOD),
        DesignationKind::BuildDoor,
    ] {
        let b = bench(Some(kind), true);
        assert!(!planned(&b.w), "{kind:?}: the roots were taken from a site");
    }
}

#[test]
fn a_lot_someone_else_holds_is_not_taken() {
    let b = bench(Some(DesignationKind::Sow), true);
    let other = b.w.agents[1].id;
    let mut w = b.w;
    assert!(w.reservations.acquire_all(
        other,
        &[ResKey::Item(b.lot)],
        w.meta.tick + hf_sim::time::TICKS_PER_HOUR
    ));
    assert!(!planned(&w), "a lot another person holds was planned for");
}

#[test]
fn a_lot_nobody_knows_is_not_taken() {
    let b = bench(Some(DesignationKind::Sow), false);
    assert!(!planned(&b.w));
}

#[test]
fn two_orders_cannot_spend_the_same_lot() {
    let b = bench(Some(DesignationKind::Sow), true);
    let mut w = b.w;
    let first = planner::plan_for(&w, w.agents[0].id, &w.designations[0]).expect("a plan");
    assert!(first.keys.contains(&ResKey::Item(b.lot)));
    assert!(w.reservations.acquire_all(
        w.agents[0].id,
        &first.keys,
        w.meta.tick + hf_sim::time::TICKS_PER_HOUR
    ));
    // The same order for the second person, who knows the same lot, finds it held.
    assert!(
        planner::plan_for(&w, w.agents[1].id, &w.designations[0]).is_none(),
        "the lot was planned for twice"
    );
}

#[test]
fn the_sow_order_itself_is_still_planned() {
    let b = bench(Some(DesignationKind::Sow), true);
    let mut w = b.w;
    // Seed for the plot lying where the sower knows of it.
    let crop = plants::crop_for(&w, LOT);
    let Gives::Crop(kind, _) = crop.lore().gives else {
        panic!("expected a food crop")
    };
    let at = STAND.offset(-2, 0, 0);
    let seed = w.create_item(kind, 3, ItemPlace::Ground(at), 0.6, "seed lot");
    w.agents[0]
        .knowledge
        .note(Known::Item(seed), at, w.meta.tick, kind as u16);
    w.rebuild_caches();
    w.ensure_nav();
    let sow = w
        .designations
        .iter()
        .find(|d| d.kind == DesignationKind::Sow)
        .unwrap();
    assert!(
        planner::plan_for(&w, w.agents[0].id, sow).is_some(),
        "the sow order was not planned"
    );
}
