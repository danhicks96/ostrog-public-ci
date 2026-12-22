//! #1609. Same start, one subject per world, with actual hazard and movement steps.
use hf_sim::{
    agents::Species as S,
    ids::TilePos as P,
    mind::Activity,
    systems::{animals, hazards, movement},
    world::{gen::GenParams, Material, Tile, TileFlags as F},
    World,
};
fn main() {
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = P::new(30, 30, 2);
    base.meta.founding_site = p;
    let cid = base.found_community(p);
    let mut bad = 0;
    for s in [
        S::Person,
        S::Goat,
        S::Deer,
        S::Bear,
        S::Duck,
        S::Crow,
        S::Hare,
    ] {
        for arm in ["near", "shallow", "blocked", "under"] {
            let mut w = base.clone();
            w.meta.tick = 49;
            let id = w.spawn_agent(s, p);
            if s == S::Goat {
                w.agents[0].kept = Some(cid);
            }
            if s == S::Hare {
                w.agents[0].born = 49;
            }
            if arm == "blocked" {
                for x in -2..=3 {
                    for y in -2..=2 {
                        if x == -2 || x == 3 || y == -2 || y == 2 {
                            for z in 0..=2 {
                                w.grid
                                    .set(p.offset(x, y, z), Tile::solid(Material::GRANITE));
                            }
                        }
                    }
                }
            }
            w.rebuild_caches();
            for x in -2..=2 {
                for y in -5i32..=5 {
                    let q = p.offset(x, y, 0);
                    if arm == "under" && y.abs() > 2
                        || arm != "under" && x != 2
                        || w.grid.get(q).shape.is_solid()
                    {
                        continue;
                    }
                    let mut t = w.grid.get(q);
                    t.flags = t.flags.with(F::WATER);
                    if arm != "shallow" {
                        t.flags = t.flags.with(F::FULL);
                        w.waters.full.insert(q);
                    }
                    w.flooded.insert(q);
                    w.grid.set(q, t);
                }
            }
            w.ensure_nav();
            assert_eq!(
                w.nav.as_ref().unwrap().reach(p, p.offset(-3, 0, 0)),
                arm != "blocked"
            );
            assert_eq!(hazards::in_floods_way(&w, p), arm != "shallow");
            assert_eq!(hazards::under_water(&w, p), arm == "under");
            w.meta.tick = 50;
            hazards::step(&mut w);
            let steps = w.agents[0].path.len();
            let going = matches!(w.agents[0].activity, Activity::Going { .. });
            for t in 50..=90 {
                w.meta.tick = t;
                if t > 50 {
                    hazards::step(&mut w);
                }
                animals::step(&mut w);
                movement::step(&mut w);
            }
            let a = &w.agents[0];
            println!("final={:?}", a.pos);
            println!(
                "{s:?} {arm} steps={steps} going={going} moved={} wet={} alive={}",
                a.pos.dist(p),
                hazards::under_water(&w, a.pos),
                a.alive
            );
            assert!(a.alive);
            if arm == "near" {
                if s == S::Person {
                    assert!(steps > 0 && going && !hazards::in_floods_way(&w, a.pos));
                } else if matches!(s, S::Goat | S::Deer | S::Bear | S::Hare) && steps == 0 {
                    bad += 1;
                }
            } else if arm == "under" {
                assert!(!hazards::under_water(&w, a.pos));
            } else {
                assert_eq!(steps, 0);
                assert!(!w.drowning.contains_key(&id));
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "missing early land-animal paths");
    }
}
