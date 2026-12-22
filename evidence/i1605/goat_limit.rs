//! #1605: count additions immediately around each daily pass.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    livestock,
    systems::animals,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H, TICKS_PER_YEAR as Y},
    world::gen::GenParams,
    World,
};
fn setup(seed: u64, kept: usize, wild: usize) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    let p = TilePos::new(30, 30, 2);
    let cid = w.found_community(p);
    for j in 0..wild + kept {
        let id = w.spawn_agent(Species::Goat, p.offset(j as i32, 0, 0));
        let a = w.agents.last_mut().unwrap();
        assert_eq!(a.id, id);
        a.born = -(2 * Y as i64);
        if j >= wild {
            a.kept = Some(cid);
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    w
}
fn run(seed: u64, kept: usize, wild: usize) -> [usize; 4] {
    let mut w = setup(seed, kept, wild);
    let mut out = [0; 4];
    for day in 0..60 {
        let t = day * D + 4 * H;
        for a in &mut w.agents {
            a.fed = t;
        }
        let n = w.agents.len();
        if wild == 0 && out[0] == 0 {
            assert!(w.agents.iter().all(|a| a.kept.is_some()));
        }
        if day == 0 || out[0] == 0 {
            let mut full = w.clone();
            full.meta.tick = t - 1;
            full.step();
            if full.agents.len() > n {
                assert!(full.agents[n..].iter().all(|a| a.kept.is_none()));
            }
            w.meta.tick = t;
            animals::step(&mut w);
            assert_eq!(full.agents.len(), w.agents.len());
        } else {
            w.meta.tick = t;
            animals::step(&mut w);
        }
        if w.agents.len() > n && out[0] == 0 {
            out[2] = day as usize + 1;
        }
        assert!(w.agents[n..]
            .iter()
            .all(|a| a.kept.is_none() && a.born == t as i64));
        out[0] += w.agents.len() - n;
        let n = w.agents.len();
        w.meta.tick = day * D + 11 * H + 321;
        livestock::step(&mut w);
        assert!(w.agents[n..]
            .iter()
            .all(|a| a.kept == Some(w.communities[0].id)));
        out[1] += w.agents.len() - n;
    }
    out[3] = w
        .agents
        .iter()
        .filter(|a| a.kept.is_none() && a.alive)
        .count();
    out
}
fn main() {
    assert_eq!(animals::wild_cap(Species::Goat), Some(8));
    let mut leaks = 0;
    let mut old = 0;
    for k in 0..12 {
        let seed = 4100 + 37 * k;
        let a = run(seed, 3, 0);
        let b = run(seed, 0, 2);
        let c = run(seed, 6, 2);
        let d = run(seed, 8, 2);
        println!("{seed} kept3={a:?} wild2={b:?} kept6wild2={c:?} kept8wild2={d:?}");
        if a[0] > 0 {
            leaks += 1;
        }
        assert!(b[0] > 0);
        assert_eq!((c[0], d[0]), (0, 0));
        let mut w = setup(seed, 1, 0);
        w.agents[0].born = -(20 * Y as i64);
        for day in 0..60 {
            w.meta.tick = day * D + 4 * H;
            animals::step(&mut w);
            if !w.agents[0].alive {
                assert_eq!(w.agents[0].death.as_deref(), Some("old age"));
                old += 1;
                break;
            }
        }
    }
    println!("kept-only runs with wild newborns {leaks}/12, old-age controls {old}/12");
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(leaks, 0);
    }
}
