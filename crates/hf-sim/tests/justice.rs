//! C77: leadership granted by deeds seen, and justice (#298, #360).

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
    w.meta.tick = day * TICKS_PER_DAY + h * TICKS_PER_HOUR + 300;
    if h == 18 {
        // The evening's hearing (#204): judge and accused come to the hearth and it is given.
        justice::convene_and_judge(w);
        return;
    }
    justice::step(w);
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

// ---- #1765: a settler is a witness to arson only if they could have seen it ----

mod arson_eyes {
    use super::*;
    use hf_sim::body::{Part, PartState};

    /// An offender at (30, 30), a watcher six tiles east, a decoy eleven tiles north (beyond
    /// eight tiles, so no witness, but within fourteen, so a suspect) whom the watcher likes
    /// least, and a fourth settler well away. Returns (world, offender, watcher, decoy).
    fn staged(seed: u64) -> (World, usize, usize, usize) {
        let (mut w, p) = meadow(seed, 4);
        let (off, watcher, decoy, far) = (p[0], p[1], p[2], p[3]);
        w.agents[off].pos = w.grid.surface(30, 30);
        w.agents[watcher].pos = w.grid.surface(36, 30);
        w.agents[decoy].pos = w.grid.surface(30, 41);
        w.agents[far].pos = w.grid.surface(56, 56);
        let (d, tick) = (w.agents[decoy].id, w.meta.tick);
        w.agents[watcher].relate(d, -0.8, 0.5, tick);
        (w, off, watcher, decoy)
    }

    fn wall_between(w: &mut World, off: usize) {
        let z = w.agents[off].pos.z;
        w.grid
            .set(TilePos::new(33, 30, z), Tile::solid(Material::GRANITE));
    }

    fn blind(w: &mut World, i: usize, eyes: &[Part]) {
        for &e in eyes {
            w.agents[i].body.parts.insert(e, PartState::Lost);
        }
    }

    /// The accusations one arson lays, over `ticks` different moments (what a nobody-saw
    /// offence does half the time depends on the moment, so one moment shows only half of it).
    fn accusations(w: &mut World, off: usize, ticks: u64) -> Vec<Vec<justice::Accusation>> {
        let at = w.agents[off].pos;
        (0..ticks)
            .map(|t| {
                w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR + t;
                w.communities[0].accused.clear();
                justice::offence(w, off, None, justice::ARSON, at);
                w.communities[0].accused.clone()
            })
            .collect()
    }

    #[test]
    fn a_sighted_settler_with_a_clear_view_names_the_one_who_set_the_fire() {
        let (mut w, off, watcher, _) = staged(7717);
        let (o, wid) = (w.agents[off].id, w.agents[watcher].id);
        for acc in accusations(&mut w, off, 8) {
            assert_eq!(acc.len(), 1);
            assert_eq!((acc[0].by, acc[0].of, acc[0].truly), (wid, o, o));
        }
    }

    #[test]
    fn a_settler_with_one_eye_left_still_sees_it() {
        let (mut w, off, watcher, _) = staged(7717);
        blind(&mut w, watcher, &[Part::EYE_L]);
        let (o, wid) = (w.agents[off].id, w.agents[watcher].id);
        for acc in accusations(&mut w, off, 8) {
            assert_eq!(acc.len(), 1);
            assert_eq!((acc[0].by, acc[0].of), (wid, o));
        }
    }

    #[test]
    fn a_settler_behind_stone_does_not_name_the_one_who_set_the_fire() {
        let (mut w, off, watcher, decoy) = staged(7717);
        wall_between(&mut w, off);
        let (o, wid, did) = (w.agents[off].id, w.agents[watcher].id, w.agents[decoy].id);
        let runs = accusations(&mut w, off, 40);
        for acc in &runs {
            assert!(acc.iter().all(|a| a.of != o), "nobody saw it: {acc:?}");
            // What is left is the uncertain branch: the finder lays it on the one they like least.
            assert!(acc.iter().all(|a| a.by == wid && a.of == did));
        }
        assert!(
            runs.iter().any(|acc| !acc.is_empty()),
            "the uncertain-blame branch is still reached"
        );
    }

    #[test]
    fn a_blind_settler_does_not_name_the_one_who_set_the_fire() {
        let (mut w, off, watcher, decoy) = staged(7717);
        blind(&mut w, watcher, &[Part::EYE_L, Part::EYE_R]);
        let (o, wid, did) = (w.agents[off].id, w.agents[watcher].id, w.agents[decoy].id);
        let runs = accusations(&mut w, off, 40);
        for acc in &runs {
            assert!(acc.iter().all(|a| a.of != o), "nobody saw it: {acc:?}");
            assert!(acc.iter().all(|a| a.by == wid && a.of == did));
        }
        assert!(runs.iter().any(|acc| !acc.is_empty()));
    }

    #[test]
    fn a_nearer_settler_who_cannot_see_does_not_stand_in_for_a_farther_one_who_can() {
        let (mut w, off, _, decoy) = staged(7717);
        // The watcher, six tiles off, is walled away; the decoy is moved in to seven tiles on
        // the other side, in the open.
        wall_between(&mut w, off);
        w.agents[decoy].pos = w.grid.surface(23, 30);
        let (o, did) = (w.agents[off].id, w.agents[decoy].id);
        for acc in accusations(&mut w, off, 8) {
            assert_eq!(acc.len(), 1);
            assert_eq!((acc[0].by, acc[0].of), (did, o));
        }
    }

    #[test]
    fn a_victim_who_cannot_see_still_reports_a_fight() {
        let (mut w, off, watcher, _) = staged(7717);
        blind(&mut w, watcher, &[Part::EYE_L, Part::EYE_R]);
        let (o, wid) = (w.agents[off].id, w.agents[watcher].id);
        let at = w.agents[off].pos;
        w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
        justice::offence(&mut w, off, Some(wid), "starting a fight", at);
        let acc = &w.communities[0].accused;
        assert_eq!(acc.len(), 1);
        assert_eq!((acc[0].by, acc[0].of), (wid, o));
    }
}

/// OST-434: the partner left behind by an exile takes nobody new for twenty days.
#[test]
fn no_new_partner_the_week_after_an_exile() {
    use hf_sim::time::TICKS_PER_DAY;
    let (mut w, idx) = meadow(434, 3);
    let (left, other) = (idx[1], idx[2]);
    let ids: Vec<_> = idx.iter().map(|&i| w.agents[i].id).collect();
    w.meta.tick = 100 * TICKS_PER_DAY + 5 * hf_sim::time::TICKS_PER_HOUR;
    let now = w.meta.tick;
    w.agents[left]
        .former
        .push((ids[0], now - TICKS_PER_DAY, hf_sim::agents::Parted::Exiled));
    w.agents[idx[0]].alive = false;
    let (lid, oid) = (w.agents[left].id, w.agents[other].id);
    w.agents[left].relate(oid, 1.0, 1.0, 0);
    w.agents[other].relate(lid, 1.0, 1.0, 0);
    // An opinion alone does not establish a meeting. Finish an actual
    // conversation while both people are here.
    w.agents[left].activity = hf_sim::mind::Activity::Talking {
        with: oid,
        ticks_left: 1,
    };
    w.agents[other].activity = hf_sim::mind::Activity::Talking {
        with: lid,
        ticks_left: 1,
    };
    hf_sim::systems::act::step(&mut w);
    assert!(w.events.pending.iter().any(|e| e.tick == now
        && matches!(e.kind, EventKind::Talked{a,b,..} if (a,b)==(lid,oid)||(a,b)==(oid,lid))));
    assert_eq!(w.agents[left].relationships[&oid].met, now);
    assert_eq!(w.agents[other].relationships[&lid].met, now);
    // The morning after: the pairing step runs at five o'clock.
    w.meta.tick = 101 * TICKS_PER_DAY + 5 * hf_sim::time::TICKS_PER_HOUR;
    hf_sim::systems::life::step(&mut w);
    assert!(w.agents[left].partner.is_none(), "paired the morning after");
    // Past the twenty days the bar is gone.
    w.meta.tick = 125 * TICKS_PER_DAY + 5 * hf_sim::time::TICKS_PER_HOUR;
    // Being free again requires an actual encounter with a known person.
    let mut absent = w.clone();
    absent.agents[other].pos = absent.grid.surface(50, 30);
    let mut hearsay = w.clone();
    hearsay.agents[left]
        .relationships
        .get_mut(&oid)
        .unwrap()
        .met = 0;
    for arm in [&mut absent, &mut hearsay] {
        hf_sim::systems::life::step(arm);
        assert!(arm.agents[left].partner.is_none() && arm.agents[other].partner.is_none());
    }
    hf_sim::systems::life::step(&mut w);
    assert_eq!(
        w.agents[left].partner,
        Some(oid),
        "free to pair after twenty days"
    );
}

/// Set the clock to `day` at `h` hours and `m` minutes and run the justice step.
fn at_time(w: &mut World, day: u64, h: u64, m: u64) {
    w.meta.tick = day * TICKS_PER_DAY + h * TICKS_PER_HOUR + m * hf_sim::time::TICKS_PER_MINUTE;
    justice::step(w);
}

fn judged_rows(w: &World) -> Vec<(Option<TilePos>, String)> {
    w.events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Judged { verdict, .. } => Some((e.at, verdict.clone())),
            _ => None,
        })
        .collect()
}

/// #204: a verdict waits for the accused to be at the hearth.
#[test]
fn a_verdict_waits_for_the_accused_to_come_to_the_hearth() {
    let (mut w, p) = meadow(2041, 5);
    let cid = w.agents[p[0]].community.unwrap();
    let (by, of) = (w.agents[p[1]].id, w.agents[p[2]].id);
    let hearth = justice::hearing_place(&w, cid).unwrap();
    // The accused is held away, thirty tiles off, awake.
    let far = w.grid.surface(hearth.x + 28, hearth.y);
    w.agents[p[2]].pos = far;
    let at = w.agents[p[1]].pos;
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w, cid, by, of, of, "starting a fight", at);
    for (h, m) in [(18, 30), (19, 0), (20, 0)] {
        let k = p[2];
        w.agents[k].pos = far;
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
        at_time(&mut w, 1, h, m);
        assert!(judged_rows(&w).is_empty(), "nothing judged at {h}:{m:02}");
    }
    // Released, they stand at the hearth and the next quarter hour gives the verdict there.
    w.agents[p[2]].pos = hearth;
    w.agents[p[2]].activity = hf_sim::mind::Activity::Idle;
    let j = justice::judge_for_test(&w, cid, of).expect("a judge");
    w.agents[j].pos = hearth;
    w.agents[j].activity = hf_sim::mind::Activity::Idle;
    at_time(&mut w, 1, 20, 15);
    let rows = judged_rows(&w);
    assert_eq!(rows.len(), 1, "judged once they are there");
    assert_eq!(rows[0].0, Some(hearth), "given at the hearth");
    assert!(!rows[0].1.contains("did not come"));
    assert_eq!(
        count(
            &w,
            |k| matches!(k, EventKind::Hearing { present, .. } if !present.is_empty())
        ),
        1
    );
}

/// #204: one who never comes is judged on the second evening without them.
#[test]
fn one_who_never_comes_is_judged_in_their_absence() {
    let (mut w, p) = meadow(2042, 5);
    let cid = w.agents[p[0]].community.unwrap();
    let (by, of) = (w.agents[p[1]].id, w.agents[p[2]].id);
    let hearth = justice::hearing_place(&w, cid).unwrap();
    let far = w.grid.surface(hearth.x + 28, hearth.y);
    let at = w.agents[p[1]].pos;
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w, cid, by, of, of, "starting a fight", at);
    for day in [1u64, 2] {
        for (h, m) in [(18, 30), (19, 0), (20, 0), (21, 0)] {
            let k = p[2];
            w.agents[k].pos = far;
            w.agents[k].activity = hf_sim::mind::Activity::Idle;
            at_time(&mut w, day, h, m);
            if day == 1 {
                assert!(judged_rows(&w).is_empty(), "kept to the second evening");
            }
        }
    }
    let rows = judged_rows(&w);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].1.contains("(did not come)"), "{}", rows[0].1);
}

/// #204: a summons rouses an accused who is asleep, tired or not, so they come to the hearth and
/// are judged that evening, not in their absence; only a body at its limit sleeps on.
#[test]
fn a_sleeping_accused_is_roused_to_come_to_the_hearing() {
    let (mut w, p) = meadow(2043, 5);
    let cid = w.agents[p[0]].community.unwrap();
    let (by, of) = (w.agents[p[1]].id, w.agents[p[2]].id);
    let hearth = justice::hearing_place(&w, cid).unwrap();
    let at = w.agents[p[1]].pos;
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w, cid, by, of, of, "starting a fight", at);
    let k = p[2];
    w.agents[k].pos = w.grid.surface(hearth.x + 7, hearth.y);
    w.agents[k].needs.rest = 0.8;
    w.agents[k].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: 2 * TICKS_PER_DAY,
    };
    w.meta.tick = TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
    justice::step(&mut w);
    assert!(
        !w.agents[k].activity.is_asleep(),
        "the summons woke them: {}",
        w.agents[k].activity.describe()
    );
    // One at the limit of exhaustion is left to sleep.
    let (mut w2, p2) = meadow(2043, 5);
    let (by2, of2) = (w2.agents[p2[1]].id, w2.agents[p2[2]].id);
    let at2 = w2.agents[p2[1]].pos;
    w2.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w2, cid, by2, of2, of2, "starting a fight", at2);
    let k2 = p2[2];
    w2.agents[k2].pos = w2.grid.surface(hearth.x + 7, hearth.y);
    w2.agents[k2].needs.rest = 0.03;
    w2.agents[k2].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: 2 * TICKS_PER_DAY,
    };
    w2.meta.tick = TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
    justice::step(&mut w2);
    assert!(
        w2.agents[k2].activity.is_asleep(),
        "out on their feet, they sleep on"
    );
    // Merely tired (0.1) they are woken too.
    let (mut w3, p3) = meadow(2043, 5);
    let (by3, of3) = (w3.agents[p3[1]].id, w3.agents[p3[2]].id);
    let at3 = w3.agents[p3[1]].pos;
    w3.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w3, cid, by3, of3, of3, "starting a fight", at3);
    let k3 = p3[2];
    w3.agents[k3].pos = w3.grid.surface(hearth.x + 7, hearth.y);
    w3.agents[k3].needs.rest = 0.1;
    w3.agents[k3].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: 2 * TICKS_PER_DAY,
    };
    w3.meta.tick = TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
    justice::step(&mut w3);
    assert!(!w3.agents[k3].activity.is_asleep(), "tired is not critical");
}

/// #204: when the judge is the one who does not come, the accused who did is judged by one who
/// is there, not "(did not come)", and is not charged an extra offence for it.
#[test]
fn a_judge_who_does_not_come_does_not_make_the_accused_absent() {
    let (mut w, p) = meadow(2047, 5);
    let cid = w.agents[p[0]].community.unwrap();
    let (by, of) = (w.agents[p[1]].id, w.agents[p[2]].id);
    let hearth = justice::hearing_place(&w, cid).unwrap();
    let at = w.agents[p[1]].pos;
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w, cid, by, of, of, "starting a fight", at);
    let ji = justice::judge_for_test(&w, cid, of).unwrap();
    for &k in &p {
        w.agents[k].pos = w.grid.surface(hearth.x + 1, hearth.y + 1);
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    // The judge is away on the far side of the valley, awake; the rest are at the hearth.
    w.agents[ji].pos = w.grid.surface(hearth.x + 28, hearth.y);
    // Two evenings, as the old rule would have judged them absent.
    for d in 1..=2u64 {
        w.meta.tick = (d + 1) * TICKS_PER_DAY + 21 * TICKS_PER_HOUR;
        justice::step(&mut w);
        if d == 1 {
            // Held to the second evening by the rule under test only if it is not yet judged.
            let _ = judged_rows(&w);
        }
    }
    let rows = judged_rows(&w);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(!rows[0].1.contains("did not come"), "{}", rows[0].1);
}

/// #204: an accused who cannot come (here, hurt) is not judged in absence however many evenings
/// pass; the case is kept.
#[test]
fn a_hurt_accused_is_not_judged_in_absence() {
    let (mut w, p) = meadow(2049, 5);
    let cid = w.agents[p[0]].community.unwrap();
    let (by, of) = (w.agents[p[1]].id, w.agents[p[2]].id);
    let hearth = justice::hearing_place(&w, cid).unwrap();
    let at = w.agents[p[1]].pos;
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w, cid, by, of, of, "starting a fight", at);
    w.agents[p[2]].pos = w.grid.surface(hearth.x + 28, hearth.y);
    hf_sim::systems::health::wound(
        &mut w,
        p[2],
        hf_sim::body::Part::TORSO,
        hf_sim::body::WoundKind::Cut,
        0.5,
        0.0,
        "test",
        None,
    );
    assert!(w.agents[p[2]].body.needs_care(), "the wound needs care");
    for d in 1..=4u64 {
        w.meta.tick = (d + 1) * TICKS_PER_DAY + 21 * TICKS_PER_HOUR;
        justice::step(&mut w);
    }
    assert!(judged_rows(&w).is_empty(), "{:?}", judged_rows(&w));
}

/// A case against `p[2]` by `p[1]`, everyone else and the hearth set up for an evening pass.
fn case(seed: u64) -> (World, Vec<usize>, hf_sim::ids::CommunityId, TilePos) {
    let (mut w, p) = meadow(seed, 6);
    let cid = w.agents[p[0]].community.unwrap();
    let (by, of) = (w.agents[p[1]].id, w.agents[p[2]].id);
    let hearth = justice::hearing_place(&w, cid).unwrap();
    let at = w.agents[p[1]].pos;
    w.meta.tick = TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    justice::accuse(&mut w, cid, by, of, of, "starting a fight", at);
    (w, p, cid, hearth)
}

/// Review of #1991: a summons does not outrank a post: one sheltering from a fire, waiting on
/// high ground, keeping watch or standing against someone stays where they are.
#[test]
fn a_summons_does_not_pull_people_off_their_posts() {
    use hf_sim::mind::{Activity, Stay};
    for why in [
        Stay::Sheltering,
        Stay::HigherGround,
        Stay::KeepingWatch,
        Stay::Confronting,
    ] {
        let (mut w, p, _cid, hearth) = case(2051);
        let far = w.grid.surface(hearth.x + 20, hearth.y);
        w.agents[p[2]].pos = far;
        w.agents[p[2]].activity = Activity::Staying {
            why,
            ticks_left: 3000,
        };
        w.meta.tick = 2 * TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
        justice::step(&mut w);
        assert!(
            matches!(w.agents[p[2]].activity, Activity::Staying { why: x, .. } if x == why),
            "{why:?}: {}",
            w.agents[p[2]].activity.describe()
        );
    }
}

/// Review of #1991: a judge at their supper at the first call keeps their seat; no stand-in
/// sits while they eat.
#[test]
fn a_judge_at_supper_keeps_their_seat() {
    let (mut w, p, cid, hearth) = case(2052);
    let of = w.agents[p[2]].id;
    let ji = justice::judge_for_test(&w, cid, of).unwrap();
    // Someone else brings the case, so the judge is not the accuser.
    let by = w.agents[p
        .iter()
        .copied()
        .find(|&k| k != ji && w.agents[k].id != of)
        .unwrap()]
    .id;
    w.communities[0].accused.clear();
    let at = w.agents[p[0]].pos;
    justice::accuse(&mut w, cid, by, of, of, "starting a fight", at);
    for &k in &p {
        w.agents[k].pos = w.grid.surface(hearth.x + 1, hearth.y + 1);
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    w.agents[ji].pos = w.grid.surface(hearth.x + 15, hearth.y);
    w.agents[ji].activity = hf_sim::mind::Activity::Drinking {
        ticks_left: 600,
        back: None,
        source: None,
    };
    w.meta.tick = 2 * TICKS_PER_DAY + 18 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    justice::step(&mut w);
    assert!(judged_rows(&w).is_empty(), "{:?}", judged_rows(&w));
}

/// Review of #1991: the one who accuses does not sit as judge in the same case.
#[test]
fn the_accuser_does_not_judge_their_own_case() {
    let (mut w, p, cid, hearth) = case(2053);
    let of = w.agents[p[2]].id;
    let ji = justice::judge_for_test(&w, cid, of).unwrap();
    // The judge brings the case themselves.
    let judge_id = w.agents[ji].id;
    w.communities[0].accused.clear();
    let at = w.agents[ji].pos;
    justice::accuse(&mut w, cid, judge_id, of, of, "starting a fight", at);
    for &k in &p {
        w.agents[k].pos = w.grid.surface(hearth.x + 1, hearth.y + 1);
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    w.meta.tick = 2 * TICKS_PER_DAY + 18 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    justice::step(&mut w);
    let judges: Vec<_> = w
        .events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Judged { judge, .. } => Some(*judge),
            _ => None,
        })
        .collect();
    assert_eq!(judges.len(), 1, "{judges:?}");
    assert_ne!(judges[0], judge_id, "they judged their own case");
}

/// Review of #1991: a child who is accused is called to the hearing like anyone, and judged.
#[test]
fn an_accused_child_is_called_and_judged() {
    let (mut w, p, _cid, hearth) = case(2054);
    let k = p[2];
    w.agents[k].born = w.meta.tick as i64 - 4 * hf_sim::time::TICKS_PER_YEAR as i64;
    assert!(w.agents[k].is_child(w.meta.tick));
    w.agents[k].pos = w.grid.surface(hearth.x + 12, hearth.y);
    w.meta.tick = 2 * TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
    justice::step(&mut w);
    assert!(
        matches!(w.agents[k].activity, hf_sim::mind::Activity::Going { .. }),
        "called: {}",
        w.agents[k].activity.describe()
    );
}

/// Review of #1991: a summons does not pull people off urgent work either: one beating out a
/// fire or taking off a limb stays at it, while one at ordinary work is called and, on the way,
/// has the load laid down and the job's hold let go so another can take it.
#[test]
fn a_summons_leaves_urgent_work_and_lets_go_of_the_rest() {
    use hf_sim::mind::Activity;
    use hf_sim::systems::settlement;
    use hf_sim::work::plan::{Plan, Step};
    use hf_sim::work::DesignationKind;
    let kinds = [
        (DesignationKind::BeatOut, true),
        (DesignationKind::TakeLimb(hf_sim::ids::AgentId(0)), true),
        (DesignationKind::Haul, false),
    ];
    for (kind, stays) in kinds {
        let (mut w, p, _cid, hearth) = case(2061);
        let k = p[2];
        let far = w.grid.surface(hearth.x + 20, hearth.y);
        w.agents[k].pos = far;
        let id = w.agents[k].id;
        let kind = match kind {
            DesignationKind::TakeLimb(_) => DesignationKind::TakeLimb(w.agents[p[3]].id),
            other => other,
        };
        let mut d = settlement::make(&mut w, kind, far, 5);
        d.owner = Some(id);
        let order = d.id;
        w.designations.push(d);
        w.reservations
            .acquire_all(id, &[hf_sim::work::ResKey::Tile(far)], w.meta.tick + 5000);
        w.agents[k].activity = Activity::Working {
            plan: Plan {
                designation: order,
                steps: vec![Step::GoTo {
                    to: far,
                    adjacent: false,
                }],
                cursor: 0,
                label: "test".into(),
            },
        };
        w.meta.tick = 2 * TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
        justice::step(&mut w);
        let still = matches!(w.agents[k].activity, Activity::Working { .. });
        assert_eq!(still, stays, "{}", w.agents[k].activity.describe());
        if !stays {
            let other = w.agents[p[4]].id;
            assert!(
                w.reservations.acquire_all(
                    other,
                    &[hf_sim::work::ResKey::Tile(far)],
                    w.meta.tick + 100
                ),
                "the call let go of the job's hold"
            );
        }
    }
}

/// Review of #1991: a hurt sleeper who cannot come is not woken, quarter hour after quarter hour,
/// for a hearing they will not be called to.
#[test]
fn a_hurt_sleeper_is_not_woken_for_a_hearing_they_cannot_attend() {
    let (mut w, p, _cid, hearth) = case(2062);
    let k = p[2];
    w.agents[k].pos = w.grid.surface(hearth.x + 7, hearth.y);
    w.agents[k].needs.rest = 0.8;
    hf_sim::systems::health::wound(
        &mut w,
        k,
        hf_sim::body::Part::TORSO,
        hf_sim::body::WoundKind::Cut,
        0.5,
        0.0,
        "test",
        None,
    );
    assert!(w.agents[k].body.needs_care());
    w.agents[k].activity = hf_sim::mind::Activity::Sleeping {
        bed: None,
        until: 3 * TICKS_PER_DAY,
    };
    for (h, m) in [(18, 0), (18, 30), (18, 45)] {
        w.meta.tick = 2 * TICKS_PER_DAY + h * TICKS_PER_HOUR + m * (TICKS_PER_HOUR / 60);
        justice::step(&mut w);
    }
    assert!(w.agents[k].activity.is_asleep(), "left to rest");
}

/// Review of #1991: with only the accuser and the accused at the hearth no stand-in is found, and
/// the accuser, who is also the judge, does not give the verdict: the case waits.
#[test]
fn an_accuser_alone_with_the_accused_does_not_judge() {
    let (mut w, p, cid, hearth) = case(2063);
    let of = w.agents[p[2]].id;
    let ji = justice::judge_for_test(&w, cid, of).unwrap();
    let judge_id = w.agents[ji].id;
    w.communities[0].accused.clear();
    let at = w.agents[ji].pos;
    justice::accuse(&mut w, cid, judge_id, of, of, "starting a fight", at);
    let near = w.grid.surface(hearth.x + 1, hearth.y + 1);
    let far = w.grid.surface(hearth.x + 40, hearth.y);
    for &k in &p {
        let here = w.agents[k].id == judge_id || w.agents[k].id == of;
        w.agents[k].pos = if here { near } else { far };
        w.agents[k].activity = hf_sim::mind::Activity::Idle;
    }
    w.meta.tick = 2 * TICKS_PER_DAY + 18 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    justice::step(&mut w);
    assert!(judged_rows(&w).is_empty(), "{:?}", judged_rows(&w));
    assert!(!w.communities[0].accused.is_empty(), "the case is kept");
}

/// Review of #1991: a case with no one but the accuser to sit does not wait for ever: the first
/// evening it is kept, after the second it lapses with a line in the record, and nobody is judged.
#[test]
fn a_case_with_no_one_to_sit_lapses_after_two_evenings() {
    let (mut w, p, cid, hearth) = case(2064);
    let of = w.agents[p[2]].id;
    let ji = justice::judge_for_test(&w, cid, of).unwrap();
    let judge_id = w.agents[ji].id;
    w.communities[0].accused.clear();
    let at = w.agents[ji].pos;
    justice::accuse(&mut w, cid, judge_id, of, of, "starting a fight", at);
    let near = w.grid.surface(hearth.x + 1, hearth.y + 1);
    let far = w.grid.surface(hearth.x + 40, hearth.y);
    let lapsed = |w: &World| {
        w.events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::HearingLapsed { .. }))
            .count()
    };
    for day in [2u64, 3] {
        for (h, m) in [(18, 0), (18, 30), (19, 0), (20, 0), (21, 0)] {
            for &k in &p {
                let here = w.agents[k].id == judge_id || w.agents[k].id == of;
                w.agents[k].pos = if here { near } else { far };
                w.agents[k].activity = hf_sim::mind::Activity::Idle;
            }
            at_time(&mut w, day, h, m);
        }
        if day == 2 {
            assert!(
                !w.communities[0].accused.is_empty(),
                "kept the first evening"
            );
            assert_eq!(lapsed(&w), 0);
        }
    }
    assert!(w.communities[0].accused.is_empty(), "the case is let go");
    assert_eq!(lapsed(&w), 1);
    assert!(judged_rows(&w).is_empty(), "{:?}", judged_rows(&w));
}

/// One evening of hearings, those in `near` at the hearth throughout and everyone else far off,
/// all awake.
fn evening(w: &mut World, p: &[usize], hearth: TilePos, day: u64, near: &[usize]) {
    let here = w.grid.surface(hearth.x + 1, hearth.y + 1);
    let far = w.grid.surface(hearth.x + 40, hearth.y);
    for (h, m) in [(18, 0), (18, 30), (19, 0), (20, 0), (21, 0)] {
        for &k in p {
            w.agents[k].pos = if near.contains(&k) { here } else { far };
            w.agents[k].path.clear();
            w.agents[k].activity = hf_sim::mind::Activity::Idle;
        }
        at_time(w, day, h, m);
    }
}

fn lapsed_rows(w: &World) -> usize {
    count(w, |k| matches!(k, EventKind::HearingLapsed { .. }))
}

/// A case the judge brings themselves: the judge, the accused and someone else who could sit.
fn judge_accuses(seed: u64) -> (World, Vec<usize>, TilePos, [usize; 3]) {
    let (mut w, p, cid, hearth) = case(seed);
    let accused = p[2];
    let of = w.agents[accused].id;
    let judge = justice::judge_for_test(&w, cid, of).unwrap();
    let judge_id = w.agents[judge].id;
    w.communities[0].accused.clear();
    let at = w.agents[judge].pos;
    justice::accuse(&mut w, cid, judge_id, of, of, "starting a fight", at);
    let other = p
        .iter()
        .copied()
        .find(|&k| k != judge && k != accused && !w.agents[k].is_child(w.meta.tick))
        .expect("someone else to sit");
    (w, p, hearth, [judge, accused, other])
}

/// Review of #1991: an evening with nobody to sit is not held against an accused who came. They
/// are judged in absence only after two evenings they missed themselves.
#[test]
fn an_evening_with_nobody_to_sit_is_not_one_the_accused_missed() {
    let (mut w, p, hearth, [judge, accused, other]) = judge_accuses(2065);
    evening(&mut w, &p, hearth, 2, &[judge, accused]);
    assert!(judged_rows(&w).is_empty(), "nobody could sit");
    evening(&mut w, &p, hearth, 3, &[judge, other]);
    assert!(
        judged_rows(&w).is_empty(),
        "the first evening they missed: {:?}",
        judged_rows(&w)
    );
    assert!(!w.communities[0].accused.is_empty(), "the case is kept");
    evening(&mut w, &p, hearth, 4, &[judge, other]);
    let rows = judged_rows(&w);
    assert_eq!(rows.len(), 1, "judged after the second they missed");
    assert!(rows[0].1.contains("(did not come)"), "{}", rows[0].1);
}

/// The other way round: an evening the accused missed does not count towards letting the case go.
#[test]
fn an_evening_the_accused_missed_is_not_one_with_nobody_to_sit() {
    let (mut w, p, hearth, [judge, accused, other]) = judge_accuses(2066);
    evening(&mut w, &p, hearth, 2, &[judge, other]);
    evening(&mut w, &p, hearth, 3, &[judge, accused]);
    assert_eq!(lapsed_rows(&w), 0, "only one evening had nobody to sit");
    assert!(!w.communities[0].accused.is_empty(), "the case is kept");
    evening(&mut w, &p, hearth, 4, &[judge, accused]);
    assert_eq!(lapsed_rows(&w), 1, "let go after the second");
    assert!(judged_rows(&w).is_empty(), "{:?}", judged_rows(&w));
}

/// An evening the accused could not have come to anyway (here, hurt) is counted as neither: the
/// case waits for them, as it does when there is someone to sit.
#[test]
fn a_case_does_not_lapse_while_the_accused_is_hurt() {
    let (mut w, p, hearth, [judge, accused, _]) = judge_accuses(2067);
    hf_sim::systems::health::wound(
        &mut w,
        accused,
        hf_sim::body::Part::TORSO,
        hf_sim::body::WoundKind::Cut,
        0.5,
        0.0,
        "test",
        None,
    );
    for day in 2..=4 {
        evening(&mut w, &p, hearth, day, &[judge]);
    }
    assert!(w.agents[accused].body.needs_care(), "still hurt");
    assert_eq!(lapsed_rows(&w), 0);
    assert!(judged_rows(&w).is_empty(), "{:?}", judged_rows(&w));
    assert!(!w.communities[0].accused.is_empty(), "the case is kept");
}
