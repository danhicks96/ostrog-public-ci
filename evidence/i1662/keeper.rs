//! #1662. The telling is at x=30. Check actual transfer and the maker's loss.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    legend::Story,
    mind::{perception::can_see, ThoughtKind},
    threat::{Band, BandState},
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(17306, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let told = TilePos::new(30, 30, 2);
    let camp = told.offset(-16, 0, 0);
    base.meta.founding_site = told;
    let cid = base.found_community(told);
    let site = base
        .overworld
        .sites
        .iter()
        .find(|s| s.people > 0)
        .unwrap()
        .id;
    let tick = 10813;
    base.meta.tick = tick - 1;
    let mut bad = 0;
    for (arm, dx, rx) in [
        ("adjacent", 0, -1),
        ("open", 2, -1),
        ("blocked", 2, -1),
        ("moved", 3, -1),
        ("far_raider", 2, -2),
        ("unreported", 0, -1),
    ] {
        let mut w = base.clone();
        let keeper = told.offset(dx, 0, 0);
        let raider = told.offset(rx, 0, 0);
        if arm == "blocked" {
            for y in -1..=1 {
                for x in 1..=3 {
                    if (x, y) != (2, 0) {
                        w.grid
                            .set(told.offset(x, y, 0), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
        let h = w.spawn_agent(Species::Person, keeper);
        w.agents[0].community = Some(cid);
        let r = w.spawn_agent(Species::Person, raider);
        w.agents[1].band = Some(77);
        let m = w.spawn_agent(Species::Person, camp);
        w.agents[2].band = Some(77);
        let item = w.create_lone_item(ItemKind::Figurine, 1, ItemPlace::Held(h), 0.9, "test");
        w.items[0].story = Some(Box::new(Story {
            name: Some("the Mourner".into()),
            cherished: true,
            owners: vec![(h, "the maker".into(), 0)],
            ..Default::default()
        }));
        w.bands.push(Band {
            id: 77,
            site,
            site_name: "test".into(),
            members: vec![r, m],
            size: 2,
            camp,
            state: BandState::Camped(tick - 1),
            formed: tick - 1,
            want: 30,
            taken: 0,
            lost: 0,
            sighted: true,
            welcomed: false,
            pursuits: vec![],
            raiders: vec![(r, item)],
            envoys: vec![],
            eaten: 0,
            night: 0,
            night_taken: 0,
            remembered: false,
            seen: vec![],
            captives: vec![],
            heard: if arm == "unreported" {
                vec![]
            } else {
                vec![(item, told)]
            },
            host: false,
        });
        w.rebuild_caches();
        w.ensure_nav();
        let visible = can_see(&w.grid, raider, keeper);
        let reach = w.nav.as_ref().unwrap().reach(raider, keeper);
        assert_eq!(reach, arm != "blocked");
        assert_eq!(visible, reach);
        w.step();
        let it = w.items.iter().find(|i| i.id == item).unwrap();
        let taken = it.place == ItemPlace::Carried(r);
        let loss = w.agents[0]
            .thoughts
            .list
            .iter()
            .any(|t| t.kind == ThoughtKind::LostTreasure);
        println!(
            "{arm} distance={} sight={visible} reach={reach} taken={taken} loss={loss} reports={}",
            keeper.dist(raider),
            w.bands[0].heard.len()
        );
        if arm == "adjacent" {
            assert!(taken);
        } else if arm == "blocked" || arm == "open" {
            if taken {
                bad += 1;
            }
        } else {
            assert_eq!(it.place, ItemPlace::Held(h));
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
