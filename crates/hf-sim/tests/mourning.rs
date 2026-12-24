//! A loss that stays (OST-215): the widowed carry a weight that eases over weeks, not a
//! seven-day thought.

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::TilePos;
use hf_sim::mind::ThoughtKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Two partners; the first dies. Returns the world and the widow's id.
fn widowed() -> (World, hf_sim::ids::AgentId) {
    let mut w = World::generate(1801, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    let (dead, wid) = (ids[0], ids[1]);
    for a in w.agents.iter_mut() {
        if a.id == dead {
            a.partner = Some(wid);
        }
        if a.id == wid {
            a.partner = Some(dead);
            a.relationships.entry(dead).or_default().opinion = 0.9;
        }
    }
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        None,
        Severity::Major,
        EventKind::Died {
            agent: dead,
            cause: "fever".into(),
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
    hf_sim::systems::strain::observe(&mut w);
    (w, wid)
}

/// The Mourning weight the widow carries `days` after the death (0 when not held).
fn mourning_at(w: &mut World, who: hf_sim::ids::AgentId, days: u64) -> f32 {
    // Days count from the death tick, which is the world's first tick here.
    let died = w.agents.iter().find(|a| a.id == who).unwrap().bereaved[0].since;
    let day0 = died - died % TICKS_PER_DAY;
    w.meta.tick = day0 + days * TICKS_PER_DAY + 450;
    let now = w.meta.tick;
    hf_sim::systems::feel::step(w);
    w.agents
        .iter()
        .find(|a| a.id == who)
        .unwrap()
        .thoughts
        .list
        .iter()
        .find(|t| t.kind == ThoughtKind::Mourning && t.until > now)
        .map(|t| t.weight)
        .unwrap_or(0.0)
}

#[test]
fn a_widow_still_mourns_after_twenty_days_and_not_after_sixty() {
    let (mut w, wid) = widowed();
    assert!(mourning_at(&mut w, wid, 20) <= -0.1);
    assert_eq!(mourning_at(&mut w, wid, 60), 0.0);
}

#[test]
fn a_loss_eases_as_it_ages() {
    let (mut w, wid) = widowed();
    let early = mourning_at(&mut w, wid, 1);
    let later = mourning_at(&mut w, wid, 30);
    assert!(early < later && later < 0.0, "{early} then {later}");
}

#[test]
fn a_grown_child_mourns_a_parent_more_briefly_than_a_widow_a_partner() {
    use hf_sim::mind::bereavement::{Bereavement, Tie};
    let id = hf_sim::ids::AgentId(1);
    let at = |tie| {
        Bereavement {
            who: id,
            tie,
            bond: 0.9,
            since: 0,
        }
        .weight(30 * TICKS_PER_DAY)
    };
    assert!(at(Tie::Partner) < at(Tie::Parent));
}

#[test]
fn a_widow_does_not_repair_for_weeks() {
    let (w, wid) = widowed();
    let a = w.agents.iter().find(|a| a.id == wid).unwrap();
    let since = a.bereaved[0].since;
    let at =
        |days: u64| hf_sim::mind::bereavement::forbids_pairing(a, since + days * TICKS_PER_DAY);
    assert!(at(8), "the old bar was seven days");
    assert!(at(11));
    assert!(!at(25));
}

/// A widow, fed and sheltered, with the partner's grave twelve tiles away. Returns the world,
/// the widow's id and the grave's tile.
fn widow_with_a_grave() -> (World, hf_sim::ids::AgentId, TilePos) {
    let (mut w, wid) = widowed();
    let dead = w.agents.iter().find(|a| a.id != wid).unwrap().id;
    let home = w.agents.iter().find(|a| a.id == wid).unwrap().pos;
    let at = home.offset(12, 0, 0);
    let ev = w.events.push(
        w.meta.tick,
        None,
        Severity::Major,
        EventKind::Died {
            agent: dead,
            cause: "fever".into(),
        },
    );
    w.graves.push(hf_sim::accounts::Grave {
        pos: at,
        dead,
        death: ev,
        rite: ev,
        laid: w.meta.tick,
        words: None,
    });
    for a in w.agents.iter_mut().filter(|a| a.id == dead) {
        a.alive = false;
    }
    w.meta.autoplan = false;
    (w, wid, at)
}

fn keep_secure(w: &mut World, who: hf_sim::ids::AgentId) {
    let a = w.agents.iter_mut().find(|a| a.id == who).unwrap();
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.rest = 1.0;
}

#[test]
fn a_secure_mourner_visits_the_grave() {
    let (mut w, wid, at) = widow_with_a_grave();
    let mut stood = false;
    for _ in 0..5 * TICKS_PER_DAY {
        keep_secure(&mut w, wid);
        w.step();
        let a = w.agents.iter().find(|a| a.id == wid).unwrap();
        if matches!(a.activity, hf_sim::mind::Activity::Mourning { .. }) && a.pos == at {
            stood = true;
            break;
        }
    }
    assert!(stood, "never stood at the grave in five days");
}

#[test]
fn a_visit_eases_the_loss_a_little() {
    let (mut w, wid, _) = widow_with_a_grave();
    let before = w.agents.iter().find(|a| a.id == wid).unwrap().bereaved[0].bond;
    for _ in 0..5 * TICKS_PER_DAY {
        keep_secure(&mut w, wid);
        w.step();
    }
    let after = w.agents.iter().find(|a| a.id == wid).unwrap().bereaved[0].bond;
    assert!(after < before, "{before} then {after}");
}

#[test]
fn every_tie_survives_a_save() {
    use hf_sim::mind::bereavement::Tie;
    for t in [Tie::Partner, Tie::Parent, Tie::Child] {
        let bytes = rmp_serde::to_vec_named(&t).unwrap();
        let back: Tie = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(back, t);
    }
}

#[test]
fn a_visited_grave_does_not_lift_the_pairing_bar() {
    let (mut w, wid) = widowed();
    let a = w.agents.iter_mut().find(|a| a.id == wid).unwrap();
    for _ in 0..40 {
        let dead = a.bereaved[0].who;
        hf_sim::mind::bereavement::eased_by_visit(&mut a.bereaved, dead);
    }
    assert!(a.bereaved[0].bond < 0.5);
    let since = a.bereaved[0].since;
    assert!(hf_sim::mind::bereavement::forbids_pairing(
        a,
        since + 11 * TICKS_PER_DAY
    ));
}

/// OST-218: a widow carrying the dead partner's blade, an hour pass at 450 past the hour.
fn hour_pass(w: &mut World, hours_after: u64) {
    // Hours count from the day of the death (the first agent's bereavement).
    let since = w
        .agents
        .iter()
        .find_map(|a| a.bereaved.first())
        .unwrap()
        .since;
    let day0 = since - since % TICKS_PER_DAY;
    w.meta.tick = day0 + hours_after * hf_sim::time::TICKS_PER_HOUR + 450;
    hf_sim::systems::feel::step(w);
}

fn reminded(w: &World, who: hf_sim::ids::AgentId) -> Option<u64> {
    w.agents
        .iter()
        .find(|a| a.id == who)
        .unwrap()
        .thoughts
        .list
        .iter()
        .find(|t| t.kind == ThoughtKind::Reminded)
        .map(|t| t.since)
}

#[test]
fn carrying_the_dead_partners_blade_brings_them_to_mind() {
    let (mut w, wid) = widowed();
    let dead = w.agents.iter().find(|a| a.id != wid).unwrap().id;
    // A nobody-in-particular far from the dead and their grave: nothing reminds them.
    hour_pass(&mut w, 30);
    assert_eq!(reminded(&w, wid), None);
    let id = w.alloc_item_id();
    w.items.push(hf_sim::items::Item {
        id,
        kind: hf_sim::items::ItemKind::Tool,
        count: 1,
        place: hf_sim::items::ItemPlace::Carried(wid),
        quality: 0.5,
        material: Default::default(),
        story: Some(Box::new(hf_sim::legend::Story {
            maker: Some(dead),
            maker_name: "Gooskge".into(),
            ..Default::default()
        })),
        rot: 0.0,
        flood_ticks: 0,
        kept_by: None,
    });
    hour_pass(&mut w, 31);
    let first = reminded(&w, wid).expect("the blade brings them to mind");
    // Not again within the day, though the hour passes.
    hour_pass(&mut w, 40);
    assert_eq!(reminded(&w, wid), Some(first));
}

#[test]
fn the_first_anniversary_of_a_death_is_felt() {
    let (mut w, wid) = widowed();
    let since = w.agents.iter().find(|a| a.id == wid).unwrap().bereaved[0].since;
    let at = |year: u64| {
        let due = since + year * hf_sim::time::TICKS_PER_YEAR;
        let mut t = due - due % hf_sim::time::TICKS_PER_HOUR + 450;
        if t < due {
            t += hf_sim::time::TICKS_PER_HOUR;
        }
        t
    };
    w.meta.tick = at(1);
    hf_sim::systems::feel::step(&mut w);
    assert!(reminded(&w, wid).is_some(), "the first anniversary is felt");
    // The fourth passes quietly.
    let (mut w, wid) = widowed();
    w.meta.tick = at(4);
    hf_sim::systems::feel::step(&mut w);
    assert_eq!(reminded(&w, wid), None);
}

/// OST-804: the visit and the reminder are recorded as events, and told in words.
#[test]
fn a_visit_to_the_grave_is_recorded_and_told() {
    let (mut w, wid, at) = widow_with_a_grave();
    let mut line = None;
    for _ in 0..5 * TICKS_PER_DAY {
        keep_secure(&mut w, wid);
        w.step();
        if let Some(e) = w.last_events.iter().find(|e| {
            matches!(&e.kind, EventKind::VisitedGrave { agent, at: g, .. } if *agent == wid && *g == at)
        }) {
            line = Some(hf_sim::view::narrate::line(&w, e));
            break;
        }
    }
    let line = line.expect("a visit is recorded");
    assert!(
        line.contains("sat a while at") && line.contains("grave"),
        "{line}"
    );
}

#[test]
fn being_reminded_of_the_dead_is_recorded_and_told() {
    let (mut w, wid, _) = widow_with_a_grave();
    let dead = w.agents.iter().find(|a| a.id == wid).unwrap().bereaved[0].who;
    let tick = w.meta.tick;
    // The anniversary hour of the death.
    let since = w.agents.iter().find(|a| a.id == wid).unwrap().bereaved[0].since;
    w.meta.tick = since + hf_sim::time::TICKS_PER_YEAR;
    let _ = tick;
    hf_sim::mind::bereavement::reminders(&mut w);
    let e = w
        .events
        .pending
        .iter()
        .find(|e| matches!(&e.kind, EventKind::Remembered { agent, dead: d, by } if *agent == wid && *d == dead && by == "the day"))
        .expect("the day is recorded");
    let line = hf_sim::view::narrate::line(&w, e);
    assert!(
        line.contains("died") && line.contains("kept apart"),
        "{line}"
    );
}
