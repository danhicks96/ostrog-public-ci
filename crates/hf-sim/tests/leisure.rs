//! OST-817. A new pastime needs a definition before it can be chosen.
use hf_sim::{
    items::ItemKind,
    mind::leisure::{parse, table, Pastime, PastimeKind, Place},
};

const STROLL: &str = r#"
[Stroll]
kind = "Outdoors"
gain = 0.35
ticks = [1200, 2400]
hours = [8, 18]
place = "path"
fit = [0.0, 0.0, 0.6, 0.0, 0.0, 0.1, 0.0, 0.3]
"#;

#[test]
fn every_pastime_has_a_row() {
    assert_eq!(table().len(), Pastime::ALL.len());
    let missing = parse("").unwrap_err();
    assert!(missing.contains("Stroll"), "{missing}");
    for &pastime in Pastime::ALL {
        let row = pastime.definition();
        assert!(row.gain > 0.0);
        assert!(row.ticks[0] <= row.ticks[1]);
        match pastime {
            Pastime::Stroll => {
                assert_eq!(row.kind, PastimeKind::Outdoors);
                assert_eq!(row.place, Place::Path);
                assert!(row.needs_item.is_none());
            }
        }
    }
}

#[test]
fn reject_invalid_rows_before_anyone_can_choose_them() {
    let with_item = parse(&format!("{STROLL}needs_item = \"Tool\"")).unwrap();
    assert_eq!(with_item[0].needs_item, Some(ItemKind::Tool));
    for (from, to) in [
        ("1200, 2400", "2400, 1200"),
        ("8, 18", "8, 24"),
        ("0.35", "nan"),
        ("0.6", "0.2"),
        ("0.1, 0.0", "0.1"),
        ("path", "unknown"),
        ("Stroll", "Unknown"),
    ] {
        assert!(parse(&STROLL.replace(from, to)).is_err(), "{to}");
    }
    assert!(parse(&STROLL.repeat(2)).is_err());
}

#[test]
fn recreation_lasts_thirty_waking_hours() {
    use hf_sim::{
        agents::Species,
        mind::{needs::Need, Activity},
        save::{self, snapshot::Snapshot},
        systems::needs,
        time::TICKS_PER_HOUR,
        world::gen::GenParams,
        World,
    };

    let mut w = World::generate(466, GenParams::small());
    let id = w.spawn_agent(Species::Person, w.meta.founding_site);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    assert_eq!(w.agents[i].needs.get(Need::Recreation), 1.0);
    // Hold the activity and basic needs fixed. Include a full night's sleep
    // halfway through and round-trip the snapshot at that point.
    let mut halfway = 0.0;
    for hour in 0..39 {
        let a = &mut w.agents[i];
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.activity = if (15..23).contains(&hour) {
            Activity::Sleeping {
                bed: None,
                until: w.meta.tick + TICKS_PER_HOUR,
            }
        } else {
            Activity::Idle
        };
        for _ in 0..TICKS_PER_HOUR {
            w.meta.tick += 1;
            needs::step(&mut w);
        }
        let level = w.agents[i].needs.recreation;
        match hour + 1 {
            15 => {
                assert!((level - 0.5).abs() < 0.0001);
                halfway = level;
                let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
                w = save::decode(&bytes).unwrap().restore();
                assert_eq!(w.agents[i].needs.recreation, halfway);
            }
            16..=23 => assert_eq!(level, halfway),
            37 => assert!(level > 0.0),
            38..=39 => assert_eq!(level, 0.0),
            _ => {}
        }
    }

    let terms = needs::mood_terms(&w.agents[i], w.meta.tick);
    w.agents[i].needs.recreation = 1.0;
    assert_eq!(needs::mood_terms(&w.agents[i], w.meta.tick), terms);
}

#[test]
fn old_needs_start_with_full_recreation() {
    let mut old = serde_json::to_value(hf_sim::mind::Needs::default()).unwrap();
    assert!(old.get("recreation").is_none());
    old["thirst"] = 0.25.into();
    let restored: hf_sim::mind::Needs = serde_json::from_value(old).unwrap();
    assert_eq!(restored.recreation, 1.0);
    assert_eq!(restored.thirst, 0.25);
}
