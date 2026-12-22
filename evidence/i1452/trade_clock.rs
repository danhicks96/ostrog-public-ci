//! #1452: track both legs before the walk, part way, on arrival and if interrupted.
use hf_sim::{
    agents::Species,
    events::EventKind as E,
    ids::TilePos,
    items::{
        ItemKind::{Log, StoneBlock},
        ItemPlace::{Carried, Ground},
    },
    mind::Activity,
    systems::society,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(63, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.meta.autoplan = false;
    base.plants.clear();
    let a = TilePos::new(10, 30, 2);
    let b = a.offset(42, 0, 0);
    for p in [a, b] {
        let c = base.found_community(p);
        let id = base.spawn_agent(Species::Person, p);
        let m = base.agents.last_mut().unwrap();
        m.community = Some(c);
        m.needs.hunger = 1.;
        m.needs.thirst = 1.;
        m.needs.rest = 1.;
        base.communities.last_mut().unwrap().members.push(id);
    }
    let id = base.agents[0].id;
    let stock = |w: &World| {
        let count = |k, p| {
            w.items
                .iter()
                .filter(|it| it.kind == k && matches!(it.place,Ground(q) if q.dist(p)<=18))
                .map(|i| i.count)
                .sum::<u32>()
        };
        let cargo = w
            .items
            .iter()
            .filter(|it| matches!(it.kind, Log | StoneBlock) && it.place == Carried(id))
            .map(|i| i.count)
            .sum::<u32>();
        [
            count(Log, a),
            count(Log, b),
            count(StoneBlock, a),
            count(StoneBlock, b),
            cargo,
        ]
    };
    for case in ["open", "one-way", "low", "off-hour", "sealed"] {
        let mut w = base.clone();
        let logs = if case == "low" { 13 } else { 24 };
        let blocks = if case == "one-way" { 0 } else { 12 };
        w.drop_item(Log, logs, a);
        if blocks > 0 {
            w.drop_item(StoneBlock, blocks, b);
        }
        if case == "sealed" {
            for x in -1..=1 {
                for y in -1..=1 {
                    if x != 0 || y != 0 {
                        w.grid
                            .set(b.offset(x, y, 0), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
        w.rebuild_caches();
        w.ensure_nav();
        assert_eq!(w.nav.as_ref().unwrap().reach(a, b), case != "sealed");
        let t = D + if case == "off-hour" { 14 } else { 15 } * H;
        let before = stock(&w);
        assert_eq!(before, [logs, 0, 0, blocks, 0]);
        w.meta.tick = t - 1;
        let mut direct = w.clone();
        direct.meta.tick = t;
        society::step(&mut direct);
        w.step();
        let after = stock(&w);
        assert_eq!(stock(&direct), after);
        let traded = w
            .last_events
            .iter()
            .any(|e| matches!(e.kind,E::Traded{carrier,..} if carrier==id));
        println!(
            "{case} tick {t} traded {traded} distance {} before {before:?} after {after:?}",
            w.agents[0].pos.dist(b)
        );
        if !matches!(case, "open" | "one-way") {
            assert!(!traded);
            assert_eq!(before, after);
            continue;
        }
        assert!(traded);
        assert_eq!(direct.agents[0].pos, a);
        assert!(w.agents[0].pos.dist(b) >= 41);
        assert!(matches!(direct.agents[0].activity,Activity::Wandering{to} if to==b));
        let back = blocks.min(8);
        assert_eq!(after, [logs - 8, 8, back, blocks - back, 0]);
        let mut stalled = w.clone();
        stalled.agents[0].path.clear();
        stalled.agents[0].set_activity(Activity::Idle);
        let mut arrived = None;
        for dt in 1..=400 {
            w.step();
            stalled.step();
            assert_eq!(stock(&w), after);
            assert_eq!(stock(&stalled), after);
            if w.agents[0].pos == b {
                arrived = Some(dt);
                break;
            }
        }
        println!(
            "arrival +{} cancelled distance {} both {:?}",
            arrived.unwrap(),
            stalled.agents[0].pos.dist(b),
            stock(&w)
        );
        assert!(stalled.agents[0].pos.dist(b) > 10);
        if std::env::var_os("ACCEPT").is_some() {
            assert_eq!(after[1], 0, "no delivery at dispatch");
        }
    }
}
