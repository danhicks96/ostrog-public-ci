//! What a person is reaching for (OST-324): wants formed from recorded causes.

use hf_sim::aims::{self, AimKind, AimState};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn party() -> (World, Vec<AgentId>) {
    let mut w = World::generate(1901, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(3);
    (w, ids)
}

/// Run the daily look at wants on day `day` (default minute of the day).
fn look(w: &mut World, day: u64) {
    w.meta.tick = day * TICKS_PER_DAY + aims::AT;
    aims::step(w);
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

#[test]
fn a_night_on_the_ground_twice_forms_a_want_for_a_bed() {
    let (mut w, ids) = party();
    let i = idx(&w, ids[0]);
    look(&mut w, 40);
    assert!(!w.agents[i].aims.holds(AimKind::OwnBed));
    w.agents[i].rough_nights = 2;
    look(&mut w, 41);
    assert!(w.agents[i].aims.holds(AimKind::OwnBed));
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(&e.kind, EventKind::AimTaken { agent, what, .. }
            if *agent == ids[0] && what == "a bed of their own")));
}

#[test]
fn a_wrong_remembered_forms_get_even_with_its_doer() {
    use hf_sim::mind::memory::{MemKind, Memory, Subject};
    let (mut w, ids) = party();
    let (me, foe) = (idx(&w, ids[0]), ids[1]);
    {
        let a = &mut w.agents[me];
        let mut d = hf_sim::mind::Dispositions::default();
        d.warmth = 0.0;
        a.dispositions = Some(d);
        a.relationships.entry(foe).or_default().opinion = -0.7;
        a.memories.long.push(Memory {
            kind: MemKind::Hardship,
            subject: Subject::Person(foe),
            valence: -0.9,
            strength: 0.9,
            formed: 0,
            reinforced: 1,
            last: 0,
            origins: Vec::new(),
        });
    }
    // Chance per day is 0.15 for the cold: a month of mornings is certain enough.
    for day in 40..100 {
        look(&mut w, day);
        if w.agents[me].aims.holds(AimKind::GetEven(foe)) {
            return;
        }
    }
    panic!("an unforgiving person never set out to get even");
}

#[test]
fn a_liked_unpaired_neighbour_forms_win() {
    let (mut w, ids) = party();
    let (me, them) = (idx(&w, ids[0]), ids[1]);
    for a in w.agents.iter_mut() {
        a.partner = None;
    }
    w.agents[me].relationships.entry(them).or_default().opinion = 0.8;
    for day in 40..140 {
        look(&mut w, day);
        if w.agents[me].aims.holds(AimKind::Win(them)) {
            return;
        }
    }
    panic!("a liked, unpaired neighbour was never wanted");
}

#[test]
fn aims_are_capped_at_three_and_eight_ended() {
    let mut a = aims::Aims::default();
    assert!(a.take(AimKind::OwnBed, 0, 5));
    assert!(!a.take(AimKind::OwnBed, 0, 5), "the same want twice");
    for i in 0..4u32 {
        a.take(AimKind::Win(AgentId(i)), 0, 5);
    }
    assert_eq!(a.wants.len(), aims::MAX_WANTS);
    for _ in 0..20 {
        a.end(0, AimState::Expired);
        a.take(AimKind::OwnBed, 0, 5);
    }
    assert!(a.done.len() <= aims::MAX_DONE);
}

#[test]
fn a_want_met_or_out_of_time_is_closed() {
    let (mut w, ids) = party();
    let i = idx(&w, ids[0]);
    w.agents[i].rough_nights = 2;
    look(&mut w, 40);
    assert!(w.agents[i].aims.holds(AimKind::OwnBed));
    // A bed at last: the next look finds it met.
    w.agents[i].rough_nights = 0;
    look(&mut w, 41);
    assert!(w.agents[i].aims.wants.is_empty());
    assert_eq!(w.agents[i].aims.done.last().unwrap().state, AimState::Met);
    // Another stretch on the ground that goes on past its deadline expires.
    w.agents[i].rough_nights = 3;
    look(&mut w, 42);
    assert!(w.agents[i].aims.holds(AimKind::OwnBed));
    look(&mut w, 42 + 11);
    assert_eq!(
        w.agents[i].aims.done.last().unwrap().state,
        AimState::Expired
    );
}

#[test]
fn progress_reads_only_the_holders_own_view() {
    let (mut w, ids) = party();
    let (me, them) = (idx(&w, ids[0]), ids[1]);
    w.agents[me].relationships.entry(them).or_default().opinion = 0.4;
    let p = aims::progress(&w, me, AimKind::Win(them));
    assert!((p - 0.5).abs() < 1e-5, "{p}");
    // The other's hidden opinion of the holder changes nothing.
    let o = idx(&w, them);
    w.agents[o].relationships.entry(ids[0]).or_default().opinion = 1.0;
    assert_eq!(aims::progress(&w, me, AimKind::Win(them)), p);
    assert_eq!(aims::progress(&w, me, AimKind::GetEven(them)), 0.0);
}

#[test]
fn a_want_survives_a_save() {
    let mut a = aims::Aims::default();
    a.take(AimKind::GetEven(AgentId(7)), 5, 30);
    a.take(AimKind::MakeFine(hf_sim::mind::skills::Skill::Cooking), 5, 30);
    let bytes = rmp_serde::to_vec_named(&a).unwrap();
    let back: aims::Aims = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(a, back);
}

#[test]
fn the_same_world_forms_the_same_aims() {
    let run = || {
        let (mut w, ids) = party();
        let i = idx(&w, ids[0]);
        w.agents[i].rough_nights = 3;
        for day in 40..60 {
            look(&mut w, day);
        }
        w.agents.iter().map(|a| a.aims.clone()).collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}
