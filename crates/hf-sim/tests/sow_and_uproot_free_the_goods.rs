//! #1921: a Sow or an Uproot order does not lock the goods that lie on its plot, in the two
//! places #1907 left. A surplus crop stack lying on such a plot was counted as locked to the
//! order by the check behind a cook's and a brewer's spare stock, so it could not be planned
//! for a meal or an ale; and loose goods lying on an Uproot plot were not hauled to the
//! stockpile, though the same goods on a Sow plot were. A tile with a building order on it
//! still holds its own materials in both.

use hf_sim::agents::Species;
use hf_sim::ids::{CommunityId, ItemId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::techniques::Learned;
use hf_sim::plants::Gives;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{plants, settlement};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::{planner, recipes, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const FIRE: TilePos = TilePos::new(30, 30, 2);
const STAND: TilePos = TilePos::new(30, 31, 2);
const LOT: TilePos = TilePos::new(34, 31, 2);

struct Bench {
    w: World,
    lot: ItemId,
}

/// A community with one field plot at `LOT`, a hearth, two people who know the lot, and twenty
/// of the plot's own crop lying on it, with `order` (if any) posted on that tile and `design`
/// posted at the hearth. The twenty are nineteen over what the plot is to be sown with.
fn bench(order: Option<DesignationKind>, design: DesignationKind) -> Bench {
    let mut w = World::generate(1921, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.tick = TICKS_PER_HOUR * 8 + 1;
    w.place_structure(StructureKind::Hearth, FIRE, Material::STONE_BLOCK, false);
    // A lit one: a meal is cooked only at a fire.
    w.structures
        .iter_mut()
        .find(|s| s.pos == FIRE)
        .unwrap()
        .active = true;
    w.spawn_agent(Species::Person, STAND);
    w.spawn_agent(Species::Person, STAND.offset(1, 0, 0));
    let cid = w.found_community(STAND);
    for person in &mut w.agents {
        person.community = Some(cid);
        w.communities[0].members.push(person.id);
    }
    w.communities[0].field_tiles.push(LOT);
    let Gives::Crop(kind, _) = plants::crop_for(&w, LOT).lore().gives else {
        panic!("expected a food crop at the plot")
    };
    let lot = w.create_item(kind, 20, ItemPlace::Ground(LOT), 0.6, "test");
    for i in 0..2 {
        w.agents[i]
            .knowledge
            .note(Known::Item(lot), LOT, w.meta.tick, kind as u16);
        w.agents[i].techniques.learn(
            recipes::craft_of(recipes::ALE).unwrap(),
            Learned::Past,
            0.6,
            0,
        );
    }
    let mut d = settlement::make(&mut w, design, FIRE, 7);
    d.community = Some(cid);
    w.designations.push(d);
    if let Some(kind) = order {
        let d = settlement::make(&mut w, kind, LOT, 3);
        w.designations.push(d);
    }
    w.rebuild_caches();
    w.ensure_nav();
    Bench { w, lot }
}

/// Whether the order at the hearth has a plan for the first person.
fn planned(w: &World) -> bool {
    planner::plan_for(w, w.agents[0].id, &w.designations[0]).is_some()
}

fn cook(order: Option<DesignationKind>) -> Bench {
    bench(order, DesignationKind::Cook)
}

fn brew(order: Option<DesignationKind>) -> Bench {
    bench(order, DesignationKind::Craft(recipes::ALE))
}

#[test]
fn a_surplus_on_a_bare_plot_is_cooked() {
    let b = cook(None);
    assert!(planned(&b.w), "the staging has a meal to plan");
}

#[test]
fn a_surplus_on_a_plot_with_a_sow_order_is_cooked() {
    let b = cook(Some(DesignationKind::Sow));
    assert!(planned(&b.w), "the surplus under a sow order was locked");
}

#[test]
fn a_surplus_on_a_plot_with_an_uproot_order_is_cooked() {
    let b = cook(Some(DesignationKind::Uproot));
    assert!(
        planned(&b.w),
        "the surplus under an uproot order was locked"
    );
}

#[test]
fn a_surplus_on_a_building_site_is_still_locked_to_it() {
    for kind in [
        DesignationKind::BuildWall(Material::WOOD),
        DesignationKind::BuildDoor,
    ] {
        let b = cook(Some(kind));
        assert!(
            !planned(&b.w),
            "{kind:?}: the surplus was cooked from a site"
        );
    }
}

#[test]
fn a_surplus_on_a_plot_with_a_sow_order_is_brewed() {
    let b = brew(Some(DesignationKind::Sow));
    assert!(
        planned(&b.w),
        "the surplus under a sow order was locked to the brew"
    );
}

#[test]
fn a_surplus_on_a_plot_with_an_uproot_order_is_brewed() {
    let b = brew(Some(DesignationKind::Uproot));
    assert!(
        planned(&b.w),
        "the surplus under an uproot order was locked to the brew"
    );
}

#[test]
fn a_surplus_on_a_bare_plot_is_brewed() {
    let b = brew(None);
    assert!(planned(&b.w), "the staging has an ale to plan");
}

/// What is to be sown is still kept back: with the whole stack no more than the plot's own
/// seed, nothing is spare for a meal, order on the plot or none.
#[test]
fn the_seed_for_the_plot_is_still_kept_back() {
    for order in [
        None,
        Some(DesignationKind::Sow),
        Some(DesignationKind::Uproot),
    ] {
        let mut b = cook(order);
        let id = b.lot;
        let it = b.w.items.iter_mut().find(|it| it.id == id).unwrap();
        it.count = 1;
        assert!(!planned(&b.w), "{order:?}: the seed was cooked");
    }
}

/// A flat meadow with a settlement of three at (30, 30) and a finished stockpile beside home.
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

/// Four planks lying at a tile with `order` (if any) on it, then one hourly planning pass.
/// Whether a haul order for the tile is open after it.
fn hauled(order: Option<DesignationKind>) -> bool {
    let (mut w, cid) = camp(1921);
    let at = w.grid.surface(36, 34);
    w.create_lone_item(ItemKind::Plank, 4, ItemPlace::Ground(at), 0.6, "test");
    if let Some(kind) = order {
        let mut d = settlement::make(&mut w, kind, at, 3);
        d.community = Some(cid);
        w.designations.push(d);
    }
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    settlement::step(&mut w);
    w.designations
        .iter()
        .any(|d| !d.done && d.kind == DesignationKind::Haul && d.pos == at)
}

#[test]
fn planks_on_a_bare_tile_are_hauled() {
    assert!(hauled(None));
}

#[test]
fn planks_on_a_plot_with_a_sow_order_are_hauled() {
    assert!(hauled(Some(DesignationKind::Sow)));
}

#[test]
fn planks_on_a_plot_with_an_uproot_order_are_hauled() {
    assert!(hauled(Some(DesignationKind::Uproot)));
}

#[test]
fn planks_on_a_building_site_are_still_not_hauled() {
    assert!(!hauled(Some(DesignationKind::BuildWall(Material::WOOD))));
}
