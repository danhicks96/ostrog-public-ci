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
