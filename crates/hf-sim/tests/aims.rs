//! What a person is reaching for (OST-324): wants formed from recorded causes.

use hf_sim::aims::{self, AimKind, AimState};
use hf_sim::events::{EventKind, Severity};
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

/// A night's sleep as the sleep system records it, felt at once (as tests/slept.rs does).
fn night(w: &mut World, who: AgentId, in_bed: bool) {
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        None,
        Severity::Minor,
        EventKind::Slept {
            agent: who,
            hours: 8.0,
            in_bed,
        },
    );
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::systems::strain::observe(w);
}

/// OST-327: two nights on the ground, as the sleep system records them, form a want for a bed,
/// and the feed says why.
#[test]
fn a_night_on_the_ground_twice_forms_a_want_for_a_bed() {
    let (mut w, ids) = party();
    let i = idx(&w, ids[0]);
    w.meta.tick = 39 * TICKS_PER_DAY;
    night(&mut w, ids[0], false);
    look(&mut w, 39);
    assert!(
        !w.agents[i].aims.holds(AimKind::OwnBed),
        "one night is not enough"
    );
    w.meta.tick = 40 * TICKS_PER_DAY;
    night(&mut w, ids[0], false);
    look(&mut w, 40);
    assert!(w.agents[i].aims.holds(AimKind::OwnBed));
    assert!(w.events.pending.iter().any(
        |e| matches!(&e.kind, EventKind::AimTaken { agent, what, because }
            if *agent == ids[0] && what == "a bed of their own"
                && because == "2 nights on the ground")
    ));
}

/// OST-327: a night on the ground and then a night in a bed forms no want.
#[test]
fn a_night_in_a_bed_does_not_form_the_want() {
    let (mut w, ids) = party();
    let i = idx(&w, ids[0]);
    for (day, in_bed) in [(38, true), (39, false), (40, true), (41, true)] {
        w.meta.tick = day * TICKS_PER_DAY;
        night(&mut w, ids[0], in_bed);
        look(&mut w, day);
    }
    assert!(!w.agents[i].aims.holds(AimKind::OwnBed));
    assert!(!w.events.pending.iter().any(
        |e| matches!(&e.kind, EventKind::AimTaken { what, .. } if what == "a bed of their own")
    ));
}

#[test]
fn a_wrong_remembered_forms_get_even_with_its_doer() {
    use hf_sim::mind::memory::{MemKind, Memory, Subject};
    let (mut w, ids) = party();
    let (me, foe) = (idx(&w, ids[0]), ids[1]);
    {
        let a = &mut w.agents[me];
        a.dispositions = Some(hf_sim::mind::Dispositions {
            warmth: 0.0,
            ..Default::default()
        });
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
    let win = aims::Aim {
        kind: AimKind::Win(them),
        since: w.meta.tick,
        deadline: w.meta.tick + 20 * TICKS_PER_DAY,
        state: AimState::Active,
    };
    w.agents[me]
        .relationships
        .entry(them)
        .or_default()
        .familiarity = 0.4;
    let p = aims::progress(&w, me, &win);
    assert!((p - 0.5).abs() < 1e-5, "{p}");
    // The other's hidden opinion of the holder changes nothing.
    let o = idx(&w, them);
    w.agents[o].relationships.entry(ids[0]).or_default().opinion = 1.0;
    assert_eq!(aims::progress(&w, me, &win), p);
    let even = aims::Aim {
        kind: AimKind::GetEven(them),
        ..win
    };
    assert_eq!(aims::progress(&w, me, &even), 0.0);
}

#[test]
fn a_want_survives_a_save() {
    let mut a = aims::Aims::default();
    a.take(AimKind::GetEven(AgentId(7)), 5, 30);
    a.take(
        AimKind::MakeFine(hf_sim::mind::skills::Skill::Cooking),
        5,
        30,
    );
    let bytes = rmp_serde::to_vec_named(&a).unwrap();
    let back: aims::Aims = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(a, back);
}

/// OST-326: the census counts a want planted on one person, and how an ended one ended.
#[test]
fn aims_census_counts_a_planted_want() {
    let (mut w, ids) = party();
    let before = aims::census(&w);
    assert!(before.adults >= 2);
    assert_eq!(
        before.holding, 0,
        "nobody wants anything before the first look"
    );
    assert!(before.by_kind.is_empty());
    let i = idx(&w, ids[0]);
    let since = w.meta.tick;
    w.agents[i].aims.take(AimKind::OwnBed, since, 10);
    w.agents[i].aims.take(AimKind::Win(ids[1]), since, 10);
    w.agents[i].aims.end(1, AimState::Expired);
    w.meta.tick += 4 * TICKS_PER_DAY;
    let c = aims::census(&w);
    assert_eq!(c.adults, before.adults);
    assert_eq!(c.holding, 1);
    assert_eq!(c.by_kind.get("own_bed"), Some(&1));
    assert_eq!(c.by_kind.len(), 1);
    assert_eq!(c.median_days(), 4);
    assert_eq!(c.ended.get("expired"), Some(&1));
}

/// OST-328: a cold heart sets out to get even with a wrong; a warm one lets it go.
#[test]
fn a_warm_person_lets_a_wrong_go_more_often_than_a_cold_one() {
    use hf_sim::mind::memory::{MemKind, Memory, Subject};
    let count = |warmth: f32| {
        let (mut w, ids) = party();
        let (me, foe) = (idx(&w, ids[0]), ids[1]);
        {
            let a = &mut w.agents[me];
            a.dispositions = Some(hf_sim::mind::Dispositions {
                warmth,
                ..Default::default()
            });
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
        let mut n = 0;
        for day in 40..140 {
            look(&mut w, day);
            // Each grudge taken is let go again at once, so the next morning can count anew.
            if let Some(k) = w.agents[me]
                .aims
                .wants
                .iter()
                .position(|a| a.kind == AimKind::GetEven(foe))
            {
                n += 1;
                w.agents[me].aims.end(k, AimState::Expired);
            }
        }
        n
    };
    let (warm, cold) = (count(0.9), count(0.1));
    assert!(cold > 0, "a cold heart never set out to get even");
    assert!(warm < cold, "warm {warm} not below cold {cold}");
}

/// OST-324: the whole sim, wants included, gives the same world on one thread and on six.
#[test]
fn the_same_world_forms_the_same_aims_at_1_and_6_threads() {
    let run = |threads: usize| {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("pool");
        pool.install(|| {
            let (mut w, _) = party();
            for _ in 0..4 * TICKS_PER_DAY {
                w.step();
            }
            let aims: Vec<_> = w.agents.iter().map(|a| a.aims.clone()).collect();
            (aims, hf_sim::digest::digest(&w))
        })
    };
    let one = std::thread::spawn(move || run(1));
    let six = std::thread::spawn(move || run(6));
    let (one, six) = (one.join().expect("one"), six.join().expect("six"));
    assert!(
        one.0
            .iter()
            .any(|a| !a.wants.is_empty() || !a.done.is_empty()),
        "nobody formed a want, so the run proves nothing"
    );
    assert_eq!(one, six, "wants or digests differ between 1 and 6 threads");
}
