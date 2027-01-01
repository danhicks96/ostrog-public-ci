//! Phase 7 gates: newcomers judged by a norm, splits with a recorded cause, trade between
//! two communities on one map.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::society::WelcomeNorm;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for i in 0..80 {
        w.plants.push(Plant::new(
            TilePos::new(4 + (i * 7) % 56, 4 + (i * 11) % 56, 2),
            PlantKind::BerryBush,
            1.0,
            i as u32,
        ));
    }
    w.meta.tick = hf_sim::time::TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

fn events_of<F: Fn(&EventKind) -> bool>(w: &World, f: F) -> usize {
    w.last_events.iter().filter(|e| f(&e.kind)).count()
}

#[test]
fn newcomer_by_norm() {
    // A fed community accepts a newcomer; a closed one turns them away.
    for (norm, expect_join) in [(WelcomeNorm::WhenFed, true), (WelcomeNorm::Closed, false)] {
        let mut w = meadow(61);
        w.meta.founding_site = TilePos::new(30, 30, 2);
        let ids = w.found_party(6);
        let cid = w
            .agents
            .iter()
            .find(|a| a.id == ids[0])
            .unwrap()
            .community
            .unwrap();
        w.communities[0].welcome = norm;
        w.drop_item(ItemKind::Meal, 40, TilePos::new(32, 32, 2));
        // A wanderer appears at the edge.
        let who = w.spawn_agent(Species::Person, TilePos::new(6, 30, 2));
        let mut joined = 0;
        let mut turned = 0;
        for _ in 0..TICKS_PER_DAY {
            w.step();
            joined += events_of(
                &w,
                |k| matches!(k, EventKind::Joined { agent, .. } if *agent == who),
            );
            turned += events_of(
                &w,
                |k| matches!(k, EventKind::TurnedAway { agent, .. } if *agent == who),
            );
            if joined + turned > 0 {
                break;
            }
        }
        let member = w.agents.iter().find(|a| a.id == who).unwrap().community == Some(cid);
        assert_eq!(
            member, expect_join,
            "norm {norm:?}: joined {joined} turned {turned}"
        );
        assert_eq!(joined + turned, 1, "exactly one verdict was recorded");
    }
}

#[test]
fn split_has_cause_event() {
    // Two cliques who dislike each other: cohesion drops, the group splits, and the Split event
    // names a leader, a count and a cause.
    let mut w = meadow(62);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    let ids = w.found_party(10);
    let tick = w.tick();
    for (i, a) in w.agents.iter_mut().enumerate() {
        for (j, other) in ids.iter().enumerate() {
            if i == j {
                continue;
            }
            let same = (i < 5) == (j < 5);
            a.relate(*other, if same { 0.6 } else { -1.0 }, 0.5, tick);
        }
    }
    let mut split = None;
    for _ in 0..TICKS_PER_DAY * 4 {
        w.step();
        for e in &w.last_events {
            if let EventKind::Split { members, cause, .. } = &e.kind {
                split = Some((*members, cause.clone()));
            }
        }
        if split.is_some() {
            break;
        }
    }
    let (members, cause) = split.expect("the group split");
    assert!(members >= 3, "a real faction left: {members}");
    assert!(!cause.is_empty());
    assert_eq!(w.communities.iter().filter(|c| !c.dissolved).count(), 2);
    let homes: Vec<TilePos> = w.communities.iter().map(|c| c.home).collect();
    assert!(
        homes[0].dist(homes[1]) >= 15,
        "the new community settles elsewhere"
    );
}

#[test]
fn two_communities_trade() {
    // One community has logs, the other meals; a carrier moves goods and both stocks change.
    let mut w = meadow(63);
    w.meta.founding_site = TilePos::new(18, 30, 2);
    let a_ids = w.found_party(5);
    let a_cid = w
        .agents
        .iter()
        .find(|a| a.id == a_ids[0])
        .unwrap()
        .community
        .unwrap();
    let b_home = TilePos::new(46, 30, 2);
    let b_cid = w.found_community(b_home);
    w.arrive_party(5, b_home, Some(b_cid));
    // Surpluses: A has lots of logs, B has lots of meals (and A none).
    w.items.retain(|it| it.kind != ItemKind::Meal);
    // Plenty: a house costs about 25 logs and five people eat ~20 meals a day.
    w.meta.autoplan = false;
    w.drop_item(ItemKind::Log, 60, TilePos::new(20, 32, 2));
    w.drop_item(ItemKind::Meal, 120, b_home.offset(2, 2, 0));
    let mut traded = 0;
    for _ in 0..TICKS_PER_DAY * 3 {
        w.step();
        traded += events_of(&w, |k| matches!(k, EventKind::Traded { .. }));
        if traded > 0 {
            break;
        }
    }
    assert!(
        traded >= 1,
        "a trade happened between {a_cid:?} and {b_cid:?}"
    );
    let meals_near_a = w.items.iter().filter(|it| it.kind == ItemKind::Meal && matches!(it.place, hf_sim::items::ItemPlace::Ground(p) if p.dist(TilePos::new(18, 30, 2)) <= 20)).map(|it| it.count).sum::<u32>();
    assert!(meals_near_a > 0, "meals arrived at the first community");
}

#[test]
fn cohesion_word_reads_divided_in_the_hour_of_a_split() {
    use hf_sim::society::cohesion_word;
    assert_eq!(cohesion_word(0.8), Some("close"));
    assert_eq!(cohesion_word(0.6), None);
    assert_eq!(cohesion_word(0.5), Some("uneasy"));
    assert_eq!(cohesion_word(0.42), Some("divided"));
    // Exact band edges.
    assert_eq!(cohesion_word(0.75), Some("close"));
    assert_eq!(cohesion_word(0.55), None);
    assert_eq!(cohesion_word(0.45), Some("uneasy"));
    assert_eq!(cohesion_word(0.4499), Some("divided"));
    // Two cliques who dislike each other read "divided" in the hour of the split (cohesion is written just before the split check). This shows the word at the split, not a reading from an earlier hour.
    let mut w = meadow(62);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    let ids = w.found_party(10);
    let tick = w.tick();
    for (i, a) in w.agents.iter_mut().enumerate() {
        for (j, other) in ids.iter().enumerate() {
            if i != j {
                let same = (i < 5) == (j < 5);
                a.relate(*other, if same { 0.6 } else { -1.0 }, 0.5, tick);
            }
        }
    }
    let mut word_before = None;
    for _ in 0..TICKS_PER_DAY * 4 {
        w.step();
        if w.last_events
            .iter()
            .any(|e| matches!(e.kind, EventKind::Split { .. }))
        {
            word_before = Some(cohesion_word(w.communities[0].cohesion));
            break;
        }
    }
    assert_eq!(word_before, Some(Some("divided")));
}

#[test]
fn independent_local_trade_requires_the_named_carrier_arrival() {
    use hf_sim::ids::{AgentId, CommunityId};
    use hf_sim::items::{ItemKind, ItemPlace};
    use hf_sim::mind::Activity;
    use hf_sim::time::TICKS_PER_HOUR;
    use hf_sim::world::Material;
    use std::collections::BTreeSet;

    fn fixture(unavailable: bool) -> (World, Vec<AgentId>, CommunityId, CommunityId, TilePos) {
        let mut w = meadow(63);
        let a_home = TilePos::new(18, 30, 2);
        let b_home = TilePos::new(46, 30, 2);
        w.meta.founding_site = a_home;
        let people = w.found_party(5);
        let a_id = w
            .agents
            .iter()
            .find(|a| a.id == people[0])
            .unwrap()
            .community
            .unwrap();
        let b_id = w.found_community(b_home);
        w.arrive_party(5, b_home, Some(b_id));
        w.meta.autoplan = false;
        w.items
            .retain(|it| !matches!(it.kind, ItemKind::Log | ItemKind::Meal));
        w.create_item_of(
            ItemKind::Log,
            Material::YEW,
            60,
            ItemPlace::Ground(a_home.offset(2, 2, 0)),
            0.6,
            "test",
        );
        w.drop_item(ItemKind::Meal, 120, b_home.offset(2, 2, 0));
        w.meta.tick = TICKS_PER_DAY + 15 * TICKS_PER_HOUR - 1;
        for c in &mut w.communities {
            c.last_trade = 0;
        }
        let until = w.meta.tick + TICKS_PER_HOUR;
        for a in &mut w.agents {
            a.activity = if unavailable {
                Activity::Sleeping { bed: None, until }
            } else {
                Activity::Idle
            };
            a.activity_ticks = 0;
            a.idle_ticks = 0;
            a.path.clear();
            a.needs.hunger = 1.;
            a.needs.thirst = 1.;
            a.needs.rest = 1.;
            a.needs.warmth = 1.;
        }
        w.rebuild_caches();
        w.ensure_nav();
        assert_eq!(people.len(), 5, "INCONCLUSIVE seller cohort size");
        assert_eq!(
            w.communities.iter().filter(|c| !c.dissolved).count(),
            2,
            "INCONCLUSIVE expected two live communities"
        );
        assert!(
            people.iter().all(|id| w.agents.iter().any(|a| {
                a.alive
                    && a.id == *id
                    && a.community == Some(a_id)
                    && a.pos.dist(b_home) > 3
                    && w.nav.as_ref().unwrap().reach(a.pos, b_home)
            })),
            "INCONCLUSIVE seller identities/distance/nav reach"
        );
        (w, people, a_id, b_id, b_home)
    }

    fn yew_at(w: &World, home: TilePos) -> u32 {
        w.items
            .iter()
            .filter(|it| {
                it.kind == ItemKind::Log
                    && it.material == Material::YEW
                    && matches!(it.place, ItemPlace::Ground(p) if p.dist(home) <= 3)
            })
            .map(|it| it.count)
            .sum()
    }
    fn total_yew(w: &World) -> u32 {
        w.items
            .iter()
            .filter(|it| it.kind == ItemKind::Log && it.material == Material::YEW)
            .map(|it| it.count)
            .sum()
    }

    let (mut blocked, blocked_people, ba, bb, bh) = fixture(true);
    assert_eq!(
        total_yew(&blocked),
        60,
        "INCONCLUSIVE negative initial stock"
    );
    assert_eq!(
        yew_at(&blocked, bh),
        0,
        "INCONCLUSIVE negative destination already stocked"
    );
    assert!(
        blocked_people.iter().all(|id| blocked
            .agents
            .iter()
            .any(|a| a.id == *id && a.activity.is_asleep())),
        "INCONCLUSIVE unavailable seller prerequisite"
    );
    let b_tick = blocked.tick();
    blocked.step();
    let blocked_events = blocked
        .last_events
        .iter()
        .filter(|e| {
            matches!(&e.kind,
        EventKind::Traded { from, to, .. } if *from == ba && *to == bb)
        })
        .count();
    eprintln!(
        "F1_UNAVAILABLE tick={} events={} destination_yew={} total_yew={}",
        blocked.tick(),
        blocked_events,
        yew_at(&blocked, bh),
        total_yew(&blocked)
    );
    assert_eq!(blocked.tick(), b_tick + 1, "INCONCLUSIVE unavailable tick");
    assert_eq!(blocked_events, 0, "RED unavailable seller recorded trade");
    assert_eq!(yew_at(&blocked, bh), 0, "RED unavailable seller delivered");
    assert_eq!(
        total_yew(&blocked),
        60,
        "INCONCLUSIVE unrelated material change in unavailable tick"
    );

    let (mut w, people, a_id, b_id, b_home) = fixture(false);
    assert_eq!(
        (people, a_id, b_id, b_home),
        (blocked_people, ba, bb, bh),
        "INCONCLUSIVE matched identities"
    );
    let people = w
        .communities
        .iter()
        .find(|c| c.id == a_id)
        .unwrap()
        .members
        .clone();
    assert_eq!(total_yew(&w), 60, "INCONCLUSIVE positive initial stock");
    assert_eq!(
        yew_at(&w, b_home),
        0,
        "INCONCLUSIVE positive destination already stocked"
    );
    let mut visited = BTreeSet::new();
    let mut first_delivery = None;
    let mut completed = None;
    let start = w.tick();
    for _ in 0..(3 * TICKS_PER_HOUR) {
        w.step();
        for a in &w.agents {
            if a.alive && people.contains(&a.id) && a.pos.dist(b_home) <= 2 {
                visited.insert(a.id);
            }
        }
        let destination = yew_at(&w, b_home);
        if first_delivery.is_none() && destination > 0 {
            first_delivery = Some((w.tick(), visited.clone(), destination));
            eprintln!(
                "F1_DELIVERY tick={} seller_visitors={:?} ground_yew={}",
                w.tick(),
                visited,
                destination
            );
        }
        if let Some(carrier) = w.last_events.iter().find_map(|e| match &e.kind {
            EventKind::Traded {
                from, to, carrier, ..
            } if *from == a_id && *to == b_id => Some(*carrier),
            _ => None,
        }) {
            let a = w
                .agents
                .iter()
                .find(|a| a.id == carrier)
                .expect("INCONCLUSIVE missing named carrier");
            eprintln!("F1_COMPLETE tick={} elapsed={} carrier={:?} pos={:?} dist={} seller_visitors={:?} ground_yew={} total_yew={}",
                w.tick(), w.tick()-start, carrier, a.pos, a.pos.dist(b_home), visited,
                destination, total_yew(&w));
            completed = Some((carrier, visited.clone()));
            break;
        }
    }
    let (carrier, visitors_at_completion) =
        completed.expect("INCONCLUSIVE no named A->B trade in three hours");
    assert!(
        people.contains(&carrier),
        "RED trade named a non-seller carrier"
    );
    let (_, visitors_at_delivery, amount) =
        first_delivery.expect("RED completed trade without physical outbound ground receipt");
    assert!(
        visitors_at_completion.contains(&carrier),
        "RED completed trade before named carrier arrival"
    );
    assert!(
        visitors_at_delivery.contains(&carrier),
        "RED outbound receipt before named carrier arrival"
    );
    assert_eq!(amount, 8, "INCONCLUSIVE non-isolated outbound amount");
    assert_eq!(
        total_yew(&w),
        60,
        "INCONCLUSIVE unrelated YEW consumption/growth changed total"
    );
}

// Independent actual F1 lifecycle controls; all trips reached via World.step.
#[cfg(test)]
mod f1_lifecycle {
    use super::meadow;
    use hf_sim::{
        events::EventKind,
        ids::{AgentId, CommunityId, TilePos},
        items::{ItemKind, ItemPlace},
        mind::{Activity, Skill, Stay},
        society::{LocalTrade, LocalTradePhase},
        time::{TICKS_PER_DAY, TICKS_PER_HOUR},
        world::Material,
        World,
    };
    fn fixture() -> (World, CommunityId, CommunityId) {
        let mut w = meadow(63);
        let ah = TilePos::new(18, 30, 2);
        let bh = TilePos::new(46, 30, 2);
        w.meta.founding_site = ah;
        let people = w.found_party(5);
        let a = w
            .agents
            .iter()
            .find(|p| p.id == people[0])
            .unwrap()
            .community
            .unwrap();
        let b = w.found_community(bh);
        w.arrive_party(5, bh, Some(b));
        w.meta.autoplan = false;
        w.items
            .retain(|it| !matches!(it.kind, ItemKind::Log | ItemKind::Meal));
        w.create_item_of(
            ItemKind::Log,
            Material::YEW,
            60,
            ItemPlace::Ground(ah.offset(2, 2, 0)),
            0.6,
            "test",
        );
        w.drop_item(ItemKind::Meal, 120, bh.offset(2, 2, 0));
        w.meta.tick = TICKS_PER_DAY + 15 * TICKS_PER_HOUR - 1;
        for c in &mut w.communities {
            c.last_trade = 0;
        }
        for p in &mut w.agents {
            p.activity = Activity::Idle;
            p.activity_ticks = 0;
            p.idle_ticks = 0;
            p.path.clear();
            p.needs.hunger = 1.;
            p.needs.thirst = 1.;
            p.needs.rest = 1.;
            p.needs.warmth = 1.;
        }
        w.rebuild_caches();
        w.ensure_nav();
        assert_eq!(people.len(), 5, "INCONCLUSIVE seller cohort");
        assert_eq!(
            w.communities.iter().filter(|c| !c.dissolved).count(),
            2,
            "INCONCLUSIVE community count"
        );
        assert!(
            people.iter().all(|id| w.agents.iter().any(|p| p.id == *id
                && p.alive
                && p.community == Some(a)
                && p.pos.dist(bh) > 3
                && w.nav.as_ref().unwrap().reach(p.pos, bh))),
            "INCONCLUSIVE initial route"
        );
        (w, a, b)
    }
    fn ci(w: &World, a: CommunityId) -> usize {
        w.communities.iter().position(|c| c.id == a).unwrap()
    }
    fn ai(w: &World, a: AgentId) -> usize {
        w.agents.iter().position(|p| p.id == a).unwrap()
    }
    fn pending(w: &World, a: CommunityId) -> Option<LocalTrade> {
        w.communities[ci(w, a)].pending_local_trade.clone()
    }
    fn events(w: &World, a: CommunityId, b: CommunityId, actor: AgentId) -> usize {
        w.last_events.iter().filter(|e|matches!(&e.kind,EventKind::Traded{from,to,carrier,..} if *from==a&&*to==b&&*carrier==actor)).count()
    }
    fn xp(w: &World, p: AgentId) -> u32 {
        w.agents[ai(w, p)].skills.get(Skill::Hauling).xp.to_bits()
    }
    fn yew(w: &World) -> u32 {
        w.items
            .iter()
            .filter(|it| it.kind == ItemKind::Log && it.material == Material::YEW)
            .map(|it| it.count)
            .sum()
    }
    fn lot(w: &World, id: hf_sim::ids::ItemId) -> &hf_sim::items::Item {
        let mut i = w.items.iter().filter(|x| x.id == id);
        let a = i.next().expect("RED exact expected lot missing");
        assert!(i.next().is_none(), "RED duplicate ID");
        a
    }
    fn cut(phase: LocalTradePhase) -> (World, CommunityId, CommunityId, LocalTrade) {
        let (mut w, a, b) = fixture();
        let start = w.tick();
        let end = start + 2 * TICKS_PER_DAY;
        while w.tick() < end {
            w.step();
            if let Some(t) = pending(&w, a) {
                if t.to == b && t.phase == phase {
                    assert_eq!(t.outbound.count, 8, "INCONCLUSIVE selected quantity");
                    assert_eq!(t.outbound.material, Material::YEW);
                    assert!(t.payment.is_some(), "INCONCLUSIVE no proposed reciprocal");
                    assert_eq!(events(&w, a, b, t.carrier), 0);
                    let at = w.agents[ai(&w, t.carrier)].pos;
                    if phase == LocalTradePhase::Pickup {
                        assert_eq!(
                            lot(&w, t.outbound.item).place,
                            ItemPlace::Ground(t.outbound.at)
                        );
                    }
                    if phase == LocalTradePhase::Outbound {
                        assert_eq!(
                            lot(&w, t.outbound.item).place,
                            ItemPlace::Carried(t.carrier)
                        );
                        assert!(
                            at.dist(t.buyer_home) > 2,
                            "INCONCLUSIVE outbound outside buyer"
                        );
                    }
                    if phase == LocalTradePhase::Return {
                        assert_eq!(
                            lot(&w, t.outbound.item).place,
                            ItemPlace::Ground(t.buyer_home.offset(1, 1, 0))
                        );
                        assert_eq!(
                            lot(&w, t.payment.unwrap().item).place,
                            ItemPlace::Carried(t.carrier)
                        );
                        assert!(
                            at.dist(t.source_home) > 2,
                            "INCONCLUSIVE return outside source"
                        );
                        assert!(t.delivered_at.is_some());
                    }
                    assert_eq!(w.communities[ci(&w, a)].last_trade, 0);
                    assert_eq!(yew(&w), 60, "INCONCLUSIVE unrelated yew quantity change");
                    eprintln!(
                        "F1_LIFE_CUT phase={:?} tick={} actor={:?} pos={:?} trip={:?}",
                        phase,
                        w.tick(),
                        t.carrier,
                        at,
                        t
                    );
                    return (w, a, b, t);
                }
            }
        }
        panic!(
            "INCONCLUSIVE actual phase {:?} not reached within fixed horizon",
            phase
        )
    }
    fn reload(w: &World) -> World {
        let bytes = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(w)).unwrap();
        hf_sim::save::decode(&bytes).unwrap().restore()
    }
    fn same_cut(w: &World, s: &World) {
        assert_eq!(
            hf_sim::digest::digest(w),
            hf_sim::digest::digest(s),
            "RED snapshot digest mismatch"
        );
        assert_eq!(w.events.next_id, s.events.next_id);
    }
    fn complete(mut u: World, a: CommunityId, b: CommunityId, t: LocalTrade, compare: bool) {
        let mut s = reload(&u);
        same_cut(&u, &s);
        let start = u.tick();
        let stop = t.started + 2 * TICKS_PER_DAY;
        let initial = xp(&u, t.carrier);
        let mut n = 0;
        let mut return_lot = if t.phase == LocalTradePhase::Return {
            t.payment
        } else {
            None
        };
        while u.tick() < stop {
            u.step();
            if compare {
                s.step();
                assert_eq!(
                    hf_sim::digest::digest(&u),
                    hf_sim::digest::digest(&s),
                    "RED restored trace digest diverged at {}",
                    u.tick()
                );
                assert_eq!(
                    u.last_events, s.last_events,
                    "RED restored native event identity"
                );
            }
            if let Some(p) = pending(&u, a) {
                if p.phase == LocalTradePhase::Return {
                    return_lot = p.payment;
                }
            }
            n += events(&u, a, b, t.carrier);
            if n > 0 {
                assert_eq!(n, 1);
                assert!(pending(&u, a).is_none());
                assert_eq!(yew(&u), 60);
                assert!(xp(&u, t.carrier) != initial, "RED no completed hauling");
                assert_eq!(u.communities[ci(&u, a)].last_trade, u.tick());
                assert_eq!(
                    lot(&u, t.outbound.item).place,
                    ItemPlace::Ground(t.buyer_home.offset(1, 1, 0))
                );
                let payment = return_lot.expect("RED missing real return custody");
                assert_eq!(
                    lot(&u, payment.item).place,
                    ItemPlace::Ground(t.source_home.offset(1, 1, 0))
                );
                assert_eq!(lot(&u, payment.item).count, payment.count);
                let e=u.last_events.iter().find(|e|matches!(&e.kind,EventKind::Traded{from,to,carrier,..} if *from==a&&*to==b&&*carrier==t.carrier)).unwrap();
                eprintln!(
                    "F1_LIFE_COMPLETED start={} tick={} event={:?} digest={} trips={}",
                    start,
                    u.tick(),
                    e.id,
                    hf_sim::digest::digest(&u),
                    n
                );
                u.step();
                assert_eq!(
                    events(&u, a, b, t.carrier),
                    0,
                    "RED duplicate immediate receipt"
                );
                return;
            }
            assert!(
                pending(&u, a).is_some(),
                "INCONCLUSIVE matched normal trip interrupted before completion"
            );
        }
        panic!("INCONCLUSIVE terminal reciprocal route not reached")
    }
    #[test]
    fn independent_f1_l1_actual_reload_outbound() {
        let (w, a, b, t) = cut(LocalTradePhase::Outbound);
        complete(w, a, b, t, true);
    }
    #[test]
    fn independent_f1_l1_actual_reload_return() {
        let (w, a, b, t) = cut(LocalTradePhase::Return);
        complete(w, a, b, t, true);
    }
    fn none_done(w: &World, a: CommunityId, b: CommunityId, t: &LocalTrade, initial: u32) {
        assert_eq!(events(w, a, b, t.carrier), 0, "RED unexpected complete");
        assert_eq!(
            w.communities[ci(w, a)].last_trade,
            0,
            "RED false completion clock"
        );
        assert_eq!(xp(w, t.carrier), initial, "RED false hauling credit");
    }
    fn until_stop(w: &mut World, a: CommunityId, b: CommunityId, t: &LocalTrade, initial: u32) {
        while w.tick() < t.started + 2 * TICKS_PER_DAY {
            w.step();
            none_done(w, a, b, t, initial);
            if pending(w, a).is_none() {
                return;
            }
        }
        panic!("INCONCLUSIVE no terminal observed")
    }
    #[test]
    fn independent_f1_l2_selected_pickup_refusal() {
        let (mut w, a, b, t) = cut(LocalTradePhase::Pickup);
        let initial = xp(&w, t.carrier);
        let shifted = t.source_home.offset(-11, -8, 0);
        assert!(w.grid.walkable(shifted), "INCONCLUSIVE moved lot target");
        w.items
            .iter_mut()
            .find(|it| it.id == t.outbound.item)
            .unwrap()
            .place = ItemPlace::Ground(shifted);
        let decoy = w.create_item_of(
            ItemKind::Log,
            Material::YEW,
            8,
            ItemPlace::Ground(t.outbound.at),
            0.6,
            "explicit decoy",
        );
        assert_ne!(decoy, t.outbound.item);
        let total = yew(&w);
        until_stop(&mut w, a, b, &t, initial);
        assert_eq!(lot(&w, t.outbound.item).place, ItemPlace::Ground(shifted));
        assert_eq!(lot(&w, decoy).place, ItemPlace::Ground(t.outbound.at));
        assert_eq!(yew(&w), total);
        eprintln!(
            "F1_PICKUP_REFUSED selected={:?} decoy={:?} tick={}",
            t.outbound.item,
            decoy,
            w.tick()
        );
    }
    fn death(phase: LocalTradePhase) {
        let (mut w, a, b, t) = cut(phase);
        let initial = xp(&w, t.carrier);
        let at = w.agents[ai(&w, t.carrier)].pos;
        let cargo = match phase {
            LocalTradePhase::Pickup => None,
            LocalTradePhase::Outbound => Some(t.outbound),
            LocalTradePhase::Return => t.payment,
        };
        hf_sim::systems::life::die(&mut w, t.carrier, "staged independent custody death".into());
        assert!(!w.agents[ai(&w, t.carrier)].alive);
        if let Some(l) = cargo {
            assert_eq!(lot(&w, l.item).place, ItemPlace::Ground(at));
            assert_eq!(lot(&w, l.item).count, l.count);
        }
        w.step();
        none_done(&w, a, b, &t, initial);
        assert!(pending(&w, a).is_none());
        let records = &w.communities[ci(&w, a)].local_trade_interruptions;
        if phase == LocalTradePhase::Pickup {
            assert!(records.is_empty());
            assert_eq!(
                lot(&w, t.outbound.item).place,
                ItemPlace::Ground(t.outbound.at)
            );
        } else {
            assert_eq!(records.len(), 1);
            assert_eq!(records[0].trip.carrier, t.carrier);
            assert_eq!(records[0].trip.phase, phase);
            assert_eq!(
                records[0].dropped_count, 0,
                "native death already dropped cargo"
            );
        }
        if let Some(l) = cargo {
            assert_eq!(lot(&w, l.item).place, ItemPlace::Ground(at));
            assert_eq!(lot(&w, l.item).count, l.count);
        }
        if phase == LocalTradePhase::Return {
            assert_eq!(
                lot(&w, t.outbound.item).place,
                ItemPlace::Ground(t.buyer_home.offset(1, 1, 0))
            );
            assert!(records[0].trip.delivered_at.is_some());
        }
        let n = records.len();
        eprintln!(
            "F1_DEATH phase={:?} actor={:?} pos={:?} records={:?}",
            phase, t.carrier, at, records
        );
        w.step();
        assert_eq!(w.communities[ci(&w, a)].local_trade_interruptions.len(), n);
        none_done(&w, a, b, &t, initial);
        assert_eq!(yew(&w), 60);
    }
    #[test]
    fn independent_f1_l4_death_before_pickup() {
        death(LocalTradePhase::Pickup);
    }
    #[test]
    fn independent_f1_l4_death_after_pickup() {
        death(LocalTradePhase::Outbound);
    }
    #[test]
    fn independent_f1_l4_death_on_return() {
        death(LocalTradePhase::Return);
    }
    #[test]
    fn independent_f1_l5_reciprocal_refusal() {
        let (mut w, a, b, t) = cut(LocalTradePhase::Outbound);
        let initial = xp(&w, t.carrier);
        let pay = t.payment.unwrap();
        let shifted = t.buyer_home.offset(8, -9, 0);
        assert!(
            w.grid.walkable(shifted),
            "INCONCLUSIVE relocated payment ground"
        );
        w.items
            .iter_mut()
            .find(|it| it.id == pay.item)
            .unwrap()
            .place = ItemPlace::Ground(shifted);
        until_stop(&mut w, a, b, &t, initial);
        let r = &w.communities[ci(&w, a)].local_trade_interruptions;
        assert_eq!(r.len(), 1);
        assert_eq!(
            r[0].reason, "reciprocal lot refused",
            "INCONCLUSIVE actual refusal not reached"
        );
        assert!(r[0].trip.delivered_at.is_none());
        let at = r[0].at.unwrap();
        assert_eq!(lot(&w, t.outbound.item).place, ItemPlace::Ground(at));
        assert_eq!(lot(&w, pay.item).place, ItemPlace::Ground(shifted));
        assert_eq!(yew(&w), 60);
        eprintln!("F1_RECIPROCAL_REFUSED receipt={:?}", r[0]);
    }
    fn staged_interrupt(phase: LocalTradePhase) {
        let (mut w, a, b, t) = cut(phase);
        let initial = xp(&w, t.carrier);
        let i = ai(&w, t.carrier);
        let at = w.agents[i].pos;
        let path_pre = w.agents[i].path.clone();
        let next = Activity::Staying {
            why: Stay::Waiting,
            ticks_left: 20,
        };
        hf_sim::systems::decide::commit(&mut w, i, next.clone());
        assert_eq!(
            w.agents[i].activity, next,
            "INCONCLUSIVE staged commit not accepted"
        );
        let path_after_commit = w.agents[i].path.clone();
        w.step();
        none_done(&w, a, b, &t, initial);
        assert!(pending(&w, a).is_none());
        let r = &w.communities[ci(&w, a)].local_trade_interruptions;
        if phase == LocalTradePhase::Pickup {
            assert!(r.is_empty());
            assert_eq!(
                lot(&w, t.outbound.item).place,
                ItemPlace::Ground(t.outbound.at)
            );
        } else {
            assert_eq!(r.len(), 1);
            assert_eq!(r[0].trip.phase, phase);
            assert!(r[0].trip.delivered_at.is_none());
            let drop_at = r[0]
                .at
                .expect("INCONCLUSIVE no actual interruption location");
            let post = w.agents[ai(&w, t.carrier)].pos;
            eprintln!("F1_DROP_DIAGNOSTIC phase={:?} pre={:?} path_pre={:?} path_after_commit={:?} post={:?} receipt_at={:?} drop={:?}",phase,at,path_pre,path_after_commit,post,drop_at,lot(&w,t.outbound.item).place);
            assert_eq!(r[0].dropped_count, t.outbound.count);
            assert_eq!(drop_at,post,"INCONCLUSIVE actual receipt location differs from post-step actor; later motion unresolved");
            assert!(
                post == at || (post.dist(at) <= 1 && path_after_commit.contains(&post)),
                "INCONCLUSIVE native one-step path evidence"
            );
            assert_eq!(
                lot(&w, t.outbound.item).place,
                ItemPlace::Ground(drop_at),
                "RED physical drop differs from authoritative actual receipt location"
            );
            assert_eq!(lot(&w, t.outbound.item).count, t.outbound.count);
        }
        let n = r.len();
        eprintln!(
            "F1_STAGED_INTERRUPT phase={:?} trip={:?} pos={:?} receipt={:?}",
            phase, t, at, r
        );
        w.step();
        assert_eq!(w.communities[ci(&w, a)].local_trade_interruptions.len(), n);
        none_done(&w, a, b, &t, initial);
        assert_eq!(yew(&w), 60);
    }
    #[test]
    fn independent_f1_l3_staged_commit_before_pickup() {
        staged_interrupt(LocalTradePhase::Pickup);
    }
    #[test]
    fn independent_f1_l3_staged_commit_after_pickup() {
        staged_interrupt(LocalTradePhase::Outbound);
    }
    #[test]
    fn independent_f1_l6_staged_native_commit_return_interrupt() {
        let (mut w, a, b, t) = cut(LocalTradePhase::Return);
        let initial = xp(&w, t.carrier);
        let i = ai(&w, t.carrier);
        let at = w.agents[i].pos;
        let pay = t.payment.unwrap();
        // Explicit staged native public commit, not a claimed ordinary autonomous cancellation.
        let path_pre = w.agents[i].path.clone();
        let next = Activity::Staying {
            why: Stay::Waiting,
            ticks_left: 20,
        };
        hf_sim::systems::decide::commit(&mut w, i, next.clone());
        assert_eq!(
            w.agents[i].activity, next,
            "INCONCLUSIVE staged commit not accepted"
        );
        let path_after_commit = w.agents[i].path.clone();
        // Preserve genuine transient mismatch in actual snapshot; reconcile on next native tick.
        let mut restored = reload(&w);
        same_cut(&w, &restored);
        w.step();
        restored.step();
        same_cut(&w, &restored);
        none_done(&w, a, b, &t, initial);
        assert!(pending(&w, a).is_none());
        let r = &w.communities[ci(&w, a)].local_trade_interruptions;
        assert_eq!(r.len(), 1);
        assert!(r[0].trip.delivered_at.is_some());
        assert_eq!(r[0].trip.payment.unwrap().item, pay.item);
        assert_eq!(
            lot(&w, t.outbound.item).place,
            ItemPlace::Ground(t.buyer_home.offset(1, 1, 0))
        );
        let drop_at = r[0]
            .at
            .expect("INCONCLUSIVE no actual interruption location");
        let post = w.agents[ai(&w, t.carrier)].pos;
        eprintln!("F1_DROP_DIAGNOSTIC phase=Return pre={:?} path_pre={:?} path_after_commit={:?} post={:?} receipt_at={:?} drop={:?}",at,path_pre,path_after_commit,post,drop_at,lot(&w,pay.item).place);
        assert_eq!(r[0].dropped_count, pay.count);
        assert_eq!(drop_at,post,"INCONCLUSIVE actual receipt location differs from post-step actor; later motion unresolved");
        assert!(
            post == at || (post.dist(at) <= 1 && path_after_commit.contains(&post)),
            "INCONCLUSIVE native one-step path evidence"
        );
        assert_eq!(
            lot(&w, pay.item).place,
            ItemPlace::Ground(drop_at),
            "RED physical drop differs from authoritative actual receipt location"
        );
        assert_eq!(lot(&w, pay.item).count, pay.count);
        eprintln!(
            "F1_RETURN_INTERRUPTED actual receipt={:?} payplace={:?}",
            r[0],
            lot(&w, pay.item).place
        );
        w.step();
        assert_eq!(w.communities[ci(&w, a)].local_trade_interruptions.len(), 1);
        none_done(&w, a, b, &t, initial);
    }

    #[test]
    fn independent_f1_staged_leave_loaded_custody() {
        let (w, a, b, t) = cut(LocalTradePhase::Outbound);
        let mut nontrade = reload(&w);
        let mut exposed = w;
        let initial = xp(&exposed, t.carrier);
        let ix = ai(&exposed, t.carrier);
        let at = exposed.agents[ix].pos;
        // Matched mechanism control removes only local-trade association from existing physical cargo.
        // This is a staged direct native-function test, neither branch claims spontaneous departure.
        let source_ci = ci(&nontrade, a);
        nontrade.communities[source_ci].pending_local_trade = None;
        for (label, x) in [
            ("ordinary-cargo", &mut nontrade),
            ("trade-cargo", &mut exposed),
        ] {
            let actor = ai(x, t.carrier);
            let prior_yew = yew(x);
            let count = t.outbound.count;
            let prior_cause = *x.ledger.by_cause.get("-carried off").unwrap_or(&0);
            let prior_destroyed = *x.ledger.destroyed.get("Log").unwrap_or(&0);
            assert_eq!(lot(x, t.outbound.item).place, ItemPlace::Carried(t.carrier));
            assert_eq!(lot(x, t.outbound.item).count, count);
            hf_sim::systems::society::leave_valley(x, actor);
            assert!(!x.agents[ai(x, t.carrier)].alive, "RED departure prevented");
            let delta = *x.ledger.by_cause.get("-carried off").unwrap_or(&0) - prior_cause;
            let log_delta = *x.ledger.destroyed.get("Log").unwrap_or(&0) - prior_destroyed;
            let exact = x.items.iter().find(|it| it.id == t.outbound.item);
            eprintln!("F1_LEAVE_DIRECT label={} actor={:?} at={:?} tick={} exact_item={:?} yew_before={} yew_after={} carried_off_delta={} log_destroyed_delta={} pending={:?}",label,t.carrier,at,x.tick(),exact.map(|it|(&it.place,it.count)),prior_yew,yew(x),delta,log_delta,pending(x,a));
            if label == "ordinary-cargo" {
                assert_eq!(
                    delta, count as i64,
                    "RED ordinary carried-off accounting changed"
                );
                assert_eq!(log_delta, count as u64, "RED ordinary log disposal changed");
                assert!(
                    exact.is_none(),
                    "RED ordinary departure did not consume matched personal lot"
                );
                assert_eq!(yew(x), prior_yew - count);
            } else {
                assert_eq!(
                    delta, 0,
                    "RED generic carried-off ledger charged unsettled trade"
                );
                assert_eq!(
                    log_delta, 0,
                    "RED generic log disposal charged unsettled trade"
                );
                let e = exact.expect("RED unsettled local-trade lot missing on departure");
                assert_eq!(e.count, count);
                assert_eq!(e.place, ItemPlace::Ground(at));
                assert_eq!(e.material, t.outbound.material);
                assert_eq!(e.quality.to_bits(), t.outbound.quality.to_bits());
                assert_eq!(yew(x), prior_yew);
            }
            hf_sim::systems::society::reconcile_local_trades(x);
            none_done(x, a, b, &t, initial);
            assert!(pending(x, a).is_none());
            let rec = &x.communities[ci(x, a)].local_trade_interruptions;
            eprintln!("F1_LEAVE_RECEIPT label={} partial={:?}", label, rec);
            if label == "ordinary-cargo" {
                assert!(rec.is_empty());
            } else {
                assert_eq!(rec.len(), 1);
                assert_eq!(rec[0].trip.outbound.item, t.outbound.item);
                assert_eq!(rec[0].trip.outbound.count, count);
                assert!(rec[0].trip.delivered_at.is_none());
                assert_eq!(rec[0].dropped_count, count);
                assert_eq!(rec[0].at, Some(at));
            }
        }
        // Explicit custody acceptance: a named unsettled trade lot must have world-visible settlement,
        // not be treated as personal export solely because the actor leaves. Existing generic ledger
        // accounts quantity, but never substitutes an explicit local-trade lot disposition.
        assert!(exposed.items.iter().any(|x|x.id==t.outbound.item&&x.count==t.outbound.count),"RED unsettled local-trade lot consumed by generic carried-off path rather than separately settled");
    }
    #[test]
    fn independent_f1_real_caravan_formation_interrupts_loaded_trade() {
        use hf_sim::expedition::{CaravanState, Purpose};
        let (mut w, a, b, t) = cut(LocalTradePhase::Outbound);
        let initial = xp(&w, t.carrier);
        // Add adult cohort via native arrival API to meet real published caravan minimum; no caravan flag edits.
        let home = t.source_home;
        w.arrive_party(16, home, Some(a));
        w.rebuild_caches();
        w.ensure_nav();
        let site = w
            .overworld
            .sites
            .first()
            .expect("INCONCLUSIVE no native generated site")
            .id;
        let id = hf_sim::systems::expedition::form_caravan_led(
            &mut w,
            a,
            Purpose::Scout { site },
            Some(t.carrier),
        )
        .expect("INCONCLUSIVE native formation prerequisites unavailable");
        let c = w.overworld.caravans.iter().find(|c| c.id == id).unwrap();
        assert!(
            c.state == CaravanState::Forming && c.members.contains(&t.carrier),
            "INCONCLUSIVE native caravan did not select exact loaded carrier"
        );
        assert_eq!(w.agents[ai(&w, t.carrier)].caravan, Some(id));
        assert_eq!(
            lot(&w, t.outbound.item).place,
            ItemPlace::Carried(t.carrier)
        );
        eprintln!(
            "F1_FORMED actor={:?} id={} tick={} state={:?} target={:?} party={:?}",
            t.carrier,
            id,
            w.tick(),
            c.state,
            c.depart_tile,
            c.members
        );
        let stop = w.tick() + TICKS_PER_DAY;
        let mut partial = None;
        while w.tick() < stop {
            w.step();
            none_done(&w, a, b, &t, initial);
            if pending(&w, a).is_none() {
                let receipts = &w.communities[ci(&w, a)].local_trade_interruptions;
                assert_eq!(receipts.len(), 1);
                assert_eq!(receipts[0].trip.outbound.item, t.outbound.item);
                assert!(receipts[0].trip.delivered_at.is_none());
                let exact = lot(&w, t.outbound.item);
                assert_eq!(exact.count, t.outbound.count);
                assert!(matches!(exact.place, ItemPlace::Ground(_)));
                eprintln!(
                    "F1_FORM_INTERRUPTED tick={} receipt={:?} exact={:?}",
                    w.tick(),
                    receipts[0],
                    exact.place
                );
                partial = Some(w.tick());
                break;
            }
        }
        assert!(
            partial.is_some(),
            "RED forming caravan did not settle prior local trade"
        );
        let deadline = w.tick() + TICKS_PER_DAY + 200;
        while w.tick() < deadline {
            w.step();
            if w.overworld.away.iter().any(|x| x.id == t.carrier) {
                let c = w.overworld.caravans.iter().find(|c| c.id == id).unwrap();
                assert!(c.members.contains(&t.carrier));
                assert!(matches!(c.state, CaravanState::Outbound { .. }));
                let e = lot(&w, t.outbound.item);
                eprintln!(
                    "F1_FORM_DEPARTED actor={:?} caravan={} tick={} actual={:?} exact_lot={:?}",
                    t.carrier,
                    id,
                    w.tick(),
                    c.state,
                    e.place
                );
                assert_eq!(e.count, t.outbound.count);
                assert!(matches!(e.place, ItemPlace::Ground(_)));
                assert_eq!(events(&w, a, b, t.carrier), 0);
                assert_eq!(w.communities[ci(&w, a)].last_trade, 0);
                assert_eq!(
                    w.overworld
                        .away
                        .iter()
                        .find(|x| x.id == t.carrier)
                        .unwrap()
                        .skills
                        .get(Skill::Hauling)
                        .xp
                        .to_bits(),
                    initial
                );
                return;
            }
        }
        panic!("INCONCLUSIVE genuine formed caravan did not take exact actor off map within fixed horizon");
    }
}
