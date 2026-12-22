//! #1647. Compare one-shot history and the words actually displayed on two hourly ticks.
use hf_sim::{
    agents::Species,
    body::{Part, PartState},
    deep::{Figure, Grave, OldSite},
    events::EventKind,
    ids::TilePos,
    mind::{perception::can_see, Activity},
    threat::{Band, BandState},
    time::TICKS_PER_HOUR as H,
    view::narrate,
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let c = TilePos::new(30, 30, 2);
    base.meta.founding_site = c;
    let tick = 10 * H;
    base.meta.tick = tick - 1;
    base.history.sites.push(OldSite {
        id: 0,
        name: "Old".into(),
        centre: c,
        founded: 100,
        ended: Some((10, "the last of them went to Vale".into())),
        people: 0,
        peak: 12,
        houses: vec![],
        burned: false,
        well: None,
    });
    base.history.figures.push(Figure {
        id: 0,
        name: "Local".into(),
        site: 0,
        born: 80,
        died: Some((30, "test".into())),
        craft: None,
    });
    let mut bad = 0;
    for arm in [
        "open", "sleep", "sealed", "zero", "combined", "dead", "other", "far",
    ] {
        let mut w = base.clone();
        let q = c.offset(
            if arm == "far" { 16 } else { 8 },
            0,
            if arm == "other" { -2 } else { 0 },
        );
        if arm == "other" {
            w.grid.set(q, Tile::AIR);
        }
        if !matches!(arm, "zero" | "combined") {
            w.history.graves.push(Grave { pos: c, figure: 0 });
        }
        let m = w.spawn_agent(Species::Person, q);
        w.agents[0].band = Some(99);
        if arm == "dead" {
            w.agents[0].alive = false;
        }
        if matches!(arm, "sealed" | "combined") {
            for x in -1..=1 {
                for y in -1..=1 {
                    if (x, y) != (0, 0) {
                        w.grid
                            .set(q.offset(x, y, 0), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
        if matches!(arm, "sleep" | "combined") {
            w.agents[0].activity = Activity::Sleeping {
                bed: None,
                until: tick + H,
            };
            w.agents[0].needs.rest = 0.1;
        }
        if arm == "combined" {
            for part in [Part::EYE_L, Part::EYE_R] {
                w.agents[0].body.parts.insert(part, PartState::Lost);
            }
        }
        w.bands.push(Band {
            id: 99,
            site: 0,
            site_name: "Vale".into(),
            members: vec![m],
            size: 1,
            camp: c,
            state: if arm == "combined" {
                BandState::Leaving
            } else {
                BandState::Camped(tick - 1)
            },
            formed: tick - 1,
            want: 6,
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
            heard: vec![],
            host: false,
            captives: vec![],
        });
        w.rebuild_caches();
        w.ensure_nav();
        let reach = w.nav.as_ref().unwrap().reach(q, c);
        let sight = can_see(&w.grid, q, c);
        let read = |w: &World| {
            w.last_events
                .iter()
                .chain(w.events.pending.iter())
                .find(|e| matches!(e.kind, EventKind::BandRemembered { .. }))
                .map(|e| narrate::line(w, e))
        };
        w.step();
        let first = read(&w);
        let spent = w.bands[0].remembered;
        if matches!(arm, "sealed" | "combined") {
            assert!(!sight && !reach);
        }
        if matches!(arm, "sleep" | "combined") {
            assert!(w.agents[0].activity.is_asleep());
        }
        if arm != "dead" {
            w.agents[0].activity = Activity::Idle;
            w.agents[0].pos = c;
            w.meta.tick = tick + H - 1;
            w.step();
        }
        let next = read(&w);
        println!(
            "{arm} reach={reach} sight={sight} spent={spent} first={first:?} next={}",
            next.is_some()
        );
        match arm {
            "open" => assert!(spent && first.is_some() && next.is_none()),
            "dead" => assert!(!spent && first.is_none()),
            "other" | "far" => assert!(!spent && first.is_none() && next.is_some()),
            "zero" => {
                if first
                    .iter()
                    .chain(next.iter())
                    .any(|v| v.contains("graves"))
                {
                    bad += 1;
                }
            }
            _ => {
                if spent || first.is_some() || arm != "combined" && next.is_none() {
                    bad += 1;
                }
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
