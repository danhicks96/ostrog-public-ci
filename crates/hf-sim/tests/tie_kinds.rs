//! OST-403: a relation carries named tie kinds, derived once a day from opinion with hysteresis.
//! Friend, CloseFriend, Rival and Enemy are labelled here; nothing reads or announces them yet.

use hf_sim::mind::memory::{Relation, TieKind};
use hf_sim::social::label_ties;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Two people, the first holding `opinion` of the second with familiarity 0.8.
fn pair(opinion: f32) -> World {
    let mut w = World::generate(5, GenParams::small());
    let ids = w.found_party(2);
    w.agents[0].relationships.insert(
        ids[1],
        Relation {
            opinion,
            familiarity: 0.8,
            ..Relation::default()
        },
    );
    w
}

fn tie(w: &World) -> Relation {
    *w.agents[0].relationships.values().next().unwrap()
}

/// Holds `opinion` for `days` daily labellings and returns the tie after the last.
fn hold(w: &mut World, opinion: f32, days: u32) -> Relation {
    for r in w.agents[0].relationships.values_mut() {
        r.opinion = opinion;
    }
    for _ in 0..days {
        label_ties(w);
    }
    tie(w)
}

fn relabel(w: &mut World, opinion: f32) -> Relation {
    hold(w, opinion, 7)
}

#[test]
fn opinion_gives_the_kinds_and_a_stranger_has_none() {
    let mut w = pair(0.0);
    label_ties(&mut w);
    assert_eq!(tie(&w).kinds, 0);
    assert!(relabel(&mut w, 0.5).has(TieKind::Friend));
    let close = relabel(&mut w, 0.9);
    assert!(close.has(TieKind::Friend) && close.has(TieKind::CloseFriend));
    let enemy = relabel(&mut w, -0.8);
    assert!(enemy.has(TieKind::Rival) && enemy.has(TieKind::Enemy));
    assert!(!enemy.has(TieKind::Friend) && !enemy.has(TieKind::CloseFriend));
}

#[test]
fn a_label_clears_only_past_its_own_lower_threshold() {
    let mut w = pair(0.9);
    assert!(relabel(&mut w, 0.9).has(TieKind::CloseFriend));
    assert!(
        relabel(&mut w, 0.7).has(TieKind::CloseFriend),
        "0.7 is under the set line but over the clear line"
    );
    let cooled = relabel(&mut w, 0.5);
    assert!(!cooled.has(TieKind::CloseFriend) && cooled.has(TieKind::Friend));
    assert!(
        !relabel(&mut w, 0.7).has(TieKind::CloseFriend),
        "and back at 0.7 it is not set again"
    );
}

#[test]
fn an_opinion_wandering_about_a_threshold_flips_no_label() {
    let mut w = pair(0.0);
    relabel(&mut w, 0.45);
    let mut tick = 0;
    let _ = &mut tick;
    let mut flips = 0;
    let mut last = tie(&w).kinds;
    for day in 0..20 {
        let o = if day % 2 == 0 { 0.36 } else { 0.44 };
        let now = hold(&mut w, o, 1).kinds;
        flips += usize::from(now != last);
        last = now;
    }
    assert_eq!(flips, 0, "Friend holds between 0.25 and 0.4");
}

#[test]
fn the_other_kinds_are_left_as_they_are_and_an_old_save_reads_as_none() {
    let mut w = pair(0.9);
    for r in w.agents[0].relationships.values_mut() {
        r.set_kind(TieKind::Lover, true);
    }
    let r = relabel(&mut w, 0.0);
    assert!(r.has(TieKind::Lover), "Lover is not derived from opinion");
    assert!(!r.has(TieKind::Friend));
    let old: Relation =
        serde_json::from_str(r#"{"opinion":0.5,"familiarity":0.5,"last_contact":0}"#).unwrap();
    assert_eq!(old.kinds, 0);
}

#[test]
fn the_daily_social_step_labels_ties() {
    let mut w = pair(0.9);
    assert_eq!(tie(&w).kinds, 0, "nothing is labelled until the day's step");
    for day in 0..5 {
        w.meta.tick =
            (3 + day) * hf_sim::time::TICKS_PER_DAY + 12 * hf_sim::time::TICKS_PER_HOUR + 41;
        hf_sim::social::step(&mut w);
    }
    assert!(tie(&w).has(TieKind::CloseFriend));
}

#[test]
fn friend_label_needs_time_and_holds_through_a_bad_day() {
    let mut w = pair(0.5);
    assert!(!hold(&mut w, 0.5, 4).has(TieKind::Friend), "not on day 4");
    assert!(hold(&mut w, 0.5, 1).has(TieKind::Friend), "on day 5");
    assert!(
        hold(&mut w, 0.3, 1).has(TieKind::Friend),
        "one day at 0.3 does not clear it"
    );
    assert!(hold(&mut w, 0.5, 1).has(TieKind::Friend));
    assert!(
        hold(&mut w, 0.2, 6).has(TieKind::Friend),
        "six days at 0.2 do not clear it"
    );
    assert!(!hold(&mut w, 0.2, 1).has(TieKind::Friend), "a week does");
}

// OST-107: the feed is told of a close friendship or an enmity once, and when it ends.

fn both(opinion: f32) -> World {
    let mut w = pair(opinion);
    let (a, b) = (w.agents[0].id, w.agents[1].id);
    w.agents[1].relationships.insert(
        a,
        Relation {
            opinion,
            familiarity: 0.8,
            ..Relation::default()
        },
    );
    let _ = b;
    w
}

fn days(w: &mut World, n: u64, opinion: Option<f32>) {
    let start = w.meta.tick / hf_sim::time::TICKS_PER_DAY;
    for d in 0..n {
        if let Some(o) = opinion {
            for ag in w.agents.iter_mut().take(2) {
                for r in ag.relationships.values_mut() {
                    r.opinion = o;
                }
            }
        }
        w.meta.tick =
            (start + d + 1) * hf_sim::time::TICKS_PER_DAY + 12 * hf_sim::time::TICKS_PER_HOUR + 41;
        hf_sim::social::step(w);
    }
}

fn told(w: &World) -> Vec<(bool, String)> {
    use hf_sim::events::EventKind::{TieEnded, TieFormed};
    w.events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            TieFormed { kind, .. } => Some((true, kind.clone())),
            TieEnded { kind, .. } => Some((false, kind.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn a_close_friendship_is_told_once() {
    let mut w = both(0.8);
    days(&mut w, 25, Some(0.8));
    assert_eq!(told(&w), vec![(true, "close friends".to_string())]);
}

#[test]
fn a_one_sided_friendship_is_not_told_but_one_sided_enmity_is() {
    let mut w = both(0.8);
    for r in w.agents[1].relationships.values_mut() {
        r.opinion = 0.0;
    }
    for r in w.agents[0].relationships.values_mut() {
        r.opinion = 0.8;
    }
    for d in 0..25u64 {
        w.agents[1]
            .relationships
            .values_mut()
            .for_each(|r| r.opinion = 0.0);
        days(&mut w, 1, None);
        let _ = d;
    }
    assert!(told(&w).is_empty(), "only one side holds it");
    let mut w = both(0.0);
    for r in w.agents[0].relationships.values_mut() {
        r.opinion = -0.8;
    }
    days(&mut w, 25, None);
    assert_eq!(told(&w), vec![(true, "enemy".to_string())]);
}

#[test]
fn an_ended_friendship_is_told_and_a_wavering_one_not_over_and_over() {
    let mut w = both(0.8);
    days(&mut w, 25, Some(0.8));
    days(&mut w, 25, Some(0.0));
    assert_eq!(
        told(&w),
        vec![
            (true, "close friends".to_string()),
            (false, "close friends".to_string())
        ]
    );
    for k in 0..30 {
        days(&mut w, 1, Some(if k % 12 < 6 { 0.9 } else { 0.0 }));
    }
    assert!(
        told(&w).len() <= 5,
        "at most one telling a pair in ten days: {:?}",
        told(&w)
    );
}

#[test]
fn the_feed_is_told_of_ties_only_on_every_tenth_day() {
    use hf_sim::mind::memory::TieKind;
    let tpd = hf_sim::time::TICKS_PER_DAY;
    let mut w = both(0.0);
    for r in w.agents[0].relationships.values_mut() {
        r.set_kind(TieKind::Enemy, true);
    }
    w.meta.tick = 13 * tpd;
    hf_sim::social::announce_ties(&mut w);
    assert!(told(&w).is_empty(), "day 13 is not a telling day");
    w.meta.tick = 20 * tpd;
    hf_sim::social::announce_ties(&mut w);
    assert_eq!(told(&w), vec![(true, "enemy".to_string())]);
}

#[test]
fn an_enmity_is_told_with_the_one_who_holds_it_first() {
    use hf_sim::events::EventKind::TieFormed;
    use hf_sim::mind::memory::TieKind;
    let tpd = hf_sim::time::TICKS_PER_DAY;
    let mut w = both(0.0);
    let (lo, hi) = (w.agents[0].id, w.agents[1].id);
    assert!(lo < hi);
    // Only the higher-id person holds it.
    for r in w.agents[1].relationships.values_mut() {
        r.set_kind(TieKind::Enemy, true);
    }
    w.meta.tick = 20 * tpd;
    hf_sim::social::announce_ties(&mut w);
    let who: Vec<_> = w
        .events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            TieFormed { a, b, kind } if kind == "enemy" => Some((*a, *b)),
            _ => None,
        })
        .collect();
    assert_eq!(who, vec![(hi, lo)], "the hater is named first");
}
