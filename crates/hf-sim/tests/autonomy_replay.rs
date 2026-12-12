//! Determinism of the autonomy policy, its diagnostics and its save boundary.
//! Debug logging is process-global. Keep the tests in one sequence so another run
//! in this binary cannot silently inherit the log.
use hf_sim::chronicle::Chronicle;
use hf_sim::digest::digest;
use hf_sim::intent::{Outcome, Purpose, Tactic, Target};
use hf_sim::policy::DecisionPolicy;
use hf_sim::world::gen::GenParams;
use hf_sim::{debuglog, par, save, Session, World};
use std::sync::atomic::Ordering;

fn party(policy: DecisionPolicy) -> World {
    let mut w = World::generate(7, GenParams::small());
    w.found_party(24);
    w.policy = policy;
    w
}

fn run(policy: DecisionPolicy, threads: usize, traced: bool) -> Vec<String> {
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .unwrap();
    let batches = par::SPREAD.load(Ordering::Relaxed);
    let out = pool.install(|| {
        let mut w = party(policy);
        if traced {
            w.trace_why(Some(w.agents[0].id));
            w.sense_trace = Some(Default::default());
            w.autonomy_metrics.enabled = true;
        }
        let mut checks = Vec::new();
        for _ in 0..4 {
            w.run(600);
            checks.push(digest(&w));
        }
        if traced {
            assert!(w.autonomy_metrics.decisions > 0);
            assert!(w.why.as_ref().unwrap().latest().is_some());
        }
        checks
    });
    assert!(par::SPREAD.load(Ordering::Relaxed) > batches);
    out
}

#[test]
fn parallel_replay_logging_and_save_boundaries_preserve_behavior() {
    let tmp = tempfile::tempdir().unwrap();
    for policy in [
        DecisionPolicy::baseline(),
        DecisionPolicy::previous(),
        DecisionPolicy::v3(),
        DecisionPolicy::v4(),
        DecisionPolicy::enhanced(),
    ] {
        let plain = run(policy, 1, false);
        assert_eq!(plain, run(policy, 6, false));
        let log = tmp.path().join("decisions.jsonl");
        debuglog::configure(log.clone(), Vec::new(), "autonomy replay".into());
        let traced = run(policy, 6, true);
        debuglog::disable();
        assert_eq!(plain, traced);
        assert!(std::fs::read_to_string(&log).unwrap().lines().any(|line| {
            serde_json::from_str::<serde_json::Value>(line).unwrap()["t"] == "decide"
        }));
        if policy.version >= 2 {
            let rows = std::fs::read_to_string(&log).unwrap();
            let mut observed = 0;
            for row in rows
                .lines()
                .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
            {
                if let Some(options) = row["options"].as_array() {
                    for option in options {
                        let detail = &option["evidence"];
                        if detail.is_null() {
                            continue;
                        }
                        observed += 1;
                        assert_eq!(option["available"], detail["rejected"].is_null());
                        assert_eq!(detail["terms"].as_array().unwrap().len(), 6);
                        assert!(detail["target"]["purpose"].is_string());
                    }
                }
            }
            assert!(observed > 0);
        }
        std::fs::remove_file(log).unwrap();
    }

    let mut policy = DecisionPolicy::enhanced();
    policy.repair = 0.39;
    let mut session = Session::new(party(policy), Chronicle::working().unwrap());
    session.world.autonomy_metrics.enabled = true;
    session.run(1573).unwrap();
    // A pending conversation with a recent failure exercises fields that may
    // otherwise be empty on this particular seed and tick.
    let now = session.world.tick();
    let neighbor = &session.world.agents[1];
    let target = Target {
        purpose: Purpose::Talk,
        id: Some(neighbor.id.0),
        at: neighbor.pos,
    };
    let intent = &mut session.world.agents[0].intent;
    intent.suspended = vec![Tactic {
        target,
        aim: None,
        since: now - 300,
        last_progress: now - 200,
        expires: now + 500,
        expected: 0.41,
        duration: 120,
        risk: 0.02,
        failures: 1,
        obstacle: Some(Outcome::Busy),
    }];
    let w = &session.world;
    assert!(w.agents.iter().any(|a| a.intent.active.is_some()));
    assert!(w.agents.iter().any(|a| !a.intent.history.is_empty()));
    let slot = tmp.path().join("intent.hfsave");
    save::write(w, &mut session.chronicle, &slot).unwrap();
    let (mut resumed, _) = save::read(&slot).unwrap();
    assert_eq!(resumed.policy, policy);
    assert_eq!(w.agents.len(), resumed.agents.len());
    for (before, after) in w.agents.iter().zip(&resumed.agents) {
        assert_eq!(before.intent, after.intent);
        assert_eq!(before.cooperation, after.cooperation);
    }
    assert!(!resumed.autonomy_metrics.enabled);
    assert_eq!(digest(w), digest(&resumed));
    let mut continuous = w.clone();
    for _ in 0..3 {
        resumed.run(600);
        continuous.run(600);
        assert_eq!(digest(&continuous), digest(&resumed));
    }
    let old =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/saves/v2.hfsave");
    let (mut legacy, _) = save::read(&old).unwrap();
    assert_eq!(legacy.policy, DecisionPolicy::baseline());
    assert!(legacy.agents.iter().all(|a| a.intent.active.is_none()));
    legacy.run(200);
    abundant_day();
}

/// Both policies face the same ordinary, mild day with meals, a well and beds
/// in sight. No planner, forced paths, assigned activities or replenishment.
fn abundant_day() {
    use hf_sim::agents::Species;
    use hf_sim::ids::TilePos;
    use hf_sim::items::ItemKind;
    use hf_sim::mind::Activity;
    use hf_sim::structures::StructureKind;
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    use hf_sim::world::Material;

    let mut meadow = World::generate(11, GenParams::small());
    meadow.meta.tick = 8 * TICKS_PER_HOUR;
    meadow.meta.autoplan = false;
    meadow.flatten(2, 2, 60, 60, 1);
    meadow.plants.clear();
    meadow.build_house(24, 22, 12, 7, 1, Material::WOOD, Material::WOOD);
    meadow.place_structure(
        StructureKind::Well,
        TilePos::new(30, 31, 2),
        Material::STONE_BLOCK,
        true,
    );
    for x in 27..33 {
        meadow.place_structure(
            StructureKind::Bed,
            TilePos::new(x, 24, 2),
            Material::WOOD,
            false,
        );
        meadow.drop_item(ItemKind::Meal, 30, TilePos::new(x, 30, 2));
        meadow.spawn_agent(Species::Person, TilePos::new(x, 29, 2));
    }
    meadow.rebuild_caches();
    meadow.ensure_nav();
    let mut weather = hf_sim::systems::weather::current(&meadow);
    weather.temperature_c = 20.0;
    weather.sky = hf_sim::systems::weather::Sky::Clear;
    meadow.force_weather = Some(weather);
    meadow.weather = weather;
    for policy in [DecisionPolicy::baseline(), DecisionPolicy::enhanced()] {
        let mut w = meadow.clone();
        w.policy = policy;
        let mut drank = [false; 6];
        for _ in 0..TICKS_PER_DAY {
            w.step();
            for (a, had_water) in w.agents.iter().zip(&mut drank) {
                *had_water |= matches!(a.activity, Activity::Drinking { .. });
                assert!(
                    a.alive && a.starving_ticks == 0 && a.needs.parched_ticks == 0,
                    "unmet basic need for {} at tick {} under v{}",
                    a.id,
                    w.tick(),
                    policy.version
                );
                assert!(
                    a.activity.is_asleep() || u64::from(a.activity_ticks) < 10 * TICKS_PER_HOUR,
                    "stalled {} at tick {} under v{}",
                    a.id,
                    w.tick(),
                    policy.version
                );
            }
        }
        assert!(drank.into_iter().all(|seen| seen));
        assert!(w.agents.iter().take(6).all(|a| a.last_meal.is_some()));
    }
}
