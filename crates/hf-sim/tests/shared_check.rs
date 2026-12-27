//! Isolated process because the flight recorder is process-wide.
use hf_sim::{
    check::{check, Mode, Modifier, SCALE},
    debuglog, digest, rng,
    world::gen::GenParams,
    World,
};
use rand::Rng;
use serde_json::Value;

fn run(seed: u64, wrapped: bool) -> String {
    let mut w = World::generate(seed, GenParams::small());
    let id = w.found_party(1)[0];
    let mut direct = rng::stream(seed, &[rng::purpose::ANIMALS, id.0.into()]);
    let mut stream = direct.clone();
    for _ in 0..16 {
        if wrapped {
            for p in [0., 0.371, 1.] {
                let a = direct.gen::<f32>();
                let b = direct.gen::<f64>();
                let c = direct.gen_bool(p);
                let x = check(
                    &w,
                    "test.float",
                    Some(id),
                    &mut stream,
                    Mode::Float32(p as f32),
                );
                let y = check(&w, "test.double", Some(id), &mut stream, Mode::Float64(p));
                let z = check(&w, "test.bool", Some(id), &mut stream, Mode::Bool(p));
                assert_eq!((x.passed, y.passed, z.passed), (a < p as f32, b < p, c));
                assert_eq!(x.margin, f64::from(p as f32) - f64::from(a));
                assert_eq!(y.margin, p - b);
                assert_eq!(direct.gen::<u64>(), stream.gen::<u64>());
            }
            let roll = direct.gen_range(1..=SCALE);
            let act = check(
                &w,
                "test.act",
                Some(id),
                &mut stream,
                Mode::Points {
                    difficulty: 10,
                    modifiers: &[
                        Modifier {
                            reason: "skill",
                            points: 3,
                        },
                        Modifier {
                            reason: "dark",
                            points: -2,
                        },
                    ],
                },
            );
            assert_eq!(act.margin, f64::from(roll + 1 - 10));
            assert_eq!(act.passed, roll + 1 >= 10);
            assert_eq!(direct.gen::<u64>(), stream.gen::<u64>());
        }
        w.step();
    }
    digest::digest(&w)
}

#[test]
fn same_stream_and_world_with_and_without_recording() {
    let tmp = tempfile::tempdir().unwrap();
    for seed in 1..=8 {
        assert!(!debuglog::enabled());
        let control = run(seed, false);
        assert_eq!(run(seed, true), control);
        let dir = tmp.path().join(seed.to_string());
        debuglog::configure_recorder(dir.clone(), vec![]).unwrap();
        let recorded = run(seed, true);
        debuglog::disable();
        assert_eq!(recorded, control);
        let raw = std::fs::read_to_string(dir.join("trace-0000000000.jsonl")).unwrap();
        let rows: Vec<Value> = raw
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .filter(|v: &Value| {
                v["t"] == "check" && v["site"].as_str().is_some_and(|s| s.starts_with("test."))
            })
            .collect();
        assert_eq!(rows.len(), 160);
        for batch in rows.chunks_exact(10) {
            assert!(batch[2]["raw_u64"].is_u64());
            assert!(batch[5]["raw_u64"].is_u64());
            assert!(batch[8]["raw_u64"].is_null());
            assert!(batch[8]["roll"].is_null());
            let r = &batch[9];
            assert_eq!(r["site"], "test.act");
            assert!(r["agent"].is_u64());
            assert_eq!(r["difficulty"], 10.0);
            assert_eq!(r["modifiers"][0]["reason"], "skill");
            assert_eq!(r["modifiers"][1]["points"], -2);
            let margin = r["roll"].as_f64().unwrap() - 9.0;
            assert_eq!(r["margin"], margin);
            assert_eq!(r["passed"], margin >= 0.0);
        }
        println!("seed {seed} {control}");
    }
}
