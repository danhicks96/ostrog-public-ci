//! #295: gossip carries what people think of someone; good turns are repaid; the estranged
//! make it up.

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{Item, ItemKind, ItemPlace};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A meal `who` carries, for the real-food-sharing tests.
fn carry_meal(w: &mut World, who: AgentId) -> hf_sim::ids::ItemId {
    let id = w.alloc_item_id();
    w.items.push(Item {
        id,
        kind: ItemKind::Meal,
        count: 1,
        place: ItemPlace::Carried(who),
        quality: 0.8,
        material: hf_sim::world::Material::AIR,
        story: None,
        rot: 0.0,
        flood_ticks: 0,
        kept_by: None,
    });
    id
}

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

fn happen(w: &mut World, kind: EventKind) {
    let tick = w.meta.tick;
    let id = w.events.push(tick, None, Severity::Minor, kind);
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::social::observe(w);
}

#[test]
fn solitary_get_lonely_slower() {
    // #947: the `.max(0.0)` on the sociability extra threw away every rate below 1, so a
    // solitary person's social need fell exactly as fast as a sociable one's.
    let (mut w, p) = party(2);
    for (i, sociability) in [(p[0], 0.1_f32), (p[1], 0.5_f32)] {
        w.agents[i].dispositions = Some(hf_sim::mind::Dispositions {
            sociability,
            ..Default::default()
        });
        w.agents[i].needs.social = 1.0;
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    for _ in 0..12 * TICKS_PER_HOUR {
        w.meta.tick += 1;
        hf_sim::systems::needs::step(&mut w);
    }
    let (solitary, average) = (w.agents[p[0]].needs.social, w.agents[p[1]].needs.social);
    assert!(
        solitary - average >= 0.15,
        "the solitary one stays lonelier for longer: solitary {solitary}, average {average}"
    );
}

#[test]
fn a_bad_name_travels_by_talk() {
    let (mut w, p) = party(4);
    let (teller, listener, subject) = (w.agents[p[0]].id, w.agents[p[1]].id, w.agents[p[2]].id);
    let t = w.meta.tick;
    w.agents[p[0]].relate(subject, -0.9, 0.5, t);
    w.agents[p[1]].relate(teller, 0.5, 0.5, t);
    let before = w.agents[p[1]].opinion_of(subject);
    // #1953: a bad name travels by being told once; saying it again adds nothing.
    for _ in 0..5 {
        happen(
            &mut w,
            EventKind::Talked {
                a: teller,
                b: listener,
                warmth: 0.5,
            },
        );
    }
    let after = w.agents[p[1]].opinion_of(subject);
    assert!(after < before - 0.05, "{before} -> {after}");
    assert!(hf_sim::social::reputation(&w, subject) < 0.0);
}

#[test]
fn repaying_a_good_turn_moves_a_real_meal() {
    let (mut w, p) = party(3);
    let (healer, patient) = (w.agents[p[0]].id, w.agents[p[1]].id);
    happen(&mut w, EventKind::Tended { healer, patient });
    assert!(w.agents[p[1]].owes.iter().any(|x| x.0 == healer));
    w.agents[p[0]].needs.hunger = 0.1;
    w.agents[p[1]].needs.hunger = 0.9;
    w.agents[p[0]].pos = w.agents[p[1]].pos;
    w.items.clear();
    let meal = carry_meal(&mut w, patient);
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 41;
    hf_sim::social::step(&mut w);
    assert_eq!(
        w.items.iter().find(|it| it.id == meal).map(|it| it.place),
        Some(ItemPlace::Carried(healer)),
        "the meal moved from the giver to the one who was owed"
    );
    assert_eq!(
        w.agents[p[1]].needs.hunger, 0.9,
        "no hunger number is set directly"
    );
    assert_eq!(
        w.agents[p[0]].needs.hunger, 0.1,
        "no hunger number is set directly"
    );
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Repaid { by, to } if by == patient && to == healer)));
}

#[test]
fn no_good_turn_is_repaid_across_a_feud() {
    let (mut w, p) = party(3);
    let (healer, patient) = (w.agents[p[0]].id, w.agents[p[1]].id);
    happen(&mut w, EventKind::Tended { healer, patient });
    hf_sim::feuds::begin(&mut w, healer, patient);
    w.agents[p[0]].needs.hunger = 0.1;
    w.agents[p[1]].needs.hunger = 0.9;
    w.agents[p[0]].pos = w.agents[p[1]].pos;
    w.items.clear();
    let meal = carry_meal(&mut w, patient);
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 41;
    hf_sim::social::step(&mut w);
    assert_eq!(
        w.items.iter().find(|it| it.id == meal).map(|it| it.place),
        Some(ItemPlace::Carried(patient)),
        "nothing is shared across a feud"
    );
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Repaid { .. })));
}

#[test]
fn with_no_food_to_hand_nothing_is_repaid() {
    let (mut w, p) = party(3);
    let (healer, patient) = (w.agents[p[0]].id, w.agents[p[1]].id);
    happen(&mut w, EventKind::Tended { healer, patient });
    w.agents[p[0]].needs.hunger = 0.1;
    w.agents[p[1]].needs.hunger = 0.9;
    w.agents[p[0]].pos = w.agents[p[1]].pos;
    w.items.clear();
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 41;
    hf_sim::social::step(&mut w);
    assert!(
        w.agents[p[1]].owes.iter().any(|x| x.0 == healer),
        "the debt stands"
    );
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Repaid { .. })));
}

#[test]
fn no_meal_jumps_across_the_camp() {
    let (mut w, p) = party(3);
    let (healer, patient) = (w.agents[p[0]].id, w.agents[p[1]].id);
    happen(&mut w, EventKind::Tended { healer, patient });
    w.agents[p[0]].needs.hunger = 0.1;
    w.agents[p[1]].needs.hunger = 0.9;
    let here = w.agents[p[1]].pos;
    w.agents[p[0]].pos = TilePos::new(here.x + 10, here.y, here.z);
    w.items.clear();
    let meal = carry_meal(&mut w, patient);
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 41;
    hf_sim::social::step(&mut w);
    assert_eq!(
        w.items.iter().find(|it| it.id == meal).map(|it| it.place),
        Some(ItemPlace::Carried(patient)),
        "no meal jumps 10 tiles across the camp"
    );
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Repaid { .. })));
    // At 1 tile, the same debt is repaid with a real meal.
    w.agents[p[0]].pos = TilePos::new(here.x + 1, here.y, here.z);
    hf_sim::social::step(&mut w);
    assert_eq!(
        w.items.iter().find(|it| it.id == meal).map(|it| it.place),
        Some(ItemPlace::Carried(healer)),
        "at 1 tile the meal is shared"
    );
}

#[test]
fn two_at_odds_in_good_spirits_sometimes_make_it_up() {
    let (mut w, p) = party(2);
    let (a, b) = (w.agents[p[0]].id, w.agents[p[1]].id);
    let mut made = false;
    for k in 0..60u64 {
        let t = w.meta.tick + k;
        w.meta.tick = t;
        w.agents[p[0]].relate(b, -2.0, 0.1, t);
        w.agents[p[0]].relate(b, 0.6, 0.0, t);
        w.agents[p[1]].relate(a, -2.0, 0.1, t);
        w.agents[p[1]].relate(a, 0.6, 0.0, t);
        w.agents[p[0]].mood = 0.6;
        w.agents[p[1]].mood = 0.6;
        happen(&mut w, EventKind::Talked { a, b, warmth: 0.4 });
        if w.events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::MadeUp { .. }))
        {
            made = true;
            break;
        }
    }
    assert!(made);
}

/// #1131 (2026-11-15 fix-1131-met-stamp-real-contact): hearing someone talked about moves
/// `last_contact` ("last heard of") but must not stamp `met`, the in-person-only marker.
#[test]
fn gossip_does_not_count_as_meeting() {
    let (mut w, p) = party(3);
    let (teller, listener, subject) = (w.agents[p[0]].id, w.agents[p[1]].id, w.agents[p[2]].id);
    let t0 = w.meta.tick;
    // The teller feels strongly about the absent subject, so gossip has something to say.
    w.agents[p[0]].relate(subject, -0.9, 0.5, t0);
    assert_eq!(
        w.agents[p[1]].relationships.get(&subject).map(|r| r.met),
        None
    );
    for k in 1..=10u64 {
        w.meta.tick = t0 + k * TICKS_PER_DAY;
        happen(
            &mut w,
            EventKind::Talked {
                a: teller,
                b: listener,
                warmth: 0.5,
            },
        );
    }
    let r = w.agents[p[1]]
        .relationships
        .get(&subject)
        .expect("gossip should have created a relation entry for the absent subject");
    assert!(
        r.last_contact > t0,
        "last_contact (last heard of) should move on gossip: {}",
        r.last_contact
    );
    assert_eq!(
        r.met, 0,
        "hearing about the subject must not stamp met (real contact only): {}",
        r.met
    );
}

/// #1131 (2026-11-15 fix-1131-met-stamp-real-contact): a finished talk is real, in-person
/// contact and must stamp `met` on both sides.
#[test]
fn talk_stamps_met() {
    use hf_sim::mind::Activity;

    let (mut w, p) = party(2);
    let (a, b) = (w.agents[p[0]].id, w.agents[p[1]].id);
    let t = w.meta.tick;
    assert_eq!(w.agents[p[0]].relationships.get(&b).map(|r| r.met), None);
    assert_eq!(w.agents[p[1]].relationships.get(&a).map(|r| r.met), None);

    // Put them side by side, mid-talk, with its last tick (so act::step finishes it now),
    // and in good odour with each other so it cannot sour into a quarrel instead.
    w.agents[p[0]].pos = w.agents[p[1]].pos;
    w.agents[p[0]].relate(b, 0.9, 0.5, t);
    w.agents[p[1]].relate(a, 0.9, 0.5, t);
    w.agents[p[0]].mood = 0.5;
    w.agents[p[1]].mood = 0.5;
    w.agents[p[0]].activity = Activity::Talking {
        with: b,
        ticks_left: 1,
    };
    w.agents[p[1]].activity = Activity::Talking {
        with: a,
        ticks_left: 1,
    };
    hf_sim::systems::act::step(&mut w);

    assert_eq!(
        w.agents[p[0]].relationships.get(&b).map(|r| r.met),
        Some(t),
        "a should have met b after a finished talk"
    );
    assert_eq!(
        w.agents[p[1]].relationships.get(&a).map(|r| r.met),
        Some(t),
        "b should have met a after a finished talk"
    );
}

fn logged(tick: u64, kind: EventKind) -> hf_sim::events::Event {
    hf_sim::events::Event {
        id: hf_sim::ids::EventId(0),
        tick,
        at: None,
        severity: Severity::Minor,
        kind,
    }
}

/// OST-420: four talks and then a pairing nine days after the first give 9 days and 4 talks.
#[test]
fn courtship_stats_from_a_built_log() {
    let (a, b, c) = (AgentId(1), AgentId(2), AgentId(3));
    let talk = |t: u64, x, y| {
        logged(
            t,
            EventKind::Talked {
                a: x,
                b: y,
                warmth: 0.5,
            },
        )
    };
    let d = TICKS_PER_DAY;
    let log = vec![
        talk(2 * d, a, b),
        talk(4 * d, b, a),
        talk(5 * d, a, c),
        talk(7 * d, a, b),
        talk(9 * d, b, a),
        logged(11 * d + 5, EventKind::Paired { a, b }),
        // A pair that never talked on record is left out.
        logged(
            12 * d,
            EventKind::Paired {
                a: AgentId(8),
                b: AgentId(9),
            },
        ),
    ];
    let s = hf_sim::social::courtship_stats(&log);
    assert_eq!(s, vec![hf_sim::social::Courtship { days: 9, talks: 4 }]);
    assert_eq!(
        hf_sim::social::quartiles(vec![9.0, 1.0, 5.0, 3.0, 7.0]),
        Some((3.0, 5.0, 7.0))
    );
    assert_eq!(hf_sim::social::quartiles(vec![]), None);
}

/// OST-439: the reputation census reads a built case (three observers at +1, +1, -1 give +1/3).
#[test]
fn reputation_census_reads_a_built_case() {
    let (mut w, p) = party(4);
    let subject = w.agents[p[0]].id;
    let t = w.meta.tick;
    w.agents[p[1]].relate(subject, 1.0, 0.5, t);
    w.agents[p[2]].relate(subject, 1.0, 0.5, t);
    w.agents[p[3]].relate(subject, -1.0, 0.5, t);
    let rep = hf_sim::social::reputation(&w, subject);
    assert!((rep - 1.0 / 3.0).abs() < 0.05, "{rep}");
    let (q1, med, q3) = hf_sim::social::reputation_quartiles(&w).expect("adults to read");
    assert!(q1 <= med && med <= q3);
}

#[test]
fn a_small_child_and_a_parent_do_not_quarrel() {
    // OST-510: talks that would certainly sour never become a quarrel when one side is a baby;
    // between two grown people the same setup does.
    use hf_sim::events::EventKind;
    use hf_sim::mind::Activity;
    let mut quarrels = [0usize; 2];
    for (case, small) in [false, true].into_iter().enumerate() {
        for round in 0..40u64 {
            let (mut w, p) = party(2);
            let (a, b) = (w.agents[p[0]].id, w.agents[p[1]].id);
            for &k in &p {
                w.agents[k].born = -30 * hf_sim::time::TICKS_PER_YEAR as i64;
                w.agents[k].mood = -0.9;
            }
            if small {
                w.agents[p[1]].born = w.meta.tick as i64;
            }
            let t = w.meta.tick + round;
            w.meta.tick = t;
            w.agents[p[0]].pos = w.agents[p[1]].pos;
            w.agents[p[0]].relate(b, -0.9, 0.5, t);
            w.agents[p[1]].relate(a, -0.9, 0.5, t);
            w.agents[p[0]].activity = Activity::Talking {
                with: b,
                ticks_left: 1,
            };
            w.agents[p[1]].activity = Activity::Talking {
                with: a,
                ticks_left: 1,
            };
            hf_sim::systems::act::step(&mut w);
            quarrels[case] += w
                .events
                .pending
                .iter()
                .filter(|e| matches!(e.kind, EventKind::Quarrelled { .. }))
                .count();
        }
    }
    assert!(quarrels[0] >= 1, "grown people at odds do quarrel");
    assert_eq!(quarrels[1], 0, "a baby and a parent never do");
}

/// A tick on the daily social stripe, `day` days in.
fn on_the_stripe(day: u64) -> u64 {
    day * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 41
}

/// OST-399: a partner gone from the valley (not dead) is missed once they have been apart three
/// days, and the ache eases but never goes for a partner.
#[test]
fn a_partner_away_is_missed() {
    use hf_sim::mind::ThoughtKind;
    let (mut w, p) = party(3);
    let (me, mate, other) = (p[0], p[1], p[2]);
    let mate_id = w.agents[mate].id;
    let me_id = w.agents[me].id;
    w.meta.tick = on_the_stripe(40);
    let t = w.meta.tick;
    w.agents[me].partner = Some(mate_id);
    w.agents[mate].partner = Some(me_id);
    w.agents[me].relate(mate_id, 0.9, 0.5, t);
    w.agents[me].relationships.get_mut(&mate_id).unwrap().met = t - 2 * TICKS_PER_DAY;
    w.agents[mate].alive = false; // gone from the valley, not dead
    hf_sim::social::step(&mut w);
    let longing = |w: &World, i: usize| {
        w.agents[i]
            .thoughts
            .list
            .iter()
            .find(|t| t.kind == ThoughtKind::Longing)
            .map(|t| t.weight)
    };
    assert_eq!(longing(&w, me), None, "two days apart is not yet missed");
    w.meta.tick = on_the_stripe(44);
    hf_sim::social::step(&mut w);
    let early = longing(&w, me).expect("missed by day four");
    assert!(early < -0.05, "{early}");
    assert_eq!(longing(&w, other), None, "a stranger misses no one");
    // The dead are not missed this way.
    w.agents[mate].death = Some("in a test".into());
    w.agents[me]
        .thoughts
        .list
        .retain(|t| t.kind != ThoughtKind::Longing);
    w.meta.tick = on_the_stripe(45);
    hf_sim::social::step(&mut w);
    assert_eq!(longing(&w, me), None);
}

#[test]
fn an_exiled_partner_is_missed_and_the_ache_lessens() {
    use hf_sim::mind::ThoughtKind;
    let (mut w, p) = party(2);
    let (me, mate) = (p[0], p[1]);
    let mate_id = w.agents[mate].id;
    let me_id = w.agents[me].id;
    w.agents[me].partner = Some(mate_id);
    w.agents[mate].partner = Some(me_id);
    let start = on_the_stripe(10);
    w.agents[me].relate(mate_id, 0.9, 0.5, start);
    w.agents[me].relationships.get_mut(&mate_id).unwrap().met = start;
    w.agents[mate].alive = false;
    let weight_at = |w: &mut World, day: u64| {
        w.meta.tick = on_the_stripe(day);
        w.agents[0]
            .thoughts
            .list
            .retain(|t| t.kind != ThoughtKind::Longing);
        hf_sim::social::step(w);
        w.agents[0]
            .thoughts
            .list
            .iter()
            .find(|t| t.kind == ThoughtKind::Longing)
            .map(|t| t.weight)
    };
    let early = weight_at(&mut w, 14).expect("missed on day 4");
    let late = weight_at(&mut w, 70).expect("still missed on day 60");
    assert!(late.abs() < early.abs() * 0.75, "{early} -> {late}");
    assert!(late < 0.0, "never zero for a partner");
}

#[path = "../examples/day_shape/talks.rs"]
mod talks;

#[test]
fn talk_census_counts_starter_and_joiner() {
    use hf_sim::mind::Activity;
    let (mut w, p) = party(2);
    let mut c = talks::Census::default();
    let (a, b) = (p[0], p[1]);
    let (first, second) = (w.agents[a].id, w.agents[b].id);
    w.agents[a].pos = w.agents[b].pos;
    w.agents[a].relate(second, 0.9, 0.5, w.meta.tick);
    w.agents[b].relate(first, 0.9, 0.5, w.meta.tick);
    for i in [a, b] {
        w.agents[i].mood = 0.5;
        w.agents[i].activity = Activity::Idle;
    }
    // The later person in the agent list starts both conversations.
    // Count a completed exchange just once, even with two speakers.
    for n in 1..=2 {
        w.agents[b].activity = Activity::Talking {
            with: first,
            ticks_left: 3,
        };
        w.last_events.clear();
        c.observe(&w);
        assert_eq!(c.completed, n - 1);
        for _ in 0..3 {
            w.meta.tick += 1;
            w.events.pending.clear();
            hf_sim::systems::act::step(&mut w);
            w.last_events = w.events.pending.clone();
            c.observe(&w);
        }
        assert_eq!(c.completed, n);
        assert_eq!(c.people[&second].started, n);
        assert_eq!(c.people[&first].joined, n);
        assert_eq!(c.people[&second].joined + c.people[&first].started, 0);
    }
    assert_eq!(c.unresolved, 0);
    assert!(c.people[&first].talking > 0);
    assert!(c.people[&second].talking > c.people[&first].talking);
    assert!(c.report().contains("sociability"));
}

#[test]
fn talk_census_keeps_failed_approaches_out_of_completed_talks() {
    use hf_sim::mind::Activity;
    let (mut w, p) = party(2);
    let (a, b) = (p[0], p[1]);
    let (who, with) = (w.agents[a].id, w.agents[b].id);
    let mut c = talks::Census::default();
    let at = w.agents[a].pos;
    for sleep in [false, true] {
        w.agents[b].pos = at;
        w.agents[b].activity = Activity::Idle;
        w.agents[a].activity = Activity::Talking {
            with,
            ticks_left: 4,
        };
        w.last_events.clear();
        c.observe(&w);
        if sleep {
            w.agents[b].activity = Activity::Sleeping {
                bed: None,
                until: w.meta.tick + TICKS_PER_HOUR,
            };
        } else {
            w.agents[b].pos = at.offset(4, 0, 0);
        }
        w.meta.tick += 1;
        w.events.pending.clear();
        hf_sim::systems::act::step(&mut w);
        w.last_events = w.events.pending.clone();
        c.observe(&w);
    }
    assert_eq!(c.completed, 0);
    assert_eq!(c.people[&who].failed, 2);
    assert_eq!(c.failures["moved away"], 1);
    assert_eq!(c.failures["fell asleep"], 1);
}

#[test]
fn talk_census_does_not_guess_between_two_simultaneous_starts() {
    use hf_sim::mind::Activity;
    let (mut w, p) = party(2);
    let mut c = talks::Census::default();
    let (a, b) = (w.agents[p[0]].id, w.agents[p[1]].id);
    w.agents[p[0]].activity = Activity::Talking {
        with: b,
        ticks_left: 1,
    };
    w.agents[p[1]].activity = Activity::Talking {
        with: a,
        ticks_left: 1,
    };
    w.last_events.clear();
    c.observe(&w);
    w.meta.tick += 1;
    w.last_events = vec![logged(w.meta.tick, EventKind::Talked { a, b, warmth: 0.7 })];
    let before = hf_sim::digest::digest(&w);
    c.observe(&w);
    assert_eq!(before, hf_sim::digest::digest(&w));
    assert_eq!((c.completed, c.unresolved), (1, 1));
    assert!(c.people.values().all(|p| p.started == 0 && p.joined == 0));
}

fn talk(w: &mut World, a: AgentId, b: AgentId) {
    happen(w, EventKind::Talked { a, b, warmth: 0.5 });
}

/// #1953: the same teller saying the same thing about someone again and again is one piece of
/// hearsay, not many. An independent teller, or the same one with a changed account, still counts.
#[test]
fn a_repeated_opinion_from_one_teller_is_not_new_evidence() {
    let (mut w, p) = party(4);
    let ids: Vec<AgentId> = p.iter().map(|i| w.agents[*i].id).collect();
    let (teller, other, listener, subject) = (ids[0], ids[1], ids[2], ids[3]);
    let t0 = w.meta.tick;
    w.agents[p[0]].relate(subject, -0.9, 0.5, t0);
    w.agents[p[1]].relate(subject, -0.9, 0.5, t0);
    let heard = |w: &World| w.agents[p[2]].opinion_of(subject);

    talk(&mut w, teller, listener);
    let once = heard(&w);
    assert!(once < 0.0, "the first telling lands: {once}");
    for k in 1..10u64 {
        w.meta.tick = t0 + k * TICKS_PER_DAY;
        talk(&mut w, teller, listener);
    }
    assert_eq!(
        heard(&w),
        once,
        "ten more tellings of the same word add nothing"
    );

    // An independent teller at equal standing is a second witness.
    w.meta.tick = t0 + 11 * TICKS_PER_DAY;
    talk(&mut w, other, listener);
    assert!(
        heard(&w) < once,
        "a second teller counts: {} vs {once}",
        heard(&w)
    );

    // The same teller changing their account is news again.
    let before = heard(&w);
    w.agents[p[0]].relate(subject, 1.8, 0.5, t0);
    w.meta.tick = t0 + 12 * TICKS_PER_DAY;
    talk(&mut w, teller, listener);
    assert_ne!(heard(&w), before, "a changed account is heard");
}

/// #1953: a repeated accusation from one teller does not pile up suspicion.
#[test]
fn a_repeated_suspicion_from_one_teller_is_not_new_evidence() {
    let (mut w, p) = party(3);
    let ids: Vec<AgentId> = p.iter().map(|i| w.agents[*i].id).collect();
    let (teller, listener, subject) = (ids[0], ids[1], ids[2]);
    let t0 = w.meta.tick;
    w.agents[p[0]].suspects.push((subject, 0.6));
    let sure = |w: &World| {
        w.agents[p[1]]
            .suspects
            .iter()
            .find(|x| x.0 == subject)
            .map_or(0.0, |x| x.1)
    };
    talk(&mut w, teller, listener);
    let once = sure(&w);
    assert!(once > 0.0, "the first telling is taken up");
    for k in 1..8u64 {
        w.meta.tick = t0 + k * TICKS_PER_DAY;
        talk(&mut w, teller, listener);
    }
    assert_eq!(
        sure(&w),
        once,
        "the same accusation again is not new evidence"
    );
}
