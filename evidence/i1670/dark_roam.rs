//! #1670. Select an ordinary roam at a reproducible stripe. Replay through world steps.
use hf_sim::{
    agents::Species as S,
    ids::TilePos,
    mind::Activity,
    structures::StructureKind as K,
    systems::animals,
    underground::{firelight_at as light, rebuild_lights},
    world::{
        gen::{caverns::Cavern, GenParams},
        Material as M, Tile,
    },
    World,
};
fn main() {
    let mut base = World::generate(2, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let c = TilePos::new(30, 30, 0);
    let p = c.offset(-8, 0, 0);
    let q = c.offset(8, 0, 0);
    base.grid.caverns = vec![Cavern {
        name: "Loop".into(),
        centre: c,
        rx: 8,
        ry: 7,
        pool: false,
        deep: true,
        opened: false,
        underworld: false,
        breach: None,
        sealed: false,
        gate_of: None,
        keeper: None,
    }];
    for x in -10..=10 {
        for y in -2..=9 {
            for z in -1..=1 {
                base.grid.set(c.offset(x, y, z), Tile::solid(M::GRANITE));
            }
        }
    }
    for x in -8..=8 {
        for y in [0, 7] {
            base.grid.set(c.offset(x, y, 0), Tile::AIR);
        }
    }
    for x in [-8, 8] {
        for y in 1..=6 {
            base.grid.set(c.offset(x, y, 0), Tile::AIR);
        }
    }
    let mut avoidable = 0;
    for species in [S::Crawler, S::BlindCaveBear] {
        let mut trial = base.clone();
        trial.spawn_agent(species, p);
        trial.rebuild_caches();
        trial.ensure_nav();
        let orig = trial.agents[0].clone();
        let tick = (1..5000)
            .map(|i| i * animals::STRIPE)
            .find(|&t| {
                trial.agents[0] = orig.clone();
                trial.meta.tick = t;
                animals::step(&mut trial);
                matches!(trial.agents[0].activity,Activity::Wandering{to} if to==q)
            })
            .unwrap();
        for arm in ["both", "unlit", "detour_only", "shortcut_only"] {
            let mut w = base.clone();
            if arm == "detour_only" {
                w.grid.set(c.offset(-3, 0, 0), Tile::solid(M::GRANITE));
            }
            if arm == "shortcut_only" {
                w.grid.set(c.offset(0, 7, 0), Tile::solid(M::GRANITE));
            }
            w.spawn_agent(species, p);
            w.place_structure(K::Hearth, c, M::STONE_BLOCK, arm != "unlit");
            w.heat_until.insert(w.structures[0].id, tick + 2000);
            w.rebuild_caches();
            w.ensure_nav();
            rebuild_lights(&mut w);
            assert!(light(&w, p) <= 0.1 && light(&w, q) <= 0.1);
            assert_eq!(light(&w, c) > 0.1, arm != "unlit");
            w.meta.tick = tick - 1;
            w.step();
            assert!(matches!(w.agents[0].activity,Activity::Wandering{to} if to==q));
            let mut seen = vec![p];
            for _ in 0..1000 {
                let at = w.agents[0].pos;
                if at != *seen.last().unwrap() {
                    seen.push(at);
                }
                if at == q {
                    break;
                }
                w.step();
            }
            assert_eq!(seen.last(), Some(&q));
            let lit = seen.iter().filter(|&&a| light(&w, a) > 0.1).count();
            println!(
                "{species:?} {tick} {arm} steps={} lit={lit} center={} elapsed={}",
                seen.len() - 1,
                seen.contains(&c),
                w.meta.tick - tick
            );
            match arm {
                "both" if lit > 0 => avoidable += 1,
                "unlit" => assert!(seen.contains(&c) && lit == 0),
                "shortcut_only" => assert!(lit > 0),
                "detour_only" => assert_eq!(lit, 0),
                _ => (),
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(avoidable, 0);
    }
}
