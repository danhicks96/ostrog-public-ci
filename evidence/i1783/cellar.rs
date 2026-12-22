//! #1783: isolate a new first-house stair from wells, quarries and other shafts.
//! Pinned main 6f5a3e21902e676174a1ea53ba4458b88644d93e.
//! cargo build --locked -p hf-sim
//! rustc --edition=2021 -O evidence/i1783/cellar.rs -L dependency=target/debug/deps --extern hf_sim=target/debug/libhf_sim.rlib -o /tmp/cellar
//! RAYON_NUM_THREADS=1 /tmp/cellar
use hf_sim::{
    houses,
    ids::TilePos,
    items::ItemKind,
    structures::StructureKind,
    systems::settlement,
    time::TICKS_PER_HOUR,
    work::DesignationKind,
    world::{gen::GenParams, Material, Shape},
    World,
};
fn main() {
    for people in [5, 6, 8] {
        let mut w = World::generate(112, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        w.meta.founding_site = TilePos::new(30, 30, 2);
        w.meta.tick = 8 * TICKS_PER_HOUR;
        w.rebuild_caches();
        w.found_party(people);
        w.meta.autoplan = true;
        w.items.clear();
        let cid = w.communities[0].id;
        let origin = TilePos::new(20, 22, 2);
        w.communities[0].house_sites.push(origin);
        for i in 0..24 {
            let p = TilePos::new(34 + i % 6, 34 + i / 6, 2);
            w.place_structure(StructureKind::Stockpile, p, Material::SOIL, true);
        }
        for complete in [false, true] {
            let mut house = w.clone();
            if complete {
                house.build_house(origin.x, origin.y, 7, 6, 1, Material::WOOD, Material::WOOD);
            }
            house.rebuild_caches();
            house.ensure_nav();
            assert_eq!(settlement::house_complete(&house, origin), complete);
            let plan = houses::plan(&house, origin);
            let top = houses::layout(&plan, houses::bed_gap(&house, cid))
                .stair
                .unwrap();
            let lower = top.offset(0, 0, -1);
            assert_eq!(house.grid.get(lower).shape, Shape::Wall);
            assert!(!house.designations.iter().any(|d| d.pos == lower));
            for stacks in [0, 44] {
                let mut arm = house.clone();
                for n in 0..stacks {
                    arm.drop_item(ItemKind::Meal, 1, TilePos::new(34 + n % 8, 34 + n / 8, 2));
                }
                let meals = arm.items.iter().filter(|i| i.kind.is_food()).count();
                assert_eq!(meals, stacks as usize);
                let stock = arm
                    .structures
                    .iter()
                    .filter(|s| {
                        s.kind == StructureKind::Stockpile
                            && s.progress >= 1.0
                            && s.pos.z == 2
                            && !arm.grid.get(s.pos).is_water()
                    })
                    .count();
                assert!(stock >= 24);
                let mut pipeline = arm.clone();
                pipeline.meta.tick -= 1;
                pipeline.step();
                settlement::step(&mut arm);
                let stair = arm
                    .designations
                    .iter()
                    .filter(|d| {
                        !d.done && d.pos == lower && matches!(d.kind, DesignationKind::DigStairs)
                    })
                    .count();
                let tick_stairs = pipeline
                    .designations
                    .iter()
                    .filter(|d| {
                        !d.done && d.pos == lower && matches!(d.kind, DesignationKind::DigStairs)
                    })
                    .count();
                assert_eq!(tick_stairs, stair);
                println!("people={people} complete={complete} stacks={meals} surface={stock} tile={lower} stairs={stair} pipeline={tick_stairs}");
                // Characterize current observations only. A future need gate should change this matrix.
                assert_eq!(stair, usize::from(complete && people >= 6));
            }
        }
    }
}
