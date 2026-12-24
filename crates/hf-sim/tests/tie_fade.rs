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
    let (w, a, b) = kept_apart(60, |w, _, b| {
        w.agents[b].alive = false;
        w.agents[b].death = Some("in a test".into());
    });
    let o = w.agents[a].opinion_of(w.agents[b].id);
    assert!(o > 0.95, "{o}");
}

fn happen(w: &mut World, kind: hf_sim::events::EventKind) {
    let tick = w.meta.tick;
    let id = w
        .events
        .push(tick, None, hf_sim::events::Severity::Minor, kind);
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
fn an_exiled_partner_fades_below_full_strength() {
    use hf_sim::agents::Parted;

    let (mut w, p) = party(2);
    let (me, ex) = (p[0], p[1]);
    let (me_id, ex_id) = (w.agents[me].id, w.agents[ex].id);
    w.agents[me].relationships.clear();
    let start = on_the_social_stripe(10);
    w.meta.tick = start;
    w.agents[me].partner = Some(ex_id);
    w.agents[ex].partner = Some(me_id);
    w.agents[me].relate(ex_id, 1.0, 1.0, start);
    w.agents[me].met(ex_id, start);

    // What `justice::exile` and `society::leave_valley` do: sent out, unpaired, and gone from
    // the valley alive (`alive = false`, `death = None`).
    w.unpair(ex_id, Parted::Exiled);
    w.agents[ex].alive = false;
    w.agents[ex].exiled = true;
    assert_eq!(w.agents[me].partner, None);

    for day in 11..=310 {
        w.meta.tick = on_the_social_stripe(day);
        hf_sim::social::step(&mut w);
        if day == 110 {
            let o = w.agents[me].opinion_of(ex_id);
            assert!(o < 0.4, "a hundred days after the exile: {o}");
        }
    }
    let o = w.agents[me].opinion_of(ex_id);
    assert!(o < 0.06, "three hundred days after the exile: {o}");
}

#[test]
fn gossip_about_an_exile_moves_last_contact_not_met_and_does_not_pin_them() {
    use hf_sim::agents::Parted;
    use hf_sim::events::EventKind;

    let (mut w, p) = party(3);
    let (me, ex, teller) = (p[0], p[1], p[2]);
    let (me_id, ex_id, teller_id) = (w.agents[me].id, w.agents[ex].id, w.agents[teller].id);
    for a in w.agents.iter_mut() {
        a.relationships.clear();
    }
    let start = on_the_social_stripe(10);
    w.meta.tick = start;
    w.agents[me].partner = Some(ex_id);
    w.agents[ex].partner = Some(me_id);
    w.agents[me].relate(ex_id, 1.0, 1.0, start);
    w.agents[me].met(ex_id, start);
    w.agents[teller].relate(ex_id, 0.5, 0.5, start);

    w.unpair(ex_id, Parted::Exiled);
    w.agents[ex].alive = false;
    w.agents[ex].exiled = true;

    let mut heard_at = start;
    for day in 11..=310 {
        let tick = on_the_social_stripe(day);
        w.meta.tick = tick;
        if day % 10 == 0 {
            happen(
                &mut w,
                EventKind::Talked {
                    a: teller_id,
                    b: me_id,
                    warmth: 0.5,
                },
            );
            heard_at = tick;
        }
        hf_sim::social::step(&mut w);
    }
    let r = w.agents[me].relationships.get(&ex_id).unwrap();
    assert_eq!(r.met, start, "hearing of the exile is not meeting them");
    assert_eq!(
        r.last_contact, heard_at,
        "gossip still stamps last heard of"
    );
    assert!(
        r.opinion < 0.7,
        "being spoken of every ten days must not hold an exile at +1.00: {}",
        r.opinion
    );
}

#[test]
fn a_season_apart_lowers_keenness_while_a_parent_endures() {
    let (mut w, p) = party(3);
    let (me, friend, mother) = (p[0], p[1], p[2]);
    let (me_id, friend_id, mother_id) = (w.agents[me].id, w.agents[friend].id, w.agents[mother].id);
    w.agents[me].relationships.clear();
    let start = on_the_social_stripe(10);
    w.meta.tick = start;
    w.agents[me].mother = Some(mother_id);
    w.agents[mother].children.push(me_id);
    w.agents[me].relate(friend_id, 0.9, 0.5, start);
    w.agents[me].met(friend_id, start);
    w.agents[me].relate(mother_id, 1.0, 1.0, start);
    w.agents[me].met(mother_id, start);

    // One season is five days (docs/TIME.md).
    for day in 11..=15 {
        w.meta.tick = on_the_social_stripe(day);
        hf_sim::social::step(&mut w);
    }
    let keen = w.agents[me].opinion_of(friend_id);
    assert!(keen < 0.9 && keen > 0.7, "a season apart: {keen}");
    let ma = w.agents[me].opinion_of(mother_id);
    assert!(ma > 0.98, "a season apart from a parent: {ma}");

    for day in 16..=210 {
        w.meta.tick = on_the_social_stripe(day);
        hf_sim::social::step(&mut w);
    }
    let old_friend = w.agents[me].opinion_of(friend_id);
    assert!(
        old_friend < 0.2,
        "two hundred days from a friend: {old_friend}"
    );
    let ma = w.agents[me].opinion_of(mother_id);
    assert!(
        (0.3..0.45).contains(&ma),
        "a parent is never forgotten: {ma}"
    );
}

#[test]
fn a_traveller_away_fades_day_for_day() {
    let (mut w, p) = party(4);
    let (a, b, c, d) = (p[0], p[1], p[2], p[3]);
    let (aid, bid, cid, did) = (
        w.agents[a].id,
        w.agents[b].id,
        w.agents[c].id,
        w.agents[d].id,
    );
    for ag in w.agents.iter_mut() {
        ag.relationships.clear();
    }
    let start = on_the_social_stripe(10);
    w.meta.tick = start;
    for (x, xid, y, yid) in [(a, aid, b, bid), (c, cid, d, did)] {
        w.agents[x].relate(yid, 1.0, 0.5, start);
        w.agents[x].met(yid, start);
        w.agents[y].relate(xid, 1.0, 0.5, start);
        w.agents[y].met(xid, start);
        // Not courtship: a court is real contact, and this test is about time apart.
        w.agents[x].relationships.get_mut(&yid).unwrap().attraction = Some(0.0);
        w.agents[y].relationships.get_mut(&xid).unwrap().attraction = Some(0.0);
    }

    let traveller = w.agents.remove(d);
    w.overworld.away.push(traveller);
    for day in 11..=60 {
        w.meta.tick = on_the_social_stripe(day);
        hf_sim::social::step(&mut w);
    }
    let home_op = w.agents[a].opinion_of(bid);
    let away_op = w.agents[c].opinion_of(did);
    assert!(home_op < 0.6, "kept apart at home: {home_op}");
    assert!(
        (away_op - home_op).abs() < 1e-6,
        "away {away_op} should fade day for day with home {home_op}"
    );

    let mut back = w.overworld.away.remove(0);
    back.home_from_road = w.meta.tick;
    w.agents.push(back);
    let back_op = w.agents[c].opinion_of(did);
    assert!(back_op < 0.6, "back from the road: {back_op}");
}

#[test]
fn a_foster_parent_keeps_the_kin_floor() {
    let (w, a, b) = kept_apart(200, |w, a, b| {
        let bid = w.agents[b].id;
        w.agents[a].foster = Some(bid);
    });
    let o = w.agents[a].opinion_of(w.agents[b].id);
    assert!((0.3..0.4).contains(&o), "a foster parent kept apart: {o}");

    let (w, a, b) = kept_apart(200, |w, a, b| {
        let aid = w.agents[a].id;
        w.agents[a].foster = Some(w.agents[b].id);
        w.agents[b].relate(aid, 1.0, 1.0, on_the_social_stripe(10));
        w.agents[b].met(aid, on_the_social_stripe(10));
    });
    let o = w.agents[b].opinion_of(w.agents[a].id);
    assert!((0.3..0.4).contains(&o), "a foster child kept apart: {o}");
}
