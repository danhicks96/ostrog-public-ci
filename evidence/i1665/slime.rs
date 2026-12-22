//! #1665. Fed slime, no threats or prey, two shores. Count actual returns and goals.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    mind::Activity,
    structures::StructureKind as K,
    time::TICKS_PER_HOUR as H,
    underground::{firelight_at as light, rebuild_lights},
    world::{gen::GenParams, Material as M, Shape, Tile, TileFlags},
    World,
};
fn main() {
    let p = TilePos::new(30, 30, 0);
    let safe = p.offset(11, 0, 0);
    let near = p.offset(3, 0, 0);
    let mut bad = 0;
    for seed in [3, 7, 10] {
        let mut base = World::generate(seed, GenParams::small());
        base.flatten(0, 0, 64, 64, 1);
        base.plants.clear();
        base.meta.autoplan = false;
        base.meta.tick = 8 * H + 1;
        for x in -14..=14 {
            for y in -10..=10 {
                for z in -1..=1 {
                    base.grid.set(
                        p.offset(x, y, z),
                        if z == 0 {
                            Tile::AIR
                        } else {
                            Tile::solid(M::GRANITE)
                        },
                    );
                }
            }
        }
        for arm in [
            "both",
            "dark_only",
            "unlit",
            "unlit_same",
            "home",
            "dark_home",
        ] {
            let mut w = base.clone();
            let lit = !arm.starts_with("unlit");
            if !arm.ends_with("home") {
                for shore in [near, safe] {
                    if arm == "dark_only" && shore == near {
                        continue;
                    }
                    w.grid.set(
                        shore.offset(0, -1, 0),
                        Tile {
                            shape: Shape::Floor,
                            material: M::WATER,
                            flags: TileFlags(TileFlags::WATER),
                        },
                    );
                }
            }
            let who = w.spawn_agent(
                Species::Slime,
                p.offset(if arm == "unlit" { 6 } else { 2 }, 0, 0),
            );
            w.creatures.nests = vec![(who, if arm == "dark_home" { safe } else { p })];
            w.agents[0].needs.hunger = 1.;
            w.place_structure(K::Hearth, p, M::STONE_BLOCK, lit);
            w.heat_until.insert(w.structures[0].id, 13 * H);
            w.rebuild_caches();
            w.ensure_nav();
            rebuild_lights(&mut w);
            let mut was = lit;
            let mut escaped = None;
            let mut returns = 0;
            let mut on = 0;
            let mut goals = 0;
            let mut moves = 0;
            let mut path_only = 0;
            for t in 1..=2 * H {
                let old = w.agents[0].pos;
                w.step();
                let a = &w.agents[0];
                assert!(a.alive && a.needs.hunger >= 0.6 && w.fires.is_empty());
                assert_eq!(light(&w, p) > 0.1, lit);
                if old != a.pos {
                    moves += 1;
                }
                let now = light(&w, a.pos) > 0.1;
                if now {
                    on += 1;
                }
                if was && !now && escaped.is_none() {
                    escaped = Some(t);
                    assert!(w.nav.as_ref().unwrap().reach(a.pos, safe));
                    assert_eq!(a.pos, p.offset(6, 0, 0));
                    assert_eq!(light(&w, safe), 0.);
                }
                if was && !now && arm == "both" {
                    assert!(
                        w.nav.as_ref().unwrap().reach(a.pos, safe)
                            && a.pos.dist(safe.offset(0, -1, 0)) <= 6
                    );
                }
                if !was && now {
                    returns += 1;
                    if let Activity::Wandering { to } = a.activity {
                        if light(&w, to) > 0.1 {
                            goals += 1;
                        } else {
                            path_only += 1;
                        }
                    }
                }
                was = now;
            }
            println!("{seed} {arm} escape={escaped:?} moves={moves} returns={returns} lit_target={goals} path_only={path_only} lit_ticks={on} end={}",w.agents[0].pos);
            if arm == "both" && goals >= 2 {
                bad += 1;
            }
            if matches!(arm, "dark_only" | "dark_home" | "unlit") {
                assert_eq!(returns, 0);
                assert!(moves > 0);
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
