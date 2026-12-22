//! #1611: finishing a Sow order leaves the ground as it lies, so what the crop makes of it is
//! the ground's own, and seed is not sown into bare rock or ore, which is turned away with the
//! seed unspent and the rock as it was.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemPlace,
    mind::{Activity, Known},
    plants::Gives,
    systems::{movement, plants, settlement, work},
    work::{planner, DesignationKind},
    world::gen::GenParams,
    world::{Material, Tile},
    World,
};

struct Sown {
    /// A job could be planned for the order.
    planned: bool,
    made: bool,
    crop: hf_sim::plants::PlantKind,
    ground: Material,
    seeds: u32,
}

/// One settler, one plot of `ground` with a lot of seed on the ground beside them, and a real
/// Sow order on it, worked to the end. With `swap`, the ground is changed to that after the job
/// was planned on the first ground and before the work is done.
fn sow(ground: Material, swap: Option<Material>) -> Sown {
    let mut w = World::generate(433, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let at = home.offset(4, 0, 0);
    let below = at.offset(0, 0, -1);
    w.grid.set(below, Tile::solid(ground));
    let who = w.spawn_agent(Species::Person, home);
    w.meta.tick = 9601;
    let crop = plants::crop_for(&w, at);
    let Gives::Crop(kind, _) = crop.lore().gives else {
        panic!("expected a food crop")
    };
    let id = w.create_item(kind, 3, ItemPlace::Ground(home), 0.6, "seed lot");
    w.agents[0]
        .knowledge
        .note(Known::Item(id), home, w.meta.tick, kind as u16);
    let d = settlement::make(&mut w, DesignationKind::Sow, at, 3);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();
    let job = planner::plan_for(&w, who, &w.designations[0]);
    let planned = job.is_some();
    if let Some(job) = job {
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.meta.tick + 2000));
        w.agents[0].activity = Activity::Working { plan: job.plan };
        if let Some(m) = swap {
            w.grid.set(below, Tile::solid(m));
        }
        for _ in 0..2000 {
            if work::run(&mut w, 0) {
                break;
            }
            movement::step(&mut w);
            w.meta.tick += 1;
        }
    }
    Sown {
        planned,
        made: w
            .plants
            .iter()
            .any(|p| p.alive && p.pos == at && p.kind == crop),
        crop,
        ground: w.grid.get(below).material,
        seeds: w
            .items
            .iter()
            .filter(|it| it.kind == kind)
            .map(|it| it.count)
            .sum(),
    }
}

#[test]
fn workable_ground_keeps_what_it_is_when_it_is_sown() {
    for m in [
        Material::SAND,
        Material::SCREE,
        Material::PEAT,
        Material::FROZEN_SOIL,
        Material::GRAVEL,
        Material::CLAY,
        Material::SOIL,
        Material::GRASS,
    ] {
        let s = sow(m, None);
        assert!(s.planned && s.made, "{m:?}: not sown");
        assert_eq!(s.ground, m, "{m:?}: the ground was changed");
        assert_eq!(s.seeds, 2, "{m:?}: one seed is spent");
    }
}

#[test]
fn the_ground_factor_of_the_crop_is_the_grounds_own() {
    let sand = sow(Material::SAND, None);
    let peat = sow(Material::PEAT, None);
    let soil = sow(Material::SOIL, None);
    let f = |s: &Sown| hf_sim::plants::crop_ground_factor(s.crop, s.ground);
    assert!(f(&sand) < f(&soil), "sand {} soil {}", f(&sand), f(&soil));
    assert!(f(&soil) < f(&peat), "soil {} peat {}", f(&soil), f(&peat));
}

#[test]
fn bare_rock_and_ore_are_not_sown_and_stay_as_they_are() {
    for m in [
        Material::GRANITE,
        Material::IRON_ORE,
        Material::COPPER_ORE,
        Material::SANDSTONE,
        Material::STONE_BLOCK,
    ] {
        let s = sow(m, None);
        assert!(!s.planned, "{m:?}: a job was planned on it");
        assert!(!s.made, "{m:?}: a crop came up");
        assert_eq!(s.ground, m, "{m:?}: the ground was changed");
        assert_eq!(s.seeds, 3, "{m:?}: seed was spent");
    }
}

#[test]
fn ground_that_turns_to_rock_under_a_planned_job_is_not_sown_either() {
    for m in [Material::GRANITE, Material::IRON_ORE] {
        let s = sow(Material::SOIL, Some(m));
        assert!(s.planned);
        assert!(!s.made, "{m:?}: a crop came up");
        assert_eq!(s.ground, m, "{m:?}: the ground was changed");
        assert_eq!(s.seeds, 3, "{m:?}: seed was spent");
    }
}
