//! #1692. Keep distant wolves in place and vary the local kill only.
use hf_sim::{
    agents::Species as S,
    ecology,
    events::EventKind as E,
    ids::TilePos,
    systems::animals,
    time::{TICKS_PER_DAY as D, TICKS_PER_YEAR as Y},
    world::{gen::GenParams, Material as M, Tile},
    World,
};
const FED: u32 = 0x6000_0001;
fn main() {
    let t = 12 * D + 120;
    let p = TilePos::new(2, 30, 2);
    let far = p.offset(60, 0, 0);
    let under = p.offset(0, 0, -4);
    let mut w = World::generate(1692, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.meta.autoplan = false;
    w.plants.clear();
    w.meta.tick = t - 1;
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                w.grid.set(under.offset(x, y, z), Tile::solid(M::GRANITE));
            }
        }
    }
    w.grid.set(under, Tile::AIR);
    for (s, pos) in [
        (S::Wolf, p.offset(1, 0, 0)),
        (S::Wolf, p.offset(0, 1, 0)),
        (S::Wolf, far),
        (S::Wolf, under),
        (S::Fox, far),
        (S::Deer, p),
    ] {
        w.spawn_agent(s, pos);
        let a = w.agents.last_mut().unwrap();
        a.born = t as i64 - 3 * Y as i64;
        a.fed = 1;
    }
    w.rebuild_caches();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    assert!(nav.reach(p, far) && !nav.reach(p, under) && w.grid.walkable(under));
    let mut failures = 0;
    for case in ["local", "no partner", "resting", "far prey"] {
        let mut u = w.clone();
        match case {
            "no partner" => u.agents[1].pos = far,
            "resting" => {
                u.agents[0].work_cooldowns.insert(FED, t + 1);
            }
            "far prey" => u.agents[5].pos = p.offset(5, 0, 0),
            _ => {}
        }
        let ready = animals::brings_down(&u, 5);
        let mut v = u.clone();
        v.meta.tick = t;
        animals::step(&mut v);
        u.step();
        let kill=u.last_events.iter().any(|e|matches!(&e.kind,E::Died{agent,cause} if *agent==u.agents[5].id&&cause=="brought down by wolves"));
        let flags = |z: &World| {
            z.agents[..5]
                .iter()
                .map(|a| {
                    (
                        a.fed,
                        *a.work_cooldowns.get(&FED).unwrap_or(&0),
                        ecology::starving(a, t, z.calendar().season).is_some(),
                        ecology::fit_to_bear(a, t),
                    )
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(kill, case == "local");
        let res = flags(&u);
        assert_eq!(res, flags(&v));
        println!("{case} enough {ready} kill {kill} {res:?}");
        assert_eq!(u.agents[2].pos, far);
        assert_eq!(u.agents[3].pos, under);
        assert_eq!(res[4], (1, 0, true, false));
        if kill {
            for k in 0..4 {
                assert_eq!(res[k], (t, t + 2 * D, false, true));
            }
            failures += 2;
        } else {
            assert_eq!(res[2], (1, 0, true, false));
            assert_eq!(res[3], res[2]);
        }
    }
    assert_eq!(failures, 2);
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(failures, 0);
    }
}
