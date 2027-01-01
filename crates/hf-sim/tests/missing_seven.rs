//! Observer-independent portal scenario. Artificial encounters are staged only here.
use hf_sim::crossing::Premise;
use hf_sim::digest::{digest, world_identity};
use hf_sim::mind::Activity;
use hf_sim::opening::{self, SurvivorState};
use hf_sim::save::{self, snapshot::Snapshot};
use hf_sim::setup::WorldSetup;
use hf_sim::systems::beliefs;
use hf_sim::World;

fn setup(seed: u64) -> WorldSetup {
    let mut s = WorldSetup::new(seed);
    s.realm_years = 0;
    s.history_years = 0;
    s.chosen = [9, 2, 5];
    s.rerolls[9] = 3;
    s.premise = Premise::MissingSeven;
    s
}

fn reload(w: &World) -> World {
    save::decode(&save::encode(&Snapshot::capture(w)).unwrap())
        .unwrap()
        .restore()
}

fn missing(w: &World) -> Vec<usize> {
    w.survivor_pool
        .iter()
        .filter_map(|s| match s.state {
            SurvivorState::Lost {
                agent,
                found: false,
            } => w.agents.iter().position(|a| a.id == agent),
            _ => None,
        })
        .collect()
}

#[test]
fn setup_preserves_the_party_but_classic_has_no_mission() {
    let mut s = setup(7);
    let w = World::from_setup(&s);
    s.premise = Premise::Classic;
    let classic = World::from_setup(&s);
    assert_ne!(world_identity(&classic), world_identity(&w));
    assert!(classic.meta.crossing.is_none());
    let old = serde_json::to_value(&s).unwrap();
    assert!(old.get("premise").is_none());
    assert_eq!(serde_json::from_value::<WorldSetup>(old).unwrap(), s);
    assert_eq!(digest(&classic), digest(&reload(&classic)));
    assert_eq!(missing(&w).len(), 7);
    for n in 0..10 {
        assert_eq!(w.agents[n].name, classic.agents[n].name);
        assert_eq!(w.agents[n].pos, classic.agents[n].pos);
    }
    let record = w.meta.crossing.as_ref().unwrap().journal(&w);
    assert!(record.contains("0 of 7"));
    for a in &w.agents[..3] {
        assert!(record.contains(&a.name));
    }
}

#[test]
fn only_a_witness_or_a_listener_gets_an_answer() {
    let mut w = World::from_setup(&setup(11));
    let [a, b, c] = [w.agents[0].id, w.agents[1].id, w.agents[2].id];
    let subject = missing(&w)[0];
    let p = w.agents[subject].pos;
    w.agents[0].pos = p;
    w.agents[0].activity = Activity::Idle;
    w.agents[subject].activity = Activity::Idle;
    w.meta.tick += 1;
    opening::reunite(&mut w);
    let book = w.meta.crossing.as_ref().unwrap();
    assert_eq!((book.known(a), book.known(b), book.known(c)), (1, 0, 0));
    assert!(book.journal(&w).contains("was seen alive"));
    let tick = w.meta.tick;
    w.agents[0].pos = w.agents[1].pos;
    beliefs::share(&mut w, 0, 1, tick);
    beliefs::share(&mut w, 0, 1, tick);
    let book = w.meta.crossing.as_ref().unwrap();
    assert_eq!((book.known(a), book.known(b), book.known(c)), (1, 1, 0));
    assert!(book
        .journal(&w)
        .contains(&format!("from {}", w.agents[0].name)));
    assert!(book.headline(&w).contains("1 of 7"));
    let restored = reload(&w);
    assert_eq!(
        book.journal(&w),
        restored.meta.crossing.as_ref().unwrap().journal(&restored)
    );

    // The eyewitness is still the source of the second founder's account on the road.
    let before = book.journal(&w);
    let witness = w.agents.remove(0);
    let name = witness.name.clone();
    w.overworld.away.push(witness);
    let away = book.journal(&w);
    assert_eq!(
        away,
        before.replace(
            &format!("[b]{name}[/b]  ·  still seeking answers"),
            &format!("[b]{name}[/b]  ·  away")
        )
    );
    assert!(away.contains(&format!("[b]{name}[/b]  ·  away")));
    let saved = reload(&w);
    assert_eq!(away, saved.meta.crossing.as_ref().unwrap().journal(&saved));
    w.agents.push(w.overworld.away.pop().unwrap());
    assert_eq!(before, book.journal(&w));
}

#[test]
fn hidden_death_is_not_an_answer_and_sleep_or_another_floor_blocks_discovery() {
    let mut w = World::from_setup(&setup(19));
    let subject = missing(&w)[0];
    let read = |w: &World| w.meta.crossing.as_ref().unwrap().journal(w);
    let before = read(&w);
    w.agents[subject].alive = false;
    w.agents[subject].death = Some("froze".into());
    let p = w.agents[subject].pos;
    w.agents[0].pos = p.offset(0, 0, 1);
    w.meta.tick += 1;
    opening::reunite(&mut w);
    assert_eq!(read(&w), before);
    w.agents[0].pos = p;
    w.agents[0].activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    opening::reunite(&mut w);
    assert_eq!(read(&w), before);
    w.agents[0].activity = Activity::Idle;
    opening::reunite(&mut w);
    assert!(read(&w).contains("had died"));
    assert_eq!(missing(&w).len(), 6);
}

#[test]
fn a_search_starts_without_a_rumour_and_survives_a_save() {
    let mut w = World::from_setup(&setup(7));
    for _ in 0..1200 {
        w.step();
        if w.agents[..3]
            .iter()
            .any(|a| w.meta.crossing.as_ref().unwrap().legs(a.id) > 0)
        {
            break;
        }
    }
    let book = w.meta.crossing.as_ref().unwrap();
    assert!(
        w.agents[..3]
            .iter()
            .any(|a| book.legs(a.id) > 0 && a.heard.is_empty()),
        "{}",
        book.journal(&w)
    );
    let mut copy = reload(&w);
    assert_eq!(digest(&w), digest(&copy));
    for _ in 0..240 {
        let _ = w.meta.crossing.as_ref().unwrap().journal(&w);
        w.step();
        copy.step();
    }
    assert_eq!(digest(&w), digest(&copy));
}

#[test]
fn a_wall_blocks_a_reunion_until_the_doorway_opens() {
    use hf_sim::world::{material::Material, tile::Tile};
    let mut w = World::from_setup(&setup(7));
    let subject = missing(&w)[0];
    let p = w.agents[subject].pos;
    let door = p.offset(1, 0, 0);
    w.agents[0].pos = p.offset(2, 0, 0);
    w.agents[0].activity = Activity::Idle;
    w.agents[subject].activity = Activity::Idle;
    w.meta.tick += 1;
    w.grid.set(door, Tile::solid(Material::STONE_BLOCK));
    opening::reunite(&mut w);
    assert_eq!(missing(&w).len(), 7);
    w.grid.set(door, Tile::floor(Material::STONE_BLOCK));
    opening::reunite(&mut w);
    assert_eq!(missing(&w).len(), 6);
}

#[test]
fn the_last_answer_reaches_each_person_separately() {
    let mut w = World::from_setup(&setup(7));
    for n in 1..3 {
        w.agents[n].activity = Activity::Sleeping {
            bed: None,
            until: u64::MAX,
        };
    }
    w.meta.tick += 1;
    let spot = w.agents[0].pos;
    w.agents[0].activity = Activity::Idle;
    for n in missing(&w) {
        w.agents[n].activity = Activity::Idle;
        w.agents[n].pos = spot;
    }
    opening::reunite(&mut w);
    let counts = |w: &World| {
        (0..3)
            .map(|n| w.meta.crossing.as_ref().unwrap().known(w.agents[n].id))
            .collect::<Vec<_>>()
    };
    assert_eq!(counts(&w), vec![7, 0, 0]);
    let tick = w.meta.tick;
    w.agents[1].activity = Activity::Idle;
    beliefs::share(&mut w, 0, 1, tick);
    assert_eq!(counts(&w), vec![7, 7, 0]);
    w.agents[2].activity = Activity::Idle;
    beliefs::share(&mut w, 1, 2, tick);
    assert_eq!(counts(&w), vec![7, 7, 7]);
    let report = w.meta.crossing.as_ref().unwrap().journal(&w);
    assert!(report.contains("All three learned"));
    assert!(report.contains(&format!("first seen by {}", w.agents[0].name)));
    w.run(240);
    assert!(w.agents[..3]
        .iter()
        .all(|a| w.meta.crossing.as_ref().unwrap().legs(a.id) == 0));
}

fn lose_sight(w: &mut World, who: usize) {
    use hf_sim::body::{Part, PartState};
    for eye in [Part::EYE_L, Part::EYE_R] {
        w.agents[who].body.parts.insert(eye, PartState::Lost);
    }
    assert!(!hf_sim::mind::perception::has_sight(&w.agents[who]));
}

#[test]
fn reunion_sight_requires_an_actual_witness() {
    use hf_sim::events::EventKind;
    let base = World::from_setup(&setup(11));
    for alive in [true, false] {
        for sighted_partner in [true, false] {
            let mut w = base.clone();
            let subject = missing(&w)[0];
            let at = w.agents[subject].pos;
            w.agents[subject].activity = Activity::Idle;
            if !alive {
                w.agents[subject].alive = false;
                w.agents[subject].death = Some("froze".into());
            }
            for a in &mut w.agents[..2] {
                a.pos = at;
                a.from = at;
                a.path.clear();
                a.activity = Activity::Idle;
            }
            lose_sight(&mut w, 0);
            if !sighted_partner {
                lose_sight(&mut w, 1);
            }
            let finder = w.agents[1].id;
            w.step();
            let book = w.meta.crossing.as_ref().unwrap();
            let seen = usize::from(sighted_partner);
            assert_eq!(book.known(w.agents[0].id), 0);
            assert_eq!(book.known(finder), seen);
            assert_eq!(missing(&w).len(), 7 - seen);
            let witnesses: Vec<_> = w
                .last_events
                .iter()
                .filter_map(|e| match &e.kind {
                    EventKind::Discovered { agent, what, .. }
                        if what.contains(&w.agents[subject].name) =>
                    {
                        Some(*agent)
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(witnesses, vec![finder; seen]);
        }
    }
}

#[test]
fn reunion_sight_preserves_a_later_listeners_source() {
    let mut w = World::from_setup(&setup(11));
    let subject = missing(&w)[0];
    let at = w.agents[subject].pos;
    w.agents[subject].activity = Activity::Idle;
    w.agents[0].pos = at;
    w.agents[0].activity = Activity::Idle;
    w.meta.tick += 1;
    opening::reunite(&mut w);
    let [a, b] = [w.agents[0].id, w.agents[1].id];
    assert_eq!(w.meta.crossing.as_ref().unwrap().known(a), 1);
    w.agents[1].pos = at;
    w.agents[1].activity = Activity::Idle;
    lose_sight(&mut w, 1);
    let mut saved = reload(&w);
    saved.meta.tick += 20;
    opening::reunite(&mut saved);
    assert_eq!(saved.meta.crossing.as_ref().unwrap().known(b), 0);
    let now = saved.meta.tick;
    beliefs::share(&mut saved, 0, 1, now);
    let book = saved.meta.crossing.as_ref().unwrap();
    assert_eq!(book.known(b), 1);
    assert!(book
        .journal(&saved)
        .contains(&format!("from {}", saved.agents[0].name)));
}

#[test]
fn reunion_sight_is_needed_to_check_a_lead() {
    let mut w = World::from_setup(&setup(11));
    let who = w
        .survivor_pool
        .iter()
        .find(|s| matches!(s.state, SurvivorState::Lost { found: false, .. }))
        .unwrap()
        .index;
    let at = w.agents[0].pos;
    let heard = w.meta.tick;
    w.agents[0].heard.push(opening::Rumour {
        who,
        at,
        heard,
        from: None,
    });
    // Save at the end of a walk, before the searcher has looked around.
    let mut book = serde_json::to_value(w.meta.crossing.as_ref().unwrap()).unwrap();
    let trail = &mut book["founders"][0];
    assert_eq!(trail["id"], serde_json::to_value(w.agents[0].id).unwrap());
    trail["walking"] = serde_json::json!(at);
    trail["lead"] = serde_json::json!([who, heard]);
    trail["legs"] = serde_json::json!(1);
    trail["attempts"] = serde_json::json!([[heard, at]]);
    w.meta.crossing = Some(serde_json::from_value(book).unwrap());
    for blind in [false, true] {
        let mut x = reload(&w);
        if blind {
            lose_sight(&mut x, 0);
        }
        let journal = |v: &World| v.meta.crossing.as_ref().unwrap().journal(v);
        assert!(journal(&x).contains("Unverified leads"));
        x.meta.tick += 1;
        opening::reunite(&mut x);
        assert_eq!(journal(&x).contains("Unverified leads"), blind);
    }
}
