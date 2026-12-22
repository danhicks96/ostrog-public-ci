//! #1663. Compare welcome, mutual contact and actual tale receipt on the same decision.
use hf_sim::{
    agents::Species,
    events::EventKind,
    ids::TilePos,
    lore::{Claim, Tale},
    mind::Activity,
    threat::{self, Band, BandState},
    world::{gen::GenParams, Tile},
    World,
};
fn main() {
    let mut base = World::generate(5923, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let tick = 10813;
    let camp = TilePos::new(12, 30, 2);
    let home = camp.offset(10, 0, 0);
    base.meta.founding_site = home;
    base.meta.tick = tick - 1;
    let cid = base.found_community(home);
    let site = base
        .overworld
        .sites
        .iter()
        .find(|s| s.people > 0)
        .unwrap()
        .id;
    let e = base.spawn_agent(Species::Person, camp);
    base.agents[0].community = Some(cid);
    base.agents[0].tales.push(Tale {
        site: 43,
        claim: Claim::Fire,
        teller: None,
        heard: tick - 100,
        how: "test".into(),
    });
    let mut bad = 0;
    for full in [false, true] {
        for arm in [
            "present", "empty", "one", "asleep", "sleepers", "below", "distant", "unlisted",
        ] {
            let mut w = base.clone();
            let sleep = Activity::Sleeping {
                bed: None,
                until: tick + 1000,
            };
            match arm {
                "asleep" => {
                    w.agents[0].activity = sleep.clone();
                    w.agents[0].needs.rest = 0.1;
                }
                "below" => {
                    let p = camp.offset(0, 0, -1);
                    w.grid.set(p, Tile::AIR);
                    let mut t = Tile::solid(hf_sim::world::Material::STONE_BLOCK);
                    t.shape = hf_sim::world::Shape::Floor;
                    w.grid.set(camp, t);
                    w.agents[0].pos = p;
                }
                "distant" => w.agents[0].pos = camp.offset(-10, 12, 0),
                _ => (),
            }
            let mut members = vec![];
            for j in 0..6 {
                let far = arm == "empty" || arm == "one" && j != 0;
                let q = camp.offset(if far { 35 } else { 1 } + j % 2, j / 2 - 1, 0);
                let m = w.spawn_agent(Species::Person, q);
                members.push(m);
                let a = w.agents.last_mut().unwrap();
                a.band = Some(77);
                if arm == "sleepers" {
                    a.activity = sleep.clone();
                    a.needs.rest = 0.1;
                }
            }
            w.bands.push(Band {
                id: 77,
                site,
                site_name: "test".into(),
                members: members.clone(),
                size: 6,
                camp,
                state: BandState::Camped(tick - 1),
                formed: tick - 1,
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
                host: false,
            });
            w.rebuild_caches();
            w.ensure_nav();
            if arm != "unlisted" {
                threat::send_envoy(&mut w, e, 77);
            }
            if full {
                w.step();
            } else {
                w.meta.tick += 1;
                threat::step(&mut w);
            }
            assert_eq!(w.bands[0].camp, camp);
            if arm == "below" {
                assert!(w.grid.walkable(w.agents[0].pos));
            }
            let welcome = w.bands[0].welcomed;
            let events = w
                .events
                .pending
                .iter()
                .chain(w.last_events.iter())
                .filter(|ev| matches!(ev.kind, EventKind::Welcomed { .. }))
                .count();
            let mut contact = 0;
            let mut tales = 0;
            let mut remote = 0;
            let mut remote_tales = 0;
            for m in members {
                let a = w.agents.iter().find(|a| a.id == m).unwrap();
                let far = a.pos.dist(camp) >= 32;
                if a.relationships
                    .get(&e)
                    .is_some_and(|r| r.familiarity >= 0.3 && r.opinion >= 0.4)
                    && w.agents[0]
                        .relationships
                        .get(&m)
                        .is_some_and(|r| r.familiarity >= 0.2 && r.opinion >= 0.2)
                {
                    contact += 1;
                    if far {
                        remote += 1;
                    }
                }
                if a.tales.iter().any(|t| t.site == 43 && t.teller == Some(e)) {
                    tales += 1;
                    if far {
                        remote_tales += 1;
                    }
                }
            }
            println!("full={full} {arm} welcome={welcome} events={events} contact={contact} remote={remote} tales={tales} remote_tales={remote_tales}");
            if arm == "present" {
                assert!(welcome && contact == 6);
            } else if matches!(arm, "distant" | "unlisted") {
                assert!(!welcome && contact == 0);
            } else if arm == "one" {
                if !welcome || contact != 1 || remote > 0 {
                    bad += 1;
                }
            } else if welcome || contact > 0 {
                bad += 1;
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
