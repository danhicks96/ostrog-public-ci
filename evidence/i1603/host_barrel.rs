//! #1603: follow a thirst decision through its first drink in a staged winter camp.
use hf_sim::{
    agents::Species,
    events::EventKind as E,
    ids::TilePos,
    mind::Activity as A,
    society::Palisade,
    structures::StructureKind,
    threat::{self, Band, BandState},
    time::TICKS_PER_HOUR,
    water::{self, DrinkSource},
    world::{gen::GenParams, Material as M, Tile, TileFlags},
    World,
};
fn main() {
    let mut base = World::generate(81001, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let home = TilePos::new(32, 32, 2);
    base.meta.founding_site = home;
    let gate = home.offset(-4, 0, 0);
    let camp = home.offset(-9, 0, 0);
    let start = 9 * TICKS_PER_HOUR + 313;
    base.meta.tick = start;
    base.weather.temperature_c = -8.;
    base.force_weather = Some(base.weather);
    let cid = base.found_community(home);
    base.place_structure(StructureKind::Barrel, home, M::WOOD, true);
    base.communities[0].water = 46;
    let siteid = base
        .overworld
        .sites
        .iter()
        .find(|s| s.people > 0)
        .unwrap()
        .id;
    let mut silent = 0;
    for (role, wall) in [
        ("host", "open"),
        ("host", "door"),
        ("host", "breach"),
        ("host", "sealed"),
        ("scout", "door"),
        ("scout", "breach"),
        ("resident", "door"),
        ("guest", "door"),
    ] {
        let mut w = base.clone();
        let start = if role == "scout" {
            19 * TICKS_PER_HOUR + 313
        } else {
            start
        };
        w.meta.tick = start;
        let id = w.spawn_agent(Species::Person, camp);
        if role == "resident" {
            w.agents[0].community = Some(cid);
        } else {
            w.agents[0].band = Some(77);
            let other = w.spawn_agent(Species::Person, camp);
            w.agents[1].band = Some(77);
            w.agents[1].needs.thirst = 1.;
            w.bands.push(Band {
                id: 77,
                site: siteid,
                site_name: "test".into(),
                members: vec![other, id],
                size: 2,
                camp,
                state: BandState::Camped(start),
                formed: start,
                want: 30,
                taken: 0,
                lost: 0,
                sighted: true,
                welcomed: false,
                pursuits: vec![],
                raiders: vec![],
                envoys: vec![],
                eaten: 0,
                night: 0,
                night_taken: 0,
                remembered: false,
                seen: vec![],
                captives: vec![],
                heard: vec![],
                host: role != "guest",
            });

            let who = w.spawn_agent(Species::Person, home.offset(25, 25, 0));
            w.agents[2].community = Some(cid);
            w.agents[2].needs.thirst = 1.;
            if role == "guest" {
                threat::welcome(&mut w, who, 77);
                assert!(w.bands[0].welcomed);
                w.agents[1].needs.thirst = 1.;
            }
        }
        if wall != "open" {
            let mut ring = vec![];
            for x in -4i32..=4 {
                for y in -4i32..=4 {
                    if x.abs().max(y.abs()) == 4 {
                        let p = home.offset(x, y, 0);
                        let mut t = Tile::solid(M::WOOD);
                        if p == gate && wall == "door" {
                            t.flags = TileFlags(TileFlags::DOOR);
                        }
                        w.grid.set(p, t);
                        ring.push(p);
                    }
                }
            }
            w.communities[0].palisade = Some(Palisade {
                ring,
                gate,
                begun: start - 200,
                stood: Some(start - 100),
                closed: true,
            });
            if wall == "breach" {
                hf_sim::siege::knock_down(&mut w, gate, None);
            }
        }
        let a = &mut w.agents[0];
        a.needs.thirst = 0.12;
        a.needs.hunger = 1.;
        a.needs.rest = 1.;
        a.needs.warmth = 1.;
        a.needs.social = 1.;
        a.activity = A::Idle;
        a.idle_ticks = 0;
        w.events.drain();
        w.last_events.clear();
        w.rebuild_caches();
        w.ensure_nav();
        let choice =
            water::nearest_knowing(&w, 0, camp, 60, &w.agents[0].knowledge, true).map(|s| s.source);
        assert_eq!(choice, (wall != "sealed").then_some(home));
        let food = home.offset(0, 3, 0);
        let meal = w.create_item(
            hf_sim::items::ItemKind::Meal,
            3,
            hf_sim::items::ItemPlace::Ground(food),
            1.0,
            "test",
        );
        let mut scout_gate = false;
        let mut saw = None;
        let mut any_drink = false;
        let mut raids = 0;
        let mut gate_seen = false;
        let mut drinking = false;
        for _ in 0..if role == "scout" { 3000 } else { 600 } {
            if role == "scout" {
                for j in 0..3 {
                    w.agents[j].needs.thirst = 1.;
                }
            }
            w.step();
            if role != "resident" {
                scout_gate |= w.agents[1].pos == gate;
                if saw.is_none() && w.bands[0].seen.contains(&(meal, food)) {
                    saw = Some((w.tick() - start, w.agents[0].pos, w.agents[1].pos));
                }
                any_drink |= w.agents[..2]
                    .iter()
                    .any(|a| matches!(a.activity, A::Drinking { .. }));
            }
            let a = &w.agents[0];
            gate_seen |= a.pos == gate;
            drinking |= matches!(a.activity,A::Drinking{source:Some(DrinkSource::Barrel{at,community}),..} if at==home&&community==cid);
            raids += w
                .last_events
                .iter()
                .filter(|e| matches!(e.kind, E::Raided { .. } | E::StoresRaided { .. }))
                .count();
            if w.communities[0].water != 46 {
                break;
            }
        }
        assert!(!w.communities[0].dissolved);
        let water = w.communities[0].water;
        let closed = w.communities[0].palisade.as_ref().is_some_and(|p| p.closed);
        let taken = w
            .bands
            .first()
            .map(|b| (b.taken, b.night_taken))
            .unwrap_or_default();
        println!("{role} {wall} elapsed {} gate {gate_seen} closed {closed} drink {drinking} water {water} thirst {:.3} raids {raids} counts {taken:?}",w.tick()-start,w.agents[0].needs.thirst);
        assert_eq!(closed, matches!(wall, "door" | "sealed"));
        println!("seen {saw:?} scout in gate {scout_gate}");
        if role == "scout" {
            assert!(!any_drink && water == 46);
            assert!(scout_gate && saw.is_some());
            continue;
        }
        if wall == "sealed" {
            assert_eq!(water, 46);
            assert!(saw.is_none() && !gate_seen);
            assert!(!drinking);
            continue;
        }
        assert!(drinking && water == 45 && w.agents[0].needs.thirst > 0.9);
        if wall == "door" {
            assert!(gate_seen);
        }
        assert_eq!((raids, taken), (0, (0, 0)));
        if role == "host" {
            assert!(w.bands[0].host && !w.bands[0].welcomed);
            assert_eq!(saw, Some((50, home.offset(0, 1, 0), camp)));
            silent += 1;
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(silent, 0);
    }
}
