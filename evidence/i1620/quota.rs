//! #1620. Isolate carving count and recency while preserving project prerequisites.
use hf_sim::{
    agents::Species,
    engrave::{self, Engraving},
    events::EventKind,
    ids::{EventId, TilePos as P},
    mind::{MemKind, Skill, Subject},
    project::ProjectKind,
    systems::projects,
    time::TICKS_PER_DAY as D,
    world::{gen::GenParams, Material as M},
    World,
};
fn main() {
    let mut b = World::generate(61218, GenParams::small());
    b.flatten(0, 0, 64, 64, 1);
    b.plants.clear();
    b.meta.autoplan = true;
    let home = P::new(20, 30, 2);
    b.meta.founding_site = home;
    for (x, h) in [(13, home), (42, P::new(48, 30, 2))] {
        let cid = b.found_community(h);
        b.build_house(x, 27, 7, 6, 1, M::STONE_BLOCK, M::STONE_BLOCK);
        b.communities
            .last_mut()
            .unwrap()
            .house_sites
            .push(P::new(x, 27, 2));
        let who = b.spawn_agent(Species::Person, h);
        b.join_community(who, cid);
    }
    let cid = b.communities[0].id;
    let me = b.agents[0].id;
    let ev = EventId(6000);
    b.culture_log.clear();
    b.culture_log.push((
        ev,
        D,
        EventKind::Arrived {
            agent: me,
            community: Some(cid),
        },
    ));
    b.agents[0].remember(D, MemKind::Company, Subject::Person(me), 0.7, 0.9, Some(ev));
    for _ in 0..400 {
        b.agents[0].skills.practise(Skill::Construction, 1.);
    }
    b.rebuild_caches();
    b.ensure_nav();
    let mut bad = 0;
    for (which, count, day_carved, second) in [
        (1, 0, 1, false),
        (1, 2, 1, false),
        (1, 3, 1, false),
        (1, 3, 1, true),
        (1, 1, 19, false),
        (0, 3, 1, false),
        (0, 1, 19, false),
    ] {
        let mut w = b.clone();
        let owner = w.communities[which].id;
        if second {
            w.build_house(12, 39, 7, 6, 1, M::STONE_BLOCK, M::STONE_BLOCK);
            w.communities[0].house_sites.push(P::new(12, 39, 2));
        }
        let mut distances = vec![];
        for j in 0..count {
            let at = engrave::wall_to_carve(&w, owner, home, 40).unwrap();
            distances.push(at.dist(home));
            w.engravings.insert(
                at,
                Engraving {
                    event: EventId(7000 + j),
                    tick: 1,
                    line: "prior work".into(),
                    carver: w.agents[which].id,
                    carver_name: w.agents[which].name.clone(),
                    carved: day_carved * D + projects::AT,
                    quality: 0.6,
                    craft: None,
                },
            );
        }
        let mut days = vec![];
        for day in [20, 23, 24, 26, 40, 80] {
            let mut trial = w.clone();
            trial.meta.tick = day * D + projects::AT;
            assert!(engrave::wall_to_carve(&trial, cid, home, 40).is_some());
            assert_eq!(engrave::choose(&trial, 0).unwrap().0, ev);
            assert!(trial.agents[0].skills.level(Skill::Construction) >= 4.);
            projects::step(&mut trial);
            let yes = trial.projects.iter().any(|p| {
                p.kind == ProjectKind::Carve
                    && p.community == cid
                    && p.by == me
                    && p.source == Some(ev)
            });
            if yes {
                days.push(day);
            }
            if which == 0 {
                assert_eq!(yes, count < 3 && day >= day_carved + 5);
            } else if !yes {
                bad += 1;
            }
        }
        println!("neighbor={} count={count} carved={day_carved} second={second} distances={distances:?} proposals={days:?}",which==1);
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "neighbor consumed quota or cooldown");
    }
}
