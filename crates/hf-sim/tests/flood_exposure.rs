//! OST-1541. Isolate exposure time from the normal hourly spoilage system.
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{EventId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::TileFlags;
use hf_sim::World;

/// A flat meadow, one person asleep by a stockpile tile.
fn territory(seed: u64) -> (World, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let store = TilePos::new(32, 30, 2);
    let who = w.spawn_agent(hf_sim::agents::Species::Person, store.offset(2, 0, 0));
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    w.agents[i].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + TICKS_PER_DAY,
    };
    (w, store)
}

/// Cover `at` with flood water, as floods.rs `rise` does, and record the flood's row.
fn flood(w: &mut World, at: TilePos) -> EventId {
    let mut t = w.grid.get(at);
    t.flags = t.flags.with(TileFlags::WATER);
    w.grid.set(at, t);
    w.flooded.insert(at);
    let tick = w.meta.tick;
    let ev = w.events.push(
        tick,
        Some(at),
        Severity::Major,
        EventKind::Flooded { tiles: 1 },
    );
    w.waters.flood_event = Some(ev);
    ev
}

#[test]
fn the_time_under_water_belongs_to_the_food() {
    use hf_sim::items::ItemPlace::Ground;
    let sample = TICKS_PER_DAY + 21 * TICKS_PER_HOUR + 53;
    let (mut initial, at) = territory(1333);
    let dry = at.offset(-1, 0, 0);
    initial.meta.tick = sample - TICKS_PER_DAY;
    let cause = flood(&mut initial, at);
    let id = initial.create_lone_item(ItemKind::Meal, 8, Ground(dry), 1.0, "test");
    let mut mismatches = Vec::new();
    for (name, begin, end) in [
        ("dry", sample, sample),
        ("full day", sample - TICKS_PER_DAY + 1, sample + 1),
        ("early half day", sample - TICKS_PER_DAY / 2, sample),
        ("late half day", sample - TICKS_PER_DAY / 2 + 1, sample + 1),
        ("one before", sample - 1, sample),
        ("one during", sample, sample + 1),
        ("one after", sample + 1, sample + 2),
        ("full day after", sample + 1, sample + 1 + TICKS_PER_DAY),
    ] {
        let mut w = initial.clone();
        for t in sample - TICKS_PER_DAY + 1..=end.max(sample + 2) {
            w.meta.tick = t;
            w.items.iter_mut().find(|i| i.id == id).unwrap().place =
                Ground(if (begin..end).contains(&t) { at } else { dry });
            hf_sim::cascade::step(&mut w);
        }
        assert_eq!(hf_sim::economy::live_counts(&w.items), w.ledger.expected());
        let remaining = w.items.iter().find(|i| i.id == id).unwrap().count;
        let losses = w
            .events
            .pending
            .iter()
            .filter_map(|e| match &e.kind {
                EventKind::Drenched {
                    at: site,
                    count,
                    cause: from,
                    ..
                } => {
                    assert_eq!((*site, *from, *count), (at, cause, 2));
                    Some(e.id)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        let lost_day = end - begin == TICKS_PER_DAY;
        if remaining != if lost_day { 6 } else { 8 }
            || losses.len() != usize::from(lost_day)
            || w.vermin.len() != losses.len()
        {
            mismatches.push((name, remaining, losses.len(), w.vermin.len()));
        }
    }
    assert!(
        mismatches.is_empty(),
        "window, meals left, losses, outbreaks: {mismatches:?}"
    );
}

fn advance(w: &mut World, n: u64) {
    for _ in 0..n {
        w.meta.tick += 1;
        hf_sim::cascade::step(w);
    }
}

#[test]
fn a_rescued_portion_keeps_its_own_clock_through_a_second_flood() {
    use hf_sim::items::ItemPlace::{Carried, Ground};
    use hf_sim::systems::{settlement, work};
    use hf_sim::work::{DesignationKind, Plan, Step};
    let (mut base, at) = territory(1333);
    let who = base.agents[0].id;
    let lot = base.create_lone_item(ItemKind::Meal, 8, Ground(at), 1.0, "test");
    let first = flood(&mut base, at);
    advance(&mut base, TICKS_PER_DAY / 2);
    // Split with a real pickup. Stage a save while four meals are in hand.
    let d = settlement::make(&mut base, DesignationKind::Haul, at, 7);
    base.agents[0].pos = at;
    base.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: d.id,
            cursor: 0,
            label: "rescue".into(),
            steps: vec![Step::PickUp {
                item: lot,
                count: 4,
            }],
        },
    };
    base.designations.push(d);
    work::run(&mut base, 0);
    assert_eq!(base.items.len(), 2);
    let part = base
        .items
        .iter()
        .position(|i| i.place == Carried(who))
        .unwrap();
    assert!(base
        .items
        .iter()
        .all(|i| i.count == 4 && i.flood_ticks == TICKS_PER_DAY / 2));
    let mut equal = base.clone();
    work::put_down(&mut equal, part, at);
    assert_eq!(equal.items.len(), 1);
    assert_eq!(equal.items[0].flood_ticks, TICKS_PER_DAY / 2);
    let bytes = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&base)).unwrap();
    let mut restored = hf_sim::save::decode(&bytes).unwrap().restore();
    for w in [&mut base, &mut restored] {
        // The other four spend another quarter day in the water.
        advance(w, TICKS_PER_DAY / 4);
        w.flooded.clear();
        w.waters.flood_event = None;
        let mut tile = w.grid.get(at);
        tile.flags = tile.flags.without(TileFlags::WATER);
        w.grid.set(at, tile);
        work::put_down(w, part, at);
        assert_eq!(w.items.len(), 2);
        let fresh = w.create_item(ItemKind::Meal, 1, Ground(at), 1.0, "fresh");
        assert_eq!(w.items.len(), 3);
        advance(w, TICKS_PER_DAY);
        assert!(w.vermin.is_empty());
        let second = flood(w, at);
        assert_ne!(first, second);
        advance(w, TICKS_PER_DAY / 4 - 1);
        assert_eq!(w.items.iter().map(|it| it.count).sum::<u32>(), 9);
        advance(w, 1);
        let old = w.items.iter().find(|i| i.id == lot).unwrap();
        assert_eq!((old.count, old.flood_ticks), (3, 0));
        assert_eq!(
            (w.items[part].count, w.items[part].flood_ticks),
            (4, TICKS_PER_DAY * 3 / 4)
        );
        assert_eq!(
            w.items.iter().find(|i| i.id == fresh).unwrap().flood_ticks,
            TICKS_PER_DAY / 4
        );
        assert_eq!(w.vermin.len(), 1);
        let loss = w
            .events
            .pending
            .iter()
            .find(|e| e.id == w.vermin[0].cause)
            .unwrap();
        assert!(
            matches!(loss.kind, EventKind::Drenched { at: site, count: 1, cause, .. } if cause == second && site == at)
        );
        assert_eq!(hf_sim::economy::live_counts(&w.items), w.ledger.expected());
    }
    assert_eq!(
        hf_sim::digest::digest(&base),
        hf_sim::digest::digest(&restored)
    );
}

#[test]
fn only_the_current_floor_and_the_observed_tick_are_charged() {
    use hf_sim::items::ItemPlace::Ground;
    let (mut w, at) = territory(1333);
    w.create_lone_item(ItemKind::Meal, 8, Ground(at), 1.0, "test");
    flood(&mut w, at);
    let saved = hf_sim::save::encode(&hf_sim::save::snapshot::Snapshot::capture(&w)).unwrap();
    assert!(!saved.windows(11).any(|c| c == b"flood_ticks"));
    let mut w = hf_sim::save::decode(&saved).unwrap().restore();
    w.meta.tick = TICKS_PER_DAY * 9 + 21 * TICKS_PER_HOUR + 53;
    hf_sim::cascade::step(&mut w);
    hf_sim::cascade::step(&mut w);
    assert_eq!(w.items[0].flood_ticks, 1);
    w.items[0].place = Ground(at.offset(0, 0, 1));
    advance(&mut w, TICKS_PER_DAY);
    assert_eq!(w.items[0].flood_ticks, 1);
    assert_eq!(w.items[0].count, 8);
    assert!(w.vermin.is_empty());
}

#[test]
fn roof_loss_and_ordinary_spoilage_do_not_charge_a_submerged_lot_twice() {
    use hf_sim::items::ItemPlace::Ground;
    let (mut w, at) = territory(1333);
    w.create_lone_item(ItemKind::Meal, 8, Ground(at), 1.0, "test");
    let dry = at.offset(-1, 0, 0);
    w.create_lone_item(ItemKind::Meal, 8, Ground(dry), 1.0, "test");
    w.weather.sky = hf_sim::systems::weather::Sky::Rain;
    let water = flood(&mut w, at);
    let roof = w.events.push(
        w.meta.tick,
        Some(at),
        Severity::Minor,
        EventKind::Burned {
            at,
            what: "roof".into(),
        },
    );
    w.cascades.unroofed.insert(at, (roof, w.meta.tick));
    for _ in 0..TICKS_PER_DAY {
        w.meta.tick += 1;
        hf_sim::systems::spoil::step(&mut w);
        hf_sim::cascade::step(&mut w);
    }
    assert_eq!((w.items[0].count, w.items[0].rot), (6, 0.75));
    assert!(w.items[1].rot > 0.0);
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::RainSpoiled { .. })));
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Drenched { cause, .. } if cause == water)));
}

#[test]
fn the_session_records_the_real_loss_once_across_reload() {
    use hf_sim::chronicle::Chronicle;
    use hf_sim::items::ItemPlace::Ground;
    use hf_sim::{debuglog, digest, Session};
    let (mut w, at) = territory(1333);
    w.create_lone_item(ItemKind::Meal, 8, Ground(at), 1.0, "test");
    let source = flood(&mut w, at);
    advance(&mut w, TICKS_PER_DAY - 2);
    assert!(w.vermin.is_empty());
    // A sleeping resident can leave a short capture entirely empty.
    // Wake them for a real, unconstrained decision in both branches.
    w.agents[0].activity = Activity::Idle;
    w.agents[0].idle_ticks = 0;
    let mut live = Session::new(w, Chronicle::working().unwrap());
    live.write_pending().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("pantry.hfsave");
    hf_sim::save::write(&live.world, &mut live.chronicle, &slot).unwrap();
    let (loaded, history) = hf_sim::save::read(&slot).unwrap();
    let mut resumed = Session::new(loaded, history);
    let run = |s: &mut Session| {
        s.step().unwrap();
        assert_eq!(s.world.items[0].count, 8);
        s.step().unwrap();
        assert_eq!(s.world.items[0].count, 6);
        s.step().unwrap();
        let rows = s.chronicle.recent(Severity::Minor, 20).unwrap();
        let causes = rows
            .iter()
            .filter_map(|(_, _, _, detail)| {
                match serde_json::from_str::<EventKind>(detail).unwrap() {
                    EventKind::Drenched {
                        at, count, cause, ..
                    } => Some((at, count, cause)),
                    _ => None,
                }
            })
            .collect::<Vec<_>>();
        assert_eq!(causes, [(at, 2, source)]);
        assert_eq!(s.world.vermin.len(), 1);
        (digest::digest(&s.world), rows)
    };
    let expected = run(&mut live);
    let dest = dir.path().join("capture");
    debuglog::configure_recorder(dest.clone(), Vec::new()).unwrap();
    let got = run(&mut resumed);
    debuglog::disable();
    assert_eq!(expected, got);
    let trace = std::fs::read_to_string(dest.join("trace-0000000000.jsonl")).unwrap();
    assert!(trace.contains("decide"));
}

#[test]
fn nearby_and_overlapping_floods_use_exact_coordinates() {
    use hf_sim::items::ItemPlace::Ground;
    let (mut w, at) = territory(1333);
    flood(&mut w, at);
    // A dry floor shares both horizontal coordinates. A second wet site
    // 16 tiles away also maps to the same lookup slot.
    let other = at.offset(0, 16, 0);
    w.flooded.insert(other);
    for pos in [at, at.offset(0, 0, 1), other, at.offset(0, -16, 0)] {
        w.create_lone_item(ItemKind::Meal, 4, Ground(pos), 1.0, "test");
    }
    advance(&mut w, 7);
    w.flooded.remove(&at);
    advance(&mut w, 3);
    assert_eq!(
        w.items.iter().map(|i| i.flood_ticks).collect::<Vec<_>>(),
        [7, 0, 10, 0]
    );
}
