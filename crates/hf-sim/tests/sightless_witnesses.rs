//! #1970: only someone with some sight can be an eyewitness, whoever is listed first.

use hf_sim::body::{Part, PartState};
use hf_sim::ids::TilePos;
use hf_sim::mind::perception::{has_sight, witnesses};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn scene() -> (World, Vec<usize>) {
    let mut w = World::generate(1970, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(4);
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for (n, i) in idx.iter().enumerate() {
        w.agents[*i].pos = w.grid.surface(30 + n as i32, 30);
        w.agents[*i].activity = hf_sim::mind::Activity::Idle;
    }
    (w, idx)
}

#[test]
fn a_sightless_person_is_not_named_as_the_witness() {
    let (mut w, p) = scene();
    // First listed: both eyes lost. Second: a Murrow. Third: one eye left. Fourth: sighted.
    for e in [Part::EYE_L, Part::EYE_R] {
        w.agents[p[0]].body.parts.insert(e, PartState::Lost);
    }
    let murrow = hf_sim::species::by_key("murrow").expect("the murrow people");
    let id = w.agents[p[1]].id;
    hf_sim::species::give(&mut w, id, murrow, None);
    w.agents[p[2]]
        .body
        .parts
        .insert(Part::EYE_L, PartState::Lost);
    assert!(!has_sight(&w.agents[p[0]]));
    assert!(!has_sight(&w.agents[p[1]]));
    assert!(has_sight(&w.agents[p[2]]));
    assert!(has_sight(&w.agents[p[3]]));
    let at = w.grid.surface(36, 30);
    let seen = witnesses(&w, at, 12, false);
    assert_eq!(
        seen,
        vec![p[2], p[3]],
        "one-eyed and sighted see, the others do not"
    );
}
