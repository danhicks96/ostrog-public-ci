//! #1691. Observe harvest, scavenging and decay without synthesizing a Hunted event.
use hf_sim::{
    agents::Species as S,
    creatures,
    events::EventKind as E,
    ids::TilePos,
    items::ItemKind as K,
    mind::{Activity, Skill},
    plants::{Plant, PlantKind},
    systems::settlement,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H, TICKS_PER_YEAR as Y},
    work::{planner, DesignationKind},
    world::gen::GenParams,
    World,
};
fn stock(w: &World, k: K) -> u32 {
    w.items
        .iter()
        .filter(|a| a.kind == k)
        .map(|a| a.count)
        .sum()
}
fn main() {
    let mut base = World::generate(1691, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    base.meta.tick = 9 * H + 8;
    let p = TilePos::new(30, 30, 2);
    base.meta.founding_site = p;
    let who = base.spawn_agent(S::Person, p.offset(-1, 0, 0));
    let id = base.spawn_agent(S::Deer, p);
    base.agents[1].born = base.tick() as i64 - 3 * Y as i64;
    base.rebuild_caches();
    base.ensure_nav();
    let mut records = vec![];
    for case in ["none", "ordinary", "skilled", "removed"] {
        let mut w = base.clone();
        if case == "skilled" {
            w.agents[0].skills.practise(Skill::Animals, 800.);
        }
        if case != "none" {
            let mut d = settlement::make(&mut w, DesignationKind::Hunt(id), p, 4);
            d.work_left = 1;
            w.designations.push(d);
            let job = planner::plan_for(&w, who, &w.designations[0]).unwrap();
            assert!(w.reservations.acquire_all(who, &job.keys, w.tick() + 2000));
            w.agents[0].activity = Activity::Working { plan: job.plan };
        }
        let mut hunts = 0;
        for _ in 0..2 {
            w.step();
            hunts += w
                .last_events
                .iter()
                .filter(|e| matches!(e.kind,E::Hunted{agent,..} if agent==who))
                .count();
            if hunts > 0 {
                break;
            }
        }
        assert_eq!(w.tick(), 10810);
        let meat = stock(&w, K::RawMeat);
        let hide = stock(&w, K::Hide);
        let killed = w.tick();
        assert!(w.creatures.carrion.is_empty());
        if case == "removed" {
            let ids = w
                .items
                .iter()
                .filter(|a| matches!(a.kind, K::RawMeat | K::Hide))
                .map(|a| (a.id, a.count))
                .collect::<Vec<_>>();
            for (id, n) in ids {
                w.consume_item(id, n, "test");
            }
        }
        w.step();
        let r = w.creatures.carrion.clone();
        println!("{case} tick {killed} hunts {hunts} harvest {meat}/{hide} remains {r:?}");
        let mut c = w.clone();
        let far = c.spawn_agent(S::Crow, p.offset(10, 0, 0));
        c.agents.last_mut().unwrap().fed = 1;
        for _ in 0..2 {
            c.spawn_agent(S::Crow, p);
            c.agents.last_mut().unwrap().fed = 1;
        }
        for h in [10, 11] {
            let was = stock(&c, K::RawMeat);
            c.meta.tick = h * H - 1;
            c.step();
            let fed = c
                .agents
                .iter()
                .filter(|a| a.species == S::Crow && a.fed == c.tick())
                .count();
            println!(
                "hour {h} fed {fed} meat {} flag {:?}",
                stock(&c, K::RawMeat),
                c.creatures.carrion
            );
            assert_eq!(fed, 2 * hunts);
            assert_eq!(stock(&c, K::RawMeat), was);
            assert_eq!(c.agents.iter().find(|a| a.id == far).unwrap().fed, 1);
        }
        c.plants
            .push(Plant::new(p.offset(0, 1, 0), PlantKind::Shrub, 0.2, 1));
        c.meta.tick = D + 10 * H;
        creatures::step(&mut c);
        println!("green {}", c.plants[0].growth);
        assert!(c.creatures.carrion.is_empty());
        assert!((c.plants[0].growth - if hunts > 0 { 0.5 } else { 0.2 }).abs() < 1e-5);
        if case == "none" {
            assert_eq!((hunts, meat, hide, r.len()), (0, 0, 0, 0));
        } else {
            assert_eq!((hunts, hide, r.len()), (1, 1, 1));
            records.push((meat, r));
        }
    }
    assert!(records[1].0 > records[0].0);
    assert_eq!(records[0].1, records[1].1);
    assert_eq!(records[0].1, records[2].1);
}
