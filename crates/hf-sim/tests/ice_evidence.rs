//! One isolated recorder process, so other tests cannot interleave the same seed's decisions.
use hf_sim::{
    agents::Species,
    debuglog, digest,
    ids::EventId,
    mind::{fears::FearOf, Activity},
    systems::{decide, settlement},
    work::DesignationKind,
    World,
};
use serde_json::Value;

#[derive(Debug, PartialEq)]
struct Observation {
    digest: String,
    agent: u32,
    fear: f32,
    chosen: bool,
    goal: String,
}

fn cycle(afraid: bool, hungry: bool, frozen: bool, other_jobs: usize) -> Observation {
    let (mut w, spot) = (0..20)
        .find_map(|seed| {
            let w = World::opening_world(seed);
            let spot = hf_sim::fish::spot(&w, w.communities[0].home)?;
            Some((w, spot))
        })
        .unwrap();
    // Enable structured evidence without changing the baseline work eligibility rules.
    w.policy.version = 2;
    // Retain fishing in the bounded Why list, but let a different option win.
    if other_jobs > 0 {
        w.policy.loiter = 10.0;
        w.policy.unsecured = 1.0;
    }
    w.weather.temperature_c = if frozen { -12.0 } else { 15.0 };
    assert_eq!(hf_sim::fish::is_ice(&w, spot), frozen);
    w.items.retain(|item| !item.kind.is_food());
    let tick = w.meta.tick;
    w.ensure_nav();
    let i = w
        .agents
        .iter()
        .position(|a| {
            a.alive && a.species == Species::Person && a.community.is_some() && !a.is_child(tick)
        })
        .unwrap();
    for a in &mut w.agents {
        a.activity = Activity::Loitering { ticks_left: 1000 };
    }
    let a = &mut w.agents[i];
    let id = a.id;
    let bank = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .map(|(x, y)| spot.offset(x, y, 0))
        .find(|p| w.grid.walkable(*p) && !w.grid.get(*p).is_water())
        .unwrap();
    a.pos = bank;
    a.from = bank;
    a.path.clear();
    a.needs.hunger = if hungry { 0.2 } else { 0.9 };
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    if afraid {
        a.fears.form(FearOf::Ice, 0.55, tick, EventId(1));
    }
    w.designations.clear();
    for _ in 0..other_jobs {
        let d = settlement::make(&mut w, DesignationKind::Mine, bank, 1);
        w.designations.push(d);
    }
    let fish = settlement::make(&mut w, DesignationKind::Fish, spot, 8);
    let goal = format!("Work({:?})", fish.id);
    w.designations.push(fish);
    w.trace_why(Some(id));
    for _ in 0..50 {
        decide::step(&mut w);
        if !matches!(w.agents[i].activity, Activity::Idle) {
            break;
        }
        w.meta.tick += 1;
    }
    let options = &w.why.as_ref().unwrap().latest().unwrap().options;
    let fish = options
        .iter()
        .find(|o| o.what == "work: fishing")
        .expect("fishing retained");
    Observation {
        digest: digest::digest(&w),
        agent: id.0,
        fear: fish.fear,
        chosen: fish.chosen,
        goal,
    }
}

#[test]
fn recorder_and_why_agree_on_fear_even_when_another_choice_wins() {
    for (afraid, hungry, frozen, others, expected) in [
        (true, false, true, 100, 0.3675),
        (true, false, true, 200, 0.3675),
        (true, false, false, 0, 1.0),
        (false, false, true, 0, 1.0),
        (true, true, true, 0, 1.0),
    ] {
        let plain = cycle(afraid, hungry, frozen, others);
        eprintln!("unrecorded {plain:?}");
        let tmp = tempfile::tempdir().unwrap();
        let dest = tmp.path().join("capture");
        debuglog::configure_recorder(dest.clone(), Vec::new()).unwrap();
        let recorded = cycle(afraid, hungry, frozen, others);
        debuglog::disable();
        assert_eq!(plain, recorded);
        if others > 0 {
            assert!(!plain.chosen);
        }
        assert!((plain.fear - expected).abs() < 1e-5);
        let row = std::fs::read_to_string(dest.join("trace-0000000000.jsonl"))
            .unwrap()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .find(|r| r["t"] == "decide" && r["agent"] == plain.agent)
            .unwrap();
        let jobs: Vec<_> = row["options"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|o| o["goal"].as_str().unwrap().starts_with("Work("))
            .collect();
        assert_eq!(jobs.len(), others + 1);
        assert!(jobs.iter().any(|job| job["goal"] == plain.goal));
        for job in jobs {
            let factor = job["evidence"]["fear"].as_f64().unwrap() as f32;
            assert_eq!(
                factor,
                if job["goal"] == plain.goal {
                    plain.fear
                } else {
                    1.0
                }
            );
        }
    }
}
