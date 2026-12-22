//! #1606. Where occupants and stock land at ignition and at the next burn pass.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind as K, ItemPlace},
    structures::StructureKind,
    systems::{hazards, life},
    world::{gen::GenParams, Material as M, Shape, Tile},
    World,
};
const SEED: u64 = 2851;
fn flat() -> (World, TilePos) {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    let p = TilePos::new(30, 30, 2);
    w.meta.founding_site = p;
    w.weather.temperature_c = 15.;
    w.force_weather = Some(w.weather);
    (w, p)
}
fn main() {
    let mut failures = 0;
    for style in ["open", "door", "sealed", "floor", "no landing"] {
        for late in [false, true] {
            let (mut w, p) = flat();
            let cid = w.found_community(p);
            let r = match style {
                "open" => 0,
                "sealed" | "door" => 1,
                _ => 3,
            };
            for dx in -r..=r {
                for dy in -r..=r {
                    if (dx, dy) == (0, 0) || style == "door" && (dx, dy) == (1, 0) {
                        continue;
                    }
                    for dz in 0..=1 {
                        w.grid.set(p.offset(dx, dy, dz), Tile::solid(M::GRANITE));
                    }
                }
            }
            if style == "floor" {
                let mut t = Tile::solid(M::GRANITE);
                t.shape = Shape::Floor;
                w.grid.set(p.offset(0, 0, 1), t);
            }
            w.place_structure(StructureKind::CarpenterBench, p, M::WOOD, true);
            w.rebuild_caches();
            w.ensure_nav();
            let reach = |q| w.nav.as_ref().unwrap().reach(p, q);
            let expect = match style {
                "open" => p.offset(0, 1, 0),
                "door" => p.offset(1, 0, 0),
                "sealed" => p.offset(-2, -2, 0),
                "floor" => p.offset(0, 0, 1),
                _ => p,
            };
            let connected = reach(expect);
            w.meta.tick = 39;
            if late {
                assert!(w.ignite(p, "test"));
            }
            w.spawn_agent(Species::Person, p);
            let dead = w.spawn_agent(Species::Person, p);
            life::die(&mut w, dead, "old age".to_string());
            w.spawn_agent(Species::Person, p);
            w.agents[2].born = 39;
            w.spawn_agent(Species::Goat, p);
            w.agents[3].kept = Some(cid);
            let lot = w.create_item(K::Plank, 5, ItemPlace::Ground(p), 0.6, "test");
            if late {
                let mut full = w.clone();
                full.step();
                if matches!(style, "sealed" | "floor") {
                    assert!(full
                        .agents
                        .iter()
                        .all(|a| a.pos != p && !w.nav.as_ref().unwrap().reach(p, a.pos)));
                    println!(
                        "end {:?}",
                        full.agents.iter().map(|a| a.pos).collect::<Vec<_>>()
                    );
                    assert!(full
                        .items
                        .iter()
                        .any(|it| it.id == lot && it.place == ItemPlace::Ground(expect)));
                }
                println!("full {:?} {:?}", full.agents[0].pos, full.agents[1].pos);
                w.meta.tick = 40;
                hazards::step(&mut w);
            } else {
                assert!(w.ignite(p, "test"));
            }
            let dest = w.agents[0].pos;
            let item = w.items.iter().find(|x| x.id == lot).unwrap();
            println!("{style} late={late} reachable={connected} person={dest:?}");
            assert_eq!(dest, expect);
            assert!(w.agents.iter().all(|a| a.pos == dest));
            assert!(!w.agents[1].alive);
            assert_eq!(item.place, ItemPlace::Ground(dest));
            assert_eq!(item.count, 5);
            if dest != p && !connected {
                failures += 1;
            }
        }
    }
    let (mut w, p) = flat();
    w.weather.temperature_c = 30.;
    w.force_weather = Some(w.weather);
    for x in 0..64 {
        for y in 0..64 {
            w.grid.set(TilePos::new(x, y, 1), Tile::solid(M::SOIL));
        }
    }
    for dx in -10..=10 {
        for dy in -5..=5 {
            w.grid.set(p.offset(dx, dy, -1), Tile::solid(M::GRASS));
        }
    }
    w.rebuild_caches();
    w.drop_item(K::Log, 20, p);
    w.drop_item(K::Hide, 10, p);
    assert!(w.ignite(p, "test"));
    w.drop_item(K::Plank, 5, p);
    let mut path = vec![p];
    for _ in 0..20000 {
        w.step();
        let logs = w.items.iter().find(|x| x.kind == K::Log).unwrap();
        let hides = w.items.iter().find(|x| x.kind == K::Hide).unwrap();
        assert_eq!(logs.place, hides.place);
        assert_eq!((logs.count, hides.count), (20, 10));
        if let ItemPlace::Ground(q) = logs.place {
            if path.last() != Some(&q) {
                path.push(q)
            }
        }
        if w.fires.is_empty() {
            break;
        }
    }
    assert!(w.fires.is_empty());
    assert!(path.len() > 2);
    let planks = w
        .items
        .iter()
        .filter(|x| x.kind == K::Plank)
        .map(|x| x.count)
        .sum::<u32>();
    println!(
        "spread tick={} scorched={} moves={} end={:?} planks={planks}",
        w.tick(),
        w.scorched.len(),
        path.len() - 1,
        path.last().unwrap()
    );
    assert_eq!(planks, 0);
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(failures, 0, "unreachable displacement");
    }
}
