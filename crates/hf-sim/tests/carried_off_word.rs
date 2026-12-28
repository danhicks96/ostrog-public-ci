//! W765: word that someone was carried off reaches those who love them, and it stays with them.

use hf_sim::accounts::{break_news, saw_carried_off, How, Said};
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::mind::{MemKind, Subject};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// Four people at a hearth: the captive (carried off, as `siege::carry_off` does), their partner
/// who is beside them, a stranger beside them, and the captive's parent far away.
fn scene() -> (World, [AgentId; 4]) {
    let mut w = World::generate(7650, GenParams::default());
    w.flatten(2, 2, 120, 120, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(60, 60, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.ensure_nav();
    let at = |w: &mut World, id: AgentId, x: i32, y: i32| {
        let i = w.agents.iter().position(|a| a.id == id).unwrap();
        w.agents[i].pos = w.grid.surface(x, y);
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    };
    let [captive, partner, stranger, parent] = [ids[0], ids[1], ids[2], ids[3]];
    for (id, x, y) in [
        (captive, 60, 60),
        (partner, 61, 60),
        (stranger, 62, 60),
        (parent, 100, 100),
    ] {
        at(&mut w, id, x, y);
    }
    let pi = w.agents.iter().position(|a| a.id == partner).unwrap();
    let ci = w.agents.iter().position(|a| a.id == captive).unwrap();
    w.agents[pi].partner = Some(captive);
    w.agents[ci].partner = Some(partner);
    w.agents[ci].father = Some(parent);
    let ki = w.agents.iter().position(|a| a.id == parent).unwrap();
    w.agents[ki].children.push(captive);
    w.agents[pi].relate(captive, 0.8, 0.8, 0);
    let at_tile = w.agents[ci].pos;
    let c = w.agents.remove(ci);
    w.overworld.away.push(c);
    let tick = w.meta.tick;
    w.overworld.sites[0].captives.push((captive, tick));
    saw_carried_off(&mut w, captive, at_tile, EventId(0));
    (w, [captive, partner, stranger, parent])
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn felt(w: &World, who: AgentId, of: AgentId) -> f32 {
    let a = &w.agents[idx(w, who)];
    a.memories
        .short
        .iter()
        .filter(|m| m.kind == MemKind::Company && m.subject == Subject::Person(of))
        .map(|m| m.valence * m.salience)
        .sum()
}

#[test]
fn those_who_saw_it_hold_an_account_of_it() {
    let (w, [captive, partner, stranger, parent]) = scene();
    for who in [partner, stranger] {
        let a = &w.agents[idx(&w, who)];
        assert!(a
            .accounts
            .iter()
            .any(|x| x.of == Some(captive) && x.said == Said::Taken && x.how == How::Saw));
    }
    assert!(w.agents[idx(&w, parent)].accounts.is_empty());
}

#[test]
fn a_partner_feels_it_more_than_a_stranger_and_it_stays_a_memory_about_them() {
    let (w, [captive, partner, stranger, _]) = scene();
    let (p, s) = (felt(&w, partner, captive), felt(&w, stranger, captive));
    assert!(p < s && p < 0.0, "partner {p}, stranger {s}");
    assert!(s <= 0.0);
}

#[test]
fn the_parent_far_away_is_told_by_one_who_saw_and_then_feels_it() {
    let (mut w, [captive, partner, _, parent]) = scene();
    assert_eq!(
        felt(&w, parent, captive),
        0.0,
        "never learns of it unless told"
    );
    let (t, l) = (idx(&w, partner), idx(&w, parent));
    assert!(break_news(&mut w, t, l));
    assert!(felt(&w, parent, captive) < 0.0);
    let heard = &w.agents[l].accounts;
    assert!(heard
        .iter()
        .any(|x| x.of == Some(captive) && x.how == How::Told));
}

#[test]
fn kin_of_the_carried_off_hope_and_dread_by_turns_until_there_is_word() {
    let (mut w, [captive, partner, stranger, _]) = scene();
    let (mut up, mut down) = (0, 0);
    for d in 1..=40u64 {
        w.meta.tick = TICKS_PER_DAY * (30 + d);
        let (pi, si) = (idx(&w, partner), idx(&w, stranger));
        w.agents[pi].memories.short.clear();
        w.agents[si].memories.short.clear();
        hf_sim::accounts::step(&mut w);
        let p = &w.agents[idx(&w, partner)];
        for m in p
            .memories
            .short
            .iter()
            .filter(|m| m.subject == Subject::Person(captive))
        {
            if m.valence > 0.0 {
                up += 1;
            } else {
                down += 1;
            }
        }
        assert!(
            w.agents[idx(&w, stranger)]
                .memories
                .short
                .iter()
                .all(|m| m.subject != Subject::Person(captive)),
            "one who barely knew them is not held by it"
        );
    }
    assert!(
        up > 0 && down > 0,
        "{up} hopeful days, {down} dreading days"
    );
}

#[test]
fn the_waiting_ends_when_the_captive_is_home() {
    let (mut w, [captive, partner, ..]) = scene();
    let home = w.overworld.away.remove(0);
    w.overworld.sites[0].captives.clear();
    w.agents.push(home);
    w.meta.tick = TICKS_PER_DAY * 31;
    let pi = idx(&w, partner);
    w.agents[pi].memories.short.clear();
    hf_sim::accounts::step(&mut w);
    assert!(w.agents[idx(&w, partner)]
        .memories
        .short
        .iter()
        .all(|m| m.subject != Subject::Person(captive)));
}

#[test]
fn a_later_journey_of_someone_once_held_is_not_dreaded_as_a_capture() {
    let (mut w, [captive, partner, ..]) = scene();
    // Let go, home, and later off on a journey of their own.
    w.overworld.sites[0].captives.clear();
    for d in 1..=10u64 {
        w.meta.tick = TICKS_PER_DAY * (90 + d);
        let pi = idx(&w, partner);
        w.agents[pi].memories.short.clear();
        hf_sim::accounts::step(&mut w);
        assert!(
            w.agents[idx(&w, partner)]
                .memories
                .short
                .iter()
                .all(|m| m.subject != Subject::Person(captive)),
            "day {d}: hope or dread over someone who is on a journey"
        );
    }
}
