//! #297 ask 7: the revered dead's things become relics, kept at the shrine; a relic carried off
//! is felt as a loss by believers; in hard times believers whose food is secured go to the
//! shrine to pray.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, CommunityId, EventId, ItemId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::mind::feelings::FeelingKind;
use hf_sim::mind::ThoughtKind;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// A party of `n` by (30, 30), all heeding the signs, with a shrine twenty tiles off.
fn territory(seed: u64, n: usize) -> (World, Vec<AgentId>, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    for (k, id) in ids.iter().enumerate() {
        let i = idx(&w, *id);
        w.agents[i].pos = w.grid.surface(30 + k as i32, 30);
        w.agents[i].activity = hf_sim::mind::activity::Activity::Idle;
        w.agents[i].needs.hunger = 1.0;
        w.agents[i]
            .beliefs
            .hold(Topic::DeitySigns, 0.6, 0.6, Source::Culture(0), 0);
    }
    // Ten days of meals: one short of food does not leave for the shrine (#415).
    let home = w.communities[0].home;
    w.drop_item(
        hf_sim::items::ItemKind::Meal,
        (n * 30) as u32,
        home.offset(3, 3, 0),
    );
    let cid = w.communities[0].id;
    let at = w.grid.surface(30, 50);
    w.place_structure(StructureKind::Shrine, at, Material::WOOD, false);
    w.faith.shrines.push(hf_sim::shrines::ShrineSite {
        community: cid,
        pos: at,
        since: 0,
    });
    assert_eq!(hf_sim::shrines::of(&w, cid), Some(at));
    w.meta.tick = w.meta.epoch + 3 * TICKS_PER_DAY;
    w.events.drain();
    (w, ids, at)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A named tool in `who`'s hand.
fn give_tool(w: &mut World, who: AgentId) -> ItemId {
    let id = w.create_item(ItemKind::Hammer, 1, ItemPlace::Held(who), 0.9, "scenario");
    let i = idx(w, who);
    hf_sim::legend::take_up(w, i, id);
    id
}

/// `who` dies; the tick's events flushed, then the dead's things go to kin and relics are made.
fn dies(w: &mut World, who: AgentId) {
    hf_sim::systems::life::die(w, who, "old age".into());
    w.last_events = w.events.drain();
    hf_sim::legend::step(w);
    hf_sim::relics::step(w);
}

#[test]
fn the_keepers_tool_becomes_a_relic_kept_at_the_shrine_and_its_theft_is_felt() {
    let (mut w, ids, shrine) = territory(2971, 6);
    let cid = w.communities[0].id;
    w.faith.keepers.push(hf_sim::keepers::Keeper {
        community: cid,
        agent: ids[0],
        since: 0,
        challenged: 0,
    });
    let tool = give_tool(&mut w, ids[0]);
    dies(&mut w, ids[0]);
    let made = w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::RelicMade { of, why, .. } => Some((*of, why.clone())),
        _ => None,
    });
    assert_eq!(
        made,
        Some((ids[0], "keeper of the observances".to_string()))
    );
    assert!(hf_sim::relics::is_relic(&w, tool));
    // Out of use, set down by the shrine: nobody holds it.
    let it = w.items.iter().find(|it| it.id == tool).unwrap();
    assert!(matches!(it.place, ItemPlace::Ground(p) if p.dist(shrine) <= 1));
    assert!(w.agents.iter().all(|a| a.tool != Some(tool)));
    assert_eq!(
        hf_sim::relics::place_of(&w, cid).map(|p| p.0.dist(shrine) <= 1),
        Some(true)
    );

    // One of them picks it up and leaves the territory with it.
    w.last_events.clear();
    w.events.drain();
    w.meta.tick += 1;
    w.items.iter_mut().find(|it| it.id == tool).unwrap().place = ItemPlace::Carried(ids[1]);
    hf_sim::relics::step(&mut w);
    assert!(hf_sim::relics::is_relic(&w, tool), "carried is not lost");
    let before = w.agents[idx(&w, ids[2])].opinion_of(ids[1]);
    let thief = idx(&w, ids[1]);
    hf_sim::systems::society::leave_territory(&mut w, thief);
    w.meta.tick += 1;
    hf_sim::relics::step(&mut w);
    let lost = w.events.pending.iter().find_map(|e| match &e.kind {
        EventKind::RelicLost { why, by, .. } => Some((why.clone(), *by)),
        _ => None,
    });
    assert_eq!(
        lost,
        Some((
            format!("it was carried away from {}", w.land()),
            Some(ids[1])
        ))
    );
    assert!(!hf_sim::relics::is_relic(&w, tool));
    let k = idx(&w, ids[2]);
    assert!(w.agents[k].thoughts.has(ThoughtKind::RelicLost));
    assert!(w.agents[k].opinion_of(ids[1]) < before);
}

#[test]
fn only_the_revered_leave_relics_and_a_move_takes_them_along() {
    let (mut w, ids, _) = territory(2972, 6);
    // Two warnings of theirs borne out and none belied: revered.
    w.faith.record.push((ids[1], 2, 0));
    // As many belied as borne out: not.
    w.faith.record.push((ids[2], 2, 2));
    let t1 = give_tool(&mut w, ids[1]);
    let t2 = give_tool(&mut w, ids[2]);
    let t3 = give_tool(&mut w, ids[3]);
    dies(&mut w, ids[1]);
    assert!(hf_sim::relics::is_relic(&w, t1));
    w.last_events.clear();
    w.events.drain();
    dies(&mut w, ids[2]);
    w.last_events.clear();
    dies(&mut w, ids[3]);
    assert!(!hf_sim::relics::is_relic(&w, t2));
    assert!(!hf_sim::relics::is_relic(&w, t3));
    assert_eq!(w.faith.relics.len(), 1);
    // The community moves camp: they take the relic with them, as anyone would.
    w.last_events.clear();
    w.events.drain();
    let new_home = w.grid.surface(30, 3);
    w.communities[0].home = new_home;
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 43;
    hf_sim::relics::step(&mut w);
    assert!(hf_sim::relics::is_relic(&w, t1), "not lost");
    let it = w.items.iter().find(|it| it.id == t1).unwrap();
    assert!(matches!(it.place, ItemPlace::Ground(p) if p.dist(new_home) <= 1));
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::RelicLost { .. })));
}

/// Each daylight hour of `days` days, at the pilgrims' minute, until `f` says to stop.
fn hours(w: &mut World, days: u64, mut f: impl FnMut(&mut World) -> bool) {
    let start = w.meta.tick / TICKS_PER_DAY + 1;
    for d in start..start + days {
        for h in 8..=16 {
            w.meta.tick = d * TICKS_PER_DAY + h * TICKS_PER_HOUR + 29;
            hf_sim::pilgrimage::step(w);
            if f(w) {
                return;
            }
        }
    }
}

#[test]
fn in_grief_a_believer_goes_to_the_shrine_and_is_eased_but_not_while_hungry() {
    let (mut w, ids, shrine) = territory(2973, 6);
    let tick = w.meta.tick;
    for &id in &ids[1..3] {
        let i = idx(&w, id);
        w.agents[i]
            .feelings
            .feel(FeelingKind::Grief, Some(ids[5]), 0.6, tick, None);
    }
    // ids[2] goes hungry the whole time: their food is not secured (#415).
    let hungry = idx(&w, ids[2]);
    let mut set_out = Vec::new();
    let watch = |w: &mut World, set_out: &mut Vec<AgentId>| {
        w.agents[hungry].needs.hunger = 0.2;
        for e in w.events.drain() {
            if let EventKind::Pilgrimage { agent, to, why } = e.kind {
                assert_eq!(to, "the shrine");
                assert_eq!(why, "in grief");
                set_out.push(agent);
            }
        }
        // Nobody else wanders off meanwhile.
        for a in w.agents.iter_mut() {
            if !matches!(a.activity, hf_sim::mind::activity::Activity::Going { .. }) {
                a.activity = hf_sim::mind::activity::Activity::Idle;
            }
        }
    };
    hours(&mut w, 4, |w| {
        watch(w, &mut set_out);
        !set_out.is_empty()
    });
    assert_eq!(set_out, vec![ids[1]], "the fed one in grief went");
    let k = idx(&w, ids[1]);
    assert!(matches!(
        &w.agents[k].activity,
        hf_sim::mind::activity::Activity::Going { to, .. } if to.dist(shrine) <= 2
    ));
    // Come to it, they pray there and are eased.
    w.agents[k].pos = w.grid.surface(shrine.x + 1, shrine.y + 1);
    let grief = |w: &World| {
        w.agents[k]
            .feelings
            .list
            .iter()
            .find(|f| f.kind == FeelingKind::Grief)
            .map(|f| f.strength)
            .unwrap()
    };
    let g0 = grief(&w);
    w.meta.tick += TICKS_PER_HOUR;
    hf_sim::pilgrimage::step(&mut w);
    assert!(w.agents[k].thoughts.has(ThoughtKind::Prayed));
    assert!(grief(&w) < g0);
    assert!(w.faith.pilgrims.is_empty());
    // Four days more: the hungry one, as much in grief, never goes.
    hours(&mut w, 4, |w| {
        watch(w, &mut set_out);
        false
    });
    assert!(!set_out.contains(&ids[2]), "{set_out:?}");
    // Those not in hard times do not go.
    assert!(!set_out.contains(&ids[3]));
}

/// Advance tick by tick to `target` through real `movement`, `act`, and hourly `pilgrimage`:
/// pilgrims walk to the shrine, pray there, and walk back to camp, so their slots free on
/// their own rather than the test clearing `pilgrims` or forcing `Idle`.
fn walk_until(w: &mut World, target: u64) {
    let home = w
        .grid
        .surface(w.communities[0].home.x, w.communities[0].home.y);
    while w.meta.tick < target {
        for k in 0..w.agents.len() {
            if w.agents[k].alive
                && matches!(w.agents[k].activity, hf_sim::mind::Activity::Idle)
                && w.agents[k].pos.dist(home) > 4
                && w.faith
                    .shrines
                    .iter()
                    .any(|s| w.agents[k].pos.dist(s.pos) <= 3)
                && w.path_agent_to(k, home)
            {
                w.agents[k].activity = hf_sim::mind::Activity::Going {
                    to: home,
                    then: Box::new(hf_sim::mind::Activity::Idle),
                };
            }
        }
        w.meta.tick += 1;
        hf_sim::systems::movement::step(w);
        hf_sim::systems::act::step(w);
        if w.meta.tick % TICKS_PER_HOUR == 29 {
            hf_sim::pilgrimage::step(w);
        }
    }
}

/// Each daylight pilgrimage hour of `days` days, with real walking in between.
fn hours_walking(w: &mut World, days: u64, mut f: impl FnMut(&mut World) -> bool) {
    let start = w.meta.tick / TICKS_PER_DAY + 1;
    for d in start..start + days {
        for h in 8..=16 {
            walk_until(w, d * TICKS_PER_DAY + h * TICKS_PER_HOUR + 29);
            if f(w) {
                return;
            }
        }
    }
}

/// The first daylight pilgrimage minute after `after` at which `id`'s hourly roll to set out
/// succeeds, so a guard can stage several hard times without depending on a lucky streak.
fn next_roll(w: &World, id: AgentId, after: u64) -> u64 {
    use hf_sim::pilgrimage::SETS_OUT_A_HOUR;
    use hf_sim::rng::{purpose, stream};
    use rand::Rng;
    let first_hour = after / TICKS_PER_HOUR + 1;
    (first_hour..first_hour + 24 * 10)
        .map(|h| h * TICKS_PER_HOUR + 29)
        .find(|&t| {
            (8..=16).contains(&((t % TICKS_PER_DAY) / TICKS_PER_HOUR))
                && stream(
                    w.meta.seed,
                    &[purpose::AGENT_SOCIAL, 0x2977, id.0 as u64, t],
                )
                .gen_bool(SETS_OUT_A_HOUR)
        })
        .expect("a daylight roll succeeds within ten days")
}

/// A bad omen read to `cid`, open for five days.
fn warn(w: &mut World, cid: CommunityId, reader: AgentId, ev: u32) {
    let until = w.meta.tick + 5 * TICKS_PER_DAY;
    w.faith.signs.push(hf_sim::faith::SignRead {
        reader,
        community: cid,
        good: false,
        of: "a bad omen".into(),
        event: EventId(ev),
        until,
    });
}

/// `keeper`'s tool becomes a relic on their death, then is carried out of the territory.
fn lose_relic(w: &mut World, cid: CommunityId, keeper: AgentId) {
    w.faith.keepers.push(hf_sim::keepers::Keeper {
        community: cid,
        agent: keeper,
        since: 0,
        challenged: 0,
    });
    let tool = give_tool(w, keeper);
    dies(w, keeper);
    assert!(hf_sim::relics::is_relic(w, tool));
    w.events.drain();
    hf_sim::relics::lose(
        w,
        cid,
        tool,
        "a hammer",
        "it was carried away from the territory",
        None,
    );
}

fn count_pilgrimages(w: &mut World, why: &str, going: &mut Vec<AgentId>) {
    for e in w.events.drain() {
        if let EventKind::Pilgrimage { agent, why: w, .. } = e.kind {
            if w == why {
                going.push(agent);
            }
        }
    }
}

/// OST-505: one warning sends each believer to pray over it once, not every few hours for as
/// long as it stays open; a second warning sends them again.
#[test]
fn one_warning_sends_each_person_to_pray_once() {
    let (mut w, ids, _shrine) = territory(2973, 4);
    let cid = w.communities[0].id;
    let mut going = Vec::new();
    warn(&mut w, cid, ids[0], 900_001);
    hours_walking(&mut w, 5, |w| {
        count_pilgrimages(w, "afraid of the warning read to them", &mut going);
        false
    });
    for id in &ids {
        let n = going.iter().filter(|a| *a == id).count();
        assert!(n <= 1, "{id:?} went {n} times over one warning");
    }
    assert!(!going.is_empty(), "somebody still goes to pray");
    let first = going.len();
    warn(&mut w, cid, ids[0], 900_002);
    hours_walking(&mut w, 5, |w| {
        count_pilgrimages(w, "afraid of the warning read to them", &mut going);
        false
    });
    for id in &ids {
        let n = going.iter().filter(|a| *a == id).count();
        assert!(n <= 2, "{id:?} went {n} times over two warnings");
    }
    assert!(going.len() > first, "a second warning sends them again");
}

/// OST-501 (#96): losing a relic sends each believer to pray over that loss once, not every
/// few hours for the five days the thought lasts; a second loss sends them again.
#[test]
fn one_loss_sends_each_person_to_pray_once() {
    let (mut w, ids, _shrine) = territory(2973, 4);
    let cid = w.communities[0].id;
    let mut going = Vec::new();
    lose_relic(&mut w, cid, ids[0]);
    hours_walking(&mut w, 2, |w| {
        count_pilgrimages(w, "troubled by what was lost", &mut going);
        false
    });
    for id in &ids[1..] {
        let n = going.iter().filter(|a| *a == id).count();
        assert!(n <= 1, "{id:?} went {n} times over one loss");
    }
    assert!(!going.is_empty(), "somebody still goes to pray");
    let first = going.len();
    lose_relic(&mut w, cid, ids[1]);
    hours_walking(&mut w, 2, |w| {
        count_pilgrimages(w, "troubled by what was lost", &mut going);
        false
    });
    for id in &ids[2..] {
        let n = going.iter().filter(|a| *a == id).count();
        assert!(n <= 2, "{id:?} went {n} times over two losses");
    }
    assert!(going.len() > first, "a second loss sends them again");
}

/// OST-501 (#96): a loss thought with no recorded event (`add_shaped` or an old save) has no
/// shrine or relic event to pray over; it never sends believers out hour after hour.
#[test]
fn a_loss_without_a_source_event_does_not_loop_pilgrimages() {
    let (mut w, ids, _shrine) = territory(2973, 4);
    let now = w.meta.tick;
    for id in &ids {
        let i = idx(&w, *id);
        w.agents[i]
            .thoughts
            .add_shaped(ThoughtKind::RelicLost, -0.3, 5.0, now);
        assert!(w.agents[i]
            .thoughts
            .list
            .iter()
            .any(|t| t.kind == ThoughtKind::RelicLost && t.source.is_none()));
    }
    let mut going = Vec::new();
    hours_walking(&mut w, 5, |w| {
        count_pilgrimages(w, "troubled by what was lost", &mut going);
        false
    });
    assert!(
        going.len() <= 1,
        "{} pilgrimages over one source-less loss: {going:?}",
        going.len()
    );
}

/// OST-501 (#96): more pilgrimages than `PRAYED_KEPT` inside a loss's five-day life must not
/// evict the loss from `prayed_over` and send the believer back to pray over it a second time.
#[test]
fn nine_pilgrimages_inside_five_days_do_not_rearm_an_active_loss() {
    let (mut w, ids, _shrine) = territory(2973, 4);
    let cid = w.communities[0].id;
    let mut going = Vec::new();
    lose_relic(&mut w, cid, ids[0]);
    hours_walking(&mut w, 1, |w| {
        count_pilgrimages(w, "troubled by what was lost", &mut going);
        !going.is_empty()
    });
    let believer = going[0];
    let b = idx(&w, believer);
    let loss_ev = w.agents[b]
        .thoughts
        .list
        .iter()
        .find(|t| t.kind == ThoughtKind::RelicLost)
        .and_then(|t| t.source)
        .expect("the loss thought names its event");
    assert_eq!(w.agents[b].prayed_over, vec![loss_ev]);
    // Seven earlier warnings already prayed over this week fill `prayed_over` to `PRAYED_KEPT`;
    // the ninth pilgrimage (`900_100`) pushes the oldest entry out unless it is still active.
    for n in 0..7 {
        w.agents[b].prayed_over.push(EventId(900_000 + n));
    }
    assert_eq!(
        w.agents[b].prayed_over.len(),
        hf_sim::pilgrimage::PRAYED_KEPT
    );
    warn(&mut w, cid, ids[1], 900_100);
    let ninth = next_roll(&w, believer, w.meta.tick);
    walk_until(&mut w, ninth);
    count_pilgrimages(&mut w, "troubled by what was lost", &mut going);
    assert!(w.agents[b].prayed_over.contains(&EventId(900_100)));

    // Once that warning closes, a believer who still holds the five-day loss thought must not
    // set out for it again at their next roll.
    w.faith.signs.clear();
    let again = next_roll(&w, believer, ninth + TICKS_PER_DAY);
    walk_until(&mut w, again);
    count_pilgrimages(&mut w, "troubled by what was lost", &mut going);
    let n = going.iter().filter(|a| **a == believer).count();
    assert_eq!(
        n, 1,
        "{believer:?} was sent back to the loss after nine pilgrimages in five days"
    );
    assert!(w.agents[b].prayed_over.contains(&loss_ev));
}

/// OST-501 (#96): a pilgrim who is hurt too badly to walk on, dies, or is carried off
/// (`overworld.away`) releases their place among the community's `AT_ONCE` pilgrims.
#[test]
fn an_incapacitated_or_lost_pilgrim_releases_their_slot() {
    let (mut w, ids, _shrine) = territory(2973, 5);
    let cid = w.communities[0].id;
    lose_relic(&mut w, cid, ids[0]);
    // Nobody walks yet: believers set out until all `AT_ONCE` places are taken.
    let mut set_out = Vec::new();
    hours(&mut w, 4, |w| {
        for e in w.events.drain() {
            if let EventKind::Pilgrimage { agent, .. } = e.kind {
                set_out.push(agent);
            }
        }
        w.faith.pilgrims.len() >= hf_sim::pilgrimage::AT_ONCE
    });
    assert_eq!(w.faith.pilgrims.len(), hf_sim::pilgrimage::AT_ONCE);
    assert_eq!(
        ids[1..].iter().filter(|id| !set_out.contains(id)).count(),
        1,
        "one believer is left waiting for a place"
    );

    let next_hour = |w: &mut World| {
        w.meta.tick += TICKS_PER_HOUR;
        w.meta.tick -= w.meta.tick % TICKS_PER_HOUR;
        w.meta.tick += 29;
        hf_sim::pilgrimage::step(w);
    };
    let hurt = idx(&w, w.faith.pilgrims[0].agent);
    w.agents[hurt].injured_until = w.meta.tick + TICKS_PER_DAY;
    next_hour(&mut w);
    assert_eq!(
        w.faith.pilgrims.len(),
        hf_sim::pilgrimage::AT_ONCE - 1,
        "the hurt pilgrim still holds a place"
    );

    let dead = idx(&w, w.faith.pilgrims[0].agent);
    w.agents[dead].alive = false;
    next_hour(&mut w);
    assert_eq!(
        w.faith.pilgrims.len(),
        1,
        "the dead pilgrim still holds a place"
    );

    let taken = idx(&w, w.faith.pilgrims[0].agent);
    let captive = w.agents.remove(taken);
    w.overworld.away.push(captive);
    next_hour(&mut w);
    assert!(
        w.faith.pilgrims.is_empty(),
        "the captured pilgrim still holds a place: {:?}",
        w.faith.pilgrims
    );
}

/// A pilgrim staged at the end of the road, beside the shrine, grief on them, and the hour of
/// their arrival: what `arm` does to the world or to them, then the step. Returns the grief
/// it left, whether a Prayed thought came, and whether the pilgrim still holds a place.
fn arrival(arm: impl FnOnce(&mut World, usize, TilePos)) -> (f32, f32, bool, bool) {
    use hf_sim::pilgrimage::Pilgrim;
    let (mut w, ids, shrine) = territory(2975, 3);
    let k = idx(&w, ids[1]);
    let tick = w.meta.tick;
    w.agents[k].pos = w.grid.surface(shrine.x + 1, shrine.y + 1);
    w.agents[k]
        .feelings
        .feel(FeelingKind::Grief, Some(ids[2]), 0.8, tick, None);
    w.agents[k]
        .feelings
        .feel(FeelingKind::Fear, None, 0.5, tick, None);
    let event = w.events.push(
        tick,
        Some(w.agents[k].pos),
        hf_sim::events::Severity::Notable,
        EventKind::Pilgrimage {
            agent: ids[1],
            to: "the shrine".into(),
            why: "in grief".into(),
        },
    );
    w.faith.pilgrims.push(Pilgrim {
        agent: ids[1],
        community: w.communities[0].id,
        to: shrine,
        since: tick,
        event,
    });
    let signs = |w: &World| {
        w.agents[k]
            .beliefs
            .get(Topic::DeitySigns)
            .map_or(0.0, |b| b.confidence)
    };
    let signs0 = signs(&w);
    arm(&mut w, k, shrine);
    w.ensure_nav();
    w.meta.tick = (tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 29;
    hf_sim::pilgrimage::step(&mut w);
    let grief = w.agents[k]
        .feelings
        .list
        .iter()
        .find(|f| f.kind == FeelingKind::Grief)
        .map_or(0.0, |f| f.strength);
    (
        grief,
        signs(&w) - signs0,
        w.agents[k].thoughts.has(ThoughtKind::Prayed),
        !w.faith.pilgrims.is_empty(),
    )
}

#[test]
fn a_pilgrim_at_a_standing_shrine_prays_and_is_eased() {
    // The control for #1735: awake, come to a standing shrine, nothing in the way.
    let (grief, signs, prayed, waiting) = arrival(|_, _, _| {});
    assert!(prayed, "the awake pilgrim at the standing shrine prays");
    assert!(grief < 0.8 * 0.7, "and is eased: {grief}");
    assert!(signs > 0.0, "and holds the signs surer");
    assert!(!waiting, "and no longer holds a place on the road");
    // Three tiles off, in the open, is come to it as well.
    let (grief, _, prayed, _) = arrival(|w, k, shrine| {
        w.agents[k].pos = w.grid.surface(shrine.x + 3, shrine.y);
    });
    assert!(
        prayed && grief < 0.8,
        "three tiles in the open is come to it"
    );
}

#[test]
fn a_pilgrim_asleep_at_the_shrine_is_not_eased() {
    // #1735: arrival resolved on distance alone, so a sleeper was eased as the rest.
    let (grief, signs, prayed, waiting) = arrival(|w, k, _| {
        w.agents[k].activity = hf_sim::mind::Activity::Sleeping {
            bed: None,
            until: u64::MAX,
        };
    });
    assert!(!prayed && grief == 0.8 && signs == 0.0, "no ease asleep");
    assert!(waiting, "an hour asleep is not the road given up");
}

#[test]
fn a_pilgrim_walled_off_from_the_shrine_is_not_eased() {
    // #1735: sealed in stone three tiles from the shrine, near enough to count as come and
    // with no way there.
    let (grief, signs, prayed, waiting) = arrival(|w, k, shrine| {
        w.agents[k].pos = w.grid.surface(shrine.x + 3, shrine.y);
        let p = w.agents[k].pos;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if (dx, dy) != (0, 0) {
                    let q = TilePos::new(p.x + dx, p.y + dy, p.z);
                    w.grid.set(q, hf_sim::world::Tile::solid(Material::GRANITE));
                }
            }
        }
        w.rebuild_caches();
    });
    assert!(
        !prayed && grief == 0.8 && signs == 0.0,
        "no ease behind stone"
    );
    assert!(!waiting, "one who cannot get there gives the road up");
}

#[test]
fn a_pilgrim_come_to_a_fallen_shrine_finds_nothing_to_pray_at() {
    // #1735: the shrine burned or fallen, and no relic: an empty place is not a shrine.
    let (grief, signs, prayed, waiting) = arrival(|w, _, shrine| {
        w.faith.shrines.clear();
        w.structures
            .retain(|s| !(s.pos == shrine && s.kind == StructureKind::Shrine));
        w.rebuild_caches();
    });
    assert!(
        !prayed && grief == 0.8 && signs == 0.0,
        "no ease at an empty place"
    );
    assert!(!waiting, "and the road is given up");
}

// ---- #1775: a pilgrim sets out over a warning only if they heard it ----

mod warning_heard {
    use super::*;
    use hf_sim::events::Severity;
    use hf_sim::mind::Activity;

    const WHY: &str = "afraid of the warning read to them";

    /// A reading of a bad omen by `reader`, through the real hearing step.
    fn read_warning(w: &mut World, reader: AgentId) -> EventId {
        let tick = w.meta.tick;
        let ev = w.events.push(
            tick,
            None,
            Severity::Notable,
            EventKind::Omen {
                reader,
                of: "a bad omen".into(),
                good: false,
            },
        );
        let e = w
            .events
            .pending
            .iter()
            .find(|e| e.id == ev)
            .unwrap()
            .clone();
        w.last_events = vec![e];
        hf_sim::faith::observe(w);
        w.last_events.clear();
        ev
    }

    /// Reader at (30, 30), a listener beside them, one far beyond hearing at (56, 30), one
    /// asleep at the reading who is up again afterwards, and one spare. Returns the world and
    /// the ids (reader, listener, far, sleeper, spare).
    fn staged(seed: u64) -> (World, [AgentId; 5]) {
        let (mut w, ids, _) = territory(seed, 5);
        let far = idx(&w, ids[2]);
        w.agents[far].pos = w.grid.surface(56, 30);
        w.agents[far].needs.hunger = 1.0;
        let a: [AgentId; 5] = [ids[0], ids[1], ids[2], ids[3], ids[4]];
        (w, a)
    }

    /// Who set out for the warning over the next six days.
    fn who_goes(w: &mut World) -> Vec<AgentId> {
        let mut going = Vec::new();
        hours(w, 6, |w| {
            count_pilgrimages(w, WHY, &mut going);
            false
        });
        going
    }

    #[test]
    fn the_hearing_of_a_reading_is_on_record_and_gone_when_the_sign_is_settled() {
        let (mut w, ids) = staged(2973);
        let sleeper = idx(&w, ids[3]);
        w.agents[sleeper].activity = Activity::Sleeping {
            bed: None,
            until: w.meta.tick + TICKS_PER_HOUR,
        };
        let ev = read_warning(&mut w, ids[0]);
        assert!(w.faith.heard(ev, ids[0]), "the reader");
        assert!(w.faith.heard(ev, ids[1]), "beside the reader, awake");
        assert!(w.faith.heard(ev, ids[4]), "beside the reader, awake");
        assert!(!w.faith.heard(ev, ids[2]), "beyond hearing");
        assert!(!w.faith.heard(ev, ids[3]), "asleep");
        // Five days pass quietly: the sign is settled and its hearing is dropped.
        w.meta.tick += 6 * TICKS_PER_DAY;
        hf_sim::faith::observe(&mut w);
        assert!(w.faith.signs.is_empty());
        assert!(w.faith.heard.is_empty());
    }

    #[test]
    fn a_listener_goes_to_pray_over_the_warning_one_beyond_hearing_does_not() {
        let (mut w, ids) = staged(2973);
        read_warning(&mut w, ids[0]);
        let going = who_goes(&mut w);
        assert!(going.contains(&ids[1]), "the listener goes: {going:?}");
        assert!(
            !going.contains(&ids[2]),
            "one beyond hearing does not: {going:?}"
        );
    }

    #[test]
    fn a_sign_with_no_hearing_on_record_still_sends_the_whole_community() {
        // The same far settler, over a sign with no hearing on record (an older save), is sent
        // as before: nothing but not having heard keeps them home above.
        let (mut w, ids) = staged(2973);
        let cid = w.communities[0].id;
        warn(&mut w, cid, ids[0], 900_001);
        let going = who_goes(&mut w);
        assert!(going.contains(&ids[2]), "{going:?}");
    }

    #[test]
    fn one_asleep_during_the_reading_does_not_go_for_that_warning() {
        let (mut w, ids) = staged(2973);
        let sleeper = idx(&w, ids[3]);
        w.agents[sleeper].activity = Activity::Sleeping {
            bed: None,
            until: w.meta.tick + TICKS_PER_HOUR,
        };
        read_warning(&mut w, ids[0]);
        // Up again afterwards.
        w.agents[sleeper].activity = Activity::Idle;
        let going = who_goes(&mut w);
        assert!(going.contains(&ids[1]), "the listener goes: {going:?}");
        assert!(
            !going.contains(&ids[3]),
            "one who slept through it does not: {going:?}"
        );
    }
}
