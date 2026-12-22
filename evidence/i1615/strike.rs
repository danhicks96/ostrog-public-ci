//! #1615. Paired initial mining events. Stop before the hourly seep.
use hf_sim::{
    agents::Species,
    aquifer,
    events::{EventKind as E, Severity},
    ids::TilePos as P,
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2721, GenParams::small());
    let cut = P::new(20, 35, -2);
    assert!(aquifer::wet(&base, cut));
    let agent = base.spawn_agent(Species::Person, cut.offset(-1, 0, 0));
    for dx in -5..=5 {
        for dy in -5..=5 {
            for dz in -2..=1 {
                if (dx, dy, dz) != (0, 0, 0) {
                    base.grid
                        .set(cut.offset(dx, dy, dz), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    let mut bad = 0;
    for opened in [false, true] {
        let mut w = base.clone();
        let pocket = cut.offset(3, 0, 0);
        let far = cut.offset(0, 4, 0);
        for x in -3..=3 {
            if opened || x <= 0 || x == 3 {
                w.grid.set(cut.offset(x, 0, 0), Tile::AIR);
            }
        }
        w.grid.set(far, Tile::AIR);
        w.rebuild_caches();
        assert!(aquifer::wet(&w, cut));
        if !opened {
            for (x, y, z) in [
                (1, 0, 0),
                (-1, 0, 0),
                (0, 1, 0),
                (0, -1, 0),
                (0, 0, 1),
                (0, 0, -1),
            ] {
                assert!(w.grid.get(pocket.offset(x, y, z)).shape.is_solid());
            }
        }
        w.dug.insert(cut);
        w.events.drain();
        w.events.push(
            w.meta.tick,
            Some(cut),
            Severity::Minor,
            E::Mined {
                agent,
                at: cut,
                found: None,
                rock: None,
            },
        );
        w.last_events = w.events.pending.clone();
        aquifer::observe(&mut w);
        let wet: Vec<_> = (-3..=3)
            .filter(|x| w.grid.get(cut.offset(*x, 0, 0)).is_water())
            .collect();
        let events = |w: &World| {
            w.events
                .pending
                .iter()
                .filter_map(|e| {
                    if let E::StruckWater { tiles, .. } = e.kind {
                        Some(tiles as usize)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(events(&w), [wet.len()]);
        assert_eq!(w.seeping, [(cut, 24)]);
        assert!(!w.grid.get(far).is_water());
        assert!((-3..=0).all(|x| wet.contains(&x)));
        if opened {
            assert_eq!(wet.len(), 7);
        } else if wet.contains(&3) {
            bad += 1;
        }
        println!(
            "opened={opened} wet_dx={wet:?} strikes={:?} far=false",
            events(&w)
        );
        aquifer::observe(&mut w);
        assert_eq!(events(&w), [wet.len()]);
        assert_eq!(w.seeping, [(cut, 24)]);
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "filled sealed chamber");
    }
}
