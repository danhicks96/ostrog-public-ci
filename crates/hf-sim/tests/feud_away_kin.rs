//! #1837: a killing whose only kin are away on a journey still starts the feud, which they hold;
//! the dead do not accuse their own killer, the case waits for the first of the kin to be back;
//! and a feud whose head dies while the side is away passes to the one who is travelling.

use hf_sim::body::{Part, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::justice;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Six people in a meadow of a community: p0 is the victim, p2 her child, p1 the killer, p3 and
/// the rest are neither. Returns the world and the ids.
fn meadow(seed: u64) -> (World, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(6);
    w.meta.autoplan = false;
    for (k, id) in ids.iter().enumerate() {
        let i = w.agents.iter().position(|a| a.id == *id).unwrap();
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    (w, ids)
}

fn at(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn parent_of(w: &mut World, parent: AgentId, child: AgentId) {
    let (pi, ci) = (at(w, parent), at(w, child));
    w.agents[ci].mother = Some(parent);
    w.agents[pi].children.push(child);
}

/// `id` leaves on a six-day journey, moved whole into `overworld.away`, as journeys.rs does.
fn go_away(w: &mut World, id: AgentId) {
    let i = at(w, id);
    let mut agent = w.agents.remove(i);
    let until = w.meta.tick + 6 * TICKS_PER_DAY;
    agent.journey = Some((until, "Greywater".to_string(), "to see it".to_string()));
    w.overworld.away.push(agent);
}

fn come_back(w: &mut World, id: AgentId) {
    let i = w.overworld.away.iter().position(|x| x.id == id).unwrap();
    let agent = w.overworld.away.remove(i);
    w.agents.push(agent);
}

fn count(w: &World, f: impl Fn(&EventKind) -> bool) -> usize {
    w.events.pending.iter().filter(|e| f(&e.kind)).count()
}

/// The victim bleeds out of a torso cut `by` struck in anger, by the real health step on day 2.
fn bled_out(w: &mut World, victim: AgentId, by: AgentId) {
    w.meta.tick = 2 * TICKS_PER_DAY + 9 * TICKS_PER_HOUR + 600;
    let i = at(w, victim);
    hf_sim::systems::health::wound(
        w,
        i,
        Part::TORSO,
        WoundKind::Cut,
        0.5,
        1.0,
        "in a fight",
        Some(by),
    );
    w.agents[i].body.wounds.last_mut().unwrap().in_anger = true;
    w.agents[i].body.blood = 0.31;
    hf_sim::systems::health::step(w);
    assert!(!w.agents[i].alive, "she bled out");
}

/// The evening's judging on day `d`.
fn evening(w: &mut World, d: u64) {
    w.meta.tick = d * TICKS_PER_DAY + 18 * TICKS_PER_HOUR + 300;
    justice::convene_and_judge(w);
}

fn morning(w: &mut World, d: u64) {
    w.meta.tick = d * TICKS_PER_DAY + 6 * TICKS_PER_HOUR + 400;
    w.last_events.clear();
    hf_sim::feuds::observe(w);
}

fn killed(k: &EventKind, victim: AgentId, by: AgentId) -> bool {
    matches!(k, EventKind::Killing { agent, by: b } if *agent == victim && *b == by)
}

#[test]
fn a_killing_whose_only_kin_are_away_starts_a_feud_they_hold() {
    let (mut w, ids) = meadow(4050);
    let (victim, killer, child) = (ids[0], ids[1], ids[2]);
    parent_of(&mut w, victim, child);
    go_away(&mut w, child);
    bled_out(&mut w, victim, killer);
    assert_eq!(count(&w, |k| killed(k, victim, killer)), 1);
    assert_eq!(
        w.feuds.len(),
        1,
        "a feud at once, though the only kin is away"
    );
    let f = w.feuds[0].clone();
    let s = f.side_of(child).expect("the traveller holds it");
    assert_eq!(f.side_of(killer), Some(1 - s));
    // The morning after, it falls to the child.
    morning(&mut w, 3);
    assert_eq!(w.feuds.len(), 1);
    assert_eq!(w.feuds[0].heads[s], child, "the child, though still away");
    assert_eq!(
        count(&w, |k| matches!(k, EventKind::FeudInherited { .. })),
        1
    );
}

#[test]
fn the_dead_do_not_accuse_their_own_killer() {
    let (mut w, ids) = meadow(4050);
    let (victim, killer, child) = (ids[0], ids[1], ids[2]);
    parent_of(&mut w, victim, child);
    go_away(&mut w, child);
    bled_out(&mut w, victim, killer);
    assert!(
        w.communities[0].accused.iter().all(|a| a.by != victim),
        "nobody accuses in the dead's name: {:?}",
        w.communities[0].accused
    );
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Accused { by, .. } if *by == victim)
        ),
        0
    );
    evening(&mut w, 2);
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Accused { by, .. } if *by == victim)
        ),
        0
    );
}

#[test]
fn the_case_waits_for_the_kin_and_is_brought_when_they_are_back() {
    let (mut w, ids) = meadow(4050);
    let (victim, killer, child) = (ids[0], ids[1], ids[2]);
    parent_of(&mut w, victim, child);
    go_away(&mut w, child);
    bled_out(&mut w, victim, killer);
    // That evening, and the next: nobody of the family is here to bring it.
    evening(&mut w, 2);
    evening(&mut w, 3);
    assert_eq!(count(&w, |k| matches!(k, EventKind::Judged { .. })), 0);
    assert_eq!(count(&w, |k| matches!(k, EventKind::Exiled { .. })), 0);
    assert_eq!(
        count(&w, |k| matches!(k, EventKind::Accused { .. })),
        0,
        "the child has not been told"
    );
    assert_eq!(w.communities[0].accused.len(), 1, "it is held for them");
    // Back; the evening's judging brings it in their name.
    come_back(&mut w, child);
    evening(&mut w, 8);
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Accused { by, of, .. } if *by == child && *of == killer)
        ),
        1
    );
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Exiled { agent, .. } if *agent == killer)
        ),
        1,
        "the killing is judged as any is"
    );
    assert!(w.communities[0].accused.is_empty());
    assert_eq!(w.feuds.len(), 1, "still the one feud");
}

#[test]
fn a_case_does_not_wait_for_ever() {
    // The traveller does not come back: after two months the case is brought all the same.
    let (mut w, ids) = meadow(4050);
    let (victim, killer, child) = (ids[0], ids[1], ids[2]);
    parent_of(&mut w, victim, child);
    go_away(&mut w, child);
    bled_out(&mut w, victim, killer);
    evening(&mut w, 40);
    assert_eq!(count(&w, |k| matches!(k, EventKind::Judged { .. })), 0);
    evening(&mut w, 63);
    assert_eq!(count(&w, |k| matches!(k, EventKind::Judged { .. })), 1);
}

#[test]
fn kin_at_home_bring_it_that_evening_as_before() {
    // The control: the child is home.
    let (mut w, ids) = meadow(4050);
    let (victim, killer, child) = (ids[0], ids[1], ids[2]);
    parent_of(&mut w, victim, child);
    bled_out(&mut w, victim, killer);
    assert_eq!(w.feuds.len(), 1);
    let acc = &w.communities[0].accused;
    assert_eq!(acc.len(), 1);
    assert_eq!(
        (acc[0].by, acc[0].of, acc[0].waiting),
        (child, killer, false),
        "her child brings it"
    );
    evening(&mut w, 2);
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Exiled { agent, .. } if *agent == killer)
        ),
        1
    );
}

#[test]
fn a_victim_with_one_kin_at_home_and_one_away_is_accused_for_by_the_one_at_home() {
    let (mut w, ids) = meadow(4050);
    let (victim, killer, child, other) = (ids[0], ids[1], ids[2], ids[3]);
    parent_of(&mut w, victim, child);
    parent_of(&mut w, victim, other);
    go_away(&mut w, other);
    bled_out(&mut w, victim, killer);
    let acc = &w.communities[0].accused;
    assert_eq!(acc.len(), 1);
    assert_eq!((acc[0].by, acc[0].waiting), (child, false));
}

#[test]
fn a_victim_with_no_kin_is_still_taken_up_in_their_own_word() {
    // Unchanged: nobody of the family anywhere, the dead's own word stands.
    let (mut w, ids) = meadow(4050);
    let (victim, killer) = (ids[0], ids[1]);
    bled_out(&mut w, victim, killer);
    assert_eq!(w.feuds.len(), 0, "no kin, no feud");
    let acc = &w.communities[0].accused;
    assert_eq!(acc.len(), 1);
    assert_eq!((acc[0].by, acc[0].waiting), (victim, false));
}

// ---- the heir who is away ----

/// A parent (p0) with their partner (p1) and child (p2), and the rival (p3), in a feud.
fn feud_of_a_family(seed: u64) -> (World, [AgentId; 4]) {
    let (mut w, ids) = meadow(seed);
    let (parent, partner, child, rival) = (ids[0], ids[1], ids[2], ids[3]);
    parent_of(&mut w, parent, child);
    let (pi, qi) = (at(&w, parent), at(&w, partner));
    w.agents[pi].partner = Some(partner);
    w.agents[qi].partner = Some(parent);
    hf_sim::feuds::begin(&mut w, parent, rival);
    (w, [parent, partner, child, rival])
}

fn kill(w: &mut World, id: AgentId) {
    let i = at(w, id);
    w.agents[i].alive = false;
    w.agents[i].death = Some("old age".into());
}

#[test]
fn a_feud_whose_head_dies_with_the_side_away_passes_to_the_child_at_once() {
    let (mut w, [parent, partner, child, _rival]) = feud_of_a_family(4050);
    let s = w.feuds[0].side_of(parent).unwrap();
    go_away(&mut w, partner);
    go_away(&mut w, child);
    kill(&mut w, parent);
    morning(&mut w, 2);
    assert_eq!(w.feuds.len(), 1, "the side is away, not gone");
    assert_eq!(w.feuds[0].heads[s], child, "not the dead parent");
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::FeudInherited { agent, from, .. } if *agent == child && *from == parent)
        ),
        1
    );
    // And not again the morning after.
    morning(&mut w, 3);
    assert_eq!(
        count(&w, |k| matches!(k, EventKind::FeudInherited { .. })),
        1
    );
}

#[test]
fn with_no_child_the_partner_who_is_away_takes_it_up() {
    let (mut w, [parent, partner, child, _rival]) = feud_of_a_family(4050);
    let s = w.feuds[0].side_of(parent).unwrap();
    // The child is gone before it falls to anyone.
    kill(&mut w, child);
    go_away(&mut w, partner);
    kill(&mut w, parent);
    morning(&mut w, 2);
    assert_eq!(w.feuds[0].heads[s], partner);
}

#[test]
fn a_child_at_home_still_takes_it_up_as_before() {
    // The control: nobody is away.
    let (mut w, [parent, _partner, child, _rival]) = feud_of_a_family(4050);
    let s = w.feuds[0].side_of(parent).unwrap();
    kill(&mut w, parent);
    morning(&mut w, 2);
    assert_eq!(w.feuds[0].heads[s], child);
    assert_eq!(
        count(&w, |k| matches!(k, EventKind::FeudInherited { .. })),
        1
    );
}
