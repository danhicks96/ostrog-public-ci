//! Phase 8b gates: customs trace to real recorded events, and they change behaviour.

use hf_sim::chronicle::Chronicle;
use hf_sim::culture::CustomKind;
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::{Calendar, TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::{Session, World};

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for i in 0..200 {
        let p = TilePos::new(3 + (i * 7) % 58, 3 + (i * 13 + i / 58) % 58, 2);
        if !w.plants.iter().any(|q| q.pos == p) {
            w.plants
                .push(Plant::new(p, PlantKind::BerryBush, 1.0, i as u32));
        }
    }
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

/// Seat `first` (then other living members of `cid`) at the community's hearth on the evening
/// of the current day and run the culture step, so an open proposal can be brought up.
fn hearth_evening_with(
    w: &mut World,
    cid: hf_sim::ids::CommunityId,
    first: &[hf_sim::ids::AgentId],
) {
    use hf_sim::time::TICKS_PER_YEAR;
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    if hf_sim::systems::culture::hearth_of(w, cid).is_none() {
        w.place_structure(
            hf_sim::structures::StructureKind::Hearth,
            home,
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
    }
    let h = hf_sim::systems::culture::hearth_of(w, cid).unwrap();
    let mut seated: Vec<hf_sim::ids::AgentId> = Vec::new();
    for &id in first {
        if w.agents.iter().any(|a| a.id == id && a.alive) && !seated.contains(&id) {
            seated.push(id);
        }
    }
    for a in w
        .agents
        .iter()
        .filter(|a| a.alive && a.community == Some(cid))
    {
        if !seated.contains(&a.id) {
            seated.push(a.id);
        }
    }
    for a in w.agents.iter_mut() {
        a.pos = TilePos::new(h.x + 30, h.y + 30, h.z);
    }
    const SEATS: [(i32, i32); 6] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1)];
    for (k, id) in seated.iter().take(SEATS.len()).enumerate() {
        let a = w.agents.iter_mut().find(|a| a.id == *id).unwrap();
        a.band = None;
        a.pos = h.offset(SEATS[k].0, SEATS[k].1, 0);
        a.activity = Activity::Idle;
        a.path.clear();
        a.stories.clear();
        a.tales.clear();
        a.beliefs = Default::default();
        a.born = -30 * TICKS_PER_YEAR as i64;
    }
    w.meta.tick =
        (w.meta.tick / TICKS_PER_DAY) * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    hf_sim::systems::culture::step(w);
}

#[test]
fn custom_origin_traceable() {
    let mut s = Session::new(meadow(91), Chronicle::in_memory().unwrap());
    s.world.place_structure(
        hf_sim::structures::StructureKind::Hearth,
        TilePos::new(30, 30, 2),
        hf_sim::world::Material::STONE_BLOCK,
        true,
    );
    let ids = s.world.found_party(8);
    s.run(TICKS_PER_HOUR).unwrap();
    // A founder dies, seen by a companion; once the dawn pass has noted it, someone who saw it
    // brings a rest day to the hearth.
    let p0 = s.world.agents.iter().find(|a| a.id == ids[0]).unwrap().pos;
    let companion = s.world.agents.iter_mut().find(|a| a.id == ids[1]).unwrap();
    companion.pos = p0.offset(1, 0, 0);
    companion.activity = Activity::Idle;
    hf_sim::systems::life::die(&mut s.world, ids[0], "old age".into());
    let died_event = s
        .world
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| e.id)
        .expect("death recorded");
    let witness = s
        .world
        .agents
        .iter()
        .find(|a| a.alive && a.accounts.iter().any(|x| x.death == died_event))
        .map(|a| a.id)
        .expect("a companion saw the death");
    s.run(TICKS_PER_DAY).unwrap();
    assert!(
        s.world
            .customs
            .iter()
            .all(|c| !matches!(c.kind, CustomKind::RestDay { .. })),
        "dawn only notes a proposal; no rest day forms before the hearth"
    );
    let cid = s
        .world
        .agents
        .iter()
        .find(|a| a.id == ids[1])
        .unwrap()
        .community
        .unwrap();
    let home = s
        .world
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .home;
    let h = hf_sim::systems::culture::hearth_of(&s.world, cid).unwrap_or(home);
    s.world.meta.tick = (s.world.meta.tick / TICKS_PER_DAY) * TICKS_PER_DAY
        + 19 * TICKS_PER_HOUR
        + TICKS_PER_HOUR / 2
        - 1;
    for (id, (dx, dy)) in [witness, ids[2], ids[3]]
        .into_iter()
        .zip([(1, 0), (-1, 0), (0, 1)])
    {
        let a = s.world.agents.iter_mut().find(|a| a.id == id).unwrap();
        a.pos = h.offset(dx, dy, 0);
        a.activity = Activity::Idle;
        a.path.clear();
    }
    s.step().unwrap();
    let custom = s
        .world
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .expect("a rest-day custom proposed at the hearth");
    let proposer = custom.proposer.expect("a witness proposed the rest day");
    assert!(
        s.world
            .agents
            .iter()
            .find(|a| a.id == proposer)
            .unwrap()
            .accounts
            .iter()
            .any(|x| x.death == died_event),
        "the proposer holds the death account"
    );
    assert_eq!(
        custom.origin, died_event,
        "the custom's origin is the death event"
    );
    assert!(custom
        .narrative
        .contains(&s.world.agents.iter().find(|a| a.id == ids[0]).unwrap().name));
    // The chronicle's taught tier points at the real row of that event.
    let hid = s
        .chronicle
        .history_id(died_event)
        .unwrap()
        .expect("death persisted in real history");
    let taught = s.chronicle.taught(50).unwrap();
    let row = taught
        .iter()
        .find(|t| t.0 == hid)
        .expect("taught history row for the custom");
    assert_eq!(
        row.4, "died",
        "the real event behind the telling is the death"
    );
    assert_eq!(row.3, custom.narrative);
    // Real history itself is untouched by the telling.
    assert!(s
        .chronicle
        .conn
        .execute("UPDATE real_history SET kind='x'", [])
        .is_err());
}

#[test]
fn custom_changes_behavior() {
    // A rest day: on that day members do no work; the day before they do.
    let mut w = meadow(92);
    let ids = w.found_party(8);
    // The meadow has no trees; without logs on hand there is no work on any day.
    w.drop_item(hf_sim::items::ItemKind::Log, 60, TilePos::new(34, 30, 2));
    w.run(TICKS_PER_HOUR * 2);
    let p7 = w.agents.iter().find(|a| a.id == ids[7]).unwrap().pos;
    let companion = w.agents.iter_mut().find(|a| a.id == ids[6]).unwrap();
    companion.pos = p7.offset(1, 0, 0);
    companion.activity = Activity::Idle;
    hf_sim::systems::life::die(&mut w, ids[7], "old age".into());
    let died_event = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| e.id)
        .expect("death recorded");
    let witnesses: Vec<hf_sim::ids::AgentId> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.accounts.iter().any(|x| x.death == died_event))
        .map(|a| a.id)
        .collect();
    let cid = w.agents[0].community.unwrap();
    w.run(TICKS_PER_DAY * 2);
    if !w
        .customs
        .iter()
        .any(|c| matches!(c.kind, CustomKind::RestDay { .. }))
    {
        hearth_evening_with(&mut w, cid, &witnesses);
    }
    let day = match w
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .map(|c| (c.kind.clone(), c.proposer))
    {
        Some((CustomKind::RestDay { day_of_season, .. }, proposer)) => {
            assert!(proposer.is_some(), "a witness proposed the rest day");
            day_of_season
        }
        _ => panic!("rest-day custom formed"),
    };
    // Run to the season after next so the anniversary falls inside the window; count work
    // activity on the rest day versus the day before it.
    let mut work_rest = 0u32;
    let mut work_before = 0u32;
    let mut rest_event = false;
    for _ in 0..TICKS_PER_DAY * 12 {
        w.step();
        let cal = Calendar::from_tick(w.tick());
        if w.last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::RestDay { .. }))
        {
            rest_event = true;
        }
        if cal.hour < 8 || cal.hour > 18 || w.tick() < TICKS_PER_DAY * 4 {
            continue;
        }
        // Only people who hold the custom in their own community are bound by it (`rest_day_for`):
        // newcomers who have not taken it up, and factions that have split off into a community
        // of their own, may keep working even though the old roll still names them.
        let holders: Vec<hf_sim::ids::AgentId> = w
            .agents
            .iter()
            .filter(|a| {
                a.alive
                    && a.community.is_some_and(|cid| {
                        w.customs.iter().any(|c| {
                            c.community == cid
                                && !c.lapsed
                                && c.adopted_by.contains(&a.id)
                                && matches!(c.kind, CustomKind::RestDay { .. })
                        })
                    })
            })
            .map(|a| a.id)
            .collect();
        let working = w
            .agents
            .iter()
            .filter(|a| {
                a.alive && holders.contains(&a.id) && matches!(a.activity, Activity::Working { .. })
            })
            .count() as u32;
        if cal.day_of_season == day {
            work_rest += working;
        } else if cal.day_of_season + 1 == day || (day == 1 && cal.day_of_season == 5) {
            work_before += working;
        }
    }
    assert!(rest_event, "the rest day was observed and recorded");
    assert!(
        work_before > 20,
        "people work on ordinary days: {work_before}"
    );
    assert!(
        work_rest * 4 < work_before,
        "work drops on the rest day: rest {work_rest} vs before {work_before}"
    );
}

#[test]
fn a_rest_day_binds_only_holders_in_its_own_community() {
    let mut w = meadow(92);
    let ids = w.found_party(8);
    w.run(TICKS_PER_HOUR * 2);
    // A rest day is proposed by someone who saw the death (OST-171): stand a companion beside
    // the one who dies, as `custom_changes_behavior` does, and let the witnesses hold the hearing.
    let p7 = w.agents.iter().find(|a| a.id == ids[7]).unwrap().pos;
    let companion = w.agents.iter_mut().find(|a| a.id == ids[6]).unwrap();
    companion.pos = p7.offset(1, 0, 0);
    companion.activity = Activity::Idle;
    hf_sim::systems::life::die(&mut w, ids[7], "old age".into());
    let died_event = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| e.id)
        .expect("death recorded");
    let witnesses: Vec<hf_sim::ids::AgentId> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.accounts.iter().any(|x| x.death == died_event))
        .map(|a| a.id)
        .collect();
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.run(TICKS_PER_DAY * 2);
    if !w
        .customs
        .iter()
        .any(|c| matches!(c.kind, CustomKind::RestDay { .. }))
    {
        hearth_evening_with(&mut w, cid, &witnesses);
    }
    let day = match w
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .map(|c| c.kind.clone())
    {
        Some(CustomKind::RestDay { day_of_season, .. }) => day_of_season,
        _ => panic!("rest-day custom formed"),
    };
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    // One person proposed it (OST-171) and the rest have yet to hear it told. This test is about
    // whom the day binds once a faction splits off, so let a second living member take it up
    // before the split, then divide the two.
    let stays = w
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .unwrap()
        .adopted_by
        .iter()
        .copied()
        .find(|id| w.agents.iter().any(|a| a.id == *id && a.alive))
        .expect("a living holder");
    let leaves = *ids
        .iter()
        .find(|&&id| id != stays && w.agents.iter().any(|a| a.id == id && a.alive))
        .unwrap();
    w.customs
        .iter_mut()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .unwrap()
        .adopted_by
        .push(leaves);
    let new_cid = w.found_community(home.offset(20, 0, 0));
    w.join_community(leaves, new_cid);

    let keeper = w.agents.iter().find(|a| a.id == stays).unwrap();
    let leaver = w.agents.iter().find(|a| a.id == leaves).unwrap();
    let rest_tick = (hf_sim::time::DAYS_PER_SEASON + day - 1) * TICKS_PER_DAY + TICKS_PER_HOUR * 10;
    w.meta.tick = rest_tick;
    assert_eq!(Calendar::from_tick(w.meta.tick).day_of_season, day);
    let custom = w
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .unwrap();
    assert!(
        custom.adopted_by.contains(&leaves),
        "the old roll still names them"
    );
    assert!(hf_sim::systems::culture::rest_day_for(&w, keeper));
    assert!(!hf_sim::systems::culture::rest_day_for(&w, leaver));

    w.meta.tick = rest_tick - TICKS_PER_DAY;
    assert!(!hf_sim::systems::culture::rest_day_for(&w, keeper));
}

/// OST-907: a custom formed for a community that then leaves the valley should not be formed and
/// lapsed over and over from the same Split, every dawn, until the event ages out of the log.
#[test]
fn a_custom_is_not_reborn_from_the_same_cause() {
    let mut w = meadow(1324);
    let ids = w.found_party(4);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let leader = ids[0];

    w.meta.tick = TICKS_PER_HOUR * 6;
    let tick = w.meta.tick;
    let split = EventKind::Split {
        from: cid,
        to: hf_sim::ids::CommunityId(999_999),
        leader,
        members: 2,
        cause: "a test leaving".into(),
    };
    let eid = w
        .events
        .push(tick, None, hf_sim::events::Severity::Major, split.clone());
    w.culture_log.push((eid, tick, split));

    let mut formed = 0;
    let mut lapsed = 0;
    for day in 0..30u64 {
        w.meta.tick = TICKS_PER_DAY * day + TICKS_PER_HOUR * 6;
        hf_sim::systems::culture::step(&mut w);
        for e in w.events.drain() {
            match &e.kind {
                EventKind::CustomFormed {
                    community, label, ..
                } if *community == cid && label.contains("take in no strangers") => formed += 1,
                EventKind::CustomLapsed {
                    community, label, ..
                } if *community == cid && label.contains("take in no strangers") => lapsed += 1,
                _ => {}
            }
        }
        if day == 2 {
            // The community leaves the valley: nobody of it is left.
            for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
                a.alive = false;
            }
            w.communities
                .iter_mut()
                .find(|c| c.id == cid)
                .unwrap()
                .dissolved = true;
        }
    }
    assert_eq!(formed, 1, "the custom should form once, not every dawn");
    assert_eq!(
        lapsed, 1,
        "the custom should lapse once when its holders are gone, not over and over"
    );
}

/// OST-907: once a rest-day custom lapses (its holders gone), a later death can still found a new
/// one — the fix against re-forming from the same cause must not block a genuinely new cause.
#[test]
fn a_new_death_can_found_a_new_rest_day() {
    let mut w = meadow(13242);
    let ids = w.found_party(4);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();

    w.meta.tick = TICKS_PER_HOUR * 6;
    let p0 = w.agents.iter().find(|a| a.id == ids[0]).unwrap().pos;
    let a1 = w.agents.iter_mut().find(|a| a.id == ids[1]).unwrap();
    a1.pos = p0.offset(1, 0, 0);
    a1.activity = Activity::Idle;
    hf_sim::systems::life::die(&mut w, ids[0], "old age".into());
    let died: Vec<_> = w
        .events
        .drain()
        .into_iter()
        .filter(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| (e.id, e.tick, e.kind))
        .collect();
    w.culture_log.extend(died);
    hf_sim::systems::culture::step(&mut w);
    hearth_evening_with(&mut w, cid, &[ids[1]]);
    let first = w
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .expect("a rest-day custom proposed at the hearth")
        .id;
    let first_origin = w.customs.iter().find(|c| c.id == first).unwrap().origin;

    // Force it to lapse quickly, as if its holders were gone.
    w.customs
        .iter_mut()
        .find(|c| c.id == first)
        .unwrap()
        .intensity = 0.05;
    w.meta.tick = TICKS_PER_DAY + TICKS_PER_HOUR * 6;
    hf_sim::systems::culture::step(&mut w);
    assert!(
        w.customs.iter().find(|c| c.id == first).unwrap().lapsed,
        "the first rest day lapsed"
    );

    // A different person's death, a new cause, founds a new one.
    w.meta.tick = TICKS_PER_DAY * 2 + TICKS_PER_HOUR * 6;
    let p1 = w.agents.iter().find(|a| a.id == ids[1]).unwrap().pos;
    let a2 = w.agents.iter_mut().find(|a| a.id == ids[2]).unwrap();
    a2.pos = p1.offset(1, 0, 0);
    a2.activity = Activity::Idle;
    hf_sim::systems::life::die(&mut w, ids[1], "an accident".into());
    let died: Vec<_> = w
        .events
        .drain()
        .into_iter()
        .filter(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| (e.id, e.tick, e.kind))
        .collect();
    w.culture_log.extend(died);
    w.meta.tick = TICKS_PER_DAY * 3 + TICKS_PER_HOUR * 6;
    hf_sim::systems::culture::step(&mut w);
    hearth_evening_with(&mut w, cid, &[ids[2]]);
    let second = w
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }) && c.id != first)
        .expect("a new rest-day custom formed from the new death");
    assert_ne!(
        second.origin, first_origin,
        "the new custom has a new cause"
    );
}

/// OST-171 (#86): two deaths on different days, both held by whoever sits at the hearth, each
/// make a rest-day proposal; once one is adopted the other is not brought up the next evening,
/// or the one after: a community keeps one rest day for its dead, not one for each death.
#[test]
fn two_deaths_before_the_hearth_found_one_rest_day() {
    let mut w = meadow(8601);
    let ids = w.found_party(5);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let mut log = Vec::new();
    for (k, dead) in [ids[0], ids[1]].into_iter().enumerate() {
        w.meta.tick = k as u64 * TICKS_PER_DAY + TICKS_PER_HOUR * 6;
        let at = w.agents.iter().find(|a| a.id == dead).unwrap().pos;
        for &friend in &ids[2..] {
            let a = w.agents.iter_mut().find(|a| a.id == friend).unwrap();
            a.pos = at.offset(1, 0, 0);
            a.activity = Activity::Idle;
        }
        hf_sim::systems::life::die(&mut w, dead, "a fever".into());
        log.extend(
            w.events
                .drain()
                .into_iter()
                .filter(|e| matches!(e.kind, EventKind::Died { .. }))
                .map(|e| (e.id, e.tick, e.kind)),
        );
    }
    w.culture_log.extend(log);
    // The next dawn takes both deaths into the hearth's proposals.
    w.meta.tick = TICKS_PER_DAY + TICKS_PER_HOUR * 6;
    hf_sim::systems::culture::step(&mut w);
    assert_eq!(
        w.communities
            .iter()
            .find(|c| c.id == cid)
            .unwrap()
            .proposals
            .iter()
            .filter(|p| matches!(p.kind, CustomKind::RestDay { .. }))
            .count(),
        2,
        "each death is a proposal"
    );
    let rest_days = |w: &hf_sim::World| {
        w.customs
            .iter()
            .filter(|c| c.community == cid && matches!(c.kind, CustomKind::RestDay { .. }))
            .count()
    };
    for evening in 0..4 {
        w.meta.tick = (2 + evening) * TICKS_PER_DAY + TICKS_PER_HOUR * 6;
        hearth_evening_with(&mut w, cid, &ids[2..]);
        assert_eq!(
            rest_days(&w),
            1,
            "evening {evening}: the community keeps one rest day for its dead"
        );
    }
    assert!(
        w.communities
            .iter()
            .find(|c| c.id == cid)
            .unwrap()
            .proposals
            .iter()
            .all(|p| !matches!(p.kind, CustomKind::RestDay { .. })),
        "the other death's proposal is dropped, not left to be brought up later"
    );
}

/// OST-507: a belief someone came to hold from what happened to them is told at the hearth to
/// whoever has not heard it from them this year, not every evening to the same circle.
#[test]
fn a_lived_belief_is_told_once_a_year_to_each_listener() {
    use hf_sim::events::EventKind;
    use hf_sim::mind::beliefs::Source;
    use hf_sim::mind::Activity;
    use hf_sim::past::Topic;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};

    let mut w = hf_sim::World::opening_world(61);
    let cid = w.communities[0].id;
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    if hf_sim::systems::culture::hearth_of(&w, cid).is_none() {
        w.place_structure(
            hf_sim::structures::StructureKind::Hearth,
            home,
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
    }
    let h = hf_sim::systems::culture::hearth_of(&w, cid).unwrap();
    for a in w.agents.iter_mut() {
        a.pos = hf_sim::ids::TilePos::new(h.x + 30, h.y + 30, h.z);
    }
    // Five sitters: the first lived through something; none holds a story or a tale.
    let seat = |w: &mut hf_sim::World, k: usize| {
        let a = &mut w.agents[k];
        a.community = Some(cid);
        a.band = None;
        a.pos = h.offset(1, 0, 0);
        a.activity = Activity::Idle;
        a.stories.clear();
        a.tales.clear();
        a.beliefs = Default::default();
        // Grown, so anyone here may tell (OST-511).
        a.born = -30 * TICKS_PER_YEAR as i64;
    };
    for k in 0..4 {
        seat(&mut w, k);
    }
    let teller = w.agents[0].id;
    w.agents[0].beliefs.hold(
        Topic::Fire,
        0.8,
        0.8,
        Source::Event(hf_sim::ids::EventId(1)),
        0,
    );
    let told = |w: &mut hf_sim::World, tick: u64| {
        w.meta.tick = tick;
        w.events.pending.clear();
        for k in 0..w.agents.len() {
            if w.agents[k].community == Some(cid) && w.agents[k].pos.dist(h) <= 2 {
                w.agents[k].activity = Activity::Idle;
            }
        }
        hf_sim::systems::culture::step(w);
        w.events
            .pending
            .iter()
            .filter(|e| {
                matches!(&e.kind, EventKind::HearthTale { teller: t, what, .. }
                    if *t == teller && what.starts_with("how they came to hold"))
            })
            .count()
    };
    let evening = |day: u64| day * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    let mut tellings = 0;
    for day in 1..=10 {
        if day == 6 {
            // A newcomer sits down.
            seat(&mut w, 4);
            assert_eq!(
                told(&mut w, evening(day)),
                1,
                "the newcomer hears it once more"
            );
            tellings += 1;
            continue;
        }
        tellings += told(&mut w, evening(day));
    }
    assert_eq!(tellings, 2, "once, and once more for the newcomer");
    // After a year it can be told again.
    let later = evening(10) + TICKS_PER_YEAR;
    assert_eq!(told(&mut w, later), 1, "a year on it can be told again");
}

/// OST-501: when a lived belief is told again for a newcomer, the telling names only the
/// newcomer as listening, not the whole circle that has already heard it this year.
#[test]
fn a_retold_lived_belief_names_only_those_who_had_not_heard_it() {
    use hf_sim::events::EventKind;
    use hf_sim::mind::beliefs::Source;
    use hf_sim::mind::Activity;
    use hf_sim::past::Topic;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};

    let mut w = hf_sim::World::opening_world(61);
    let cid = w.communities[0].id;
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    if hf_sim::systems::culture::hearth_of(&w, cid).is_none() {
        w.place_structure(
            hf_sim::structures::StructureKind::Hearth,
            home,
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
    }
    let h = hf_sim::systems::culture::hearth_of(&w, cid).unwrap();
    for a in w.agents.iter_mut() {
        a.pos = hf_sim::ids::TilePos::new(h.x + 30, h.y + 30, h.z);
    }
    let seat = |w: &mut hf_sim::World, k: usize| {
        let a = &mut w.agents[k];
        a.community = Some(cid);
        a.band = None;
        a.pos = h.offset(1, 0, 0);
        a.activity = Activity::Idle;
        a.stories.clear();
        a.tales.clear();
        a.beliefs = Default::default();
        a.born = -30 * TICKS_PER_YEAR as i64;
    };
    for k in 0..4 {
        seat(&mut w, k);
    }
    let teller = w.agents[0].id;
    w.agents[0].beliefs.hold(
        Topic::Fire,
        0.8,
        0.8,
        Source::Event(hf_sim::ids::EventId(1)),
        0,
    );
    let told = |w: &mut hf_sim::World, tick: u64| -> Vec<hf_sim::ids::AgentId> {
        w.meta.tick = tick;
        w.events.pending.clear();
        for k in 0..w.agents.len() {
            if w.agents[k].community == Some(cid) && w.agents[k].pos.dist(h) <= 2 {
                w.agents[k].activity = Activity::Idle;
            }
        }
        hf_sim::systems::culture::step(w);
        w.events
            .pending
            .iter()
            .find_map(|e| match &e.kind {
                EventKind::HearthTale {
                    teller: t,
                    what,
                    listeners,
                } if *t == teller && what.starts_with("how they came to hold") => {
                    Some(listeners.clone())
                }
                _ => None,
            })
            .unwrap_or_default()
    };
    let evening = |day: u64| day * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    assert_eq!(
        told(&mut w, evening(1)).len(),
        3,
        "the first evening names all three"
    );
    seat(&mut w, 4);
    let newcomer = w.agents[4].id;
    assert_eq!(
        told(&mut w, evening(2)),
        vec![newcomer],
        "a retelling names only the one who had not heard it"
    );
}

/// A person saved before the hearth record existed still loads, with it empty (OST-507).
#[test]
fn an_old_save_loads_without_the_hearth_record() {
    let w = hf_sim::World::opening_world(61);
    let mut v = serde_json::to_value(&w.agents[0]).expect("an agent serialises");
    assert!(v.as_object_mut().unwrap().remove("hearth_heard").is_some());
    let a: hf_sim::agents::Agent = serde_json::from_value(v).expect("an old agent still loads");
    assert!(a.hearth_heard.is_empty());
}

/// OST-171: a save from before hearth proposals loads with no open proposals and no proposer.
#[test]
fn an_old_save_loads_without_custom_proposals() {
    let mut w = hf_sim::World::opening_world(61);
    let cid = w.communities[0].id;
    w.communities[0].proposals.push(hf_sim::culture::Proposal {
        kind: CustomKind::StoreFood,
        origin: hf_sim::ids::EventId(9),
        origin_tick: 0,
        narrative: "We sow and cook more than we need.".into(),
        since: 0,
    });
    let mut cv = serde_json::to_value(&w.communities[0]).expect("a community serialises");
    assert!(cv.as_object_mut().unwrap().remove("proposals").is_some());
    let c: hf_sim::society::Community = serde_json::from_value(cv).expect("an old community loads");
    assert!(c.proposals.is_empty());

    let custom = staged_custom(cid, 0, CustomKind::StoreFood, Vec::new());
    let mut kv = serde_json::to_value(&custom).expect("a custom serialises");
    assert!(
        kv.as_object_mut().unwrap().remove("proposer").is_none(),
        "an absent proposer is not written"
    );
    let k: hf_sim::culture::Custom = serde_json::from_value(kv).expect("an old custom loads");
    assert_eq!(k.proposer, None);

    let ev = EventKind::CustomFormed {
        community: cid,
        custom: 0,
        label: "store food against hunger".into(),
        origin: hf_sim::ids::EventId(9),
        narrative: "n".into(),
        proposer: None,
        agreed: 0,
    };
    let mut evv = serde_json::to_value(&ev).expect("an event serialises");
    let inner = evv
        .get_mut("CustomFormed")
        .unwrap()
        .as_object_mut()
        .unwrap();
    assert!(inner.remove("proposer").is_none());
    assert!(inner.remove("agreed").is_some());
    let back: EventKind = serde_json::from_value(evv).expect("an old event loads");
    assert!(matches!(
        back,
        EventKind::CustomFormed {
            proposer: None,
            agreed: 0,
            ..
        }
    ));
}

/// OST-546: a teller who holds what a dead member of the valley was known for tells it at the
/// hearth to those who do not, and they come to hold it.
#[test]
fn the_hearth_remembers_its_own_dead() {
    use hf_sim::events::EventKind;
    use hf_sim::mind::Activity;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};

    let mut w = hf_sim::World::opening_world(61);
    let cid = w.communities[0].id;
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    if hf_sim::systems::culture::hearth_of(&w, cid).is_none() {
        w.place_structure(
            hf_sim::structures::StructureKind::Hearth,
            home,
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
    }
    let h = hf_sim::systems::culture::hearth_of(&w, cid).unwrap();
    for a in w.agents.iter_mut() {
        a.pos = hf_sim::ids::TilePos::new(h.x + 30, h.y + 30, h.z);
    }
    for k in 0..3 {
        let a = &mut w.agents[k];
        a.community = Some(cid);
        a.band = None;
        a.pos = h.offset(1, 0, 0);
        a.activity = Activity::Idle;
        a.stories.clear();
        a.tales.clear();
        a.beliefs = Default::default();
        a.born = -30 * TICKS_PER_YEAR as i64;
        a.repute.clear();
    }
    // The fourth is dead, of the same community, and far from the fire.
    let (dead, dead_name) = {
        let d = &mut w.agents[3];
        d.community = Some(cid);
        d.alive = false;
        (d.id, d.name.clone())
    };
    let teller = w.agents[0].id;
    w.agents[0].repute.push((dead, 0, 0.8, 0));
    let evening = |day: u64| day * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    let told = |w: &mut hf_sim::World, tick: u64| -> usize {
        w.meta.tick = tick;
        w.events.pending.clear();
        for k in 0..3 {
            w.agents[k].activity = Activity::Idle;
        }
        hf_sim::systems::culture::step(w);
        w.events
            .pending
            .iter()
            .filter(|e| {
                matches!(&e.kind, EventKind::HearthTale { teller: t, what, .. }
                    if *t == teller && what.starts_with(&format!("how {dead_name} ")))
            })
            .count()
    };
    assert_eq!(told(&mut w, evening(1)), 1, "the teller tells it");
    for k in 1..3 {
        assert!(
            w.agents[k].repute.iter().any(|x| x.0 == dead && x.1 == 0),
            "listener {k} comes to hold it"
        );
    }
    // Everyone holds it now: it is not told again.
    assert_eq!(told(&mut w, evening(2)), 0, "nobody lacks it");
    // A newcomer who lacks it: the same teller waits out twenty days before telling it again.
    w.agents[1].repute.clear();
    assert_eq!(
        told(&mut w, evening(3)),
        0,
        "the same teller does not repeat it within twenty days"
    );
}

/// A hearth with `n` grown members of the first community sitting at it, everyone else far
/// away, no tale or story to tell and nobody's opinion of anyone. The community's custom of
/// gathering there is staged, held by those sitting, so the first evening forms no new custom for
/// the whole community. Returns the world, the community and the hearth.
fn hearth_circle(n: usize) -> (hf_sim::World, hf_sim::ids::CommunityId, TilePos) {
    use hf_sim::time::TICKS_PER_YEAR;
    let mut w = hf_sim::World::opening_world(61);
    w.culture_log.clear();
    w.customs.clear();
    let cid = w.communities[0].id;
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    if hf_sim::systems::culture::hearth_of(&w, cid).is_none() {
        w.place_structure(
            hf_sim::structures::StructureKind::Hearth,
            home,
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
    }
    let h = hf_sim::systems::culture::hearth_of(&w, cid).unwrap();
    for a in w.agents.iter_mut() {
        a.pos = TilePos::new(h.x + 30, h.y + 30, h.z);
    }
    for k in 0..n {
        let id = w.agents[k].id;
        let a = &mut w.agents[k];
        a.community = Some(cid);
        a.band = None;
        a.alive = true;
        a.pos = h.offset(1, 0, 0);
        a.activity = Activity::Idle;
        a.stories.clear();
        a.tales.clear();
        a.beliefs = Default::default();
        a.relationships.clear();
        a.born = -30 * TICKS_PER_YEAR as i64;
        let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        if !c.members.contains(&id) {
            c.members.push(id);
        }
    }
    let sitters: Vec<hf_sim::ids::AgentId> = w.agents[..n].iter().map(|a| a.id).collect();
    w.customs
        .push(staged_custom(cid, 0, CustomKind::HearthNight, sitters));
    (w, cid, h)
}

fn staged_custom(
    cid: hf_sim::ids::CommunityId,
    id: u32,
    kind: CustomKind,
    adopted_by: Vec<hf_sim::ids::AgentId>,
) -> hf_sim::culture::Custom {
    hf_sim::culture::Custom {
        id: hf_sim::culture::CustomId(id),
        community: cid,
        kind,
        origin: hf_sim::ids::EventId(0),
        origin_tick: 0,
        narrative: "We sow and cook more than we need.".into(),
        intensity: 0.9,
        adopted_by,
        heard_not_taken: Vec::new(),
        formed: 0,
        lapsed: false,
        version: 1,
        proposer: None,
    }
}

/// OST-536: a custom held by one person is taken up at the hearth by the listeners who think
/// well of the one telling it, and not by the one who does not.
#[test]
fn a_custom_spreads_through_trusted_tellers() {
    let (mut w, cid, _) = hearth_circle(4);
    let ids: Vec<hf_sim::ids::AgentId> = w.agents[..4].iter().map(|a| a.id).collect();
    let teller = ids[0];
    w.customs
        .push(staged_custom(cid, 1, CustomKind::StoreFood, vec![teller]));
    w.agents[1].relate(teller, 0.5, 0.5, 0);
    w.agents[2].relate(teller, 0.4, 0.5, 0);
    w.agents[3].relate(teller, -0.3, 0.5, 0);
    w.meta.tick = TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    w.events.pending.clear();
    hf_sim::systems::culture::step(&mut w);
    let c = w
        .customs
        .iter()
        .find(|c| c.kind == CustomKind::StoreFood)
        .unwrap();
    assert!(
        c.adopted_by.contains(&ids[1]) && c.adopted_by.contains(&ids[2]),
        "the two who think well of the teller take it up: {:?}",
        c.adopted_by
    );
    assert!(
        !c.adopted_by.contains(&ids[3]),
        "the one who does not, does not"
    );
    assert!(
        c.heard_not_taken.iter().any(|x| x.0 == ids[3]),
        "they heard it and did not take it up"
    );
    let adopted = w
        .events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::CustomAdopted { .. }))
        .count();
    assert_eq!(adopted, 2, "two adoptions recorded");
}

/// Four units of ale on the ground at the community's home.
fn ale_at_home(w: &mut hf_sim::World, cid: hf_sim::ids::CommunityId) {
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    w.create_lone_item(
        hf_sim::items::ItemKind::Ale,
        4,
        hf_sim::items::ItemPlace::Ground(home),
        0.6,
        "stores",
    );
}

/// The half hour of an evening at the hearth, with the events of it cleared first.
fn the_evening(w: &mut hf_sim::World) {
    w.meta.tick = TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    w.events.pending.clear();
    hf_sim::systems::culture::step(w);
}

/// Who drank together in the events since the last clear, if anyone did.
fn drank_together(w: &hf_sim::World) -> Option<Vec<hf_sim::ids::AgentId>> {
    w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::DrankTogether { drinkers, .. } => Some(drinkers.clone()),
        _ => None,
    })
}

/// #1700: two grown people within two tiles of a finished hearth with ale to share. The second
/// is `variant`ed (put behind a wall, sent off, and so on) before the evening.
fn drink_with(variant: impl Fn(&mut hf_sim::World, TilePos)) -> Option<Vec<hf_sim::ids::AgentId>> {
    let (mut w, cid, h) = hearth_circle(2);
    ale_at_home(&mut w, cid);
    variant(&mut w, h);
    the_evening(&mut w);
    drank_together(&w)
}

#[test]
fn a_wall_between_a_person_and_the_hearth_keeps_them_out_of_its_circle() {
    use hf_sim::world::{Material, Tile};
    // Both in the open: the two share the ale.
    let open = drink_with(|w, h| w.agents[1].pos = h.offset(-2, 0, 0));
    assert_eq!(open.map(|d| d.len()), Some(2), "open ground, two tiles");
    // The same places with granite between the second and the fire: one alone does not drink.
    let walled = drink_with(|w, h| {
        w.agents[1].pos = h.offset(-2, 0, 0);
        w.grid
            .set(h.offset(-1, 0, 0), Tile::solid(Material::GRANITE));
        w.rebuild_caches();
    });
    assert!(
        walled.is_none(),
        "drank together through a wall: {walled:?}"
    );
}

#[test]
fn someone_walking_away_or_in_a_tantrum_or_dazed_is_not_at_the_circle() {
    use hf_sim::mind::Stay;
    for what in ["walking away", "in a tantrum", "dazed"] {
        let drank = drink_with(|w, h| {
            w.agents[1].pos = h.offset(-1, 0, 0);
            w.agents[1].activity = match what {
                "walking away" => Activity::Going {
                    to: h.offset(20, 0, 0),
                    then: Box::new(Activity::Idle),
                },
                "in a tantrum" => Activity::Smashing {
                    at: h.offset(1, 1, 0),
                    over: w.agents[0].id,
                },
                _ => Activity::Staying {
                    ticks_left: 30,
                    why: Stay::Dazed,
                },
            };
        });
        assert!(
            drank.is_none(),
            "{what}, yet drank with the circle: {drank:?}"
        );
    }
    // Heading for the hearth itself still counts, as does standing about by it.
    let arriving = drink_with(|w, h| {
        w.agents[1].pos = h.offset(-1, 0, 0);
        w.agents[1].activity = Activity::Going {
            to: h.offset(-1, 0, 0),
            then: Box::new(Activity::Idle),
        };
    });
    assert_eq!(arriving.map(|d| d.len()), Some(2), "arriving at the hearth");
}

#[test]
fn someone_with_no_hearing_shares_the_drink_but_is_told_nothing() {
    use hf_sim::body::{Part, PartState};
    for deaf in [false, true] {
        let (mut w, cid, _) = hearth_circle(2);
        let (teller, listener) = (w.agents[0].id, w.agents[1].id);
        w.customs
            .push(staged_custom(cid, 1, CustomKind::StoreFood, vec![teller]));
        w.agents[1].relate(teller, 0.5, 0.5, 0);
        if deaf {
            for ear in [Part::EAR_L, Part::EAR_R] {
                w.agents[1].body.parts.insert(ear, PartState::Lost);
            }
        }
        ale_at_home(&mut w, cid);
        the_evening(&mut w);
        assert_eq!(
            drank_together(&w).map(|d| d.len()),
            Some(2),
            "the drink is shared (deaf: {deaf})"
        );
        let c = w
            .customs
            .iter()
            .find(|c| c.kind == CustomKind::StoreFood)
            .unwrap();
        if deaf {
            assert!(
                !c.adopted_by.contains(&listener)
                    && c.heard_not_taken.iter().all(|x| x.0 != listener),
                "a custom was told to one who cannot hear"
            );
        } else {
            assert!(
                c.adopted_by.contains(&listener),
                "the one who hears, and thinks well of the teller, takes it up"
            );
        }
    }
}

/// OST-536: a newcomer who knows everyone well but never sits at the hearth takes up no custom.
#[test]
fn nobody_adopts_without_hearing_it() {
    use hf_sim::time::TICKS_PER_YEAR;
    let (mut w, cid, h) = hearth_circle(4);
    let ids: Vec<hf_sim::ids::AgentId> = w.agents[..4].iter().map(|a| a.id).collect();
    w.customs
        .push(staged_custom(cid, 1, CustomKind::StoreFood, ids.clone()));
    // The newcomer: grown, a member, well known to and fond of everyone, far from the fire.
    let newcomer = w.agents[4].id;
    {
        let a = &mut w.agents[4];
        a.community = Some(cid);
        a.band = None;
        a.alive = true;
        a.born = -30 * TICKS_PER_YEAR as i64;
        a.pos = TilePos::new(h.x + 30, h.y + 30, h.z);
        a.relationships.clear();
        for &o in &ids {
            a.relate(o, 0.6, 0.8, 0);
        }
    }
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .members
        .push(newcomer);
    for day in 1..=30u64 {
        for hour in [6, 18, 19, 20] {
            w.meta.tick = day * TICKS_PER_DAY
                + hour * TICKS_PER_HOUR
                + if hour == 6 { 0 } else { TICKS_PER_HOUR / 2 };
            for k in 0..4 {
                w.agents[k].activity = Activity::Idle;
            }
            hf_sim::systems::culture::step(&mut w);
        }
    }
    for c in w.customs.iter().filter(|c| c.community == cid) {
        assert!(
            !c.adopted_by.contains(&newcomer),
            "the newcomer took up {:?} without hearing it",
            c.kind
        );
    }
}

/// OST-171 (#86): a death seen by one member is only a proposal at dawn; at the next hearth
/// evening that member proposes it, and the sitters who think well of them take it up.
#[test]
fn a_custom_starts_with_the_one_who_saw_it() {
    let (mut w, cid, h) = hearth_circle(5);
    let ids: Vec<hf_sim::ids::AgentId> = w.agents[..5].iter().map(|a| a.id).collect();
    let far = TilePos::new(h.x + 30, h.y + 30, h.z);
    for &id in &ids[1..4] {
        w.agents.iter_mut().find(|a| a.id == id).unwrap().pos = far;
    }
    let witness_pos = w.agents[0].pos;
    {
        let dead = w.agents.iter_mut().find(|a| a.id == ids[4]).unwrap();
        dead.pos = witness_pos.offset(1, 0, 0);
        dead.activity = Activity::Idle;
    }
    w.meta.tick = TICKS_PER_DAY + 8 * TICKS_PER_HOUR;
    hf_sim::systems::life::die(&mut w, ids[4], "old age".into());
    let died_event = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { agent, .. } if agent == ids[4]))
        .map(|e| e.id)
        .expect("death recorded");
    assert!(w.agents[0].accounts.iter().any(|x| x.death == died_event));
    for k in 1..4 {
        assert!(
            !w.agents[k].accounts.iter().any(|x| x.death == died_event)
                && !w.agents[k]
                    .memories
                    .long
                    .iter()
                    .any(|m| m.origins.contains(&died_event)),
            "member {k} neither saw nor was told of the death"
        );
    }

    let died: Vec<_> = w
        .events
        .drain()
        .into_iter()
        .filter(|e| e.id == died_event)
        .map(|e| (e.id, e.tick, e.kind))
        .collect();
    w.culture_log.extend(died);
    w.meta.tick = TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    hf_sim::systems::culture::step(&mut w);
    assert!(
        w.customs
            .iter()
            .all(|c| !matches!(c.kind, CustomKind::RestDay { .. })),
        "dawn forms no automatic rest day"
    );
    assert_eq!(
        w.communities
            .iter()
            .find(|c| c.id == cid)
            .unwrap()
            .proposals
            .len(),
        1,
        "the death is noted as an open proposal"
    );

    let teller = ids[0];
    w.agents[1].relate(teller, 0.5, 0.5, 0);
    w.agents[2].relate(teller, 0.4, 0.5, 0);
    w.agents[3].relate(teller, -0.3, 0.5, 0);
    for k in 0..4 {
        let a = &mut w.agents[k];
        a.pos = h.offset(1, 0, 0);
        a.activity = Activity::Idle;
    }
    w.meta.tick = TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    w.events.pending.clear();
    hf_sim::systems::culture::step(&mut w);

    let formed: Vec<_> = w
        .events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::CustomFormed {
                proposer,
                label,
                origin,
                ..
            } if label.starts_with("rest on day") => Some((*proposer, *origin)),
            _ => None,
        })
        .collect();
    assert_eq!(
        formed,
        vec![(Some(teller), died_event)],
        "one CustomFormed naming the witness as proposer"
    );
    let custom = w
        .customs
        .iter()
        .find(|c| matches!(c.kind, CustomKind::RestDay { .. }))
        .unwrap();
    assert_eq!(custom.proposer, Some(teller));
    assert!(custom.adopted_by.contains(&ids[0]));
    assert!(custom.adopted_by.contains(&ids[1]));
    assert!(custom.adopted_by.contains(&ids[2]));
    assert!(
        !custom.adopted_by.contains(&ids[3]),
        "the sitter who thinks ill of the proposer does not take it up"
    );
    assert!(w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .proposals
        .is_empty());
}

/// OST-171 (#86): a death away from the valley that nobody holds an account or memory of notes
/// a proposal at dawn, but forms no rest-day custom over thirty days of hearth evenings.
#[test]
fn a_death_nobody_saw_makes_no_custom() {
    let (mut w, cid, h) = hearth_circle(4);
    let ids: Vec<hf_sim::ids::AgentId> = w.agents[..5].iter().map(|a| a.id).collect();
    {
        let dead = w.agents.iter_mut().find(|a| a.id == ids[4]).unwrap();
        dead.community = Some(cid);
        dead.pos = TilePos::new(h.x + 30, h.y + 30, h.z);
    }
    w.meta.tick = TICKS_PER_DAY + 8 * TICKS_PER_HOUR;
    hf_sim::systems::life::die_away(&mut w, ids[4], "lost on the road".into());
    let died_event = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::Died { agent, .. } if agent == ids[4]))
        .map(|e| e.id)
        .expect("death recorded");
    assert!(
        w.agents
            .iter()
            .all(|a| !a.accounts.iter().any(|x| x.death == died_event)
                && !a.memories.short.iter().any(|r| r.event == Some(died_event))
                && !a
                    .memories
                    .long
                    .iter()
                    .any(|m| m.origins.contains(&died_event))),
        "nobody holds the off-map death"
    );
    let died: Vec<_> = w
        .events
        .drain()
        .into_iter()
        .filter(|e| e.id == died_event)
        .map(|e| (e.id, e.tick, e.kind))
        .collect();
    w.culture_log.extend(died);

    let mut custom_formed = 0;
    for day in 1..=31u64 {
        w.meta.tick = day * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        hf_sim::systems::culture::step(&mut w);
        if day == 1 {
            assert_eq!(
                w.communities
                    .iter()
                    .find(|c| c.id == cid)
                    .unwrap()
                    .proposals
                    .len(),
                1,
                "dawn notes the unseen death as a proposal"
            );
        }
        for k in 0..4 {
            let a = &mut w.agents[k];
            a.pos = h.offset(1, 0, 0);
            a.activity = Activity::Idle;
        }
        w.meta.tick = day * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
        hf_sim::systems::culture::step(&mut w);
        custom_formed += w
            .events
            .drain()
            .into_iter()
            .filter(|e| matches!(e.kind, EventKind::CustomFormed { .. }))
            .count();
    }
    assert_eq!(
        custom_formed, 0,
        "an unseen death forms no custom in 30 days"
    );
    assert!(w
        .customs
        .iter()
        .all(|c| !matches!(c.kind, CustomKind::RestDay { .. })));
    assert!(
        w.communities
            .iter()
            .find(|c| c.id == cid)
            .unwrap()
            .proposals
            .is_empty(),
        "the unheld proposal expired"
    );
}

/// OST-171: a proposal whose only witness never sits at the hearth expires after thirty days.
#[test]
fn a_proposal_nobody_brings_to_the_hearth_expires() {
    let (mut w, cid, h) = hearth_circle(4);
    let ids: Vec<hf_sim::ids::AgentId> = w.agents[..5].iter().map(|a| a.id).collect();
    let far = TilePos::new(h.x + 30, h.y + 30, h.z);
    for &id in &ids[1..4] {
        w.agents.iter_mut().find(|a| a.id == id).unwrap().pos = far;
    }
    let witness_pos = w.agents[0].pos;
    {
        let dead = w.agents.iter_mut().find(|a| a.id == ids[4]).unwrap();
        dead.community = Some(cid);
        dead.pos = witness_pos.offset(1, 0, 0);
        dead.activity = Activity::Idle;
    }
    w.meta.tick = TICKS_PER_DAY + 8 * TICKS_PER_HOUR;
    hf_sim::systems::life::die(&mut w, ids[4], "old age".into());
    let died: Vec<_> = w
        .events
        .drain()
        .into_iter()
        .filter(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| (e.id, e.tick, e.kind))
        .collect();
    assert!(w.agents[0].accounts.iter().any(|x| x.death == died[0].0));
    w.culture_log.extend(died);

    for day in 1..=31u64 {
        w.meta.tick = day * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        hf_sim::systems::culture::step(&mut w);
        if day == 1 {
            assert_eq!(
                w.communities
                    .iter()
                    .find(|c| c.id == cid)
                    .unwrap()
                    .proposals
                    .len(),
                1,
                "dawn notes the witnessed death as a proposal"
            );
        }
        for k in 1..4 {
            let a = &mut w.agents[k];
            a.pos = h.offset(1, 0, 0);
            a.activity = Activity::Idle;
        }
        w.agents[0].pos = far;
        w.meta.tick = day * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
        hf_sim::systems::culture::step(&mut w);
    }
    assert!(w
        .customs
        .iter()
        .all(|c| !matches!(c.kind, CustomKind::RestDay { .. })));
    assert!(w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .proposals
        .is_empty());
}

/// OST-171: a holder with only the event in their memory's origins (no account) may propose,
/// and among holders sitting at the hearth the highest `talk_weight` speaks.
#[test]
fn the_heaviest_talker_holding_the_memory_proposes() {
    use hf_sim::mind::{MemKind, Subject, Trait};
    let (mut w, cid, _) = hearth_circle(4);
    let ids: Vec<hf_sim::ids::AgentId> = w.agents[..4].iter().map(|a| a.id).collect();
    let origin = hf_sim::ids::EventId(4242);
    for k in 0..2 {
        let a = &mut w.agents[k];
        a.dispositions = None;
        a.memories.long.push(hf_sim::mind::Memory {
            kind: MemKind::Hardship,
            subject: Subject::None,
            valence: -0.5,
            strength: 0.8,
            formed: 0,
            reinforced: 0,
            last: 0,
            origins: vec![origin],
        });
    }
    w.agents[0].traits.list = vec![Trait::Solitary];
    w.agents[1].traits.list = vec![Trait::Sociable];
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .proposals
        .push(hf_sim::culture::Proposal {
            kind: CustomKind::StoreFood,
            origin,
            origin_tick: 0,
            narrative: "We sow and cook more than we need.".into(),
            since: 0,
        });
    w.meta.tick = TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    w.events.pending.clear();
    hf_sim::systems::culture::step(&mut w);
    let custom = w
        .customs
        .iter()
        .find(|c| c.kind == CustomKind::StoreFood)
        .expect("the memory holder proposed it");
    assert_eq!(custom.proposer, Some(ids[1]), "the sociable holder speaks");
}

/// OST-171: when a ninth proposal evicts the oldest past `PROPOSALS_KEPT`, the next dawn does
/// not re-enqueue the evicted event from the thirty-day culture log.
#[test]
fn evicted_proposal_does_not_reenter_next_dawn() {
    let (mut w, cid, _) = hearth_circle(4);
    let dead = w.agents[4].id;
    w.agents[4].community = Some(cid);
    for day in 1..=5u64 {
        for k in 0..2u64 {
            let idx = (day - 1) * 2 + k;
            if idx >= 9 {
                break;
            }
            let eid = hf_sim::ids::EventId(100 + idx as u32);
            let etick = (day - 1) * TICKS_PER_DAY + 8 * TICKS_PER_HOUR + k * TICKS_PER_HOUR;
            w.culture_log.push((
                eid,
                etick,
                EventKind::Died {
                    agent: dead,
                    cause: "old age".into(),
                },
            ));
        }
        w.meta.tick = day * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
        hf_sim::systems::culture::step(&mut w);
    }
    {
        let com = w.communities.iter().find(|c| c.id == cid).unwrap();
        assert_eq!(
            com.proposals.len(),
            8,
            "the ninth proposal evicts the first"
        );
        assert!(!com
            .proposals
            .iter()
            .any(|p| p.origin == hf_sim::ids::EventId(100)));
        assert_eq!(com.dropped_proposals.len(), 1);
    }

    w.meta.tick = 6 * TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    hf_sim::systems::culture::step(&mut w);
    let com = w.communities.iter().find(|c| c.id == cid).unwrap();
    let origins: Vec<u32> = com.proposals.iter().map(|p| p.origin.0).collect();
    assert_eq!(origins, (101..=108).collect::<Vec<_>>());
    assert_eq!(
        com.dropped_proposals.len(),
        1,
        "the evicted proposal did not re-enter and churn further evictions"
    );
    assert_eq!(com.dropped_proposals[0].0, hf_sim::ids::EventId(100));
}

/// OST-171: a nine-year-old who alone saw a death does not institute a custom; once an adult
/// holds the account, the adult proposes it at the hearth.
#[test]
fn a_child_witness_tells_an_adult_rather_than_proposing_alone() {
    use hf_sim::time::TICKS_PER_YEAR;
    let (mut w, cid, h) = hearth_circle(4);
    let ids: Vec<hf_sim::ids::AgentId> = w.agents[..4].iter().map(|a| a.id).collect();
    w.meta.tick = TICKS_PER_DAY + 8 * TICKS_PER_HOUR;
    w.agents[0].born = w.meta.tick as i64 - 9 * TICKS_PER_YEAR as i64;
    let far = TilePos::new(h.x + 30, h.y + 30, h.z);
    w.agents[1].pos = far;
    w.agents[2].pos = far;
    let witness_pos = w.agents[0].pos;
    {
        let dead = &mut w.agents[3];
        dead.pos = witness_pos.offset(1, 0, 0);
        dead.activity = Activity::Idle;
    }
    hf_sim::systems::life::die(&mut w, ids[3], "old age".into());
    let died: Vec<_> = w
        .events
        .drain()
        .into_iter()
        .filter(|e| matches!(e.kind, EventKind::Died { .. }))
        .map(|e| (e.id, e.tick, e.kind))
        .collect();
    let (died_id, _, _) = died[0].clone();
    assert!(
        w.agents[0].accounts.is_empty(),
        "accounts::witnessed records grown witnesses only"
    );
    w.agents[0].accounts.push(hf_sim::accounts::Account {
        death: died_id,
        of: Some(ids[3]),
        at: witness_pos,
        said: hf_sim::accounts::Said::Age,
        teller: None,
        how: hf_sim::accounts::How::Saw,
        heard: w.meta.tick,
    });
    w.culture_log.extend(died);
    w.meta.tick = TICKS_PER_DAY + 6 * TICKS_PER_HOUR;
    hf_sim::systems::culture::step(&mut w);
    assert_eq!(
        w.communities
            .iter()
            .find(|c| c.id == cid)
            .unwrap()
            .proposals
            .len(),
        1
    );

    for k in 0..3 {
        w.agents[k].pos = h.offset(1, 0, 0);
        w.agents[k].activity = Activity::Idle;
    }
    w.meta.tick = TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    w.events.pending.clear();
    hf_sim::systems::culture::step(&mut w);
    assert!(
        !w.events
            .pending
            .iter()
            .any(|e| matches!(e.kind, EventKind::CustomFormed { .. })),
        "a child holding the death does not propose a custom alone"
    );

    let account = w.agents[0].accounts[0].clone();
    w.agents[1].accounts.push(account);
    w.meta.tick = 2 * TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    w.events.pending.clear();
    hf_sim::systems::culture::step(&mut w);
    assert!(
        w.events.pending.iter().any(|e| matches!(
            &e.kind,
            EventKind::CustomFormed { proposer: Some(p), .. } if *p == ids[1]
        )),
        "the adult told of the death proposes it"
    );
}

/// OST-171: at most one hearth-proposed custom forms in a community in one evening.
#[test]
fn at_most_one_hearth_custom_per_evening() {
    use hf_sim::mind::{MemKind, Subject};
    let (mut w, cid, h) = hearth_circle(4);
    for k in 0..4 {
        w.agents[k].pos = h.offset(1, 0, 0);
        w.agents[k].activity = Activity::Idle;
    }
    w.agents[0].memories.long.push(hf_sim::mind::Memory {
        kind: MemKind::Hardship,
        subject: Subject::None,
        valence: -0.5,
        strength: 0.8,
        formed: 0,
        reinforced: 0,
        last: 0,
        origins: vec![hf_sim::ids::EventId(501), hf_sim::ids::EventId(502)],
    });
    {
        let com = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        com.proposals.push(hf_sim::culture::Proposal {
            kind: CustomKind::StoreFood,
            origin: hf_sim::ids::EventId(501),
            origin_tick: 0,
            narrative: "We sow and cook more than we need.".into(),
            since: 0,
        });
        com.proposals.push(hf_sim::culture::Proposal {
            kind: CustomKind::FoodTaboo(hf_sim::items::ItemKind::Berries),
            origin: hf_sim::ids::EventId(502),
            origin_tick: 0,
            narrative: "We do not eat berries.".into(),
            since: 0,
        });
    }
    w.meta.tick = TICKS_PER_DAY + 19 * TICKS_PER_HOUR + TICKS_PER_HOUR / 2;
    w.events.pending.clear();
    hf_sim::systems::culture::step(&mut w);
    let formed = w
        .events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::CustomFormed { .. }))
        .count();
    assert_eq!(formed, 1, "only one custom is proposed in one evening");
    assert_eq!(
        w.communities
            .iter()
            .find(|c| c.id == cid)
            .unwrap()
            .proposals
            .len(),
        1,
        "the second proposal waits for another evening"
    );
}
