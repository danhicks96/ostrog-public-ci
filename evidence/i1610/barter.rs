//! #1610. Off-map exchange only. Reverse site order while retaining IDs and inventories.
use hf_sim::{
    expedition::{Site, SiteKind},
    items::ItemKind::{self as K, GrainSheaf as G, IronBar, Leather as L},
    trade::{self, Exchange},
    world::{gen::GenParams, Material as M},
    World,
};
fn n(s: &Site, k: K) -> f32 {
    s.stores.get(&k).copied().unwrap_or(0.)
}
fn main() {
    let base = World::generate(61219, GenParams::small());
    let mut bad = 0;
    for (arm, k, people, goods, grain) in [
        ("low", L, 4, 3., 4.),
        ("iron", IronBar, 4, 3., 4.),
        ("adequate", L, 130, 42., 75.),
        ("not-short", L, 4, 3., 5.),
    ] {
        let mut b = base.clone();
        b.overworld.sites.truncate(2);
        let sites = &mut b.overworld.sites;
        for s in sites.iter_mut() {
            s.kind = SiteKind::Village;
            s.realm_site = None;
            s.stores.clear();
            s.store_material.clear();
            s.exchanges.clear();
        }
        sites[0].people = people;
        sites[0].stores.insert(k, goods);
        sites[0].stores.insert(G, grain);
        sites[1].people = 40;
        sites[1].stores.insert(G, 500.);
        let a = sites[0].id;
        let other = sites[1].id;
        assert_ne!(a, other);
        for reverse in [false, true] {
            let mut w = b.clone();
            if reverse {
                w.overworld.sites.reverse();
            }
            let buyer = &w.overworld.sites[1];
            let x = trade::price_at(&w, buyer, k, M::AIR);
            let y = trade::price_at(&w, buyer, G, M::AIR);
            trade::between_sites(&mut w);
            if reverse {
                w.overworld.sites.reverse();
            }
            let [s, t] = &w.overworld.sites[..] else {
                unreachable!()
            };
            let sale = goods - n(s, k);
            let payment = n(s, G) - grain;
            assert_eq!((n(t, k), n(t, G)), (sale, 500. - payment));
            println!("{arm} reverse={reverse} unit_prices={x:.3}/{y:.3} A={:?} B={:?} exchanged={sale}/{payment} records={}/{}",s.stores,t.stores,s.exchanges.len(),t.exchanges.len());
            if sale == 0. {
                assert_eq!(payment, 0.);
                assert!(s.exchanges.is_empty() && t.exchanges.is_empty());
            } else {
                assert!(payment > 0.);
                let give = (k, sale as u32);
                let receive = (G, payment as u32);
                let tick = w.meta.tick;
                assert_eq!(
                    s.exchanges,
                    [Exchange {
                        tick,
                        with: other,
                        gave: give,
                        got: receive
                    }]
                );
                assert_eq!(
                    t.exchanges,
                    [Exchange {
                        tick,
                        with: a,
                        gave: receive,
                        got: give
                    }]
                );
            }
            match arm {
                "adequate" => assert!(sale > 0. && payment > 0.),
                "not-short" => assert_eq!(sale, 0.),
                _ => {
                    if sale > 0. && payment * y < x * 0.5 {
                        bad += 1;
                    }
                }
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "sales with zero rounded buying power");
    }
}
