//! #1715: after a quarrel the one who finds the other hurt or sick says so truly. A wound or a
//! sickness that was there before the quarrel is old harm ("all along"); one that began at or
//! after it, including a wound the judge struck, is not, and the account says when. What the
//! finding does to them (opinion, help, amends) does not depend on when it began.

use hf_sim::body::{Illness, Part, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Two healthy people three tiles apart on a flat meadow at ten on day 30, fed and rested; the
/// quarrel (set by `judge`) was at nine.
fn pair(seed: u64) -> (World, AgentId, AgentId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.ensure_nav();
    for a in w.agents.iter_mut() {
        a.needs.hunger = 0.95;
        a.needs.thirst = 0.95;
        a.needs.rest = 0.9;
        a.needs.social = 0.95;
        a.needs.warmth = 1.0;
        a.stress = 0.0;
        a.activity = Activity::Idle;
    }
    let (a, b) = (ids[0], ids[1]);
    let near = w.agents[idx(&w, a)].pos.offset(3, 0, 0);
    let ib = idx(&w, b);
    w.agents[ib].pos = w.grid.surface(near.x, near.y);
    w.agents[ib].from = w.agents[ib].pos;
    (w, a, b)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn temper(w: &mut World, who: AgentId, warm: bool) {
    let v = if warm { 0.9 } else { 0.1 };
    let i = idx(w, who);
    w.agents[i].dispositions = Some(Dispositions {
        warmth: v,
        caution: v,
        independence: 1.0 - v,
        ..Dispositions::default()
    });
}

fn quarrel_at(w: &World) -> u64 {
    w.meta.tick - TICKS_PER_HOUR
}

/// A wound through the real wound function, made at `tick`, struck by `by`.
fn wounded_at(w: &mut World, who: AgentId, tick: u64, by: Option<AgentId>) {
    let now = w.meta.tick;
    w.meta.tick = tick;
    let i = idx(w, who);
    hf_sim::systems::health::wound(
        w,
        i,
        Part::TORSO,
        WoundKind::Bruise,
        0.5,
        0.0,
        "a test blow",
        by,
    );
    w.meta.tick = now;
}

fn sick_since(w: &mut World, who: AgentId, since: u64) {
    let i = idx(w, who);
    w.agents[i].body.illness = Some(Illness {
        severity: 0.5,
        since,
        kind: Default::default(),
        treated: None,
    });
}

/// The quarrel is on record and the hour's conscience step runs. Returns what the judge told
/// themselves ("what", "because"), if they judged, with the opinion and help it left them.
fn judge(w: &mut World, a: AgentId, b: AgentId) -> Option<(String, String, f32, f32)> {
    let q = quarrel_at(w);
    let i = idx(w, a);
    let before = w.agents[i].opinion_of(b);
    w.agents[i].conscience.quarrelled(b, Some(EventId(4242)), q);
    w.events.pending.clear();
    hf_sim::systems::conscience::step(w);
    let said = w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::Chose {
            agent,
            what,
            because,
        } if *agent == a => Some((what.clone(), because.clone())),
        _ => None,
    })?;
    let me = &w.agents[i];
    Some((
        said.0,
        said.1,
        me.opinion_of(b) - before,
        me.conscience.help_toward(b, w.meta.tick),
    ))
}

const HOUR: u64 = TICKS_PER_HOUR;

#[test]
fn a_wound_from_before_the_quarrel_is_old_harm() {
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, true);
    let q = quarrel_at(&w);
    wounded_at(&mut w, b, q - 6 * HOUR, None);
    let (what, because, _, _) = judge(&mut w, a, b).expect("regretted");
    assert!(what.starts_with("regretted"), "{what}");
    assert!(because.ends_with("was hurt all along"), "{because}");
}

#[test]
fn a_wound_the_judge_struck_at_the_quarrel_is_their_own_blow_not_old_harm() {
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, true);
    let q = quarrel_at(&w);
    wounded_at(&mut w, b, q, Some(a));
    let (what, because, _, _) = judge(&mut w, a, b).expect("regretted");
    assert!(what.starts_with("regretted"), "{what}");
    assert!(because.ends_with("was hurt by their own blow"), "{because}");
    assert!(!because.contains("all along"), "{because}");
}

#[test]
fn a_wound_from_a_while_after_the_quarrel_is_not_old_harm() {
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, true);
    let q = quarrel_at(&w);
    wounded_at(&mut w, b, q + HOUR / 2, None);
    let (_, because, _, _) = judge(&mut w, a, b).expect("regretted");
    assert!(because.ends_with("was hurt after the quarrel"), "{because}");
}

#[test]
fn a_sickness_from_a_while_after_the_quarrel_is_not_old_harm() {
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, true);
    let q = quarrel_at(&w);
    sick_since(&mut w, b, q + HOUR / 2);
    let (_, because, _, _) = judge(&mut w, a, b).expect("regretted");
    assert!(because.ends_with("was sick after the quarrel"), "{because}");

    // Control: the same sickness, but begun before the quarrel.
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, true);
    let q = quarrel_at(&w);
    sick_since(&mut w, b, q - 3 * HOUR);
    let (_, because, _, _) = judge(&mut w, a, b).expect("regretted");
    assert!(because.ends_with("was sick all along"), "{because}");
}

#[test]
fn an_old_wound_still_counts_when_a_new_one_lies_beside_it() {
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, true);
    let q = quarrel_at(&w);
    wounded_at(&mut w, b, q - 6 * HOUR, None);
    wounded_at(&mut w, b, q + HOUR / 2, None);
    let (_, because, _, _) = judge(&mut w, a, b).expect("regretted");
    assert!(because.ends_with("was hurt all along"), "{because}");
}

#[test]
fn one_who_rationalises_is_told_when_it_began_too() {
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, false);
    let q = quarrel_at(&w);
    wounded_at(&mut w, b, q + HOUR / 2, None);
    let (what, because, _, _) = judge(&mut w, a, b).expect("rationalised");
    assert!(what.starts_with("told themselves"), "{what}");
    assert_eq!(
        because.split_once(" was ").map(|x| x.1),
        Some("hurt after the quarrel, but they would not own the quarrel")
    );
    // Control: an old wound reads as it always did.
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, false);
    let q = quarrel_at(&w);
    wounded_at(&mut w, b, q - 6 * HOUR, None);
    let (_, because, _, _) = judge(&mut w, a, b).expect("rationalised");
    assert_eq!(
        because.split_once(" was ").map(|x| x.1),
        Some("hurt, but they would not own the quarrel")
    );
}

#[test]
fn what_it_does_to_them_does_not_depend_on_when_it_began() {
    // Opinion and help, and with them the amends, are the same old harm or new.
    let mut outcomes = Vec::new();
    for when in [-6 * HOUR as i64, 0, (HOUR / 2) as i64] {
        let (mut w, a, b) = pair(5681);
        temper(&mut w, a, true);
        let q = quarrel_at(&w);
        let by = (when == 0).then_some(a);
        wounded_at(&mut w, b, (q as i64 + when) as u64, by);
        let (_, _, opinion, help) = judge(&mut w, a, b).expect("regretted");
        outcomes.push((opinion, help));
    }
    assert!(outcomes[0].0 > 0.0 && outcomes[0].1 > 1.0, "{outcomes:?}");
    assert_eq!(outcomes[0], outcomes[1], "{outcomes:?}");
    assert_eq!(outcomes[0], outcomes[2], "{outcomes:?}");
}

#[test]
fn a_healthy_other_is_not_judged() {
    let (mut w, a, b) = pair(5681);
    temper(&mut w, a, true);
    assert_eq!(judge(&mut w, a, b), None);
    assert!(w.agents[idx(&w, a)].conscience.pending().next().is_some());
}
