//! #1603: an unwelcome band's people do not drink the defenders' stored water as an ordinary
//! drink; a resident or a welcomed guest does.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    structures::StructureKind,
    threat::{Band, BandState},
    time::TICKS_PER_HOUR,
    world::{gen::GenParams, Material as M},
    World,
};

/// A world with one settlement whose barrel holds 40 drinks, and a person standing by it who is
/// of `role`: "host" (unwelcome band), "guest" (welcomed band), or "resident".
fn beside_the_barrel(role: &str) -> (World, usize) {
    let mut w = World::generate(81001, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    let home = TilePos::new(32, 32, 2);
    w.meta.founding_site = home;
    w.meta.tick = 9 * TICKS_PER_HOUR + 313;
    w.weather.temperature_c = -8.0;
    w.force_weather = Some(w.weather);
    let cid = w.found_community(home);
    w.place_structure(StructureKind::Barrel, home, M::WOOD, true);
    w.communities[0].water = 40;
    let stand = home.offset(1, 0, 0);
    let id = w.spawn_agent(Species::Person, stand);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    if role == "resident" {
        w.agents[i].community = Some(cid);
    } else {
        w.agents[i].band = Some(77);
        let site = w.overworld.sites.iter().find(|s| s.people > 0).unwrap().id;
        w.bands.push(Band {
            id: 77,
            site,
            site_name: "test".into(),
            members: vec![id],
            size: 1,
            camp: stand,
            state: BandState::Camped(w.meta.tick),
            formed: w.meta.tick,
            want: 30,
            taken: 0,
            lost: 0,
            sighted: true,
            welcomed: role == "guest",
            pursuits: vec![],
            raiders: vec![],
            rations: Vec::new(),
            envoys: vec![],
            eaten: 0,
            night: 0,
            night_taken: 0,
            remembered: false,
            seen: vec![],
            host: false,
            captives: vec![],
            heard: vec![],
        });
    }
    w.agents[i].needs.thirst = 0.0;
    w.rebuild_caches();
    w.ensure_nav();
    (w, i)
}

#[test]
fn an_unwelcome_host_does_not_drink_the_defenders_barrel_but_others_do() {
    for (role, drinks) in [("host", false), ("guest", true), ("resident", true)] {
        let (mut w, i) = beside_the_barrel(role);
        let ok = hf_sim::water::drink(&mut w, i);
        assert_eq!(ok, drinks, "{role}");
        assert_eq!(
            w.communities[0].water,
            if drinks { 39 } else { 40 },
            "{role}"
        );
        // At the choice: no barrel is offered to the host. (Cold: no open water, no well.)
        let spot = hf_sim::water::nearest_knowing(
            &w,
            i,
            w.agents[i].pos,
            30,
            &w.agents[i].knowledge,
            true,
        );
        assert_eq!(spot.is_some(), drinks, "{role} at choice");
    }
}
