use hf_sim::{
    events::EventKind,
    mind::Activity,
    save::{self, snapshot::Snapshot},
    setup::WorldSetup,
    thin,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    World,
};

#[derive(Debug, PartialEq, Eq)]
struct Pulse {
    gift: Option<String>,
    patch: Option<String>,
    dream: bool,
}

fn pulse(w: &World, day: u64, asleep: bool) -> Pulse {
    let mut w = w.clone();
    let at = thin::stone(&w).unwrap();
    let tick = day * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
    w.meta.tick = tick;
    assert!(w.agents.iter().all(|a| !a.activity.is_asleep()));
    for a in &mut w.agents[..3] {
        assert!(a.alive && a.community.is_some() && !a.past.is_empty());
        assert!(a.pos.dist(at) < 18);
        if asleep {
            a.activity = Activity::Sleeping {
                bed: None,
                until: tick + TICKS_PER_HOUR,
            };
        }
    }
    let begin = w.events.pending.len();
    let mut out = Pulse {
        gift: None,
        patch: None,
        dream: false,
    };
    thin::step(&mut w);
    assert_eq!(w.thin.strength, 1.0);
    for e in &w.events.pending[begin..] {
        assert_eq!(e.tick, tick);
        match &e.kind {
            EventKind::ThingFromHome { item, maker, .. } => {
                let owners: Vec<_> = w.thin.from_home.iter().filter(|x| x.0 == *item).collect();
                assert_eq!(owners.len(), 1);
                assert_eq!(&owners[0].2, maker);
                let stock = w.items.iter().find(|it| it.id == *item).unwrap();
                assert_eq!(stock.count, 1);
                let sig = format!(
                    "{:?} {} {:?} {:?} {}",
                    owners[0].1,
                    maker,
                    stock.kind,
                    stock.place,
                    stock.quality.to_bits()
                );
                assert!(out.gift.replace(sig).is_none());
            }
            EventKind::WrongWeather { at, cold } => {
                assert_eq!(
                    w.thin.patches.as_slice(),
                    &[(*at, tick + 6 * TICKS_PER_HOUR, *cold)]
                );
                let value = format!("{at:?} {cold}");
                assert!(out.patch.replace(value).is_none());
            }
            EventKind::SharedDream { dreamers, .. } => {
                assert!(asleep && !out.dream && dreamers.len() >= 2);
                assert!(dreamers
                    .iter()
                    .all(|id| w.agents[..3].iter().any(|p| p.id == *id)));
                out.dream = true;
            }
            _ => {}
        }
    }
    assert_eq!(out.patch.is_some(), !w.thin.patches.is_empty());
    assert_eq!(out.gift.is_some(), !w.thin.from_home.is_empty());
    out
}

#[test]
fn other_effects_are_independent_of_the_sleepers() {
    let mut setup = WorldSetup::new(72);
    setup.history_years = 0;
    setup.realm_years = 0;
    setup.chosen = [1, 2, 0];
    setup.rerolls[2] = 1;
    let mut original = World::from_setup(&setup);
    original.thin.woke = Some(original.tick());
    original.thin.strength = 1.0;
    assert!(original.thin.patches.is_empty() && original.thin.from_home.is_empty());
    let saved = save::encode(&Snapshot::capture(&original)).unwrap();
    let restored = save::decode(&saved).unwrap().restore();
    let first = original.tick() / TICKS_PER_DAY + 1;
    let (mut dreams, mut gifts, mut patches) = (0, 0, 0);
    let (mut gift_diff, mut patch_diff) = (Vec::new(), Vec::new());
    for day in first..first + 64 {
        let awake = pulse(&original, day, false);
        let asleep = pulse(&original, day, true);
        assert_eq!(awake, pulse(&restored, day, false));
        assert_eq!(asleep, pulse(&restored, day, true));
        assert!(!awake.dream);
        dreams += usize::from(asleep.dream);
        gifts += usize::from(awake.gift.is_some());
        patches += usize::from(awake.patch.is_some());
        if awake.gift != asleep.gift {
            gift_diff.push(day);
        }
        if awake.patch != asleep.patch {
            patch_diff.push(day);
        }
        println!("CUT {day} awake={awake:?} asleep={asleep:?}");
    }
    println!("PULSES dreams={dreams} gifts={gifts} patches={patches} gifts_changed={gift_diff:?} patches_changed={patch_diff:?}");
    assert!(
        dreams > 0 && gifts > 0 && patches > 0,
        "positive controls required"
    );
    assert!(gift_diff.is_empty() && patch_diff.is_empty());
}
