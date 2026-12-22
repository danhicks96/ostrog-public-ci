//! #1651. Seven adults, fixed deference, just the nightly keeper decision tick.
use hf_sim::{
    agents::Species,
    events::EventKind as E,
    ids::TilePos,
    justice::Domain,
    keepers::{keeper_of, Keeper},
    mind::{
        beliefs::{Source, Topic},
        Activity,
    },
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2981, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(30, 30, 2);
    base.meta.founding_site = p;
    let cid = base.found_community(p);
    let tick = 11 * D + 17 * H + 600;
    base.meta.tick = tick - 1;
    for j in 0..7 {
        base.spawn_agent(Species::Person, p.offset(j, 0, 0));
        let a = base.agents.last_mut().unwrap();
        a.community = Some(cid);
        assert!(!a.is_child(tick));
        a.beliefs
            .hold(Topic::DeitySigns, 0.5, 0.6, Source::Culture(0), 0);
    }
    let old = base.agents[0].id;
    let rival = base.agents[1].id;
    base.faith.keepers.push(Keeper {
        community: cid,
        agent: old,
        since: D,
        challenged: D,
    });
    let mut bad = 0;
    for arm in [
        "awake",
        "sleep",
        "wake",
        "sealed",
        "lose",
        "sleep_lose",
        "recent",
        "ineligible",
        "dead_support",
    ] {
        let mut w = base.clone();
        let n = if arm.ends_with("lose") { 1 } else { 3 };
        for j in 2..7 {
            let mut v = [0.; 4];
            v[Domain::Spirit as usize] = if j < 2 + n { 1.5 } else { 0.3 };
            w.agents[j]
                .defers
                .push((if j < 2 + n { rival } else { old }, v));
        }
        if matches!(arm, "sleep" | "wake" | "sealed" | "sleep_lose") {
            w.agents[1].activity = Activity::Sleeping {
                bed: None,
                until: tick + H,
            };
            w.agents[1].needs.rest = 0.1;
        }
        if arm == "wake" {
            w.agents[1].activity = Activity::Idle;
        }
        if arm == "sealed" {
            let q = p.offset(-15, 0, 0);
            w.agents[1].pos = q;
            for x in -1..=1 {
                for y in -1..=1 {
                    if (x, y) != (0, 0) {
                        w.grid
                            .set(q.offset(x, y, 0), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
        if arm == "recent" {
            w.faith.keepers[0].challenged = tick - D;
        }
        if arm == "ineligible" {
            w.agents[1]
                .beliefs
                .hold(Topic::DeitySigns, -1., 1., Source::Culture(0), 0);
        }
        if arm == "dead_support" {
            for j in 2..5 {
                w.agents[j].alive = false;
            }
        }
        w.rebuild_caches();
        w.ensure_nav();
        let at = w.agents[1].pos;
        let sleep = w.agents[1].activity.is_asleep();
        let before = w.faith.keepers[0].challenged;
        if arm == "sealed" {
            assert!(!w.nav.as_ref().unwrap().reach(p, at));
        }
        w.step();
        let event = w
            .last_events
            .iter()
            .chain(w.events.pending.iter())
            .find_map(|e| match e.kind {
                E::KeeperChallenged {
                    by,
                    won,
                    with_by,
                    with_keeper,
                    ..
                } if by == rival => {
                    assert_eq!(e.at, Some(at));
                    Some((won, with_by, with_keeper))
                }
                _ => None,
            });
        let changed = keeper_of(&w, cid) == Some(rival);
        let spent = w.faith.keepers[0].challenged != before;
        println!("{arm} asleep_before={sleep} asleep_after={} event={event:?} changed={changed} spent={spent}",w.agents[1].activity.is_asleep());
        if sleep {
            assert!(w.agents[1].activity.is_asleep());
            if changed || spent || event.is_some() {
                bad += 1;
            }
        } else if matches!(arm, "awake" | "wake") {
            assert_eq!(event, Some((true, 3, 2)));
            assert!(changed && spent);
        } else if arm == "lose" {
            assert_eq!(event, Some((false, 1, 4)));
            assert!(!changed && spent);
        } else {
            assert!(!changed && !spent && event.is_none());
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
