//! #1451. Normal scout round trips with the same two ration regimes and identical departure hunger.
use hf_sim::{
    expedition::{CaravanState as C, Purpose},
    ids::TilePos as P,
    items::ItemKind as K,
    systems::expedition::{self, form_caravan},
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::gen::GenParams,
    World,
};
fn main() {
    let mut b = World::generate(1001, GenParams::small());
    b.flatten(0, 0, 64, 64, 1);
    b.plants.clear();
    b.meta.tick = 8 * H;
    b.meta.founding_site = P::new(30, 30, 2);
    b.rebuild_caches();
    b.found_party(10);
    b.ensure_nav();
    let cid = b.communities[0].id;
    b.items.retain(|it| it.kind != K::Meal);
    let mut values = vec![];
    for plenty in [true, false] {
        for days in [1, 3, 10] {
            let mut w = b.clone();
            if plenty {
                w.drop_item(K::Meal, 200, w.communities[0].home);
            }
            w.overworld.sites[0].danger = 0.;
            w.overworld.sites[0].days = days;
            let site = w.overworld.sites[0].id;
            form_caravan(&mut w, cid, Purpose::Scout { site }).unwrap();
            let c = &w.overworld.caravans[0];
            let heads = c.members.len() as u32;
            let packed = c.rations;
            assert_eq!(packed, if plenty { heads * 2 * days } else { 0 });
            let ids = c.members.clone();
            for a in &mut w.agents {
                if ids.contains(&a.id) {
                    a.pos = c.depart_tile;
                    a.needs.hunger = 0.875;
                }
            }
            w.meta.tick = 8 * H + 17;
            expedition::step(&mut w);
            assert_eq!(w.overworld.away.len(), ids.len());
            let mut roads = 0;
            for d in 1..=30 {
                let c = &w.overworld.caravans[0];
                if matches!(c.state, C::Outbound { .. } | C::Returning { .. }) {
                    roads += 1;
                }
                let before = c.rations;
                w.meta.tick = d * D + 6 * H;
                expedition::step(&mut w);
                let c = &w.overworld.caravans[0];
                assert_eq!(c.rations, packed.saturating_sub(roads * heads));
                if matches!(c.state, C::Done) {
                    assert_eq!(before, if plenty { heads } else { 0 });
                    break;
                }
                assert!(w.overworld.away.iter().all(|a| a.needs.hunger == 0.875));
            }
            let c = &w.overworld.caravans[0];
            assert_eq!(c.state, C::Done);
            assert_eq!(roads, 2 * days);
            let hunger: Vec<_> = ids
                .iter()
                .map(|id| w.agents.iter().find(|a| a.id == *id).unwrap().needs.hunger)
                .collect();
            println!(
                "road_days={roads} heads={heads} packed={packed} remaining={} returned={hunger:?}",
                c.rations
            );
            values.push(hunger);
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_ne!(
            values[3], values[5],
            "no difference between short and long returns without packed meals"
        );
    }
}
