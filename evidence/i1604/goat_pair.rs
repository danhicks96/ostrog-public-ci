//! #1604. Isolate the daily kept-herd pass and check its first birth via World::step.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    livestock,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material as M, Tile},
    World,
};
fn run(case: &str) -> Vec<u64> {
    let mut w = World::generate(2851, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    let a = TilePos::new(12, 30, 2);
    let b = a.offset(35, 0, 0);
    let c = b.offset(1, 0, 0);
    let cid = w.found_community(b);
    let sealed = matches!(case, "sealed" | "first" | "last");
    if sealed {
        for x in -1..=1 {
            for y in -1..=1 {
                for z in 0..=1 {
                    if (x, y, z) != (0, 0, 0) {
                        let t = a.offset(x, y, z);
                        w.grid.set(t, Tile::solid(M::GRANITE));
                        assert!(!w.grid.walkable(t));
                    }
                }
            }
        }
    }
    let start = match case {
        "alone" => vec![b],
        "near" => vec![b, c],
        "first" => vec![a, b, c],
        "last" => vec![b, c, a],
        _ => vec![a, b],
    };
    for &p in &start {
        w.spawn_agent(Species::Goat, p);
        w.agents.last_mut().unwrap().kept = Some(cid);
    }
    w.rebuild_caches();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    assert!(start.iter().all(|p| w.grid.walkable(*p)));
    assert_eq!(nav.reach(a, b), !sealed);
    assert!(nav.reach(b, c));
    let mut before = Some(w.clone());
    let mut days = vec![];
    let mut ages = vec![];
    for d in 1..=200 {
        let t = d * D + 11 * H + 321;
        let n = w.agents.len();
        w.meta.tick = t;
        livestock::step(&mut w);
        if w.agents.len() > n {
            let kid = &w.agents[n];
            assert_eq!(kid.kept, Some(cid));
            assert_eq!(kid.pos, start[0]);
            assert!(kid.born < t as i64);
            ages.push(kid.age_years(t));
            days.push(d);
            if days.len() == 1 {
                let mut full = before.take().unwrap();
                full.meta.tick = t - 1;
                full.step();
                assert_eq!(full.agents.len(), n + 1);
                let actual = &full.agents[n];
                assert_eq!((actual.pos, actual.kept), (kid.pos, Some(cid)));
                assert_eq!(actual.born, kid.born);
                println!("{case} tick {t} full age {}", actual.age_years(t));
            }
        }
    }
    println!(
        "{case} herd {} cell {} days {days:?} ages {ages:?}",
        w.agents.len(),
        w.agents.iter().filter(|g| g.pos == a).count()
    );
    days
}
fn main() {
    assert!(run("alone").is_empty());
    let a = run("sealed");
    assert!(!a.is_empty());
    for case in ["far", "near", "first", "last"] {
        assert_eq!(run(case), a);
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert!(a.is_empty(), "no reachable pair");
    }
}
