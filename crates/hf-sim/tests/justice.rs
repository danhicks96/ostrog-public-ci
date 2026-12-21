//! C77: leadership granted by deeds seen, and justice (#298, #360).

#[path = "support/hearing.rs"]
mod hearing;

use hf_sim::events::EventKind;
use hf_sim::ids::{ItemId, TilePos};
use hf_sim::justice::{self, Domain};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn meadow(seed: u64, n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    // All together, awake, adults.
    for (k, &i) in idx.iter().enumerate() {
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    (w, idx)
}

/// Run one event through the deed observer as if it had just happened.
fn happen(w: &mut World, kind: EventKind) {
    let tick = w.meta.tick;
    let id = w
        .events
        .push(tick, None, hf_sim::events::Severity::Notable, kind);
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    justice::observe(w);
}

fn at_hour(w: &mut World, day: u64, h: u64) {
    if h == 18 {
        hearing::evening(w, day);
    } else {
        w.meta.tick = day * TICKS_PER_DAY + h * TICKS_PER_HOUR + 300;
        justice::step(w);
    }
}

fn count(w: &World, f: impl Fn(&EventKind) -> bool) -> usize {
    w.events.pending.iter().filter(|e| f(&e.kind)).count()
}

#[test]
fn a_healer_seen_tending_is_followed_in_settling_what_is_between_people() {
    let (mut w, p) = meadow(7701, 5);
    let healer = w.agents[p[0]].id;
    for &k in &p[1..5] {
        let patient = w.agents[k].id;
        for _ in 0..2 {
            happen(&mut w, EventKind::Tended { healer, patient });
        }
    }
    at_hour(&mut w, 1, 17);
    assert_eq!(
        w.communities[0].leaders[Domain::Social as usize],
        Some(healer)
    );
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Followed { agent, .. } if *agent == healer)
        ),
        1
    );
    // Deeds not renewed fade: two months on, nobody has done anything, and nobody is followed.
    for d in 2..70 {
        at_hour(&mut w, d, 17);
    }
    assert_eq!(w.communities[0].leaders[Domain::Social as usize], None);
}

#[test]
fn a_third_fight_by_one_nobody_likes_is_exile() {
    let (mut w, p) = meadow(7702, 5);
    let (off, vic) = (p[0], p[1]);
    let who = w.agents[off].id;
    let victim = w.agents[vic].id;
    // Nobody likes them (exile is for one the judge does not like, C77 soaks).
    let tick0 = w.meta.tick;
    for &k in &p {
        if k != off {
            w.agents[k].relate(who, -0.8, 0.5, tick0);
        }
    }
    let site_grudge = |w: &World| w.overworld.sites.iter().map(|s| s.grudge).sum::<u32>();
    let before = site_grudge(&w);
    let mut verdicts = Vec::new();
    for d in 1..=3u64 {
        w.meta.tick = d * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
        let at = w.agents[off].pos;
        justice::offence(&mut w, off, Some(victim), "starting a fight", at);
        at_hour(&mut w, d, 18);
        for e in &w.events.pending {
            if let EventKind::Judged { of, verdict, .. } = &e.kind {
                if *of == who && !verdicts.contains(verdict) {
                    verdicts.push(verdict.clone());
                }
            }
        }
        w.events.pending.clear();
    }
    assert!(verdicts.contains(&"exiled".to_string()), "{verdicts:?}");
    assert_eq!(w.agents[off].community, None);
    assert!(w.agents[off].leaving);
    if w.overworld.sites.iter().any(|s| s.people > 0) {
        assert_eq!(
            site_grudge(&w),
            before + 1,
            "the place they went to holds it"
        );
    }
}

#[test]
fn an_offence_nobody_saw_can_be_laid_on_the_wrong_one_and_costs_the_judge() {
    let (mut w, p) = meadow(7703, 5);
    let (off, finder, scapegoat, friend) = (p[0], p[1], p[2], p[3]);
    // Everyone asleep: nobody sees the tantrum.
    for &i in &p {
        w.agents[i].activity = hf_sim::mind::Activity::Sleeping {
            bed: None,
            until: u64::MAX,
        };
    }
    let (sid, oid) = (w.agents[scapegoat].id, w.agents[off].id);
    let tick = w.meta.tick;
    w.agents[finder].relate(sid, -0.9, 0.5, tick);
    w.agents[finder].relate(oid, 0.9, 0.5, tick);
    w.agents[friend].relate(sid, 0.9, 0.5, tick);
    let at = w.agents[off].pos;
    // A broken stool is made a case of only some of the time: at whichever moment it is.
    for k in 0..200 {
        w.meta.tick += k;
        justice::offence(&mut w, off, None, "breaking the table", at);
        if !w.communities[0].accused.is_empty() {
            break;
        }
    }
    let acc = w.communities[0].accused.clone();
    assert_eq!(acc.len(), 1);
    assert_eq!(acc[0].of, sid, "laid on the one the finder likes least");
    assert_eq!(acc[0].truly, oid);
    for &i in &p {
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
    }
    // Whoever judges has the friend's following before.
    for &k in &p {
        let to = w.agents[k].id;
        justice::credit(&mut w, friend, to, Domain::Social, 1.0);
    }
    at_hour(&mut w, 1, 18);
    let judge = w
        .events
        .pending
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::Judged {
                judge,
                of,
                wrongly: true,
                ..
            } if *of == sid => Some(*judge),
            _ => None,
        })
        .expect("judged, wrongly");
    let left = w.agents[friend]
        .defers
        .iter()
        .find(|x| x.0 == judge)
        .map(|x| x.1[Domain::Social as usize])
        .unwrap_or(0.0);
    assert!(
        left < 0.6,
        "the wronged one's friend follows the judge less: {left}"
    );
}

#[test]
fn two_in_the_record_against_each_other_twice_are_in_a_feud() {
    let (mut w, p) = meadow(7704, 4);
    let (a, b) = (p[0], p[1]);
    let (ai, bi) = (w.agents[a].id, w.agents[b].id);
    for d in 1..=3u64 {
        w.meta.tick = d * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
        let (x, v) = if d % 2 == 1 { (a, bi) } else { (b, ai) };
        let at = w.agents[x].pos;
        justice::offence(&mut w, x, Some(v), "starting a fight", at);
        at_hour(&mut w, d, 18);
    }
    assert_eq!(count(&w, |k| matches!(k, EventKind::Feud { .. })), 1);
}

#[test]
fn a_liked_one_who_fights_three_times_makes_amends_and_stays() {
    let (mut w, p) = meadow(7705, 5);
    let (off, vic) = (p[0], p[1]);
    let (who, victim) = (w.agents[off].id, w.agents[vic].id);
    let tick0 = w.meta.tick;
    for &k in &p[1..] {
        w.agents[k].relate(who, 0.8, 0.5, tick0);
    }
    for d in 1..=3u64 {
        w.meta.tick = d * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
        let at = w.agents[off].pos;
        justice::offence(&mut w, off, Some(victim), "starting a fight", at);
        at_hour(&mut w, d, 18);
    }
    assert_eq!(count(&w, |k| matches!(k, EventKind::Exiled { .. })), 0);
    assert!(w.agents[off].community.is_some());
}

/// #404: 52 accusations and no exile in the M5 soaks. Setting a fire is one of the gravest
/// offences: always taken up, and exile even for one everybody likes.
#[test]
fn a_fire_set_in_a_rage_is_exile_even_for_one_who_is_liked() {
    let (mut w, p) = meadow(7706, 5);
    let off = p[0];
    let who = w.agents[off].id;
    let tick0 = w.meta.tick;
    for &k in &p[1..] {
        w.agents[k].relate(who, 0.8, 0.5, tick0);
    }
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    let at = w.agents[off].pos;
    justice::offence(&mut w, off, None, justice::ARSON, at);
    assert_eq!(w.communities[0].accused.len(), 1, "always taken up");
    at_hour(&mut w, 1, 18);
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Judged { of, verdict, .. } if *of == who && verdict == "exiled")
        ),
        1
    );
    assert_eq!(count(&w, |k| matches!(k, EventKind::Exiled { .. })), 1);
    assert_eq!(w.agents[off].community, None);
}

/// #1247: the seers of a deed were anyone of the community, awake, on the same level and
/// within 10 tiles — no line of sight, so a miner in the next gallery credited the cook.
/// D48 says "a person who sees another build...": a watcher behind a wall earns no deference.
#[test]
fn a_deed_behind_a_wall_earns_no_deference() {
    let (mut w, p) = meadow(7707, 3);
    let cook = w.agents[p[0]].id;
    let z = w.agents[p[0]].pos.z;
    let at = w.agents[p[0]].pos;
    // Watcher in the open, 5 tiles off: sees the deed.
    w.agents[p[1]].pos = TilePos::new(at.x + 5, at.y, z);
    // Watcher behind a wall 5 tiles off: cannot see it.
    w.agents[p[2]].pos = TilePos::new(at.x, at.y + 5, z);
    w.grid.set(
        TilePos::new(at.x, at.y + 2, z),
        Tile::solid(Material::GRANITE),
    );

    happen(
        &mut w,
        EventKind::Cooked {
            agent: cook,
            item: ItemId(0),
        },
    );

    let open_watcher = w.agents[p[1]].id;
    let walled_watcher = w.agents[p[2]].id;
    let defers_to_cook = |w: &World, who: hf_sim::ids::AgentId| {
        w.agents
            .iter()
            .find(|a| a.id == who)
            .and_then(|a| a.defers.iter().find(|x| x.0 == cook))
            .map(|x| x.1[Domain::Provision as usize])
            .unwrap_or(0.0)
    };
    assert!(
        defers_to_cook(&w, open_watcher) > 0.0,
        "a watcher in the open should credit the cook"
    );
    assert_eq!(
        defers_to_cook(&w, walled_watcher),
        0.0,
        "a watcher behind a wall should not credit the cook"
    );
}

/// #1807: a verdict against someone, other than a pardon, leaves their family cool toward
/// whoever accused them. The accused's mother's opinion of the accuser falls by about 0.1 and
/// an unrelated bystander's does not change; after a pardon the mother's does not change.
#[test]
fn kin_of_the_judged_hold_it_against_the_accuser() {
    let (mut w, p) = meadow(7707, 5);
    let (off, vic, mom, stranger) = (p[0], p[1], p[2], p[3]);
    let (who, victim) = (w.agents[off].id, w.agents[vic].id);
    let mother_id = w.agents[mom].id;
    w.agents[off].mother = Some(mother_id);
    let tick0 = w.meta.tick;
    // Nobody likes the offender, so a first offence is "to make amends", not pardoned.
    for &k in &p {
        if k != off {
            w.agents[k].relate(who, -0.8, 0.5, tick0);
        }
    }
    let before_mom = w.agents[mom].opinion_of(victim);
    let before_stranger = w.agents[stranger].opinion_of(victim);
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    let at = w.agents[off].pos;
    justice::offence(&mut w, off, Some(victim), "starting a fight", at);
    at_hour(&mut w, 1, 18);
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Judged { of, verdict, .. } if *of == who && verdict == "to make amends")
        ),
        1,
        "set up as a first, disliked offence"
    );
    let after_mom = w.agents[mom].opinion_of(victim);
    assert!(
        after_mom < before_mom - 0.05,
        "the mother holds the verdict against the accuser: {before_mom} -> {after_mom}"
    );
    assert!(
        (before_mom - after_mom - 0.1).abs() < 0.03,
        "about 0.1 (#1807): {before_mom} -> {after_mom}"
    );
    assert_eq!(
        w.agents[stranger].opinion_of(victim),
        before_stranger,
        "an unrelated member is unaffected"
    );

    // A pardon changes nothing.
    let (mut w2, p2) = meadow(7708, 5);
    let (off2, vic2, mom2) = (p2[0], p2[1], p2[2]);
    let (who2, victim2) = (w2.agents[off2].id, w2.agents[vic2].id);
    let mother_id2 = w2.agents[mom2].id;
    w2.agents[off2].mother = Some(mother_id2);
    // Everyone likes the offender, so a first offence is pardoned.
    let tick1 = w2.meta.tick;
    for &k in &p2 {
        if k != off2 {
            w2.agents[k].relate(who2, 0.8, 0.5, tick1);
        }
    }
    let before_mom2 = w2.agents[mom2].opinion_of(victim2);
    w2.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    let at2 = w2.agents[off2].pos;
    justice::offence(&mut w2, off2, Some(victim2), "starting a fight", at2);
    at_hour(&mut w2, 1, 18);
    assert_eq!(
        count(
            &w2,
            |k| matches!(k, EventKind::Judged { of, verdict, .. } if *of == who2 && verdict == "pardoned")
        ),
        1,
        "set up as a first, liked offence"
    );
    assert_eq!(
        w2.agents[mom2].opinion_of(victim2),
        before_mom2,
        "a pardon leaves the mother's opinion unchanged"
    );
}

#[test]
fn a_deed_seen_is_held_by_the_one_who_saw_it_and_fades() {
    let (mut w, p) = meadow(7710, 4);
    let healer = w.agents[p[0]].id;
    let near = p[1];
    let patient = w.agents[p[2]].id;
    // One of the party is far off, with no line of sight to anything.
    let far = p[3];
    w.agents[far].pos = w.grid.surface(55, 55);
    happen(&mut w, EventKind::Tended { healer, patient });
    let held = |w: &World, k: usize| {
        w.agents[k]
            .repute
            .iter()
            .find(|x| x.0 == healer && x.1 == Domain::Social as u8)
            .map(|x| x.2)
    };
    let first = held(&w, near).expect("the one who stood by holds the deed");
    assert!(first > 0.0);
    assert!(held(&w, far).is_none(), "one far off holds nothing of it");
    // Seen again, it builds.
    happen(&mut w, EventKind::Tended { healer, patient });
    assert!(held(&w, near).unwrap() > first);
    // Never renewed, it fades and is let go.
    for d in 2..200 {
        w.meta.tick = d * TICKS_PER_DAY;
        justice::step(&mut w);
    }
    assert!(held(&w, near).is_none(), "an old deed is forgotten");
}

#[test]
fn what_a_person_holds_of_others_is_bounded() {
    let (mut w, p) = meadow(7711, 5);
    let seer = p[0];
    for n in 0..40u32 {
        let who = hf_sim::ids::AgentId(1000 + n);
        justice::credit(&mut w, seer, who, Domain::Provision, 0.1);
    }
    assert!(w.agents[seer].repute.len() <= justice::REPUTE_CAP);
}

/// OST-431: an exile is felt by the partner and a close friend, not by a stranger.
#[test]
fn exile_hurts_those_who_loved_them() {
    use hf_sim::mind::feelings::FeelingKind;
    use hf_sim::mind::ThoughtKind;
    let (mut w, idx) = meadow(431, 4);
    let (gone, mate, friend, stranger) = (idx[0], idx[1], idx[2], idx[3]);
    let ids: Vec<_> = idx.iter().map(|&i| w.agents[i].id).collect();
    w.agents[gone].partner = Some(ids[1]);
    w.agents[mate].partner = Some(ids[0]);
    for &i in &[mate, friend] {
        w.agents[i].relate(ids[0], 0.9, 0.0, 0);
    }
    w.agents[stranger].relationships.clear();
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        None,
        hf_sim::events::Severity::Major,
        EventKind::Exiled {
            agent: ids[0],
            to: "elsewhere".into(),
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
    hf_sim::systems::feel::observe(&mut w);
    for &i in &[mate, friend] {
        let a = &w.agents[i];
        assert!(a
            .thoughts
            .list
            .iter()
            .any(|t| t.kind == ThoughtKind::LovedOneExiled));
        assert!(a.feelings.of(FeelingKind::Grief) > 0.2);
    }
    let s = &w.agents[stranger];
    assert!(!s
        .thoughts
        .list
        .iter()
        .any(|t| t.kind == ThoughtKind::LovedOneExiled));
    assert_eq!(s.feelings.of(FeelingKind::Grief), 0.0);
}

#[test]
fn an_exiled_leader_has_no_vote_in_the_next_case() {
    let (mut w, people) = meadow(7706, 6);
    let leader = w.agents[people[0]].id;
    let second = w.agents[people[1]].id;
    w.communities[0].leaders[Domain::Social as usize] = Some(leader);
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    for &i in &people[..2] {
        let at = w.agents[i].pos;
        justice::offence(&mut w, i, None, justice::ARSON, at);
    }
    at_hour(&mut w, 1, 18);
    let cases: Vec<_> = w
        .events
        .pending
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Judged { judge, of, .. } => Some((judge, of)),
            _ => None,
        })
        .collect();
    assert_eq!(cases.len(), 2);
    assert_eq!(cases[0].1, leader);
    assert_eq!(cases[1].1, second);
    assert_ne!(cases[1].0, leader);
    let c = &w.communities[0];
    assert!(!c.leaders.contains(&Some(leader)));
    for id in [leader, second] {
        assert!(!c.members.contains(&id));
    }
}

fn evening_case() -> (World, Vec<usize>, TilePos) {
    let (mut w, p) = meadow(204, 4);
    let fire = TilePos::new(22, 30, 2);
    w.place_structure(
        hf_sim::structures::StructureKind::Hearth,
        fire,
        Material::STONE_BLOCK,
        true,
    );
    let cid = w.agents[p[0]].community.unwrap();
    let [judge, accused, by] = [p[0], p[1], p[2]].map(|i| w.agents[i].id);
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .leaders[Domain::Social as usize] = Some(judge);
    w.agents[p[0]].pos = TilePos::new(23, 30, 2);
    w.agents[p[1]].pos = TilePos::new(52, 30, 2);
    w.agents[p[1]].activity = hf_sim::mind::Activity::Working {
        plan: hf_sim::work::Plan {
            designation: hf_sim::work::DesignationId(204),
            steps: vec![],
            cursor: 0,
            label: "cutting wood".into(),
        },
    };
    for &i in &p {
        let a = &mut w.agents[i];
        a.from = a.pos;
        a.needs.hunger = 0.95;
        a.needs.thirst = 0.95;
        a.needs.rest = 0.95;
    }
    assert_eq!(hf_sim::systems::culture::hearth_of(&w, cid), Some(fire));
    justice::accuse(&mut w, cid, by, accused, accused, "starting a fight", fire).unwrap();
    (w, p, fire)
}

fn sit(w: &mut World, day: u64, end_hour: u64) {
    for h in (18 * TICKS_PER_HOUR..=end_hour * TICKS_PER_HOUR).step_by(300) {
        w.meta.tick = day * TICKS_PER_DAY + h;
        justice::step(w);
    }
}

#[test]
fn a_verdict_waits_for_the_accused_to_come_to_the_hearth() {
    use hf_sim::{
        mind::Activity,
        systems::{act, movement},
    };
    let (mut w, p, fire) = evening_case();
    let [judge, accused, by] = [p[0], p[1], p[2]].map(|i| w.agents[i].id);
    sit(&mut w, 0, 20);
    assert!(matches!(w.agents[p[1]].activity, Activity::Working { .. }));
    assert_eq!(w.agents[p[1]].pos.dist(fire), 30);
    assert_eq!(
        count(&w, |e| matches!(
            e,
            EventKind::Judged { .. } | EventKind::Hearing { .. }
        )),
        0
    );
    w.agents[p[1]].set_activity(Activity::Idle);
    let mut walked = false;
    while w.meta.tick < 21 * TICKS_PER_HOUR {
        w.meta.tick += 1;
        act::step(&mut w);
        movement::step(&mut w);
        justice::step(&mut w);
        let a = &w.agents[p[1]];
        walked |= matches!(a.activity, Activity::Going { .. });
        if a.pos.dist(fire) > 4 {
            assert_eq!(count(&w, |e| matches!(e, EventKind::Judged { .. })), 0);
        }
    }
    assert!(walked && w.agents[p[1]].pos.dist(fire) <= 4);
    let events: Vec<_> = w
        .events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Judged { .. } | EventKind::Hearing { .. }))
        .collect();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].at, Some(fire));
    assert_eq!(events[1].at, Some(fire));
    assert_eq!(events[0].tick, events[1].tick);
    assert!(events[0].tick > 20 * TICKS_PER_HOUR);
    assert!(
        matches!(&events[0].kind,EventKind::Hearing{judge:j,of,by:b,present}
        if (*j,*of,*b)==(judge,accused,by) && present.contains(&judge) && present.contains(&accused))
    );
    assert!(
        matches!(&events[1].kind, EventKind::Judged{judge:j,of,verdict,..}
        if (*j,*of)==(judge,accused) && !verdict.contains("did not come"))
    );
}

#[test]
fn one_who_never_comes_is_judged_in_their_absence() {
    let (mut w, p, fire) = evening_case();
    let [judge, accused, by] = [p[0], p[1], p[2]].map(|i| w.agents[i].id);
    sit(&mut w, 0, 21);
    assert_eq!(w.communities[0].accused.len(), 1);
    assert_eq!(count(&w, |e| matches!(e, EventKind::Judged { .. })), 0);
    let bytes = rmp_serde::to_vec_named(&w.communities[0]).unwrap();
    w.communities[0] = rmp_serde::from_slice(&bytes).unwrap();
    sit(&mut w, 1, 21);
    assert!(w.communities[0].accused.is_empty());
    assert_eq!(
        count(&w, |e| matches!(e,EventKind::Hearing{present,..}
        if present.contains(&judge) && !present.contains(&accused))),
        1
    );
    assert_eq!(
        count(&w, |e| matches!(e,EventKind::Judged{verdict,..}
        if verdict.ends_with(" (did not come)"))),
        1
    );
    assert_eq!(w.communities[0].absences, [(accused, w.meta.tick)]);
    assert_eq!(w.communities[0].record, [(accused, by, w.meta.tick)]);
    assert!(
        w.feuds.is_empty(),
        "one quarrel does not make two grievances"
    );
    // For a later fight, though, these are two priors. The absence
    // expires on the same forty-day boundary as the original offence.
    for (day, exile) in [(2, true), (42, false)] {
        let mut later = w.clone();
        let cid = later.communities[0].id;
        later.meta.tick = day * TICKS_PER_DAY;
        later.agents[p[0]].relate(accused, -0.9, 0.1, later.meta.tick);
        later.agents[p[1]].pos = fire.offset(1, 1, 0);
        later.agents[p[1]].set_activity(hf_sim::mind::Activity::Idle);
        justice::accuse(
            &mut later,
            cid,
            by,
            accused,
            accused,
            "starting a fight",
            fire,
        )
        .unwrap();
        sit(&mut later, day, 19);
        assert_eq!(count(&later, |e| matches!(e, EventKind::Judged { .. })), 2);
        assert_eq!(later.agents[p[1]].exiled, exile);
    }
}

#[test]
fn an_absent_judge_cannot_convict_or_count_a_missed_evening() {
    let (mut w, p, fire) = evening_case();
    w.agents[p[0]].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    sit(&mut w, 0, 21);
    w.agents[p[0]].activity = hf_sim::mind::Activity::Idle;
    w.agents[p[0]].pos = fire.offset(0, 0, -1);
    w.agents[p[0]].needs.thirst = 0.1;
    sit(&mut w, 1, 21);
    assert_eq!(w.communities[0].accused[0].first_sitting, None);
    assert_eq!(count(&w, |e| matches!(e, EventKind::Judged { .. })), 0);
    w.structures.clear();
    let home = w.communities[0].home;
    w.agents[p[0]].pos = home;
    w.agents[p[1]].pos = home.offset(4, 0, 0);
    w.agents[p[1]].activity = hf_sim::mind::Activity::Idle;
    w.agents[p[2]].pos = home.offset(6, 0, 0);
    w.agents[p[3]].pos = home.offset(0, 0, -1);
    sit(&mut w, 2, 19);
    let e = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Hearing { .. }))
        .unwrap();
    assert_eq!(e.at, Some(home));
    assert_eq!(e.tick, 2 * TICKS_PER_DAY + 18 * TICKS_PER_HOUR + 600);
    assert_eq!(
        e.participants(),
        p[..3].iter().map(|&i| w.agents[i].id).collect::<Vec<_>>()
    );
    assert!(w.communities[0].absences.is_empty());
}

#[test]
fn a_witness_is_invited_for_what_they_saw_not_where_they_stand_at_dusk() {
    use hf_sim::{
        items::ItemKind,
        mind::{Activity, Known, Stay},
        structures::StructureKind,
    };
    let (mut w, p, fire) = evening_case();
    w.communities[0].accused.clear();
    let by = w.agents[p[2]].id;
    let incident = w.agents[p[1]].pos;
    w.agents[p[3]].pos = incident.offset(1, 0, 0);
    justice::offence(&mut w, p[1], Some(by), "starting a fight", incident);
    assert_eq!(w.communities[0].accused[0].witnesses, [w.agents[p[3]].id]);
    let home = w.communities[0].home;
    w.drop_item(ItemKind::Meal, 120, home);
    w.place_structure(StructureKind::Bed, home, Material::WOOD, false);
    let bed = w.structures.last().unwrap().id;
    for &i in &p[2..] {
        let a = &mut w.agents[i];
        a.knowledge.note(
            Known::Structure(bed),
            home,
            w.meta.tick,
            StructureKind::Bed as u16,
        );
        a.from = a.pos;
    }
    let mut hungry = w.clone();
    hungry.agents[p[3]].needs.hunger = 0.2;
    sit(&mut hungry, 0, 18);
    assert!(matches!(hungry.agents[p[3]].activity, Activity::Idle));
    sit(&mut w, 0, 18);
    for &i in &p[2..] {
        assert!(matches!(&w.agents[i].activity,Activity::Going{to,then}
            if to.dist(fire)<=4 && matches!(**then,Activity::Staying{why:Stay::AtMeeting,..})));
    }
    assert_eq!(count(&w, |e| matches!(e, EventKind::Hearing { .. })), 0);
}

#[test]
fn a_journey_leaves_no_stand_in_at_the_last_known_tile() {
    let (mut w, p, fire) = evening_case();
    w.agents[p[1]].pos = fire.offset(1, 1, 0);
    w.agents[p[1]].activity = hf_sim::mind::Activity::Idle;
    w.agents[p[1]].journey = Some((TICKS_PER_DAY, "west".into(), "a visit".into()));
    sit(&mut w, 0, 21);
    assert_eq!(count(&w, |e| matches!(e, EventKind::Judged { .. })), 0);
    assert!(matches!(
        w.agents[p[1]].activity,
        hf_sim::mind::Activity::Idle
    ));
    w.agents[p[1]].journey = None;
    sit(&mut w, 1, 19);
    assert_eq!(
        count(
            &w,
            |e| matches!(e,EventKind::Judged{verdict,..} if !verdict.contains("did not come"))
        ),
        1
    );
    assert!(w.communities[0].absences.is_empty());
}

#[test]
fn a_sleeping_judge_at_closing_does_not_deadlock_a_second_evening_no_show() {
    use hf_sim::mind::Activity;
    let (mut w, p, _) = evening_case();
    let [_, accused, by] = [p[0], p[1], p[2]].map(|i| w.agents[i].id);
    sit(&mut w, 0, 21);
    assert_eq!(w.communities[0].accused[0].first_sitting, Some(0));
    assert_eq!(count(&w, |e| matches!(e, EventKind::Judged { .. })), 0);

    // An early-rising judge sits on the second evening too, then goes to sleep at 20:00.
    // With everyone else asleep by 21:00, the sitting still closes and records the no-show.
    sit(&mut w, 1, 20);
    for &i in &p {
        w.agents[i].activity = Activity::Sleeping {
            bed: None,
            until: u64::MAX,
        };
    }
    sit(&mut w, 1, 21);
    assert!(
        w.communities[0].accused.is_empty(),
        "a second-evening no-show must not stay pending forever when the judge sleeps at 21:00"
    );
    assert_eq!(
        count(&w, |e| matches!(
            e,
            EventKind::Judged { of, verdict, .. }
                if *of == accused && verdict.ends_with(" (did not come)")
        )),
        1
    );
    let closed = TICKS_PER_DAY + 21 * TICKS_PER_HOUR;
    assert_eq!(w.communities[0].absences, [(accused, closed)]);
    assert_eq!(w.communities[0].record, [(accused, by, closed)]);

    // When another adult is still awake at the hearth at 21:00, they close the sitting.
    let (mut w, p, fire) = evening_case();
    let [judge, accused, bystander] = [p[0], p[1], p[2]].map(|i| w.agents[i].id);
    sit(&mut w, 0, 21);
    sit(&mut w, 1, 20);
    w.agents[p[0]].activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    w.agents[p[2]].pos = fire.offset(1, 0, 0);
    w.agents[p[2]].activity = Activity::Idle;
    w.agents[p[3]].activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    sit(&mut w, 1, 21);
    assert!(w.communities[0].accused.is_empty());
    assert_eq!(
        count(&w, |e| matches!(
            e,
            EventKind::Hearing { judge: j, present, .. }
                if *j == bystander && present.contains(&bystander) && !present.contains(&judge)
        )),
        1
    );
    assert_eq!(
        count(&w, |e| matches!(
            e,
            EventKind::Judged { judge: j, of, verdict, .. }
                if *j == bystander && *of == accused && verdict.ends_with(" (did not come)")
        )),
        1
    );
}

#[test]
fn a_named_watcher_is_not_pulled_off_the_stores_for_a_hearing() {
    use hf_sim::mind::{Activity, Stay};
    let (mut w, p, fire) = evening_case();
    w.communities[0].accused[0].witnesses = vec![w.agents[p[3]].id];
    for &i in &p {
        w.agents[i].pos = fire.offset(1, 0, 0);
        w.agents[i].from = w.agents[i].pos;
        w.agents[i].activity = Activity::Staying {
            why: Stay::KeepingWatch,
            ticks_left: 400,
        };
    }
    sit(&mut w, 0, 18);
    for &i in &p {
        assert!(
            matches!(
                w.agents[i].activity,
                Activity::Staying {
                    why: Stay::KeepingWatch,
                    ..
                }
            ),
            "{:?} was pulled off watch: {:?}",
            w.agents[i].id,
            w.agents[i].activity
        );
    }
}

#[test]
fn an_incapacitated_judge_neither_presides_nor_counts_as_present() {
    use hf_sim::{
        body::{Part, Tissue, Wound, WoundKind},
        mind::{Activity, Stay},
    };
    // Someone who needs care is not called to a hearing; lying beside the hearth does not
    // make them an awake judge either.
    let (mut w, p, fire) = evening_case();
    let [judge, accused] = [p[0], p[1]].map(|i| w.agents[i].id);
    w.agents[p[1]].pos = fire.offset(1, 0, 0);
    w.agents[p[1]].activity = Activity::Idle;
    w.agents[p[0]].pos = fire.offset(0, 1, 0);
    w.agents[p[0]].activity = Activity::Idle;
    w.agents[p[0]].body.wounds.push(Wound {
        part: Part::TORSO,
        kind: WoundKind::Cut,
        severity: 0.5,
        bleeding: 0.0,
        infected: false,
        since: 0,
        by: None,
        tissue: Tissue::Skin,
        treated: None,
        in_anger: false,
    });
    assert!(w.agents[p[0]].body.needs_care());
    sit(&mut w, 0, 19);
    assert_eq!(w.communities[0].accused[0].first_sitting, None);
    assert_eq!(count(&w, |e| matches!(e, EventKind::Judged { .. })), 0);
    assert_eq!(
        count(&w, |e| matches!(
            e,
            EventKind::Hearing { present, .. } if present.contains(&judge)
        )),
        0
    );

    // Neither can a judge in a breakdown daze or a tantrum beside the hearth.
    for activity in [
        Activity::Staying {
            why: Stay::Dazed,
            ticks_left: 600,
        },
        Activity::Smashing {
            at: fire,
            over: accused,
        },
    ] {
        let (mut w, p, fire) = evening_case();
        w.agents[p[1]].pos = fire.offset(1, 0, 0);
        w.agents[p[1]].activity = Activity::Idle;
        w.agents[p[0]].pos = fire.offset(0, 1, 0);
        w.agents[p[0]].activity = activity;
        sit(&mut w, 0, 18);
        assert_eq!(w.communities[0].accused[0].first_sitting, None);
        assert_eq!(count(&w, |e| matches!(e, EventKind::Judged { .. })), 0);
    }
}
