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

/// Two communities twenty-eight tiles apart: A has sixty logs and no meals, B a hundred and
/// twenty meals and no logs, so A sends logs and B can spare meals.
fn trade_world(seed: u64) -> (World, TilePos, TilePos) {
    let mut w = meadow(seed);
    w.meta.founding_site = TilePos::new(18, 30, 2);
    w.found_party(5);
    let a_home = TilePos::new(18, 30, 2);
    let b_home = TilePos::new(46, 30, 2);
    let b_cid = w.found_community(b_home);
    w.arrive_party(5, b_home, Some(b_cid));
    // The parties arrive with logs and meals of their own; only what is laid out here counts.
    w.items
        .retain(|it| !matches!(it.kind, ItemKind::Meal | ItemKind::Log));
    w.meta.autoplan = false;
    w.drop_item(ItemKind::Log, 60, TilePos::new(20, 32, 2));
    w.drop_item(ItemKind::Meal, 120, b_home.offset(2, 2, 0));
    (w, a_home, b_home)
}

/// Loose stacks of a kind within `radius` tiles of `at`.
fn stock_within(w: &World, kind: ItemKind, at: TilePos, radius: i32) -> u32 {
    w.items
        .iter()
        .filter(|it| {
            it.kind == kind
                && matches!(it.place, hf_sim::items::ItemPlace::Ground(p) if p.dist(at) <= radius)
        })
        .map(|it| it.count)
        .sum()
}

/// What lies at a home: its own stores are within a few tiles of it.
fn at_home(w: &World, kind: ItemKind, home: TilePos) -> u32 {
    stock_within(w, kind, home, 4)
}

/// Step until a carrier has set out with a load; returns the `Traded` events seen. Other
/// trades are held off for a day, so that one trip can be followed on its own.
fn until_set_out(w: &mut World) -> usize {
    let mut traded = 0;
    for _ in 0..TICKS_PER_DAY * 3 {
        if !w.meta.trade_trips.is_empty() {
            let now = w.tick();
            for c in w.communities.iter_mut() {
                c.last_trade = now;
            }
            return traded;
        }
        w.step();
        traded += events_of(w, |k| matches!(k, EventKind::Traded { .. }));
    }
    panic!("no carrier set out in three days");
}

/// Whether the trip that set out at `set_out` is still on the road.
fn on_the_road(w: &World, set_out: u64) -> Option<&hf_sim::society::TradeTrip> {
    w.meta.trade_trips.iter().find(|t| t.set_out == set_out)
}

/// #1452: the load was set down at the far home in the tick the carrier set out, and the carrier's
/// walk moved nothing. The goods leave the giver's stacks with the carrier, reach the far home
/// only when the carrier does, and what comes back reaches the first home only when the carrier
/// is home; the trade is recorded then, once.
#[test]
fn trade_goods_reach_the_far_home_when_the_carrier_does() {
    let (mut w, a_home, b_home) = trade_world(63);
    let mut traded = until_set_out(&mut w);
    let trip = w.meta.trade_trips[0].clone();
    let carrier = w.agents.iter().position(|a| a.id == trip.carrier).unwrap();
    let n = trip.load.n;
    assert!(n > 0);
    assert_eq!(trip.load.kind, ItemKind::Log);
    assert_eq!(
        stock_within(&w, ItemKind::Log, a_home, 20),
        60 - n,
        "taken at set-out"
    );
    assert_eq!(
        at_home(&w, ItemKind::Log, b_home),
        0,
        "nothing is at the far home the tick the carrier sets out"
    );
    assert!(
        w.agents[carrier].pos.dist(b_home) > 6,
        "the carrier has a way to go"
    );
    // On the road, the far home gains nothing and the near home's meals stay away.
    while on_the_road(&w, trip.set_out).is_some_and(|t| !t.delivered) {
        assert_eq!(
            at_home(&w, ItemKind::Log, b_home),
            0,
            "no logs before the carrier"
        );
        assert_eq!(
            at_home(&w, ItemKind::Meal, a_home),
            0,
            "no meals before the carrier"
        );
        w.step();
        traded += events_of(&w, |k| matches!(k, EventKind::Traded { .. }));
        assert!(w.tick() < TICKS_PER_DAY * 6, "the carrier got there");
    }
    // Delivered: with the carrier at the door, and the meals still with them.
    assert!(
        w.agents[carrier].pos.dist(b_home) <= 10,
        "set down when the carrier is at the far home, not elsewhere"
    );
    assert_eq!(at_home(&w, ItemKind::Log, b_home), n);
    assert_eq!(
        at_home(&w, ItemKind::Meal, a_home),
        0,
        "the meals are not home yet"
    );
    assert_eq!(traded, 0, "and the trade is not yet recorded");
    // Home again.
    while on_the_road(&w, trip.set_out).is_some() {
        w.step();
        traded += events_of(&w, |k| matches!(k, EventKind::Traded { .. }));
        assert!(w.tick() < TICKS_PER_DAY * 6, "the carrier got home");
    }
    assert_eq!(traded, 1, "recorded once, when it is done");
    assert_eq!(
        at_home(&w, ItemKind::Meal, a_home),
        8,
        "meals set down at home"
    );
    assert_eq!(stock_within(&w, ItemKind::Log, a_home, 20), 60 - n);
    assert_eq!(at_home(&w, ItemKind::Log, b_home), n);
}

/// #1452: a carrier who dies on the road leaves the goods where they fall; nothing reaches the
/// far home and no trade is recorded.
#[test]
fn a_carrier_who_dies_on_the_road_leaves_the_goods_there() {
    let (mut w, a_home, b_home) = trade_world(63);
    until_set_out(&mut w);
    let trip = w.meta.trade_trips[0].clone();
    let body = w.agents.iter().find(|a| a.id == trip.carrier).unwrap().pos;
    assert!(
        body.dist(b_home) > 6,
        "the carrier is not yet at the far home"
    );
    hf_sim::systems::life::die(&mut w, trip.carrier, "a test".into());
    let mut traded = 0;
    for _ in 0..hf_sim::time::TICKS_PER_HOUR * 2 {
        w.step();
        traded += events_of(&w, |k| matches!(k, EventKind::Traded { .. }));
    }
    assert!(on_the_road(&w, trip.set_out).is_none(), "the trip is over");
    assert_eq!(traded, 0, "no trade is recorded");
    assert_eq!(
        at_home(&w, ItemKind::Log, b_home),
        0,
        "nothing reaches the far home"
    );
    assert!(
        stock_within(&w, ItemKind::Log, body, 1) >= trip.load.n,
        "the load lies where the carrier fell"
    );
    assert_eq!(at_home(&w, ItemKind::Meal, a_home), 0);
}

/// #1452: a trip on the road is part of the save.
#[test]
fn a_trip_on_the_road_survives_a_save() {
    use hf_sim::chronicle::Chronicle;
    let (mut w, _, b_home) = trade_world(63);
    until_set_out(&mut w);
    let trip = w.meta.trade_trips[0].clone();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("trip.hfsave");
    hf_sim::save::write(&w, &mut Chronicle::in_memory().unwrap(), &path).unwrap();
    let mut w = hf_sim::save::read(&path).unwrap().0;
    assert_eq!(w.meta.trade_trips, vec![trip.clone()]);
    for _ in 0..TICKS_PER_DAY * 3 {
        if on_the_road(&w, trip.set_out).is_none() {
            break;
        }
        w.step();
    }
    assert!(
        on_the_road(&w, trip.set_out).is_none(),
        "the loaded trip finishes"
    );
    assert_eq!(at_home(&w, ItemKind::Log, b_home), trip.load.n);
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
