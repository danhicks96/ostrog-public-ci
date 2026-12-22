//! #1616. Check debit in both directions and replay from a mid-series snapshot.
use hf_sim::{
    agents::Species,
    fish,
    ids::TilePos as P,
    save,
    time::TICKS_PER_HOUR as H,
    world::{gen::GenParams, TileFlags},
    World,
};
fn connected(w: &World, a: P, b: P) -> bool {
    let mut todo = vec![a];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(p) = todo.pop() {
        if p == b {
            return true;
        }
        if !seen.insert(p) {
            continue;
        }
        for (x, y, z) in [
            (1, 0, 0),
            (-1, 0, 0),
            (0, 1, 0),
            (0, -1, 0),
            (0, 0, 1),
            (0, 0, -1),
        ] {
            let q = p.offset(x, y, z);
            if w.grid.in_bounds(q) && w.grid.get(q).is_water() {
                todo.push(q);
            }
        }
    }
    false
}
fn series(w: &mut World, a: P, b: P, restore: bool) -> (f32, f32, usize) {
    for h in 1..=12 {
        if restore && h == 7 {
            let bytes = save::encode(&save::snapshot::Snapshot::capture(w)).unwrap();
            *w = save::decode(&bytes).unwrap().restore();
        }
        w.weather.temperature_c = 18.;
        w.meta.tick = h * H;
        assert!(!fish::is_ice(w, a));
        fish::caught(w, 0, a);
    }
    (fish::stock(w, a), fish::stock(w, b), w.fish.len())
}
fn compare(name: &str, w: &World, a: P, b: P, same: bool) -> usize {
    assert!(w.grid.get(a).is_water() && w.grid.get(b).is_water());
    assert_eq!(connected(w, a, b), same);
    let mut bad = 0;
    for (p, q) in [(a, b), (b, a)] {
        assert_eq!((fish::stock(w, p), fish::stock(w, q)), (24., 24.));
        let r = series(&mut w.clone(), p, q, false);
        assert_eq!(r, series(&mut w.clone(), p, q, true));
        println!("{name} fish={p:?} other={q:?} result={r:?}");
        assert!(r.0 < 24.);
        if r.1 != if same { r.0 } else { 24. } {
            bad += 1;
        }
    }
    bad
}
fn main() {
    let mut w = World::opening_world(3);
    let a = P::new(67, 8, -9);
    let b = P::new(64, 1, 2);
    w.ensure_nav();
    for c in &mut w.grid.caverns {
        if c.pool && c.contains(P::new(a.x, a.y, c.centre.z)) {
            c.opened = true;
        }
    }
    assert!([(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .any(|(x, y)| {
            let p = a.offset(x, y, 0);
            w.grid.walkable(p) && !w.grid.get(p).is_water() && fish::cave_spot(&w, p) == Some(a)
        }));
    let mut bad = compare("generated", &w, a, b, false);
    let mut base = World::generate(5617, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.spawn_agent(Species::Person, P::new(20, 20, 2));
    for site in ["split", "straddle", "inside"] {
        let mut w = base.clone();
        let a = P::new(if site == "straddle" { 30 } else { 18 }, 18, 2);
        let b = if site == "split" {
            a.offset(6, 6, 0)
        } else {
            a.offset(3, 3, 0)
        };
        for x in 0..64 {
            for y in 0..64 {
                let p = P::new(x, y, 2);
                if p == a
                    || (if site == "split" {
                        x >= 24 && x <= 30 && y >= 24 && y <= 30
                    } else {
                        x >= a.x && x <= b.x && y >= a.y && y <= b.y
                    })
                {
                    let mut t = w.grid.get(p);
                    t.flags = t.flags.with(TileFlags::WATER);
                    w.grid.set(p, t);
                }
            }
        }
        w.rebuild_caches();
        bad += compare(site, &w, a, b, site != "split");
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "water stock isolation/sharing");
    }
}
