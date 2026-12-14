//! OST-1511. Accelerated births, conversation opportunities and relocation.
//! A retold encounter, observed carpentry and a surviving book have distinct sources.
use hf_sim::{
    agents::Species,
    archives::{self, Medium},
    crossing::Premise,
    digest::digest,
    ids::{AgentId, TilePos},
    items::ItemPlace,
    mind::{techniques::Learned, Activity, Needs, Technique::Carpentry},
    opening::{self, SurvivorState},
    policy::DecisionPolicy,
    save::{self, snapshot::Snapshot},
    setup::WorldSetup,
    systems::{beliefs, learn, life},
    time::{TICKS_PER_HOUR, TICKS_PER_YEAR},
    World,
};
fn index(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}
fn restore(w: &World) -> World {
    save::decode(&save::encode(&Snapshot::capture(w)).unwrap())
        .unwrap()
        .restore()
}
fn child(w: &mut World, parent: AgentId) -> AgentId {
    let other = w.spawn_agent(Species::Person, TilePos::new(40, 40, 2));
    let id = w.give_birth(parent, other).unwrap();
    let i = index(w, id);
    let a = &mut w.agents[i];
    a.age_scale = 1.;
    a.activity = Activity::Idle;
    a.needs = Needs::default();
    a.pos = TilePos::new(31, 30, 2);
    assert!(!a.techniques.knows(Carpentry));
    assert_eq!(w.meta.crossing.as_ref().unwrap().known(id), 0);
    assert_eq!(
        w.meta.lives.as_ref().unwrap().lineage[&id]
            .family
            .values()
            .sum::<u16>(),
        1024
    );
    id
}
fn speak(w: &mut World, from: AgentId, to: AgentId) {
    w.meta.tick += TICKS_PER_HOUR;
    let now = w.tick();
    beliefs::share(w, index(w, from), index(w, to), now);
    assert_eq!(w.meta.crossing.as_ref().unwrap().known(to), 1);
}
fn run(keep: bool, resume: bool) -> String {
    let mut setup = WorldSetup::new(7);
    setup.premise = Premise::MissingSeven;
    setup.history_years = 0;
    setup.realm_years = 0;
    setup.ancient_years = 5000;
    setup.lifepaths = true;
    let mut w = World::from_setup(&setup);
    w.policy = DecisionPolicy::enhanced();
    w.flatten(2, 2, 60, 60, 1);
    w.rebuild_caches();
    let home = TilePos::new(30, 30, 2);
    let new = TilePos::new(50, 50, 2);
    let i = w
        .agents
        .iter()
        .position(|a| a.community.is_some() && a.species == Species::Person)
        .unwrap();
    let founder = w.agents[i].id;
    let cid = w.agents[i].community.unwrap();
    let lost = w
        .survivor_pool
        .iter()
        .find_map(|s| match s.state {
            SurvivorState::Lost { agent, .. } => Some(agent),
            _ => None,
        })
        .unwrap();
    for a in &mut w.agents {
        if a.species == Species::Person {
            a.pos = if a.id == founder {
                home
            } else if a.id == lost {
                TilePos::new(30, 31, 2)
            } else {
                new
            };
            a.activity = Activity::Idle;
        }
    }
    w.agents[i].age_scale = 1.;
    w.agents[i].born = w.meta.tick as i64 - (25 * TICKS_PER_YEAR) as i64;
    w.agents[i].techniques = Default::default();
    w.agents[i]
        .techniques
        .learn(Carpentry, Learned::Past, 0.8, w.meta.tick);
    w.meta.tick += 20 - w.meta.tick % 20 + 1;
    opening::reunite(&mut w);
    let observed = w.tick();
    assert_eq!(w.meta.crossing.as_ref().unwrap().known(founder), 1);
    let pupil = child(&mut w, founder);
    let absent = child(&mut w, founder);
    let absent_i = index(&w, absent);
    w.agents[absent_i].pos = new;
    let foster_parent = w.spawn_agent(Species::Person, home);
    let foster = child(&mut w, foster_parent);
    let foster_i = index(&w, foster);
    w.agents[foster_i].community = Some(cid);
    w.agents[foster_i].foster = Some(founder);
    w.meta.tick += 10 * TICKS_PER_YEAR;
    speak(&mut w, founder, pupil);
    assert!(!w.agents[index(&w, pupil)].techniques.knows(Carpentry));
    for _ in 0..2 {
        w.meta.tick += TICKS_PER_HOUR;
        learn::witnessed(&mut w, i, Carpentry);
    }
    for id in [pupil, foster] {
        let learned = w.agents[index(&w, id)]
            .techniques
            .list
            .iter()
            .find(|r| r.technique == Carpentry)
            .unwrap();
        assert_eq!(learned.learned, Learned::Watched);
        assert_eq!(learned.since, w.tick());
        assert!(learned.from.contains(&w.agents[i].name));
    }
    for id in [absent, foster] {
        assert_eq!(w.meta.crossing.as_ref().unwrap().known(id), 0);
        assert_eq!(
            w.meta.lives.as_ref().unwrap().lineage[&id]
                .family
                .values()
                .sum::<u16>(),
            1024
        );
    }
    assert!(!w.agents[absent_i].techniques.knows(Carpentry));
    w.meta.tick += 10 * TICKS_PER_YEAR;
    let grand = child(&mut w, pupil);
    w.meta.tick += 20 * TICKS_PER_YEAR;
    speak(&mut w, pupil, grand);
    let last = child(&mut w, grand);
    w.meta.tick += 20 * TICKS_PER_YEAR;
    speak(&mut w, grand, last);
    let heard = w.tick();
    speak(&mut w, grand, last);
    let reader = index(&w, last);
    assert!(!w.agents[reader].techniques.knows(Carpentry));
    let h = &mut w.meta.lives.as_mut().unwrap().archives;
    let (&copy, &k) = h.copies.first_key_value().unwrap();
    let b = &mut h.works[k];
    b.medium = Medium::Book;
    b.technique = Carpentry;
    b.clarity = 100;
    b.sealed = false;
    w.items.iter_mut().find(|it| it.id == copy).unwrap().place = ItemPlace::Ground(home);
    if !keep {
        assert!(w.consume_item(copy, 1, "lost"));
    }
    if resume {
        w = restore(&w);
    }
    life::die(&mut w, founder, "old age".into());
    let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
    c.home = home;
    c.house_sites.push(home);
    hf_sim::left_sites::record_move(&mut w, cid, home, new);
    assert!(w.left_sites.iter().any(|s| s.home == home && s.to == new));
    w.communities.iter_mut().find(|c| c.id == cid).unwrap().home = new;
    for a in &mut w.agents {
        if a.community == Some(cid) && a.alive {
            a.pos = new;
        }
    }
    if resume {
        w = restore(&w);
    }
    assert_eq!(archives::read(&mut w, reader, copy), Some(false));
    let before = digest(&w);
    assert_eq!(w.agents[reader].pos, new);
    assert!(!w.agents[index(&w, founder)].alive);
    let crossing = w.meta.crossing.as_ref().unwrap();
    let _ = crossing.journal(&w);
    let _ = archives::page(&w, &format!("archives:{k}"));
    assert_eq!(before, digest(&w));
    let account = &serde_json::to_value(crossing).unwrap()["accounts"][last.0.to_string()][0];
    assert_eq!(account["witness"], founder.0);
    assert_eq!(account["via"], grand.0);
    assert_eq!(account["witnessed"], observed);
    assert_eq!(account["learned"], heard);
    w.agents[reader].pos = home;
    assert!(!w.agents[reader].techniques.knows(Carpentry));
    for _ in 0..4 {
        w.meta.tick += 7 * TICKS_PER_HOUR;
        if archives::read(&mut w, reader, copy) == Some(true) {
            break;
        }
    }
    assert_eq!(w.agents[reader].techniques.knows(Carpentry), keep);
    if keep {
        let studied = w.agents[reader]
            .techniques
            .list
            .iter()
            .find(|t| t.technique == Carpentry)
            .unwrap();
        assert_eq!(studied.learned, Learned::Studied);
        assert_eq!(studied.since, w.tick());
        assert_eq!(
            w.meta.lives.as_ref().unwrap().archives.sources[&last][&Carpentry],
            k
        );
        assert!(w.consume_item(copy, 1, "lost"));
        assert!(w.agents[reader].techniques.knows(Carpentry));
    }
    assert!(w.agents[index(&w, pupil)].techniques.knows(Carpentry));
    assert!(!w.agents[absent_i].techniques.knows(Carpentry));
    digest(&w)
}
#[test]
fn retellings_never_replace_a_witness_or_teach_a_craft() {
    for keep in [true, false] {
        assert_eq!(run(keep, false), run(keep, true));
    }
}
