//! #491 Compare the planner and the shipped census on occupied beds.
#[path = "../../crates/hf-sim/examples/room_census.rs"]
mod room;
use hf_sim::{
    houses::{fittings_to_post, layout, seats_wanted, sleepers_in},
    ids::TilePos,
    mind::Activity,
    society::HousePlan,
    structures::{Structure, StructureKind as K},
    world::{gen::GenParams, Material},
    World,
};
fn place(w: &mut World, kind: K, pos: TilePos) -> hf_sim::ids::StructureId {
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind,
        pos,
        material: Material::WOOD,
        progress: 1.,
        active: false,
        condition: 1.,
        owner: None,
        quality: 0.5,
    });
    id
}
fn main() {
    for (width, height, n, up) in [
        (3, 2, 2, 0),
        (3, 3, 2, 0),
        (4, 4, 2, 0),
        (8, 8, 6, 0),
        (8, 8, 7, 0),
        (8, 8, 7, 1),
    ] {
        let mut w = World::generate(6707, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.founding_site = TilePos::new(14, 14, 2);
        w.rebuild_caches();
        let ids = w.found_party(n);
        let o = TilePos::new(22, 22, 2);
        let floor: Vec<_> = (0..height)
            .flat_map(|y| (0..width).map(move |x| o.offset(x, y, 0)))
            .collect();
        let plan = HousePlan {
            upper_floor: if up == 0 {
                vec![]
            } else {
                floor.iter().map(|p| p.offset(0, 0, 1)).collect()
            },
            upper_stair: if up == 0 {
                None
            } else {
                Some(o.offset(1, 0, 0))
            },
            upper_reason: None,
            floor,
            doors: vec![o.offset(1, -1, 0)],
        };
        w.communities[0].house_sites = vec![o];
        w.communities[0].house_plans = vec![plan.clone()];
        let gap = 2;
        let lay = layout(&plan, gap);
        for (i, id) in ids.into_iter().enumerate() {
            let p = lay.beds[i].offset(0, 0, if i < n - up { 0 } else { 1 });
            let bed = place(&mut w, K::Bed, p);
            let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
            a.pos = p;
            a.activity = Activity::Sleeping {
                bed: Some(bed),
                until: w.meta.tick + 1200,
            };
        }
        assert_eq!(sleepers_in(&w, &plan), n);
        for _ in 0..12 {
            let ask = fittings_to_post(&w, &plan, gap);
            if ask.is_empty() {
                break;
            }
            for (k, p) in ask {
                place(&mut w, k, p);
            }
        }
        assert!(fittings_to_post(&w, &plan, gap).is_empty());
        let row = room::census(&w)
            .into_iter()
            .find(|r| r.origin == o)
            .unwrap();
        assert_eq!((row.beds, row.sleepers), (n - up, n - up));
        let beside = w
            .structures
            .iter()
            .filter(|s| {
                s.kind == K::Stool
                    && w.structures.iter().any(|t| {
                        t.kind == K::Table
                            && t.pos.z == s.pos.z
                            && (t.pos.x - s.pos.x).abs() + (t.pos.y - s.pos.y).abs() == 1
                    })
            })
            .count();
        assert_eq!(beside, row.stools);
        assert_eq!(beside, if height == 2 { 0 } else { n.min(6) });
        if std::env::var_os("ACCEPT").is_some() {
            assert_eq!(row.sleepers, n, "Census lost an occupied bed");
        }
        println!("{width}x{height} occupied={n} upstairs={up} target={} census={} stools={beside} tables={} census_pass={} actual_pass={}",seats_wanted(n),row.sleepers,row.tables,beside>=row.sleepers,beside>=n);
    }
}
