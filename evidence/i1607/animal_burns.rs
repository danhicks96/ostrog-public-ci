//! #1607. Matched contained exposure with and without ignition.
use hf_sim::{
    agents::Species as S,
    body::WoundKind,
    ids::TilePos,
    items::ItemKind,
    structures::StructureKind,
    systems::hazards,
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(2, 2, 60, 60, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(30, 30, 2);
    base.meta.founding_site = p;
    for dx in -3..=3 {
        for dy in -3..=3 {
            if dx != 0 || dy != 0 {
                base.grid
                    .set(p.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
                base.grid
                    .set(p.offset(dx, dy, 1), Tile::solid(Material::GRANITE));
            }
        }
    }
    let cid = base.found_community(p);
    base.place_structure(StructureKind::CarpenterBench, p, Material::WOOD, true);
    base.drop_item(ItemKind::Plank, 5, p);
    let species = [S::Person, S::Goat, S::Deer, S::Bear, S::Duck, S::Hare];
    for sp in species {
        let id = base.spawn_agent(sp, p);
        let a = base.agents.iter_mut().find(|a| a.id == id).unwrap();
        if sp == S::Goat {
            a.kept = Some(cid);
        }
        if sp == S::Hare {
            a.born = 0;
        }
    }
    base.rebuild_caches();
    base.ensure_nav();
    base.weather.temperature_c = 15.;
    base.force_weather = Some(base.weather);
    let mut failures = 0;
    for lit in [false, true] {
        let mut w = base.clone();
        if lit {
            assert!(w.ignite(p, "test"))
        }
        let mut exposure = [0; 6];
        let mut old = [0; 6];
        let mut counts = [0; 6];
        for t in 1..=720 {
            w.step();
            if t % hazards::FIRE_STEP != 0 {
                continue;
            }
            for (j, &sp) in species.iter().enumerate() {
                let a = &w.agents[j];
                assert_eq!(a.species, sp);
                assert_eq!(a.pos, p);
                if w.fires.iter().any(|f| f.pos == p) {
                    exposure[j] += 1;
                }
                counts[j] = a
                    .body
                    .wounds
                    .iter()
                    .filter(|x| x.kind == WoundKind::Burn)
                    .count();
                assert!(counts[j] <= old[j] + 1);
                old[j] = counts[j];
                if j > 0 {
                    assert!(a.alive);
                    assert_eq!(a.body.blood, base.agents[j].body.blood);
                }
            }
        }
        assert!(w.fires.is_empty());
        assert_eq!(w.agents[1].kept, Some(cid));
        let planks = w
            .items
            .iter()
            .filter(|x| x.kind == ItemKind::Plank)
            .map(|x| x.count)
            .sum::<u32>();
        println!(
            "lit={lit} present={exposure:?} burns={counts:?} planks={planks} fuel={} wounds={:?}",
            hazards::fuel_at(&w, p),
            w.agents[..6]
                .iter()
                .map(|a| a.body.wounds.len())
                .collect::<Vec<_>>()
        );
        if lit {
            assert_eq!(exposure, [17; 6]);
            assert_eq!(counts[0], 17);
            failures = counts[1..].iter().filter(|&&x| x == 0).count();
        } else {
            assert_eq!(counts, [0; 6]);
        }
    }
    // Isolate each species to remove interactions, keeping the same terrain.
    for sp in species {
        for lit in [false, true] {
            let mut w = base.clone();
            w.agents.retain(|a| a.species == sp);
            let blood = w.agents[0].body.blood;
            if lit {
                assert!(w.ignite(p, "test"));
            }
            let mut exposures = 0;
            for _ in 0..720 {
                w.step();
                assert_eq!(w.agents[0].pos, p);
                if w.tick() % hazards::FIRE_STEP == 0 && w.fires.iter().any(|f| f.pos == p) {
                    exposures += 1;
                }
            }
            assert_eq!(exposures, if lit { 17 } else { 0 });
            let a = &w.agents[0];
            let burns = a
                .body
                .wounds
                .iter()
                .filter(|wd| wd.kind == WoundKind::Burn)
                .count();
            assert_eq!(burns, if sp == S::Person && lit { 17 } else { 0 });
            if sp != S::Person {
                assert!(a.alive && a.body.wounds.is_empty() && a.body.blood == blood);
            }
            println!(
                "alone {sp:?} lit={lit} exposures={exposures} burns={burns} alive={}",
                a.alive
            );
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(failures, 0, "exposed animals without a burn");
    }
}
