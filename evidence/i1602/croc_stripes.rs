//! #1602. Compare stripe calls and an uninterrupted 201-tick run.
use hf_sim::{
    agents::Species as S,
    events::EventKind as E,
    ids::TilePos,
    mind::perception::can_see,
    systems::animals::{self, STRIPE},
    time::TICKS_PER_DAY as D,
    world::{gen::GenParams, Material as M, Shape, Tile, TileFlags},
    World,
};
const KEY: u32 = 0x6000_0000;
fn main() {
    let mut base = World::generate(2985, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(30, 30, 0);
    for x in -15..=6 {
        for y in -2..=2 {
            for z in -1..=2 {
                base.grid.set(p.offset(x, y, z), Tile::solid(M::GRANITE));
            }
        }
    }
    let mut unexpected = 0;
    for case in [
        "open", "preset", "wall", "far", "dry", "deer", "above", "expired",
    ] {
        let mut w = base.clone();
        let q = p.offset(
            if case == "far" { 3 } else { 2 },
            0,
            i32::from(case == "above"),
        );
        for t in [p, q] {
            w.grid.set(t, Tile::AIR);
        }
        if case == "far" {
            w.grid.set(p.offset(2, 0, 0), Tile::AIR);
        }
        if case != "wall" {
            w.grid.set(p.offset(1, 0, 0), Tile::AIR);
        }
        if case != "dry" {
            w.grid.set(
                q.offset(0, 1, 0),
                Tile {
                    shape: Shape::Floor,
                    material: M::WATER,
                    flags: TileFlags(TileFlags::WATER),
                },
            );
        }
        let beast = w.spawn_agent(S::CaveCroc, p);
        let target = w.spawn_agent(if case == "deer" { S::Deer } else { S::Person }, q);
        w.rebuild_caches();
        w.ensure_nav();
        assert!(w.grid.walkable(p) && w.grid.walkable(q) && !w.grid.walkable(p.offset(-14, 0, 0)));
        let los = can_see(&w.grid, p, q);
        let reach = w.nav.as_ref().unwrap().reach(p, q);
        if case == "wall" {
            assert!(!los && !reach);
        }
        if matches!(case, "open" | "far") {
            assert!(los && reach);
        }
        let start = 40 * 181;
        if case == "preset" || case == "expired" {
            w.agents[0].work_cooldowns.insert(
                KEY,
                if case == "preset" {
                    start + 4 * D
                } else {
                    start
                },
            );
        }
        let hit =
            |e: &E| matches!(e,E::Attacked{animal,agent,..} if *animal==beast&&*agent==target);
        let mut full = w.clone();
        full.meta.tick = start - 1;
        let mut live = vec![];
        for _ in 0..=5 * STRIPE {
            full.step();
            if full.last_events.iter().any(|e| hit(&e.kind)) {
                live.push(full.tick());
            }
        }
        let mut stripes = vec![];
        let mut blocked = 0;
        for k in 0..6 {
            let t = start + k * STRIPE;
            w.meta.tick = t;
            let until = w.agents[0].work_cooldowns.get(&KEY).copied().unwrap_or(0);
            w.events.drain();
            animals::step(&mut w);
            if w.events.pending.iter().any(|e| hit(&e.kind)) {
                stripes.push((t, w.agents[0].work_cooldowns[&KEY]));
                if until > t || case == "wall" {
                    blocked += 1;
                }
            }
        }
        println!("{case} sight {los} reachable {reach} attacks and deadlines {stripes:?} premature or walled {blocked} full {live:?}");
        if matches!(case, "far" | "above" | "deer" | "dry") {
            assert!(stripes.is_empty() && live.is_empty());
        } else {
            assert_eq!(stripes.len(), 6);
            assert_eq!(stripes.iter().map(|p| p.0).collect::<Vec<_>>(), live);
        }
        unexpected += blocked;
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(unexpected, 0);
    }
}
