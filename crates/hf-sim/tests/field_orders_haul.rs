//! #1921: loose goods on a plot with an Uproot order are hauled to the store as they are on a
//! plot with a Sow order; a building order still holds its own materials where they lie.
use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::Known;
use hf_sim::structures::StructureKind;
use hf_sim::systems::settlement;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const LOT: TilePos = TilePos::new(36, 30, 2);

fn hauled_from_lot(order: DesignationKind) -> bool {
    let mut w = World::generate(1921, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = true;
    w.place_structure(
        StructureKind::Stockpile,
        TilePos::new(28, 30, 2),
        Material::WOOD,
        true,
    );
    // The founders' own loose goods would use up the haul cap first: leave only the planks.
    w.items.clear();
    let item = w.create_item(ItemKind::Plank, 4, ItemPlace::Ground(LOT), 0.6, "test");
    for a in w.agents.iter_mut().filter(|a| ids.contains(&a.id)) {
        a.knowledge
            .note(Known::Item(item), LOT, 0, ItemKind::Plank as u16);
    }
    let d = settlement::make(&mut w, order, LOT, 3);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    settlement::step(&mut w);
    w.designations
        .iter()
        .any(|d| !d.done && d.kind == DesignationKind::Haul && d.pos == LOT)
}

#[test]
fn control_goods_on_a_sow_plot_are_hauled() {
    assert!(hauled_from_lot(DesignationKind::Sow));
}

#[test]
fn goods_on_an_uproot_plot_are_hauled() {
    assert!(hauled_from_lot(DesignationKind::Uproot));
}

#[test]
fn control_goods_on_a_building_site_are_not_hauled() {
    assert!(!hauled_from_lot(DesignationKind::BuildWall(Material::WOOD)));
}
