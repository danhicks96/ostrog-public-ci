//! #1614. Observe the strike, then compare its actual queued head with a relocated control.
use hf_sim::{
    agents::Species,
    aquifer,
    events::{EventKind as E, Severity},
    ids::TilePos as P,
    time::TICKS_PER_HOUR as H,
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let base = World::generate(2721, GenParams::small());
    let mut bad = 0;
    for (arm, len) in [
        ("wet", 12),
        ("repeat", 12),
        ("edge", 12),
        ("dry", 12),
        ("long", 32),
        ("edge-long", 32),
    ] {
        let mut w = base.clone();
        let dry = arm == "dry";
        let p = if dry {
            (8..50)
                .map(|y| P::new(20, y, -2))
                .find(|p| !aquifer::wet(&w, *p))
                .unwrap()
        } else {
            P::new(20, 35, -2)
        };
        let pocket = p.offset(8, 2, 0);
        for x in -4..=len + 1 {
            for y in -4..=4 {
                for z in -2..=1 {
                    w.grid
                        .set(p.offset(x, y, z), Tile::solid(Material::GRANITE));
                }
            }
        }
        for dx in 0..=len {
            w.grid.set(p.offset(dx, 0, 0), Tile::AIR);
        }
        w.grid.set(pocket, Tile::AIR);
        let agent = w.spawn_agent(Species::Person, p);
        w.dug.insert(p);
        w.rebuild_caches();
        assert_eq!(aquifer::wet(&w, p), !dry);
        w.events.drain();
        w.events.push(
            0,
            Some(p),
            Severity::Minor,
            E::Mined {
                agent,
                at: p,
                found: None,
                rock: None,
            },
        );
        w.last_events = w.events.pending.clone();
        aquifer::observe(&mut w);
        aquifer::observe(&mut w);
        let count = |w: &World| {
            (0..=len)
                .filter(|x| w.grid.get(p.offset(*x, 0, 0)).is_water())
                .count()
        };
        let initial = count(&w);
        assert_eq!(
            w.events
                .pending
                .iter()
                .filter(|e| matches!(e.kind, E::StruckWater { .. }))
                .count(),
            usize::from(!dry)
        );
        if dry {
            assert_eq!(initial, 0);
            assert!(w.seeping.is_empty());
        } else {
            assert_eq!(initial, 4);
            assert_eq!(w.seeping, [(p, 24)]);
        }
        if arm.starts_with("edge") {
            w.seeping[0].0 = p.offset(3, 0, 0);
        }
        let mut trace = vec![];
        for h in 1..=48 {
            w.meta.tick = h * H + 123;
            aquifer::flow(&mut w);
            assert!(!w.grid.get(pocket).is_water());
            let wet = count(&w);
            assert!(wet <= initial + 24 && wet <= initial + h as usize);
            if [1, 9, 24, 48].contains(&h) {
                trace.push((h, wet, w.seeping.first().map(|s| s.1)));
            }
        }
        println!("{arm} at={p:?} initial={initial} hours/wet/budget={trace:?}");
        let expected = if dry {
            0
        } else {
            (len as usize + 1).min(initial + 24)
        };
        if dry || arm.starts_with("edge") {
            assert_eq!(count(&w), expected);
        } else {
            bad += usize::from(count(&w) != expected);
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "connected tunnel left dry");
    }
}
