//! Named residents outlive some disasters. Check the last year of generation and
//! the first year of play through the same war, then isolate a beast attack.
use hf_sim::{
    chronicle::Chronicle,
    digest::digest,
    events::EventKind,
    realm::{
        self,
        beasts::Beast,
        figures::{Figure, Role},
        sites::{self, Realm, RealmEventKind as K},
        RealmMap, RealmParams,
    },
    save,
    time::{TICKS_PER_HOUR, TICKS_PER_YEAR},
    view::legends,
    world::gen::GenParams,
    Session, World,
};

fn map(seed: u64) -> RealmMap {
    realm::generate(
        seed,
        &RealmParams {
            size: 24,
            ..Default::default()
        },
    )
}

fn at_portal(mut r: Realm, map: RealmMap) -> World {
    let mut w = World::generate_at(r.seed, GenParams::small(), 200 * TICKS_PER_YEAR);
    r.arrived = r.year;
    w.realm = r;
    w.realm_map = Some(map);
    w.events.pending.clear();
    w
}

fn next_year(w: &mut World) -> Vec<K> {
    w.meta.tick = w.meta.epoch
        + (w.realm.year - w.realm.arrived + 1) as u64 * TICKS_PER_YEAR
        + 6 * TICKS_PER_HOUR;
    let first = w.events.pending.len();
    realm::live::step(w);
    w.events.pending[first..]
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Realm { what } => {
                assert_eq!(e.tick, w.meta.tick);
                Some(what.clone())
            }
            _ => None,
        })
        .collect()
}

fn check_burn(r: &Realm, rows: &[K]) {
    let home = &r.sites[19];
    assert_eq!(home.parent, Some(2));
    let (year, why) = home.ended.as_ref().unwrap();
    assert_eq!(*year, 123);
    assert!(why.starts_with("burned in the war"));
    assert!(r.sites[2].alive());
    let f = &r.figures[25];
    assert!(f.alive());
    assert_eq!(f.site, 2);
    let end = rows
        .iter()
        .position(|e| matches!(e, K::Ended { site: 19, .. }))
        .unwrap();
    let outcomes: Vec<_> = rows
        .iter()
        .enumerate()
        .filter(|(_, e)| matches!(e, K::Moved { figure: 25, .. } | K::Died { figure: 25, .. }))
        .collect();
    assert_eq!(outcomes.len(), 1);
    assert!(outcomes[0].0 > end);
    assert_eq!(*outcomes[0].1, K::Moved { figure: 25, to: 2 });
}

#[test]
fn war_in_the_last_generated_year_leaves_no_stranded_resident() {
    let (r, events) = sites::run(1, &map(1), 123);
    let rows: Vec<_> = events
        .into_iter()
        .filter(|e| e.year == 123)
        .map(|e| e.kind)
        .collect();
    check_burn(&r, &rows);
    assert!(r
        .figures
        .iter()
        .filter(|f| f.alive())
        .all(|f| r.sites[f.site as usize].alive()));
}

#[test]
fn a_live_burn_survives_the_next_year_and_a_reload() {
    let m = map(1);
    let (r, _) = sites::run(1, &m, 122);
    assert_eq!(r.figures[25].site, 19);
    let mut w = at_portal(r, m);
    let rows = next_year(&mut w);
    check_burn(&w.realm, &rows);
    let mut s = Session::new(w, Chronicle::in_memory().unwrap());
    s.write_pending().unwrap();
    let page = |s: &Session| legends::page(&s.world, &s.chronicle, "figure:25");
    let before = page(&s);
    assert!(
        before.contains("Lives at [url=site:2]")
            && before.contains("1 year after the portal")
            && before.contains("went to live at"),
        "{before}"
    );
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("year.hfsave");
    save::write(&s.world, &mut s.chronicle, &path).unwrap();
    let (w, c) = save::read(&path).unwrap();
    let mut loaded = Session::new(w, c);
    assert_eq!(page(&loaded), before);
    let next = next_year(&mut s.world);
    assert!(loaded.world.realm_map.is_none());
    let replay = next_year(&mut loaded.world);
    assert_eq!(loaded.world.realm_map.as_ref().unwrap().size, 24);
    assert_eq!(replay, next);
    assert_eq!(digest(&s.world), digest(&loaded.world));
    assert!(!next
        .iter()
        .any(|e| matches!(e, K::Moved { figure: 25, .. })));
    loaded.write_pending().unwrap();
    // Even the receiving site is lost a year later. Both years must stand.
    assert!(next.iter().any(|e| matches!(e, K::Ended { site: 2, .. })));
    assert_eq!(
        loaded.world.realm.figures[25].died,
        Some((124, "lost when their home emptied".into()))
    );
    let later = page(&loaded);
    assert!(
        later.contains("1 year after the portal")
            && later.contains("Died 2 years after the portal"),
        "{later}"
    );
}

#[test]
fn the_portal_does_not_move_as_the_realm_ages() {
    let r = Realm {
        arrived: 122,
        year: 124,
        ..Realm::default()
    };
    assert_eq!(legends::when(&r, 122), "the year before the portal");
    assert_eq!(legends::when(&r, 123), "1 year after the portal");
    assert_eq!(legends::when(&r, 124), "2 years after the portal");
}

// A small deep settlement survives the ordinary step, then the beast kills two
// named residents and empties it. A second site may have emptied earlier that year.
fn beast_world() -> World {
    let m = map(2);
    let (mut r, _) = sites::run(2, &m, 0);
    let s = &mut r.sites[5];
    assert!(s.deep);
    s.population = 4.5;
    r.beasts.push(Beast {
        id: 0,
        name: "Basalt".into(),
        plan: "wyrm".into(),
        made_of: "basalt".into(),
        layer: "deep_caverns".into(),
        region: s.region,
        woke: 0,
        ruined: Vec::new(),
    });
    for id in 0..6 {
        r.figures.push(Figure {
            id,
            site: 5,
            people: s.people,
            name: format!("Resident {id}"),
            role: Role::Maker,
            died: None,
            partner: None,
            parent: None,
            born: 0,
            born_at: 5,
        });
    }
    at_portal(r, m)
}

#[test]
fn a_beast_ruin_accounts_for_casualties_and_survivors_once() {
    // An absent parent, a surface settlement and a stale ID cannot receive
    // residents of the deep.
    for parent in [Some(6), None, Some(0), Some(u32::MAX)] {
        let mut w = beast_world();
        w.realm.sites[5].parent = parent;
        let rows = next_year(&mut w);
        assert_eq!(w.realm.beasts[0].ruined, [5]);
        assert!(w.realm.sites[6].alive() && w.realm.sites[6].deep);
        for f in &w.realm.figures[..6] {
            let outcomes = rows
                .iter()
                .filter(|e| matches!(e, K::Moved { figure, .. } | K::Died { figure, .. } if *figure == f.id))
                .count();
            assert_eq!(outcomes, 1, "{f:?}");
            if matches!(f.id, 2 | 3) {
                assert_eq!(f.died, Some((1, "slain by Basalt".into())));
            } else if parent == Some(6) {
                assert!(f.alive() && f.site == 6);
                assert!(rows.contains(&K::Moved {
                    figure: f.id,
                    to: 6
                }));
            } else {
                assert_eq!(f.died, Some((1, "lost when their home emptied".into())));
            }
        }
    }
}

#[test]
fn a_parent_lost_later_the_same_year_is_not_a_destination() {
    let mut w = beast_world();
    w.realm.sites[6].population = 1.0;
    w.realm.sites[6].parent = Some(5);
    let mut child = w.realm.figures[0].clone();
    child.id = 6;
    child.site = 6;
    child.born_at = 6;
    w.realm.figures.push(child);
    let rows = next_year(&mut w);
    assert_eq!(w.realm.beasts[0].ruined, [5]);
    assert!(!w.realm.sites[6].alive());
    assert!(!rows.iter().any(|e| matches!(e, K::Moved { figure: 6, .. })));
    assert_eq!(
        rows.iter()
            .filter(|e| matches!(e, K::Died { figure: 6, .. }))
            .count(),
        1
    );
    assert_eq!(
        w.realm.figures[6].died,
        Some((1, "lost when their home emptied".into()))
    );
}

#[test]
fn burning_a_home_without_kin_records_one_dated_death() {
    let m = map(1);
    let (mut r, _) = sites::run(1, &m, 122);
    r.sites[19].parent = None;
    let mut w = at_portal(r, m);
    let rows = next_year(&mut w);
    let cause = "lost when their home emptied".to_string();
    assert!(rows
        .iter()
        .any(|e| matches!(e, K::Ended { site: 19, cause } if cause.starts_with("burned"))));
    assert_eq!(w.realm.figures[25].died, Some((123, cause.clone())));
    assert_eq!(
        rows.iter()
            .filter(|e| matches!(e, K::Died { figure: 25, .. }))
            .count(),
        1
    );
    assert!(rows.contains(&K::Died { figure: 25, cause }));
    assert!(!rows
        .iter()
        .any(|e| matches!(e, K::Moved { figure: 25, .. })));
    let mut s = Session::new(w, Chronicle::in_memory().unwrap());
    s.write_pending().unwrap();
    let page = legends::page(&s.world, &s.chronicle, "figure:25");
    assert!(
        page.contains("Died 1 year after the portal") && !page.contains("Lives at"),
        "{page}"
    );
}

#[test]
fn an_unresolved_resident_in_an_old_world_is_not_backdated() {
    let m = map(1);
    let (mut r, _) = sites::run(1, &m, 122);
    // Reconstruct the state left by a lost last-year event in an older save.
    r.end_site(19, "burned in the war", &mut Vec::new());
    let mut w = at_portal(r, m);
    let c = Chronicle::in_memory().unwrap();
    let page = legends::page(&w, &c, "figure:25");
    assert!(page.contains("Last recorded at") && !page.contains("Lives at"));
    let before = w.realm.sites[19].ended.clone();
    let rows = next_year(&mut w);
    assert_eq!(w.realm.sites[19].ended, before);
    assert!(rows.contains(&K::Moved { figure: 25, to: 2 }));
    assert!(!rows.iter().any(|e| matches!(e, K::Ended { site: 19, .. })));
    assert_eq!(w.realm.figures[25].id, 25);
    assert_eq!(w.realm.figures[25].site, 2);
}

#[test]
fn people_can_still_die_of_age_in_the_year_they_lose_their_home() {
    let mut control = beast_world().realm;
    control.beasts.clear();
    control.year = 100;
    control.sites[5].parent = Some(6);
    let mut loss = control.clone();
    let mut normal = Vec::new();
    let mut ended = Vec::new();
    loss.end_site(5, "hunger emptied it", &mut ended);
    realm::figures::step(&mut control, 24, 0, &mut normal);
    realm::figures::step(&mut loss, 24, 0, &mut ended);
    assert!(control.figures[..6].iter().any(|f| !f.alive()));
    for f in &control.figures[..6] {
        assert_eq!(loss.figures[f.id as usize].died, f.died);
        if !f.alive() {
            assert!(!ended
                .iter()
                .any(|e| matches!(e.kind, K::Moved {figure,..} if figure == f.id)));
        }
    }
}
