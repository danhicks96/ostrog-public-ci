//! OST-905: the last smith dies and the craft dies with them. When a person is the only one
//! left who knows a craft their own community uses, and is old enough it could die with them
//! tonight, they carve the way of it instead of an event (D37).

use hf_sim::ids::TilePos;
use hf_sim::mind::techniques::{Learned, Technique};
use hf_sim::mind::Skill;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material as M;
use hf_sim::World;

fn village(seed: u64, people: usize) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.build_house(36, 24, 7, 6, 1, M::STONE_BLOCK, M::STONE_BLOCK);
    w.rebuild_caches();
    let ids = w.found_party(people);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    for a in w.agents.iter_mut() {
        a.techniques
            .list
            .retain(|k| !hf_sim::mind::techniques::CRAFTS.contains(&k.technique));
    }
    w.meta.autoplan = true;
    w.communities[0].house_sites.push(TilePos::new(36, 24, 2));
    w.place_structure(
        StructureKind::Smelter,
        TilePos::new(33, 30, 2),
        M::STONE_BLOCK,
        true,
    );
    let _ = cid;
    w.ensure_nav();
    w
}

/// Agent `i` is a seasoned, old smelter: knows the craft and is past their ailing years.
fn make_old_smelter(w: &mut World, i: usize) {
    let now = w.meta.tick;
    w.agents[i]
        .techniques
        .learn(Technique::Smelting, Learned::Past, 0.6, now);
    w.agents[i].born = -((60 * TICKS_PER_YEAR) as i64);
    w.agents[i].skills.practise(Skill::Construction, 1.0);
    for _ in 0..400 {
        w.agents[i].skills.practise(Skill::Construction, 1.0);
    }
}

#[test]
fn the_last_smith_carves_the_way_of_smelting() {
    let mut w = village(9101, 4);
    let i = 0;
    make_old_smelter(&mut w, i);
    assert_eq!(
        hf_sim::engrave::craft_to_carve(&w, i),
        Some(Technique::Smelting),
        "the only old smelter should prefer to carve the craft"
    );
    let wall = hf_sim::engrave::wall_to_carve(&w, w.communities[0].id, w.communities[0].home, 40)
        .expect("a bare wall stands to carve");
    hf_sim::engrave::carve(&mut w, i, wall);
    let e = w
        .engravings
        .get(&wall)
        .expect("the wall now carries a carving");
    assert_eq!(e.craft, Some(Technique::Smelting), "{e:?}");
    assert!(
        e.line.contains("the way of") && e.line.contains("smelting"),
        "{}",
        e.line
    );
}

#[test]
fn the_planner_proposes_the_craft_carving_within_five_days() {
    // A fresh world, so the one wall this house has is still bare for the planner to find.
    let mut w = village(9103, 4);
    let i = 0;
    make_old_smelter(&mut w, i);
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(&mut w);
    let p = w
        .projects
        .iter()
        .find(|p| p.kind == hf_sim::project::ProjectKind::Carve)
        .expect("a carving proposed within five days");
    assert_eq!(p.by, w.agents[i].id);
    assert!(
        p.because.starts_with("is the last who knows it"),
        "{}",
        p.because
    );
}

#[test]
fn with_two_smelters_nobody_carves_the_craft() {
    let mut w = village(9102, 4);
    make_old_smelter(&mut w, 0);
    make_old_smelter(&mut w, 1);
    assert_eq!(
        hf_sim::engrave::craft_to_carve(&w, 0),
        None,
        "two knowers: the craft is not about to die"
    );
    assert_eq!(hf_sim::engrave::craft_to_carve(&w, 1), None);
}

#[test]
fn an_old_saves_engravings_load_with_craft_none() {
    // The field is new; an engraving recorded before it existed carries no craft tag.
    let old = r#"{
        "event": 3,
        "tick": 100,
        "line": "strangers were seen on the ridge",
        "carver": 1,
        "carver_name": "Galn",
        "carved": 120,
        "quality": 0.5
    }"#;
    let e: hf_sim::engrave::Engraving = serde_json::from_str(old).expect("old shape still loads");
    assert_eq!(e.craft, None);
}

/// #1671: a death in the culture log, of a member of the carver's community, that nobody has any
/// memory or account of. Returns the death's event id and who died.
fn log_a_death_nobody_learned(w: &mut World) -> (hf_sim::ids::EventId, hf_sim::ids::AgentId) {
    use hf_sim::events::EventKind;
    let dead = w.agents[3].id;
    let id = hf_sim::ids::EventId(900_001);
    for a in w.agents.iter_mut() {
        a.memories = Default::default();
        a.accounts.clear();
    }
    w.culture_log.clear();
    w.culture_log.push((
        id,
        10,
        EventKind::Died {
            agent: dead,
            cause: "a gored throat".into(),
        },
    ));
    (id, dead)
}

#[test]
fn a_death_nobody_learned_is_not_carved_from_the_raw_log() {
    let mut w = village(9102, 4);
    let (id, _) = log_a_death_nobody_learned(&mut w);
    // About the carver's own people, and weighed highest of anything in the log, yet nobody
    // remembers it or was told: there is nothing to carve, and no cause to give.
    assert_eq!(hf_sim::engrave::choose(&w, 0), None);
    assert!(!hf_sim::engrave::can_carve(&w, 0));
    // Controls: the same death, remembered by the carver, or held by them as an account.
    let (dead, teller, here) = (w.agents[3].id, w.agents[1].id, w.agents[0].pos);
    w.agents[0].remember(
        10,
        hf_sim::mind::MemKind::Hardship,
        hf_sim::mind::Subject::Person(dead),
        -0.6,
        0.8,
        Some(id),
    );
    let (got, _, line) = hf_sim::engrave::choose(&w, 0).expect("a remembered death is carved");
    assert_eq!(got, id);
    assert!(!line.is_empty());
    w.agents[0].memories = Default::default();
    w.agents[0].accounts.push(hf_sim::accounts::Account {
        death: id,
        of: Some(dead),
        at: here,
        said: hf_sim::accounts::Said::Other("a gored throat".into()),
        teller: Some(teller),
        how: hf_sim::accounts::How::Told,
        heard: 11,
        capture: None,
    });
    let (got, _, _) = hf_sim::engrave::choose(&w, 0).expect("a death one was told of is carved");
    assert_eq!(got, id);
}

#[test]
fn an_unlearned_death_does_not_beat_a_fight_everyone_remembers() {
    use hf_sim::events::EventKind;
    let mut w = village(9103, 4);
    let (death, _) = log_a_death_nobody_learned(&mut w);
    let fight = hf_sim::ids::EventId(900_002);
    let (fa, fb) = (w.agents[1].id, w.agents[2].id);
    w.culture_log
        .push((fight, 12, EventKind::Fought { a: fa, b: fb }));
    for k in 0..3 {
        let other = w.agents[(k + 1) % 3].id;
        w.agents[k].remember(
            12,
            hf_sim::mind::MemKind::Hardship,
            hf_sim::mind::Subject::Person(other),
            -0.3,
            0.6,
            Some(fight),
        );
    }
    let (got, _, _) = hf_sim::engrave::choose(&w, 0).expect("the remembered fight is carved");
    assert_eq!(got, fight, "the death nobody knew of is not what is carved");
    assert_ne!(got, death);
}

/// #1671: those an event happened to know of it, though no memory of theirs names it. A pairing is
/// carved while one of the two lives among them, and a birth while a parent does; once nobody who
/// took part is left and nobody remembers, neither is.
#[test]
fn a_pairing_or_a_birth_is_known_to_those_who_took_part_in_it() {
    use hf_sim::events::EventKind;
    let id = hf_sim::ids::EventId(900_003);
    let stage = |birth: bool| {
        let mut w = village(9104, 4);
        for a in w.agents.iter_mut() {
            a.memories = Default::default();
            a.accounts.clear();
        }
        let (one, two, child) = (w.agents[1].id, w.agents[2].id, w.agents[3].id);
        w.culture_log.clear();
        let kind = if birth {
            EventKind::Born {
                agent: child,
                mother: one,
                father: Some(two),
            }
        } else {
            EventKind::Paired { a: one, b: two }
        };
        w.culture_log.push((id, 10, kind));
        w
    };
    for birth in [false, true] {
        let mut w = stage(birth);
        // One of the two carves it, and so does a neighbour who lives beside them.
        for carver in [1, 0] {
            let got = hf_sim::engrave::choose(&w, carver).map(|c| c.0);
            assert_eq!(got, Some(id), "birth {birth}, carver {carver}");
        }
        w.agents[1].alive = false;
        assert!(hf_sim::engrave::choose(&w, 0).is_some(), "one still lives");
        // Both gone: the child cannot tell of its own birth, and nobody else was told.
        w.agents[2].alive = false;
        for carver in [0, 3] {
            let got = hf_sim::engrave::choose(&w, carver);
            assert_eq!(got, None, "birth {birth}, carver {carver}");
        }
    }
}
