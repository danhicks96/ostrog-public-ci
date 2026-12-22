//! #1696. Hold the successful parents fixed as population crosses the wild cap.
use hf_sim::{
    agents::Species as S,
    ids::TilePos,
    systems::animals,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H, TICKS_PER_YEAR as Y},
    world::gen::GenParams,
    World,
};
fn run(seed: u64, s: S, n: usize) -> Vec<i32> {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    let t = D + 4 * H;
    w.meta.tick = t - 1;
    for x in 0..n {
        let p = TilePos::new(10 + x as i32, 20, 2);
        w.spawn_agent(s, p);
        let a = w.agents.last_mut().unwrap();
        a.fed = t - 1;
        a.born = t as i64 - 2 * Y as i64;
        assert!(a.kept.is_none());
    }
    w.rebuild_caches();
    w.ensure_nav();
    let mut u = w.clone();
    u.meta.tick = t;
    animals::step(&mut u);
    w.step();
    let kids = |v: &World| {
        assert!(v
            .agents
            .iter()
            .all(|a| a.alive && a.species == s && a.kept.is_none()));
        v.agents[n..]
            .iter()
            .map(|a| {
                assert_eq!(a.born, t as i64);
                a.pos.x
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(kids(&u), kids(&w));
    kids(&w)
}
fn main() {
    let mut overflow = 0;
    for (s, seed, positions) in [(S::Goat, 38, [13, 15]), (S::Hare, 3, [11, 22])] {
        let cap = animals::wild_cap(s).unwrap();
        for slots in [2, 1, 0] {
            let n = cap - slots;
            let x = run(seed, s, n);
            println!(
                "{s:?} seed {seed} start {n} cap {cap} newborn x {x:?} total {}",
                n + x.len()
            );
            if slots == 0 {
                assert!(x.is_empty());
            } else {
                assert_eq!(positions.as_slice(), x.as_slice());
            }
            overflow += (n + x.len()).saturating_sub(cap);
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(overflow, 0);
    }
}
