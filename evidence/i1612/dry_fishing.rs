//! #1612. Stage a shore, then let the planner issue its own Fish order.
use hf_sim::{
    events::EventKind as E,
    fish,
    ids::TilePos,
    items::ItemKind as I,
    mind::Activity,
    systems::{settlement, work},
    time::TICKS_PER_HOUR as H,
    work::{planner, DesignationKind as D, Step},
    world::{gen::GenParams, TileFlags},
    World,
};
fn patch(w: &mut World, wet: bool) {
    let p = w.communities[0].home;
    for dx in 6..9 {
        for dy in -1..=1 {
            let q = p.offset(dx, dy, 0);
            let mut t = w.grid.get(q);
            if wet {
                t.flags = t.flags.with(TileFlags::WATER);
                w.flooded.insert(q);
                w.waters.flood_of.insert(q, 0);
            } else {
                t.flags = t.flags.without(TileFlags::WATER | TileFlags::FULL);
                w.flooded.remove(&q);
                w.waters.flood_of.remove(&q);
            }
            w.grid.set(q, t);
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}
fn count(w: &World) -> u32 {
    w.items
        .iter()
        .filter(|x| x.kind == I::RawMeat)
        .map(|x| x.count)
        .sum()
}
fn main() {
    let mut dry = World::generate(48317, GenParams::small());
    dry.flatten(0, 0, 64, 64, 1);
    dry.plants.clear();
    dry.rebuild_caches();
    dry.meta.founding_site = TilePos::new(30, 30, 2);
    let ids = dry.found_party(6);
    let who = ids[0];
    let i = dry.agents.iter().position(|a| a.id == who).unwrap();
    for it in &mut dry.items {
        if it.kind.is_food() {
            it.count = 0;
        }
    }
    dry.meta.tick = 8 * H;
    dry.meta.autoplan = true;
    dry.weather.temperature_c = 15.;
    dry.force_weather = Some(dry.weather);
    dry.ensure_nav();
    let home = dry.communities[0].home;
    let mut wet = dry.clone();
    assert_eq!(fish::spot(&dry, home), None);
    settlement::step(&mut dry);
    assert!(!dry.designations.iter().any(|d| d.kind == D::Fish));
    patch(&mut wet, true);
    settlement::step(&mut wet);
    let d = wet
        .designations
        .iter()
        .find(|d| d.kind == D::Fish)
        .unwrap()
        .clone();
    let p = d.pos;
    println!("order {:?} water {p:?} left {}", d.id, d.work_left);
    assert!(wet.grid.get(p).is_water());
    let mut bad = 0;
    for label in ["wet", "before", "after"] {
        let mut w = wet.clone();
        if label == "before" {
            patch(&mut w, false);
            assert_eq!(fish::spot(&w, home), None);
        }
        for _ in 0..48 {
            w.meta.tick += H;
            settlement::step(&mut w);
        }
        let k = w
            .designations
            .iter()
            .position(|x| x.id == d.id && !x.done)
            .unwrap();

        let job = planner::plan_for(&w, who, &w.designations[k]).expect("planned");
        assert!(w
            .reservations
            .acquire_all(who, &job.keys, w.tick() + job.estimate as u64));
        let Step::GoTo { to, .. } = job.plan.steps[0] else {
            panic!()
        };
        w.agents[i].pos = to;
        w.agents[i].activity = Activity::Working { plan: job.plan };
        work::run(&mut w, i);
        assert!(
            matches!(&w.agents[i].activity, Activity::Working{plan} if matches!(plan.current(),Some(Step::Work{..})))
        );
        if label == "after" {
            patch(&mut w, false);
        }
        let water = w.grid.get(p).is_water();
        assert_eq!(water, label == "wet");
        let m = count(&w);
        let stock = fish::stock(&w, p);
        w.events.drain();
        let initial = w.clone();
        for _ in 0..200 {
            w.step();
            if w.last_events
                .iter()
                .any(|e| matches!(e.kind, E::Fished { .. }))
            {
                break;
            }
        }
        assert_eq!(water, w.grid.get(p).is_water());
        let catch = w.last_events.iter().find_map(|e| match e.kind {
            E::Fished { agent, count, .. } if agent == who => Some(count),
            _ => None,
        });
        let delta = count(&w) - m;
        let debit = stock - fish::stock(&w, p);
        println!("{label}: t={} stand={to:?} wet={water} Fished={catch:?} meat=+{delta} stock=-{debit} done={}",w.tick(),w.designations[k].done);
        assert_eq!(catch, Some(delta));
        assert!(delta > 0 && debit == delta as f32);
        if !water {
            bad += 1;
        }
        let mut cold = initial;
        cold.weather.temperature_c = -8.;
        cold.force_weather = Some(cold.weather);
        cold.designations[k].work_left = 1;
        let mut scan = cold.clone();
        let t = (cold.tick() + 1..cold.tick() + 300)
            .find(|&t| {
                scan.meta.tick = t;
                fish::caught(&mut scan, i, p);
                !scan.agents[i].alive
            })
            .expect("first accident in scan");
        cold.meta.tick = t - 1;
        cold.step();
        let ice = cold
            .last_events
            .iter()
            .any(|e| matches!(e.kind,E::WentThroughIce{at,agent,..} if at==p && agent==who));
        let dead=cold.last_events.iter().any(|e| matches!(&e.kind,E::Died{cause,agent} if *agent==who && cause=="drowned through the ice"));
        println!(
            "  cold tick {t} wet={} ice={ice} drowned={dead}",
            cold.grid.get(p).is_water()
        );
        assert!(ice && dead);
        assert_eq!(cold.grid.get(p).is_water(), water);
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "dry successes");
    }
}
