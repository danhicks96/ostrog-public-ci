use super::{run, RealmEventKind, SiteKind};
use crate::realm::{culture::SPLIT_DISTANCE, generate, RealmParams};

#[test]
fn culture_splits_measure_from_the_homeland_in_every_direction() {
    let n = 2 * SPLIT_DISTANCE + 5;
    let map = generate(
        1,
        &RealmParams {
            size: n,
            ..Default::default()
        },
    );
    // Reverse the order of founding too. Each direction gets different site IDs.
    for sign in [1isize, -1] {
        let (mut realm, _) = run(1, &map, 0);
        realm.sites.clear();
        realm.claimed.clear();
        realm.claimed_deep.clear();
        let center = n / 2;
        let home = center * n + center;
        realm.peoples[0].homeland = home;
        let mut rows = Vec::new();
        // The parent has the original culture but is off centre. Measure from home.
        realm.found(0, home + 2, SiteKind::Hamlet, 30.0, None, &mut rows);
        let first = realm.cultures.len();
        let mut failures = Vec::new();
        for dx in -1isize..=1 {
            for dy in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                for d in [SPLIT_DISTANCE - 1, SPLIT_DISTANCE, SPLIT_DISTANCE + 1] {
                    let (dx, dy) = (dx * sign, dy * sign);
                    let x = center.checked_add_signed(dx * d as isize).unwrap();
                    let y = center.checked_add_signed(dy * d as isize).unwrap();
                    let before = realm.cultures.len();
                    let id = realm.sites.len() as u32;
                    rows.clear();
                    realm.found(0, y * n + x, SiteKind::Hamlet, 30.0, Some(0), &mut rows);
                    let split = d >= SPLIT_DISTANCE;
                    if realm.cultures.len() != before + usize::from(split) {
                        failures.push((dx, dy, d));
                        continue;
                    }
                    let culture = realm.sites[id as usize].culture;
                    let mut expected = Vec::new();
                    if split {
                        assert_eq!(culture as usize, before);
                        let child = &realm.cultures[before];
                        assert_eq!(
                            (child.id, child.from, child.site),
                            (culture, Some(0), Some(id))
                        );
                        expected.push(RealmEventKind::CultureSplit {
                            culture,
                            from: 0,
                            site: id,
                        });
                    } else {
                        assert_eq!(culture, 0);
                    }
                    expected.push(RealmEventKind::Founded {
                        site: id,
                        parent: Some(0),
                    });
                    assert!(rows.iter().all(|e| e.year == realm.year));
                    assert!(rows.iter().map(|e| &e.kind).eq(&expected));
                }
            }
        }
        assert_eq!(failures, []);
        assert_eq!(realm.cultures.len(), first + 16);
        // Neither a grandchild of a split culture nor a new root should split again.
        let parent = realm.cultures[first].site.unwrap();
        rows.clear();
        realm.found(0, 1, SiteKind::Hamlet, 30.0, Some(parent), &mut rows);
        assert_eq!(realm.sites.last().unwrap().culture as usize, first);
        realm.found(0, 2, SiteKind::Hamlet, 30.0, None, &mut rows);
        assert_eq!(realm.sites.last().unwrap().culture, 0);
        assert_eq!(realm.cultures.len(), first + 16);
        assert!(rows
            .iter()
            .all(|e| matches!(e.kind, RealmEventKind::Founded { .. })));
    }
}
