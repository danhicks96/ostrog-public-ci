//! #352: not every landing is a valley.

use hf_sim::world::gen::{generate, GenParams, Landform};

fn mean_relief(p: &GenParams, seed: u64) -> (f32, usize) {
    let g = generate(seed, p);
    let n = (p.width * p.height) as usize;
    let mean = g.grid.ground.iter().map(|z| *z as f32).sum::<f32>() / n as f32;
    let water = (0..p.height)
        .flat_map(|y| (0..p.width).map(move |x| (x, y)))
        .filter(|(x, y)| {
            let z = g.grid.ground_z(*x, *y) + 1;
            g.grid.get(hf_sim::ids::TilePos::new(*x, *y, z)).is_water()
        })
        .count();
    (mean, water)
}

#[test]
fn the_lie_of_the_land_shapes_the_ground() {
    let base = GenParams::small();
    let at = |lf| GenParams {
        landform: lf,
        ..GenParams::small()
    };
    let (valley, vw) = mean_relief(&base, 11);
    let (plateau, _) = mean_relief(&at(Landform::Plateau), 11);
    let (marsh, mw) = mean_relief(&at(Landform::Marsh), 11);
    assert!(
        plateau > valley,
        "a plateau stands higher: {plateau} vs {valley}"
    );
    assert!(marsh < valley, "a marsh lies lower: {marsh} vs {valley}");
    assert!(mw >= vw, "and wetter: {mw} vs {vw} tiles of water");
    // Openings draw a mix.
    let kinds: std::collections::BTreeSet<String> = (0..60u64)
        .map(|s| format!("{:?}", Landform::of_seed(s)))
        .collect();
    assert!(kinds.len() >= 4, "{kinds:?}");
}

#[test]
fn every_landform_has_somewhere_to_land() {
    use std::collections::BTreeSet;
    let mut done = BTreeSet::new();
    for seed in 0..80u64 {
        let lf = Landform::of_seed(seed);
        if !done.insert(format!("{lf:?}")) {
            continue;
        }
        let w = hf_sim::World::opening_world(seed);
        let home = w.communities[0].home;
        assert!(
            w.grid.walkable(home),
            "{lf:?} (seed {seed}): a landing to stand on"
        );
        assert!(
            w.agents
                .iter()
                .filter(|a| a.alive && a.community.is_some())
                .count()
                >= 3,
            "{lf:?}: the party is there"
        );
    }
    assert!(done.len() >= 5, "{done:?}");
}

/// A small world of the given landform.
fn world_of(landform: Landform) -> hf_sim::World {
    hf_sim::World::generate(
        3,
        GenParams {
            landform,
            ..GenParams::small()
        },
    )
}

/// On-screen text names the settlers' home area by its generated landform, and calls it a
/// valley only when it is one.
#[test]
fn on_screen_text_names_the_home_area_by_its_landform() {
    use hf_sim::chronicle::Chronicle;
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::{AgentId, EventId, TilePos};
    use hf_sim::view::{block, known_world, legends, narrate};
    let c = Chronicle::in_memory().unwrap();
    for (lf, place, within) in [
        (Landform::Valley, "the valley", "in the valley"),
        (Landform::Plain, "the plain", "on the plain"),
        (Landform::Plateau, "the plateau", "on the plateau"),
        (Landform::Ridge, "the ridge", "on the ridge"),
        (Landform::Coast, "the coast", "on the coast"),
        (Landform::Marsh, "the marsh", "in the marsh"),
    ] {
        let w = world_of(lf);
        let line = |kind| {
            narrate::line(
                &w,
                &Event {
                    id: EventId(0),
                    tick: 0,
                    at: None,
                    severity: Severity::Major,
                    kind,
                },
            )
        };
        let left = line(EventKind::Left { agent: AgentId(1) });
        assert!(left.ends_with(&format!(" left {place}.")), "{left}");
        let empty = line(EventKind::ValleyFallow { since: 0 });
        assert!(
            empty.starts_with("The ") && empty.to_lowercase() == format!("{place} lies empty."),
            "{empty}"
        );
        let last = line(EventKind::LastOne {
            agent: AgentId(1),
            community: "Ash".into(),
        });
        assert!(
            last.ends_with(&format!("is the last of Ash left {within}.")),
            "{last}"
        );
        let known = known_world::page(&w);
        assert!(known.contains(&format!("What {place} knows")), "{known}");
        let outside = block::inspect(&w, TilePos::new(-1, -1, 0)).title;
        assert!(
            outside.starts_with(&format!("Outside {place} (")),
            "{outside}"
        );
        for text in [left, empty, last, known, legends::page(&w, &c, ""), outside] {
            assert!(!text.contains("region"), "{lf:?}: {text}");
            assert!(
                lf == Landform::Valley || !text.to_lowercase().contains("valley"),
                "{lf:?} is no valley: {text}"
            );
        }
    }
}

/// The new-game screen and the arrival describe the ground by its landform, the one the world
/// is then made with.
#[test]
fn the_arrival_is_described_by_the_landform_the_world_has() {
    use hf_sim::events::EventKind;
    for seed in [1, 2, 3, 5] {
        let mut s = hf_sim::setup::WorldSetup::new(seed);
        s.history_years = 0;
        let w = hf_sim::World::from_setup(&s);
        let lf = w.meta.params.landform;
        let map = w.realm_map.as_ref().unwrap();
        assert_eq!(hf_sim::setup::region_landform(seed, map, None), lf);
        let said = w
            .events
            .pending
            .iter()
            .find_map(|e| match &e.kind {
                EventKind::SetupChosen { valley, .. } => Some(valley.clone()),
                _ => None,
            })
            .expect("the choices are on record");
        assert!(
            said.starts_with("a ") && said.ends_with(&format!(" {}", lf.noun())),
            "seed {seed} {lf:?}: {said}"
        );
    }
}
