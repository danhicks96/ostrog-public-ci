//! #319: the first chaos cascade family, causally recorded (docs/design-emergence.md):
//! a flood drowns a stockpile, the drenched grain rots, the rot draws vermin, the vermin
//! bite a sleeper, the bite festers. Every step holds the previous step's event row — the
//! conditions.rs cause machinery, so the chronicle can trace the whole spiral (D9: history
//! is recorded, never invented). No step fires without the recorded row before it.

use hf_sim::body::WoundKind;
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{EventId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::TileFlags;
use hf_sim::World;

/// A flat meadow, one person asleep by a stockpile tile.
fn territory(seed: u64) -> (World, usize, TilePos) {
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
    (w, i, store)
}

/// Cover `at` with flood water, as floods.rs `rise` does, and record the flood's row.
fn flood(w: &mut World, at: TilePos) -> EventId {
    flood_tiles(w, &[at])
}

fn flood_tiles(w: &mut World, sites: &[TilePos]) -> EventId {
    for &at in sites {
        let mut t = w.grid.get(at);
        t.flags = t.flags.with(TileFlags::WATER);
        w.grid.set(at, t);
        w.flooded.insert(at);
    }
    let tick = w.meta.tick;
    let ev = w.events.push(
        tick,
        sites.first().copied(),
        Severity::Major,
        EventKind::Flooded {
            tiles: sites.len() as u32,
        },
    );
    w.waters.flood_event = Some(ev);
    ev
}

/// Keep the original night checks, running the cascade throughout the
/// interval so sustained submersion is observed rather than inferred.
fn night(w: &mut World, d: u64) {
    let until = d * TICKS_PER_DAY + 21 * TICKS_PER_HOUR + 53;
    while w.meta.tick < until {
        w.meta.tick += 1;
        hf_sim::cascade::step(w);
    }
}

fn find(w: &World, f: impl Fn(&EventKind) -> bool) -> Option<EventId> {
    w.events.pending.iter().find(|e| f(&e.kind)).map(|e| e.id)
}

fn cause_of(w: &World, id: EventId) -> EventId {
    let e = w.events.pending.iter().find(|e| e.id == id).unwrap();
    match &e.kind {
        EventKind::Drenched { cause, .. }
        | EventKind::VerminDrawn { cause, .. }
        | EventKind::VerminBite { cause, .. }
        | EventKind::Festered { cause, .. } => *cause,
        _ => panic!("event {id:?} holds no cascade cause"),
    }
}

#[test]
fn a_flood_cascades_to_rot_vermin_bite_and_fester() {
    let (mut w, sleeper, store) = territory(7);
    w.drop_item(ItemKind::GrainSheaf, 40, store);
    let flood = flood(&mut w, store);
    // Night one: the grain under water rots, and the rot draws vermin.
    night(&mut w, 1);
    let drench = find(
        &w,
        |k| matches!(k, EventKind::Drenched { at, .. } if *at == store),
    )
    .expect("the drenched grain rotted with a recorded row");
    assert_eq!(cause_of(&w, drench), flood, "the rot holds the flood's row");
    let vermin = find(
        &w,
        |k| matches!(k, EventKind::VerminDrawn { at, .. } if *at == store),
    )
    .expect("the rot drew vermin");
    assert_eq!(
        cause_of(&w, vermin),
        drench,
        "the vermin hold the rot's row"
    );
    assert!(
        w.vermin.iter().any(|v| v.at == store),
        "an outbreak is tracked at the stockpile"
    );
    assert!(
        w.items
            .iter()
            .all(|it| it.kind != ItemKind::GrainSheaf || it.count < 40),
        "the flooded stack lost a share to the rot"
    );
    // The nights after: the vermin bite the sleeper, and the bite festers.
    let mut bite = None;
    for d in 2..14 {
        night(&mut w, d);
        if let Some(b) = find(&w, |k| matches!(k, EventKind::VerminBite { .. })) {
            bite = Some(b);
            break;
        }
    }
    let bite = bite.expect("the vermin bit the sleeper within a fortnight");
    assert_eq!(
        cause_of(&w, bite),
        vermin,
        "the bite holds the vermin's row"
    );
    let festered =
        find(&w, |k| matches!(k, EventKind::Festered { .. })).expect("the bite festered, recorded");
    assert_eq!(
        cause_of(&w, festered),
        bite,
        "the fester holds the bite's row"
    );
    let a = &w.agents[sleeper];
    assert!(
        a.body
            .wounds
            .iter()
            .any(|wd| wd.kind == WoundKind::Puncture && wd.infected),
        "the sleeper carries the festering bite"
    );
}

#[test]
fn no_recorded_flood_no_cascade() {
    // Flood water with no recorded flood row: nothing is taken by chance alone (D9).
    let (mut w, _i, store) = territory(11);
    w.drop_item(ItemKind::GrainSheaf, 40, store);
    let mut t = w.grid.get(store);
    t.flags = t.flags.with(TileFlags::WATER);
    w.grid.set(store, t);
    w.flooded.insert(store);
    assert!(w.waters.flood_event.is_none());
    night(&mut w, 1);
    assert!(
        find(&w, |k| matches!(k, EventKind::Drenched { .. })).is_none(),
        "no flood row, no recorded rot"
    );
    assert!(w.vermin.is_empty(), "no rot row, no vermin");
    assert!(
        w.items
            .iter()
            .any(|it| it.kind == ItemKind::GrainSheaf && it.count == 40),
        "the grain is untouched"
    );
}

// D32 protects the individual item from rot. An ordinary hide beside it can still spoil.
#[test]
fn flood_rot_respects_the_story_on_each_hide_across_a_save() {
    use hf_sim::digest::digest;
    use hf_sim::items::ItemPlace;
    for (wet, storied, fresh) in [
        (false, true, true),
        (true, false, true),
        (true, true, true),
        (true, true, false),
    ] {
        let (mut w, _, at) = territory(1333);
        let place = ItemPlace::Ground(at);
        let story = hf_sim::legend::Story {
            name: Some("Winter's End".into()),
            wear: 0.8,
            ..Default::default()
        };
        let trophy = storied.then(|| {
            let id = w.create_lone_item(ItemKind::Hide, 1, place, 0.9, "trophy");
            let hide = w.items.iter_mut().find(|it| it.id == id).unwrap();
            hide.story = Some(Box::new(story.clone()));
            hide.rot = 0.25;
            id
        });
        let plain = fresh.then(|| w.create_lone_item(ItemKind::Hide, 4, place, 0.9, "fresh"));
        let source = wet.then(|| flood(&mut w, at));
        let dir = tempfile::tempdir().unwrap();
        let slot = dir.path().join("trophy.hfsave");
        let mut history = hf_sim::chronicle::Chronicle::working().unwrap();
        hf_sim::save::write(&w, &mut history, &slot).unwrap();
        let (mut restored, _) = hf_sim::save::read(&slot).unwrap();
        night(&mut w, 1);
        night(&mut restored, 1);
        assert_eq!(digest(&w), digest(&restored));
        assert_eq!(w.ledger.expected(), hf_sim::economy::live_counts(&w.items));
        if let Some(id) = trophy {
            let hide = w.items.iter().find(|it| it.id == id).expect("D32 keepsake");
            assert_eq!((hide.count, hide.place, hide.rot), (1, place, 0.25));
            assert_eq!(hide.story.as_deref(), Some(&story));
        }
        if let Some(id) = plain {
            let hide = w.items.iter().find(|it| it.id == id).unwrap();
            assert_eq!(hide.count, if wet { 3 } else { 4 });
        }
        let losses: Vec<_> = w
            .events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Drenched { .. }))
            .collect();
        if wet && fresh {
            assert_eq!(losses.len(), 1);
            let loss = losses[0];
            assert!(
                matches!(loss.kind, EventKind::Drenched {count: 1, cause, ..} if Some(cause) == source)
            );
            assert_eq!(w.vermin.len(), 1);
            assert_eq!(cause_of(&w, w.vermin[0].row), loss.id);
        } else {
            assert!(losses.is_empty());
            assert!(w.vermin.is_empty());
            assert!(!w.events.pending.iter().any(|e| matches!(
                e.kind,
                EventKind::VerminDrawn { .. }
                    | EventKind::VerminBite { .. }
                    | EventKind::Festered { .. }
            )));
        }
    }
}

#[test]
fn a_keepsake_does_not_replace_the_cause_of_an_existing_outbreak() {
    let (mut w, _, at) = territory(1333);
    w.drop_item(ItemKind::Meal, 1, at);
    flood(&mut w, at);
    night(&mut w, 1);
    let original = w.vermin.clone();
    assert_eq!(original.len(), 1);
    let id = w.create_lone_item(
        ItemKind::Hide,
        1,
        hf_sim::items::ItemPlace::Ground(at),
        0.9,
        "trophy",
    );
    w.items.iter_mut().find(|it| it.id == id).unwrap().story = Some(Box::default());
    w.events.drain();
    night(&mut w, 2);
    assert_eq!(w.vermin, original);
    assert!(find(&w, |k| matches!(
        k,
        EventKind::Drenched { .. } | EventKind::VerminDrawn { .. }
    ))
    .is_none());
    assert!(w.items.iter().any(|it| it.id == id));
}

#[test]
fn the_cascade_is_deterministic() {
    fn run() -> (EventId, EventId, EventId, EventId) {
        let (mut w, _sleeper, store) = territory(7);
        w.drop_item(ItemKind::GrainSheaf, 40, store);
        let flood = flood(&mut w, store);
        night(&mut w, 1);
        let drench = find(&w, |k| matches!(k, EventKind::Drenched { .. })).unwrap();
        let vermin = find(&w, |k| matches!(k, EventKind::VerminDrawn { .. })).unwrap();
        let mut bite = None;
        for d in 2..14 {
            night(&mut w, d);
            if let Some(b) = find(&w, |k| matches!(k, EventKind::VerminBite { .. })) {
                bite = Some(b);
                break;
            }
        }
        (flood, drench, vermin, bite.unwrap())
    }
    assert_eq!(run(), run(), "same seed, same cascade rows");
}

fn mixed_store(w: &mut World, at: TilePos, reverse: bool) {
    let mut stacks = [
        (ItemKind::Meal, 4),
        (ItemKind::Berries, 8),
        (ItemKind::Meal, 4),
    ];
    if reverse {
        stacks.swap(0, 1);
    }
    for (kind, count) in stacks {
        w.create_lone_item(
            kind,
            count,
            hf_sim::items::ItemPlace::Ground(at),
            1.0,
            "test",
        );
    }
}

fn remaining(w: &World, at: TilePos, kind: ItemKind) -> u32 {
    w.items
        .iter()
        .filter(|i| i.place == hf_sim::items::ItemPlace::Ground(at) && i.kind == kind)
        .map(|i| i.count)
        .sum()
}

#[test]
fn flood_names_the_actual_losses_at_each_store_in_either_stack_order() {
    for reverse in [false, true] {
        let (mut w, _, at) = territory(1333);
        let other = at.offset(20, 0, 0);
        let dry = at.offset(0, 1, 0);
        mixed_store(&mut w, at, reverse);
        w.drop_item(ItemKind::Meal, 4, other);
        w.drop_item(ItemKind::Meal, 8, dry);
        let source = flood_tiles(&mut w, &[at, other]);
        night(&mut w, 1);

        assert_eq!(remaining(&w, at, ItemKind::Meal), 6);
        assert_eq!(remaining(&w, at, ItemKind::Berries), 6);
        assert_eq!(remaining(&w, other, ItemKind::Meal), 3);
        assert_eq!(remaining(&w, dry, ItemKind::Meal), 8);
        assert_eq!(w.ledger.expected(), hf_sim::economy::live_counts(&w.items));
        let rows: Vec<_> = w
            .events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Drenched { .. }))
            .collect();
        assert_eq!(rows.len(), 2);
        assert_eq!(w.vermin.len(), 2);
        for (site, n, recorded, shown) in [
            (at, 4, "2 berries and 2 meals", "2 berries and 2 meals"),
            (other, 1, "1 meals", "1 meal"),
        ] {
            let row = rows.iter().find(|e| e.at == Some(site)).unwrap();
            let EventKind::Drenched {
                at,
                what,
                count,
                cause,
            } = &row.kind
            else {
                unreachable!()
            };
            assert_eq!((*at, *count, *cause), (site, n, source));
            assert_eq!(what, recorded);
            assert_eq!(
                hf_sim::view::narrate::line(&w, row),
                format!("The flood water spoiled {shown} where it stood.")
            );
            let outbreak = w.vermin.iter().find(|v| v.at == site).unwrap();
            assert_eq!(cause_of(&w, outbreak.row), row.id);
        }
    }
}

#[test]
fn rain_names_each_loss_with_the_burned_roof_as_cause() {
    for reverse in [false, true] {
        let (mut w, _, at) = territory(1333);
        mixed_store(&mut w, at, reverse);
        let burned = w.events.push(
            w.meta.tick,
            Some(at),
            Severity::Notable,
            EventKind::Burned {
                at,
                what: "roof".into(),
            },
        );
        hf_sim::cascade::step(&mut w);
        w.weather.sky = hf_sim::systems::weather::Sky::Rain;
        for h in 9..=14 {
            w.meta.tick = h * TICKS_PER_HOUR + 53;
            hf_sim::cascade::step(&mut w);
        }
        assert_eq!(remaining(&w, at, ItemKind::Meal), 6);
        assert_eq!(remaining(&w, at, ItemKind::Berries), 6);
        assert_eq!(w.ledger.expected(), hf_sim::economy::live_counts(&w.items));
        let rows: Vec<_> = w
            .events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::RainSpoiled { .. }))
            .collect();
        assert_eq!(rows.len(), 1);
        let row = rows[0];
        let EventKind::RainSpoiled {
            what, count, cause, ..
        } = &row.kind
        else {
            unreachable!()
        };
        assert_eq!((*count, *cause), (4, burned));
        assert_eq!(what, "2 berries and 2 meals");
        assert_eq!(
            hf_sim::view::narrate::line(&w, row),
            "The rain came in where the roof had gone and spoiled 2 berries and 2 meals."
        );
        assert_eq!(w.vermin.len(), 1);
        assert_eq!(cause_of(&w, w.vermin[0].row), row.id);
    }
}

#[test]
fn mixed_flood_loss_survives_a_save_before_and_after_the_night() {
    let (mut w, _, at) = territory(1333);
    mixed_store(&mut w, at, false);
    let cause = flood(&mut w, at);
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("store.hfsave");
    let mut history = hf_sim::chronicle::Chronicle::working().unwrap();
    history.record(&w.events.drain()).unwrap();
    hf_sim::save::write(&w, &mut history, &slot).unwrap();
    let (mut restored, mut history) = hf_sim::save::read(&slot).unwrap();
    night(&mut w, 1);
    night(&mut restored, 1);
    assert_eq!(
        hf_sim::digest::digest(&w),
        hf_sim::digest::digest(&restored)
    );
    history.record(&restored.events.drain()).unwrap();
    hf_sim::save::write(&restored, &mut history, &slot).unwrap();
    let (after, history) = hf_sim::save::read(&slot).unwrap();
    let rows = history.recent(Severity::Minor, 20).unwrap();
    let spoiled: Vec<_> = rows
        .iter()
        .filter_map(
            |(_, _, _, detail)| match serde_json::from_str::<EventKind>(detail).unwrap() {
                EventKind::Drenched {
                    at,
                    what,
                    count,
                    cause,
                } => Some((at, what, count, cause)),
                _ => None,
            },
        )
        .collect();
    assert_eq!(
        spoiled,
        [(at, "2 berries and 2 meals".to_owned(), 4, cause)]
    );
    assert_eq!(remaining(&after, at, ItemKind::Berries), 6);
    assert_eq!(remaining(&after, at, ItemKind::Meal), 6);
}
