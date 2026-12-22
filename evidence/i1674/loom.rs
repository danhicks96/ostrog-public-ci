//! #1674. Check both the six eligible plots and admission of a real grain order.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::{Activity, Known},
    plants::{Plant, PlantKind as P},
    structures::StructureKind as K,
    systems::{
        movement,
        plants::crop_for,
        settlement::{self, Here},
        work,
    },
    work::{planner, DesignationKind},
    world::{
        gen::{biome::Biome, GenParams},
        Material, Tile,
    },
    World,
};
fn main() {
    let mut base = World::generate(61221, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let home = TilePos::new(12, 24, 2);
    let other = home.offset(36, 0, 0);
    base.meta.founding_site = home;
    let cid = base.found_community(home);
    base.found_community(other);
    let here = Here::of(&base, cid, home);
    let plots: Vec<_> = (18..24)
        .flat_map(|x| (24..30).map(move |y| TilePos::new(x, y, 2)))
        .collect();
    for p in &plots {
        let c = base.grid.col(p.x, p.y);
        base.grid.biome[c] = Biome::Grassland;
        assert!(here.holds(*p));
    }
    base.communities[0].field_tiles = plots.clone();
    let own = home.offset(2, 3, 0);
    let foreign = other.offset(-3, 0, 0);
    let wild = home.offset(2, 5, 0);
    assert!(here.holds(own) && here.holds(wild) && !here.holds(foreign));
    let mut bad = 0;
    for (arm, expected) in [
        ("none", 0),
        ("own", 6),
        ("neighbor", 0),
        ("sealed_neighbor", 0),
        ("wreck", 0),
        ("unfinished", 0),
        ("immature", 6),
        ("mature", 0),
        ("dead", 6),
        ("sealed_reed", 6),
    ] {
        let mut w = base.clone();
        w.meta.tick = 9601;
        if arm != "none" {
            let at = if arm.ends_with("neighbor") {
                foreign
            } else {
                own
            };
            w.place_structure(K::Loom, at, Material::WOOD, true);
            if arm == "wreck" {
                w.structures[0].condition = 0.;
            }
            if arm == "unfinished" {
                w.structures[0].progress = 0.5;
            }
        }
        if matches!(arm, "immature" | "mature" | "dead" | "sealed_reed") {
            let mut plant = Plant::new(wild, P::Reed, if arm == "immature" { 0.01 } else { 1. }, 0);
            plant.alive = arm != "dead";
            w.plants.push(plant);
        }
        if arm.starts_with("sealed") {
            let at = if arm == "sealed_reed" { wild } else { foreign };
            for x in -1..=1 {
                for y in -1..=1 {
                    if (x, y) != (0, 0) {
                        w.grid
                            .set(at.offset(x, y, 0), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
        let who = w.spawn_agent(Species::Person, home);
        w.agents[0].community = Some(cid);
        let seed = w.create_item(
            ItemKind::GrainSheaf,
            1,
            ItemPlace::Ground(home),
            0.6,
            "seed",
        );
        w.agents[0].knowledge.note(
            Known::Item(seed),
            home,
            w.meta.tick,
            ItemKind::GrainSheaf as u16,
        );
        let at = plots[0];
        let mut d = settlement::make(&mut w, DesignationKind::Sow, at, 3);
        d.community = Some(cid);
        w.designations.push(d);
        w.rebuild_caches();
        w.ensure_nav();
        let nav = w.nav.as_ref().unwrap();
        assert_eq!(nav.reach(home, foreign), arm != "sealed_neighbor");
        assert_eq!(nav.reach(home, wild), arm != "sealed_reed");
        let mut flax = 0;
        for p in &plots {
            match crop_for(&w, *p) {
                P::Flax => flax += 1,
                P::Grain => (),
                _ => panic!(),
            }
        }
        let job = planner::plan_for(&w, who, &w.designations[0]);
        assert_eq!(job.is_some(), flax == 0);
        if let Some(job) = job {
            assert!(w
                .reservations
                .acquire_all(who, &job.keys, w.meta.tick + 2000));
            w.agents[0].activity = Activity::Working { plan: job.plan };
            for _ in 0..2000 {
                if work::run(&mut w, 0) {
                    break;
                }
                movement::step(&mut w);
                w.meta.tick += 1;
            }
        }
        let made = w
            .plants
            .iter()
            .any(|p| p.pos == at && p.kind == P::Grain && p.alive);
        println!("{arm} flax={flax}/36 grain_planted_at_first={made}");
        assert_eq!(made, flax == 0);
        if flax != expected {
            bad += 1;
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
