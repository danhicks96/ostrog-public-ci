//! #1939: a Sow order is planned, posted and finished only on a tile a seed can really be sown
//! on: open air, not under water, nothing built on it, soil below. When the plot is flooded,
//! walled in or built on between planning the job and finishing it, the seed is not spent, no crop
//! comes up, and the work is let go; a plot that is still fine is sown as before.

use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemPlace,
    mind::{Activity, Known},
    plants::Gives,
    structures::StructureKind,
    systems::{movement, plants, settlement, work},
    work::{planner, DesignationKind},
    world::gen::GenParams,
    world::{Material, Tile, TileFlags},
    World,
};

struct Sown {
    /// A job could be planned for the order.
    planned: bool,
    /// A living crop stands on the plot at the end.
    made: bool,
    /// Seed left in the world, in lots on the ground or carried.
    seeds: u32,
}

/// One settler, one plot of soil with a lot of three seeds on the ground beside them, and a real
/// Sow order on it. `before` changes the plot before the job is planned; `after` changes it once
/// the job is planned and the settler has begun the work, before it is done.
fn sow(before: impl Fn(&mut World, TilePos), after: impl Fn(&mut World, TilePos)) -> Sown {
    let mut w = World::generate(1939, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    let home = TilePos::new(30, 29, 2);
    let at = home.offset(4, 0, 0);
    w.grid.set(at.offset(0, 0, -1), Tile::solid(Material::SOIL));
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
    before(&mut w, at);
    w.rebuild_caches();
    w.ensure_nav();
    let job = planner::plan_for(&w, who, &w.designations[0]);
    let planned = job.is_some();
    if let Some(job) = job {
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.meta.tick + 2000));
        w.agents[0].activity = Activity::Working { plan: job.plan };
        // The plot changes once the work on it has begun, with the rest of it still to be done.
        let begun = w.designations[0].work_left;
        let mut changed = false;
        for _ in 0..2000 {
            if !changed && w.designations[0].work_left < begun {
                after(&mut w, at);
                changed = true;
            }
            if work::run(&mut w, 0) {
                break;
            }
            movement::step(&mut w);
            w.meta.tick += 1;
        }
        assert!(changed, "the settler never began the work");
    }
    Sown {
        planned,
        made: w.plants.iter().any(|p| p.alive && p.pos == at),
        seeds: w
            .items
            .iter()
            .filter(|it| it.kind == kind)
            .map(|it| it.count)
            .sum(),
    }
}

fn nothing(_: &mut World, _: TilePos) {}

fn flood(w: &mut World, at: TilePos) {
    let mut t = w.grid.get(at);
    t.flags = TileFlags(TileFlags::WATER);
    w.grid.set(at, t);
}

fn wall_in(w: &mut World, at: TilePos) {
    w.grid.set(at, Tile::solid(Material::GRANITE));
}

fn build_hearth(w: &mut World, at: TilePos) {
    w.place_structure(StructureKind::Hearth, at, Material::STONE_BLOCK, true);
}

#[test]
fn a_plot_that_is_still_fine_is_sown_and_spends_a_seed() {
    let s = sow(nothing, nothing);
    assert!(s.planned && s.made, "not sown");
    assert_eq!(s.seeds, 2, "one seed is spent");
}

#[test]
fn a_plot_flooded_before_the_job_is_planned_is_not_planned() {
    let s = sow(flood, nothing);
    assert!(!s.planned, "a job was planned on water");
    assert!(!s.made);
    assert_eq!(s.seeds, 3);
}

#[test]
fn a_plot_walled_in_before_the_job_is_planned_is_not_planned() {
    let s = sow(wall_in, nothing);
    assert!(!s.planned, "a job was planned inside a wall");
    assert!(!s.made);
    assert_eq!(s.seeds, 3);
}

#[test]
fn a_plot_with_a_hearth_on_it_is_not_planned() {
    let s = sow(build_hearth, nothing);
    assert!(!s.planned, "a job was planned on a hearth");
    assert!(!s.made);
    assert_eq!(s.seeds, 3);
}

#[test]
fn a_plot_that_floods_under_a_planned_job_is_not_sown() {
    let s = sow(nothing, flood);
    assert!(s.planned);
    assert!(!s.made, "a crop came up in the water");
    assert_eq!(s.seeds, 3, "seed was spent on water");
}

#[test]
fn a_plot_walled_in_under_a_planned_job_is_not_sown() {
    let s = sow(nothing, wall_in);
    assert!(s.planned);
    assert!(!s.made, "a crop came up inside the wall");
    assert_eq!(s.seeds, 3, "seed was spent inside a wall");
}

#[test]
fn a_hearth_built_on_the_plot_under_a_planned_job_is_not_sown() {
    let s = sow(nothing, build_hearth);
    assert!(s.planned);
    assert!(!s.made, "a crop came up on the hearth");
    assert_eq!(s.seeds, 3, "seed was spent on a hearth");
}

#[test]
fn water_and_a_hearth_beside_the_plot_do_not_stop_the_sowing() {
    let s = sow(
        |w, at| {
            flood(w, at.offset(1, 0, 0));
            build_hearth(w, at.offset(0, 1, 0));
        },
        nothing,
    );
    assert!(
        s.planned && s.made,
        "a plot beside water and a hearth is sown"
    );
    assert_eq!(s.seeds, 2);
}
