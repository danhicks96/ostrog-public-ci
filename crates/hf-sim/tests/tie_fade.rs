//! OST-388: opinion of someone not met for a while fades toward a baseline.

use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn party(n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(2951, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    (w, idx)
}

/// OST-388: opinion of someone not met for a while fades toward a baseline: kin toward +0.3,
/// others (and grudges) toward 0; the dead are left alone.
fn on_the_social_stripe(day: u64) -> u64 {
    day * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 41
}

fn kept_apart(days: u64, rel: impl Fn(&mut World, usize, usize)) -> (World, usize, usize) {
    let (mut w, p) = party(2);
    let (a, b) = (p[0], p[1]);
    let bid = w.agents[b].id;
    let start = on_the_social_stripe(10);
    // Barely acquainted (familiarity 0): the fastest fade, half-life about 46 days.
    w.agents[a].relate(bid, 1.0, 0.0, start);
    w.agents[a].relationships.get_mut(&bid).unwrap().met = start;
    rel(&mut w, a, b);
    for d in 1..=days {
        w.meta.tick = on_the_social_stripe(10 + d);
        hf_sim::social::step(&mut w);
    }
    (w, a, b)
}

#[test]
fn ties_fade_without_meeting() {
    let (w, a, b) = kept_apart(40, |_, _, _| {});
    let o = w.agents[a].opinion_of(w.agents[b].id);
    assert!(o < 0.6, "forty days apart: {o}");
    let (w, a, b) = kept_apart(2, |_, _, _| {});
    assert!(
        w.agents[a].opinion_of(w.agents[b].id) > 0.95,
        "inside the grace"
    );
}

#[test]
fn kin_fade_to_a_floor_not_to_nothing() {
    let (w, a, b) = kept_apart(200, |w, a, b| {
        let (aid, bid) = (w.agents[a].id, w.agents[b].id);
        w.agents[a].mother = Some(bid);
        w.agents[b].children.push(aid);
    });
    let o = w.agents[a].opinion_of(w.agents[b].id);
    assert!(
        (0.3..0.4).contains(&o),
        "a parent kept apart settles near the floor: {o}"
    );
}

#[test]
fn a_grudge_cools_untended() {
    let (mut w, p) = party(2);
    let (a, b) = (p[0], p[1]);
    let bid = w.agents[b].id;
    let start = on_the_social_stripe(10);
    w.agents[a].relate(bid, -0.8, 0.5, start);
    w.agents[a].relationships.get_mut(&bid).unwrap().met = start;
    let before = w.agents[a].opinion_of(bid);
    for d in 1..=60 {
        w.meta.tick = on_the_social_stripe(10 + d);
        hf_sim::social::step(&mut w);
    }
    let after = w.agents[a].opinion_of(bid);
    assert!(after > -0.4 && after < 0.0, "{before} -> {after}");
}

#[test]
fn the_dead_are_not_faded() {
    let (w, a, b) = kept_apart(60, |w, _, b| w.agents[b].alive = false);
    let o = w.agents[a].opinion_of(w.agents[b].id);
    assert!(o > 0.95, "{o}");
}
