//! #1653. Two daytime bird checks and a later eligible witness.
use hf_sim::{
    agents::Species,
    body::{Part, PartState},
    events::EventKind,
    ids::TilePos,
    mind::{
        beliefs::{Source, Topic},
        feelings::FeelingKind,
        Activity,
    },
    systems::perceive::sight_radius,
    threat::{Band, BandState},
    time::TICKS_PER_HOUR as H,
    world::gen::GenParams,
    World,
};
fn main() {
    let mut base = World::generate(2983, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(25, 30, 2);
    base.meta.founding_site = p;
    let cid = base.found_community(p);
    let tick = 10 * H + 53;
    let first = base.spawn_agent(Species::Person, p);
    let second = base.spawn_agent(Species::Person, p.offset(1, 0, 0));
    for a in &mut base.agents {
        a.community = Some(cid);
        a.beliefs
            .hold(Topic::DeitySigns, 0.8, 0.7, Source::Culture(0), 0);
    }
    let walker = base.spawn_agent(Species::Person, p.offset(20, 0, 0));
    base.agents[2].band = Some(7);
    base.bands.push(Band {
        id: 7,
        site: base.overworld.sites[0].id,
        site_name: "test".into(),
        members: vec![walker],
        size: 1,
        camp: p.offset(10, 0, 0),
        state: BandState::Approaching,
        formed: tick - 1,
        want: 18,
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![],
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        captives: vec![],
        heard: vec![],
        host: false,
    });
    let mut bad = 0;
    for arm in [
        "open",
        "blind_first",
        "blind_deaf_first",
        "blind_only",
        "sleep_first",
        "sleep_only",
        "far",
        "sighted",
    ] {
        let mut w = base.clone();
        let away = p.offset(-14, 0, 0);
        if arm.starts_with("blind") {
            for part in [Part::EYE_L, Part::EYE_R] {
                w.agents[0].body.parts.insert(part, PartState::Lost);
            }
        }
        if arm == "blind_deaf_first" {
            for part in [Part::EAR_L, Part::EAR_R] {
                w.agents[0].body.parts.insert(part, PartState::Lost);
            }
        }
        if arm.starts_with("sleep") {
            w.agents[0].activity = Activity::Sleeping {
                bed: None,
                until: tick + 4 * H,
            };
            w.agents[0].needs.rest = 0.1;
        }
        if arm.ends_with("only") || arm == "far" {
            w.agents[1].pos = away;
        }
        if arm == "far" {
            w.agents[0].pos = away;
        }
        if arm == "sighted" {
            w.bands[0].sighted = true;
        }
        let radius = sight_radius(&w, &w.agents[0], tick);
        w.rebuild_caches();
        w.ensure_nav();
        let mut results = vec![];
        for hour in 0..2 {
            if hour == 1 {
                w.agents[1].pos = p.offset(1, 0, 0);
            }
            w.meta.tick = tick + hour * H - 1;
            w.step();
            let readers: Vec<_> = w
                .events
                .pending
                .iter()
                .filter_map(|e| match &e.kind {
                    EventKind::Omen { reader, of, .. } if of.contains("crows") => Some(*reader),
                    _ => None,
                })
                .collect();
            assert!(readers.len() <= 1);
            results.push(readers.first().copied());
            if hour == 0 {
                println!(
                    "{arm} first_sight={radius} reader={:?} foretold={} fear={:.3}",
                    results[0],
                    w.faith.foretold.contains(&7),
                    w.agents[0].feelings.of(FeelingKind::Fear)
                );
                assert_eq!(w.faith.foretold.contains(&7), !readers.is_empty());
            }
        }
        println!("next {:?}", results[1]);
        let want = match arm {
            "open" => vec![Some(first), None],
            "sighted" => vec![None, None],
            "far" | "sleep_only" | "blind_only" => vec![None, Some(second)],
            _ => vec![Some(second), None],
        };
        if arm.starts_with("blind") {
            assert_eq!(radius, 0);
            if results != want {
                bad += 1;
            }
        } else {
            assert_eq!(results, want);
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
