//! The Legends browser (M3, C28): pages about the world that link only to things that exist,
//! and carry the record of each thing.

use hf_sim::chronicle::Chronicle;
use hf_sim::view::legends;
use hf_sim::Session;

fn links(page: &str) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    let mut rest = page;
    while let Some(k) = rest.find("[url=") {
        let after = &rest[k + 5..];
        let end = after.find(']').unwrap();
        let (kind, id) = after[..end].split_once(':').unwrap();
        out.push((kind.to_string(), id.parse().unwrap()));
        rest = &after[end..];
    }
    out
}

#[test]
fn every_page_links_only_to_what_exists_and_tells_its_record() {
    let w = hf_sim::World::from_setup(&hf_sim::setup::WorldSetup::new(3));
    let mut s = Session::new(w, Chronicle::in_memory().unwrap());
    s.write_pending().unwrap();
    let (w, c) = (&s.world, &s.chronicle);
    let r = &w.realm;
    let mut pages = vec!["world:0".to_string()];
    pages.extend((0..r.peoples.len()).map(|i| format!("people:{i}")));
    pages.extend((0..r.polities.len().min(5)).map(|i| format!("polity:{i}")));
    pages.extend((0..r.wars.len().min(5)).map(|i| format!("war:{i}")));
    pages.extend((0..r.sites.len()).step_by(37).map(|i| format!("site:{i}")));
    pages.extend(
        (0..r.figures.len())
            .step_by(211)
            .map(|i| format!("figure:{i}")),
    );
    let mut recorded = 0;
    for p in &pages {
        let text = legends::page(w, c, p);
        assert!(!text.is_empty(), "{p}");
        assert!(
            !text.contains("someone") && !text.contains("a place"),
            "{p} has a placeholder: {text}"
        );
        for (kind, id) in links(&text) {
            let ok = match kind.as_str() {
                "world" => true,
                // What the territory knows (#351): one page.
                "known" => id == 0,
                "people" => (id as usize) < r.peoples.len(),
                "site" => (id as usize) < r.sites.len(),
                "figure" => (id as usize) < r.figures.len(),
                "polity" => (id as usize) < r.polities.len(),
                "war" => (id as usize) < r.wars.len(),
                "culture" => (id as usize) < r.cultures.len(),
                "beast" => (id as usize) < r.beasts.len(),
                "community" => w.communities.iter().any(|c| c.id.0 == id),
                "species" => w.kinds().iter().any(|(k, _)| k.0 as u32 == id),
                "person" => w.agents.iter().any(|a| a.id.0 == id),
                _ => false,
            };
            assert!(ok, "{p} links to {kind}:{id}");
        }
        if text.contains("[b]The record[/b]") {
            recorded += 1;
        }
    }
    assert!(recorded >= 5, "pages with a record: {recorded}");
    // A settlement's page tells when it was founded, in years before the portal.
    let first = legends::page(w, c, "site:0");
    assert!(first.contains("years before the portal"), "{first}");
}

#[test]
fn the_map_shows_the_world_as_it_was_in_a_year() {
    let w = hf_sim::World::from_setup(&hf_sim::setup::WorldSetup::new(3));
    let m = hf_sim::realm::generate(3, &hf_sim::realm::RealmParams::default());
    let early = legends::map_rgb(&w, &m, 10);
    let late = legends::map_rgb(&w, &m, w.realm.year);
    assert_eq!(early.len(), m.size * m.size * 3);
    // More of the world is settled at the end than in its tenth year.
    let marked = |px: &[u8]| {
        w.realm
            .sites
            .iter()
            .filter(|x| {
                let k = x.region * 3;
                let base = px[k..k + 3].to_vec();
                w.realm.peoples.iter().any(|p| p.colour.to_vec() == base)
            })
            .count()
    };
    assert!(
        marked(&late) > marked(&early) * 3,
        "{} then, {} now",
        marked(&early),
        marked(&late)
    );
}

#[test]
fn world_page_links_the_territory_communities() {
    // OST-144: the territory the game is about is listed above the world, one link each.
    let mut w = hf_sim::World::opening_world(3);
    let c = Chronicle::in_memory().unwrap();
    let mut second = w.communities[0].clone();
    second.id = hf_sim::ids::CommunityId(w.communities.iter().map(|c| c.id.0).max().unwrap() + 1);
    second.name = "Northhold".into();
    w.communities.push(second);
    let page = legends::page(&w, &c, "world:0");
    let found: Vec<(String, u32)> = links(&page)
        .into_iter()
        .filter(|(k, _)| k == "community")
        .collect();
    assert_eq!(found.len(), 2, "{page}");
    let territory = page
        .find(&format!("[b]T{}[/b]", &w.land()[1..]))
        .expect("a section for the place itself");
    let world = page.find("The world").expect("the world section");
    assert!(territory < world, "the place itself comes first");
    let first = legends::page(&w, &c, &format!("community:{}", found[0].1));
    assert!(first.contains(&w.communities[0].name), "{first}");
    assert!(first.contains("[url=world:0]"), "{first}");
}

/// OST-145 (#62): a colonist has a page of their own. A built family of four, the mother's page
/// holds three links to kin that each open to a page of their own, and her years as chapters.
#[test]
fn person_page_renders_life_and_kin() {
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::EventId;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};

    let mut w = hf_sim::World::opening_world(3);
    let cid = w.communities[0].id;
    let home = w.communities[0].home;
    w.arrive_party(4, home, Some(cid));
    // The four who came last: whoever else the territory held stays out of the family.
    let mut ids: Vec<hf_sim::ids::AgentId> = w
        .agents
        .iter()
        .filter(|a| {
            a.alive && a.species == hf_sim::agents::Species::Person && a.community == Some(cid)
        })
        .map(|a| a.id)
        .collect();
    ids.sort_by_key(|id| std::cmp::Reverse(id.0));
    ids.truncate(4);
    assert_eq!(ids.len(), 4);
    let (mother, father, first, second) = (ids[0], ids[1], ids[2], ids[3]);
    w.meta.epoch = 10 * TICKS_PER_YEAR;
    let epoch = w.meta.epoch;
    for (who, mom, dad, partner, kids) in [
        (mother, None, None, Some(father), vec![first, second]),
        (father, None, None, Some(mother), vec![first, second]),
        (first, Some(mother), Some(father), None, vec![]),
        (second, Some(mother), Some(father), None, vec![]),
    ] {
        let a = w.agents.iter_mut().find(|a| a.id == who).unwrap();
        a.mother = mom;
        a.father = dad;
        a.partner = partner;
        a.children = kids;
    }
    let mut c = Chronicle::in_memory().unwrap();
    let specs = [
        (
            epoch + TICKS_PER_DAY,
            Severity::Major,
            EventKind::Arrived {
                agent: mother,
                community: None,
            },
        ),
        (
            epoch + TICKS_PER_YEAR + TICKS_PER_DAY,
            Severity::Major,
            EventKind::Paired {
                a: mother,
                b: father,
            },
        ),
        (
            epoch + 2 * TICKS_PER_YEAR + TICKS_PER_DAY,
            Severity::Major,
            EventKind::Born {
                agent: first,
                mother,
                father: Some(father),
            },
        ),
    ];
    let evs: Vec<Event> = specs
        .into_iter()
        .enumerate()
        .map(|(i, (tick, severity, kind))| Event {
            id: EventId(i as u32 + 1),
            tick,
            at: None,
            severity,
            kind,
        })
        .collect();
    c.record(&evs).unwrap();

    let page = legends::page(&w, &c, &format!("person:{}", mother.0));
    let name =
        |id: hf_sim::ids::AgentId| w.agents.iter().find(|a| a.id == id).unwrap().name.clone();
    assert!(page.contains(&name(mother)), "{page}");
    let kin: Vec<u32> = links(&page)
        .into_iter()
        .filter(|(k, _)| k == "person")
        .map(|(_, id)| id)
        .collect();
    assert_eq!(kin.len(), 3, "partner and two children: {page}");
    for who in [father, first, second] {
        assert!(kin.contains(&who.0), "{} missing from {page}", name(who));
    }
    assert!(!kin.contains(&mother.0), "{page}");
    for title in ["Year 1 · Arrived", "Year 2 · Paired", "Year 3 · A child"] {
        assert!(page.contains(title), "{title} missing from {page}");
    }
    assert!(page.contains("Still living."), "{page}");
    assert!(page.contains(&w.communities.iter().find(|x| x.id == cid).unwrap().name));

    // Every kin link opens to a page of its own, which links back to the mother.
    for id in kin {
        let theirs = legends::page(&w, &c, &format!("person:{id}"));
        assert!(
            links(&theirs).contains(&("person".to_string(), mother.0)),
            "{theirs}"
        );
    }
    // The community page names them, living, each a link.
    let home = legends::page(&w, &c, &format!("community:{}", cid.0));
    let named: Vec<u32> = links(&home)
        .into_iter()
        .filter(|(k, _)| k == "person")
        .map(|(_, id)| id)
        .collect();
    for who in ids {
        assert!(named.contains(&who.0), "{} missing from {home}", name(who));
    }
}

/// OST-145 (#62): a colonist who has died has a page too. The mother of a built family dies:
/// her page says she lived in the territory, closes her years with the death and not "Still
/// living.", and still links her partner and child; their pages still link back to her, and the
/// community page lists her among the remembered, each a link.
#[test]
fn a_dead_colonist_keeps_a_page_with_kin_and_chapters() {
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::EventId;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};

    let mut w = hf_sim::World::opening_world(3);
    let cid = w.communities[0].id;
    let home = w.communities[0].home;
    w.arrive_party(3, home, Some(cid));
    let mut ids: Vec<hf_sim::ids::AgentId> = w
        .agents
        .iter()
        .filter(|a| {
            a.alive && a.species == hf_sim::agents::Species::Person && a.community == Some(cid)
        })
        .map(|a| a.id)
        .collect();
    ids.sort_by_key(|id| std::cmp::Reverse(id.0));
    ids.truncate(3);
    let (mother, father, child) = (ids[0], ids[1], ids[2]);
    w.meta.epoch = 10 * TICKS_PER_YEAR;
    let epoch = w.meta.epoch;
    for (who, mom, dad, partner, kids) in [
        (mother, None, None, Some(father), vec![child]),
        (father, None, None, Some(mother), vec![child]),
        (child, Some(mother), Some(father), None, vec![]),
    ] {
        let a = w.agents.iter_mut().find(|a| a.id == who).unwrap();
        a.mother = mom;
        a.father = dad;
        a.partner = partner;
        a.children = kids;
    }
    {
        let a = w.agents.iter_mut().find(|a| a.id == mother).unwrap();
        a.alive = false;
        a.death = Some("a fever".into());
    }
    let mut c = Chronicle::in_memory().unwrap();
    let specs = [
        (
            epoch + TICKS_PER_DAY,
            EventKind::Arrived {
                agent: mother,
                community: None,
            },
        ),
        (
            epoch + TICKS_PER_YEAR + TICKS_PER_DAY,
            EventKind::Born {
                agent: child,
                mother,
                father: Some(father),
            },
        ),
        (
            epoch + 3 * TICKS_PER_YEAR + TICKS_PER_DAY,
            EventKind::Died {
                agent: mother,
                cause: "a fever".into(),
            },
        ),
    ];
    let evs: Vec<Event> = specs
        .into_iter()
        .enumerate()
        .map(|(i, (tick, kind))| Event {
            id: EventId(i as u32 + 1),
            tick,
            at: None,
            severity: Severity::Major,
            kind,
        })
        .collect();
    c.record(&evs).unwrap();

    let page = legends::page(&w, &c, &format!("person:{}", mother.0));
    let people = |p: &str| -> Vec<u32> {
        links(p)
            .into_iter()
            .filter(|(k, _)| k == "person")
            .map(|(_, id)| id)
            .collect()
    };
    let kin = people(&page);
    assert!(
        kin.contains(&father.0) && kin.contains(&child.0) && kin.len() == 2,
        "partner and child: {page}"
    );
    assert!(page.contains("Lived in"), "{page}");
    assert!(page.contains("Year 4 · Died"), "{page}");
    assert!(page.contains("Year 1 · Arrived"), "{page}");
    assert!(!page.contains("Still living."), "{page}");
    for id in kin {
        let theirs = legends::page(&w, &c, &format!("person:{id}"));
        assert!(people(&theirs).contains(&mother.0), "{theirs}");
    }
    let home = legends::page(&w, &c, &format!("community:{}", cid.0));
    let remembered = home
        .split("Remembered")
        .nth(1)
        .unwrap_or_else(|| panic!("no remembered list: {home}"));
    assert!(
        people(remembered).contains(&mother.0),
        "the dead are listed: {home}"
    );
}

/// OST-145 (#62): the survivor of a death keeps a way to the one who died. A living couple, the
/// real death (`life::die`, which unpairs them and records the pairing as ended), and the
/// survivor's page still links the deceased, as a former partner who died; the deceased's page
/// links back. A page for the dead alone would not be reachable from the survivor's kin.
#[test]
fn a_survivor_still_links_the_partner_who_died() {
    let mut w = hf_sim::World::opening_world(3);
    let cid = w.communities[0].id;
    let home = w.communities[0].home;
    w.arrive_party(2, home, Some(cid));
    let mut ids: Vec<hf_sim::ids::AgentId> = w
        .agents
        .iter()
        .filter(|a| {
            a.alive && a.species == hf_sim::agents::Species::Person && a.community == Some(cid)
        })
        .map(|a| a.id)
        .collect();
    ids.sort_by_key(|id| std::cmp::Reverse(id.0));
    let (dying, survivor) = (ids[0], ids[1]);
    for (who, partner) in [(dying, survivor), (survivor, dying)] {
        let a = w.agents.iter_mut().find(|a| a.id == who).unwrap();
        a.partner = Some(partner);
    }
    let c = Chronicle::in_memory().unwrap();
    let dying_name = w
        .agents
        .iter()
        .find(|a| a.id == dying)
        .unwrap()
        .name
        .clone();
    let before = legends::page(&w, &c, &format!("person:{}", survivor.0));
    assert!(
        links(&before).contains(&("person".to_string(), dying.0)),
        "while they live, the partner is linked: {before}"
    );

    hf_sim::systems::life::die(&mut w, dying, "a fever".into());
    let s = w.agents.iter().find(|a| a.id == survivor).unwrap();
    assert_eq!(s.partner, None, "the death unpaired them");
    let page = legends::page(&w, &c, &format!("person:{}", survivor.0));
    assert!(
        links(&page).contains(&("person".to_string(), dying.0)),
        "the survivor's page links the deceased: {page}"
    );
    assert!(page.contains("Former partner"), "{page}");
    assert!(page.contains("died"), "{page}");
    assert!(page.contains(&dying_name), "{page}");
    let theirs = legends::page(&w, &c, &format!("person:{}", dying.0));
    assert!(
        links(&theirs).contains(&("person".to_string(), survivor.0)),
        "and the deceased's page links the survivor: {theirs}"
    );
    // A person never paired has no such row.
    let alone = w
        .agents
        .iter()
        .find(|a| {
            a.species == hf_sim::agents::Species::Person
                && a.former.is_empty()
                && ![dying, survivor].contains(&a.id)
        })
        .map(|a| a.id)
        .expect("someone never paired");
    let page = legends::page(&w, &c, &format!("person:{}", alone.0));
    assert!(!page.contains("Former partner"), "{page}");
}
