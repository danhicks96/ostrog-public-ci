//! #1611. Compare material under one plot through the normal seed pickup and completion.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemPlace,
    mind::{Activity, Known},
    plants::{ground_factor, takes_root, Gives, Plant, PlantKind},
    systems::{plants, settlement},
    work::{planner, DesignationKind},
    world::{gen::GenParams, Material as M, Shape},
    World,
};
fn main() {
    let mut base = World::generate(61219, GenParams::small());
    base.flatten(2, 2, 60, 60, 1);
    base.plants.clear();
    base.meta.tick = 9601;
    base.meta.autoplan = false;
    let home = TilePos::new(30, 29, 2);
    let plot = home.offset(4, 0, 0);
    let below = plot.offset(0, 0, -1);
    let who = base.spawn_agent(Species::Person, home);
    let mut changed = 0;
    for (label, m, occupied) in [
        ("soil", M::SOIL, false),
        ("sand", M::SAND, false),
        ("peat", M::PEAT, false),
        ("scree", M::SCREE, false),
        ("frozen", M::FROZEN_SOIL, false),
        ("granite", M::GRANITE, false),
        ("ore", M::IRON_ORE, false),
        ("occupied sand", M::SAND, true),
    ] {
        let mut w = base.clone();
        let mut t = w.grid.get(below);
        assert_eq!(t.shape, Shape::Wall);
        t.material = m;
        w.grid.set(below, t);
        w.rebuild_caches();
        w.ensure_nav();
        let crop = plants::crop_for(&w, plot);
        let Gives::Crop(kind, _) = crop.lore().gives else {
            panic!()
        };
        let lot = w.create_item(kind, 2, ItemPlace::Ground(home), 0.6, "seed lot");
        let now = w.tick();
        w.agents[0]
            .knowledge
            .note(Known::Item(lot), home, now, kind as u16);
        let order = settlement::make(&mut w, DesignationKind::Sow, plot, 3);
        w.designations.push(order);
        let job = planner::plan_for(&w, who, &w.designations[0]).expect("sowing plan");
        assert!(w.reservations.acquire_all(who, &job.keys, w.tick() + 2000));
        w.agents[0].activity = Activity::Working { plan: job.plan };
        let mut carried = false;
        for _ in 0..2000 {
            w.step();
            if !carried
                && w.items
                    .iter()
                    .any(|x| x.place == ItemPlace::Carried(who) && x.kind == kind && x.count == 1)
            {
                carried = true;
                if occupied {
                    w.plants
                        .push(Plant::new(plot, PlantKind::BerryBush, 0.3, 0));
                }
            }
            if !matches!(w.agents[0].activity, Activity::Working { .. }) {
                break;
            }
        }
        let after = w.grid.get(below).material;
        let left = w
            .items
            .iter()
            .filter(|x| x.kind == kind)
            .map(|x| x.count)
            .sum::<u32>();
        let live: Vec<_> = w
            .plants
            .iter()
            .filter(|p| p.alive && p.pos == plot)
            .map(|p| p.kind)
            .collect();
        println!("{label} tick={} root={} factor={}->{} soil={} carried={carried} {kind:?} left={left} plants={live:?}",w.tick(),takes_root(m),ground_factor(m),ground_factor(after),after==M::SOIL);
        assert!(carried && w.reservations.held_by(who).is_empty());
        assert_eq!(left, if occupied { 2 } else { 1 });
        assert_eq!(
            live,
            vec![if occupied { PlantKind::BerryBush } else { crop }]
        );
        if after != m {
            changed += 1;
        }
        assert_eq!(after, if occupied { m } else { M::SOIL });
        assert_eq!(w.ledger.expected(), hf_sim::economy::live_counts(&w.items));
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(changed, 0, "sowing silently changed terrain");
    }
}
