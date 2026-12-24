//! OST-805: the other causes of lasting change: an attack, a bad fright, a return from
//! captivity, and the slow easing back toward the start. Each is small and capped.

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::core_shift::{self as cs, Axis, Cause};
use hf_sim::mind::feelings::FeelingKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn party() -> (World, Vec<AgentId>) {
    let mut w = World::generate(1802, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    (w, ids)
}

fn ix(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// Push `kind`, make it the tick's only event, and read the tick's events.
fn happen(w: &mut World, kind: EventKind) {
    let tick = w.meta.tick;
    let id = w.events.push(tick, None, Severity::Major, kind);
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    cs::observe(w);
}

#[test]
fn being_attacked_leaves_a_person_warier_and_says_why() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    let before = w.agents[i].dispositions.unwrap().caution;
    happen(
        &mut w,
        EventKind::Attacked {
            animal: AgentId(9999),
            agent: ids[0],
            driven_off: false,
        },
    );
    let after = w.agents[i].dispositions.unwrap().caution;
    assert!((after - before - cs::ATTACK_CAUTION).abs() < 1e-5);
    let s = w.agents[i].core_shifts.last().unwrap();
    assert_eq!(s.why, Cause::Attacked);
    assert!(s.cause.is_some());
    assert_eq!(s.how(), "grew warier after being set upon by a beast");
    // Attacked again the same day: no second shift.
    happen(
        &mut w,
        EventKind::Attacked {
            animal: AgentId(9999),
            agent: ids[0],
            driven_off: false,
        },
    );
    assert_eq!(w.agents[i].core_shifts.len(), 1);
}

#[test]
fn a_bad_fright_leaves_a_smaller_mark_and_a_mild_one_none() {
    let (mut w, ids) = party();
    let (a, b) = (ix(&w, ids[0]), ix(&w, ids[1]));
    let t = w.meta.tick;
    w.agents[a]
        .feelings
        .feel(FeelingKind::Fear, None, 0.95, t, None);
    w.agents[b]
        .feelings
        .feel(FeelingKind::Fear, None, 0.4, t, None);
    w.meta.tick = (t / 1_200) * 1_200 + 450;
    cs::hourly(&mut w);
    let s = w.agents[a].core_shifts.last().unwrap();
    assert_eq!((s.axis, s.why), (Axis::Caution, Cause::Fright));
    assert!((s.delta - cs::FRIGHT_CAUTION).abs() < 1e-5);
    assert_eq!(s.how(), "grew warier after a bad fright");
    assert!(w.agents[b].core_shifts.is_empty());
}

#[test]
fn coming_home_from_captivity_leaves_them_downcast_and_wary() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    let d0 = w.agents[i].dispositions.unwrap();
    happen(
        &mut w,
        EventKind::Returned {
            agent: ids[0],
            site: "the hill camp".into(),
        },
    );
    let d1 = w.agents[i].dispositions.unwrap();
    assert!((d1.cheerfulness - d0.cheerfulness - cs::CAPTIVITY_CHEERFULNESS).abs() < 1e-5);
    assert!((d1.caution - d0.caution - cs::CAPTIVITY_CAUTION).abs() < 1e-5);
    let lines: Vec<String> = w.agents[i].core_shifts.iter().map(|s| s.how()).collect();
    assert!(lines.contains(&"grew more downcast after being held captive".to_string()));
    assert!(lines.contains(&"grew warier after being held captive".to_string()));
}

#[test]
fn shocks_pile_up_only_to_the_cap_and_then_ease_back() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    let start = w.agents[i].dispositions.unwrap().caution;
    // A shock every week for years: never past the cap.
    for week in 0..200u64 {
        w.meta.tick = week * 7 * TICKS_PER_DAY;
        happen(
            &mut w,
            EventKind::Attacked {
                animal: AgentId(9999),
                agent: ids[0],
                driven_off: false,
            },
        );
    }
    let top = w.agents[i].dispositions.unwrap().caution;
    assert!((top - start - cs::CAP).abs() < 1e-4, "{top} {start}");
    // Left alone, it eases back, quietly.
    let events_before = w.events.pending.len();
    let mut t = w.meta.tick;
    let mut last = top;
    for _ in 0..6 {
        t = (t / (cs::SETTLE_DAYS * TICKS_PER_DAY) + 1) * cs::SETTLE_DAYS * TICKS_PER_DAY + 450;
        w.meta.tick = t;
        cs::hourly(&mut w);
        let now = w.agents[i].dispositions.unwrap().caution;
        assert!(now < last, "easing, {now} {last}");
        last = now;
    }
    assert!(last >= start, "never past where they began");
    assert_eq!(w.events.pending.len(), events_before, "easing is quiet");
    let total = w.agents[i].core_shifts.last().unwrap().total;
    assert!((total - (last - start)).abs() < 1e-4);
}

#[test]
fn a_fresh_shift_is_not_eased_away() {
    let (mut w, ids) = party();
    let i = ix(&w, ids[0]);
    w.meta.tick = 10 * TICKS_PER_DAY;
    happen(
        &mut w,
        EventKind::Attacked {
            animal: AgentId(9999),
            agent: ids[0],
            driven_off: false,
        },
    );
    let held = w.agents[i].dispositions.unwrap().caution;
    w.meta.tick = 30 * TICKS_PER_DAY + 450;
    cs::hourly(&mut w);
    assert_eq!(w.agents[i].dispositions.unwrap().caution, held);
}
