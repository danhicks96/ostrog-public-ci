//! #1673. Same seven mushrooms behind granite, beyond range or linked by a passage.
use hf_sim::{
    cave_life,
    ids::TilePos,
    plants::{Plant, PlantKind::Mushroom},
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(27120, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.grid.caverns.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(24, 30, 0);
    for dx in -3..=16 {
        for dy in -3..=3 {
            for dz in -1..=1 {
                base.grid
                    .set(p.offset(dx, dy, dz), Tile::solid(Material::GRANITE));
            }
        }
    }
    for x in [-1, 4, 11] {
        for dx in x..=x + 2 {
            for dy in -1..=1 {
                base.grid.set(p.offset(dx, dy, 0), Tile::AIR);
            }
        }
    }
    base.plants.push(Plant::new(p, Mushroom, 1., 0));
    let mut curves = vec![];
    for arm in ["empty", "far", "sealed", "connected"] {
        let mut w = base.clone();
        let connected = arm == "connected";
        if connected {
            for x in 2..=3 {
                w.grid.set(p.offset(x, 0, 0), Tile::AIR);
            }
        }
        if arm != "empty" {
            for i in 0..7 {
                let q = p.offset((if arm == "far" { 11 } else { 4 }) + i / 3, i % 3 - 1, 0);
                assert_eq!(q.dist(p) <= 6, arm != "far");
                w.plants.push(Plant::new(q, Mushroom, 1., 0));
            }
        }
        w.rebuild_caches();
        w.ensure_nav();
        for pl in &w.plants {
            assert!(w.grid.walkable(pl.pos) && hf_sim::underground::below(&w, pl.pos));
            assert_eq!(
                w.nav.as_ref().unwrap().reach(p, pl.pos),
                pl.pos == p || connected
            );
        }
        let mut curve = vec![];
        for day in 1..=200 {
            w.meta.tick = day * D + 3 * H + 443;
            if day <= 5 {
                w.step();
            } else {
                w.meta.tick += 1;
                cave_life::step(&mut w);
            }
            curve.push(
                w.plants
                    .iter()
                    .filter(|pl| pl.kind == Mushroom && pl.alive && pl.pos.dist(p) <= 1)
                    .count(),
            );
        }
        let first = curve.iter().position(|&v| v > 1).map(|i| i + 1);
        println!(
            "{arm} first={first:?} left5={} left200={} all={}",
            curve[4],
            curve[199],
            w.plants.len()
        );
        if connected {
            assert_eq!(w.plants.len(), 8);
        }
        curves.push(curve);
    }
    assert_eq!(curves[0][199], 8);
    assert_eq!(curves[1][199], 8);
    assert_eq!(curves[3][199], 1);
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(curves[2][199], curves[0][199]);
    }
}
