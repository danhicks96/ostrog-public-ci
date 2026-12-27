// Exercise the daily journey decision directly in a staged world.
use hf_sim::{
    events::EventKind,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    journeys,
    save::{self, snapshot::Snapshot},
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::gen::GenParams,
    World,
};

fn roundtrip(w: &World) -> World {
    let bytes = save::encode(&Snapshot::capture(w)).unwrap();
    save::decode(&bytes).unwrap().restore()
}

#[test]
fn one_traveller_preflight_and_identity() {
    let mut w = World::generate(3471, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(6);
    w.meta.autoplan = false;
    w.ensure_nav();
    let cid = w.communities[0].id;
    let who = ids[0];
    for a in &mut w.agents {
        if a.community == Some(cid) {
            a.traits.list = if a.id == who {
                vec![hf_sim::mind::Trait::Curious]
            } else {
                vec![]
            };
        }
    }
    w.overworld
        .sites
        .iter_mut()
        .find(|s| s.people > 0)
        .unwrap()
        .known_by
        .push(cid);
    let at = w.agents.iter().find(|a| a.id == who).unwrap().pos;
    let held = w.create_item(ItemKind::Hammer, 1, ItemPlace::Held(who), 0.6, "test");
    let load = w.create_item(ItemKind::Jewel, 1, ItemPlace::Carried(who), 0.6, "test");
    let check = |w: &World, away: bool| {
        assert_eq!(
            w.agents.iter().filter(|a| a.id == who).count(),
            usize::from(!away)
        );
        assert_eq!(
            w.overworld.away.iter().filter(|a| a.id == who).count(),
            usize::from(away)
        );
        let a = w
            .agents
            .iter()
            .chain(w.overworld.away.iter())
            .find(|a| a.id == who)
            .unwrap();
        assert!(a.alive);
        assert_eq!(a.community, Some(cid));
        assert_eq!(a.journey.is_some(), away);
        for (id, place) in [(held, ItemPlace::Held(who)), (load, ItemPlace::Ground(at))] {
            let found: Vec<_> = w
                .items
                .iter()
                .filter(|x| x.id == id)
                .map(|x| x.place)
                .collect();
            assert_eq!(found, [place]);
        }
    };
    for day in 15..800 {
        w.meta.tick = day * D + 7 * H + 23;
        w.events.pending.clear();
        journeys::step(&mut w);
        if w.overworld.away.iter().any(|a| a.id == who) {
            break;
        }
    }
    check(&w, true);
    println!(
        "staged departure tick {} person {:?} tool {:?} cargo {:?}",
        w.meta.tick, who, held, load
    );
    assert_eq!(
        w.events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::WentAway { agent, .. } if agent == who))
            .count(),
        1
    );
    let mut w = roundtrip(&w);
    w.ensure_nav();
    check(&w, true);
    let due = w
        .overworld
        .away
        .iter()
        .find(|a| a.id == who)
        .unwrap()
        .journey
        .as_ref()
        .unwrap()
        .0;
    w.meta.tick = due;
    w.communities[0].dissolved = true;
    w.events.pending.clear();
    let before = save::encode(&Snapshot::capture(&w)).unwrap();
    journeys::step(&mut w);
    check(&w, true);
    assert!(
        save::encode(&Snapshot::capture(&w)).unwrap() == before,
        "closed home wrote snapshot"
    );
    assert!(w.events.pending.is_empty());
    w.communities[0].dissolved = false;
    // Prevent a fresh departure on the same tick as return.
    w.overworld
        .away
        .iter_mut()
        .find(|a| a.id == who)
        .unwrap()
        .traits
        .list
        .clear();
    journeys::step(&mut w);
    check(&w, false);
    assert_eq!(
        w.events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::CameBack { agent, .. } if agent == who))
            .count(),
        1
    );
    let mut w = roundtrip(&w);
    w.ensure_nav();
    check(&w, false);
    w.events.pending.clear();
    journeys::step(&mut w);
    check(&w, false);
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::CameBack { agent, .. } if agent == who)));
    println!("closed home preserved snapshot, accepted return tick {due}, two snapshots and no duplicate");
}
