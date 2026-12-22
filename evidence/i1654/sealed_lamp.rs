//! #1654. Full hourly light rebuild, exposure and real object perception.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemKind,
    mind::{perception::can_see, Known, ThoughtKind},
    structures::StructureKind::Lamp,
    systems::perceive::sight_radius,
    time::TICKS_PER_HOUR as H,
    underground::{firelight_at, light_at},
    world::{gen::GenParams, Material as M, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    base.meta.tick = 10 * H - 1;
    let p = TilePos::new(30, 30, 0);
    let mark = p.offset(-4, 0, 0);
    for x in -6..=6 {
        for y in -2..=2 {
            for z in -2..=1 {
                base.grid.set(p.offset(x, y, z), Tile::solid(M::GRANITE));
            }
        }
    }
    for x in -4..=0 {
        base.grid.set(p.offset(x, 0, 0), Tile::AIR);
    }
    base.spawn_agent(Species::Person, p);
    base.drop_item(ItemKind::Log, 1, mark);
    let key = Known::Item(base.items[0].id);
    let mut bad = 0;
    for arm in [
        "none", "sealed", "open", "unlit", "expired", "below", "near", "far",
    ] {
        let mut w = base.clone();
        let dx = match arm {
            "near" => 2,
            "far" => 5,
            _ => 3,
        };
        let q = p.offset(dx, 0, if arm == "below" { -1 } else { 0 });
        w.grid.set(q, Tile::AIR);
        if !matches!(arm, "sealed" | "below") {
            for x in 1..dx {
                w.grid.set(p.offset(x, 0, 0), Tile::AIR);
            }
        }
        if arm != "none" {
            w.place_structure(Lamp, q, M::WOOD, arm != "unlit");
            w.lamp_ticks
                .insert(w.structures[0].id, if arm == "expired" { 1 } else { 6 * H });
        }
        w.rebuild_caches();
        w.ensure_nav();
        let los = can_see(&w.grid, p, q);
        let reach = w.nav.as_ref().unwrap().reach(p, q);
        assert!(can_see(&w.grid, p, mark));
        assert!(w.agents[0].knowledge.get(key).is_none());
        w.step();
        w.run(20);
        let a = &w.agents[0];
        assert_eq!(a.pos, p);
        let light = light_at(&w, p);
        let fire = firelight_at(&w, p);
        let sight = sight_radius(&w, a, w.meta.tick);
        let dark = a.thoughts.list.iter().any(|t| t.kind == ThoughtKind::Dark);
        let noticed = a.knowledge.get(key).is_some();
        println!("{arm} los={los} path={reach} light={light:.4} fire={fire:.4} sight={sight} dark={dark} knows_log={noticed}");
        match arm {
            "sealed" => {
                assert!(!los && !reach);
                if light > 0. || fire > 0. || sight > 3 || !dark || noticed {
                    bad += 1;
                }
            }
            "open" | "near" => assert!(los && reach && light > 0.3 && !dark),
            _ => assert!(light == 0. && fire == 0. && dark && !noticed),
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
