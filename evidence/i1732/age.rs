//! #1732 • Matching artificial game states on main 6f5a3e21902e676174a1ea53ba4458b88644d93e.
//! cargo build --locked -p hf-sim
//! rustc --edition=2021 -O evidence/i1732/age.rs -L dependency=target/debug/deps --extern hf_sim=target/debug/libhf_sim.rlib -o /tmp/age
//! RAYON_NUM_THREADS=1 /tmp/age
use hf_sim::{
    agents::Species,
    body::{Part, WoundKind},
    ids::TilePos,
    rng,
    systems::{combat, health},
    time::{TICKS_PER_HOUR, TICKS_PER_YEAR},
    world::gen::GenParams,
    World,
};

fn cut(w: &mut World, i: usize, value: f32) {
    health::wound(
        w,
        i,
        Part::TORSO,
        WoundKind::Cut,
        value,
        0.04,
        "fixture",
        None,
    );
}
fn main() {
    let mut w = World::generate(4207, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_YEAR * 20;
    w.rebuild_caches();
    let kinds = [
        Species::Person,
        Species::Deer,
        Species::Bear,
        Species::Wolf,
        Species::Rats,
    ];
    for (i, kind) in kinds.into_iter().enumerate() {
        let id = w.spawn_agent(kind, TilePos::new(30 + i as i32, 30, 2));
        assert_eq!(id, w.agents[i].id);
        cut(&mut w, i, if i == 2 { 0.45 } else { 0.25 });
    }
    cut(&mut w, 2, 0.45);
    let initial = w.clone();
    let start = w.tick();
    for h in 0..(2 * TICKS_PER_YEAR / TICKS_PER_HOUR) {
        w.meta.tick = start + h * TICKS_PER_HOUR + 600;
        for a in &mut w.agents {
            a.needs.hunger = 1.;
        }
        health::step(&mut w);
        w.events.drain();
    }
    w.meta.tick = start + 2 * TICKS_PER_YEAR;
    for (i, kind) in kinds.into_iter().enumerate() {
        let before = combat::battered(&initial, i);
        let after = combat::battered(&w, i);
        println!(
            "{kind:?} before={before:.4} after={after:.4} nerve={:.4} blood={:.4} alive={}",
            combat::nerve(&w, i),
            w.agents[i].body.blood,
            w.agents[i].alive
        );
        assert!(before > 0. && w.agents[i].alive);
        if i == 0 || i == 4 {
            assert_eq!(after, 0.);
        } else {
            assert_eq!(after, before);
            let wound = &w.agents[i].body.wounds[0];
            assert_eq!(wound.since, start);
            assert_eq!(wound.bleeding, initial.agents[i].body.wounds[0].bleeding);
            assert_eq!(w.agents[i].body.blood, initial.agents[i].body.blood);
        }
    }
    // Keep the final world and random stream fixed. Change only the old deer's
    // wound timestamp, or remove the record as a resolved-injury contrast.
    let mut fresh = w.clone();
    fresh.agents[1].body.wounds[0].since = w.tick();
    let mut resolved = w.clone();
    resolved.agents[1].body.wounds.clear();
    assert_eq!(combat::battered(&w, 1), combat::battered(&fresh, 1));
    assert_eq!(combat::battered(&resolved, 1), 0.);
    // Fixed stream chosen from a landed torso blow on the cleared control.
    let mut elsewhere = w.clone();
    elsewhere.agents[1].body.wounds[0].part = Part::HEAD;
    let hit = |state: &World| {
        let mut arm = state.clone();
        let mut r = rng::stream(4207, &[1732, 14]);
        assert!(combat::blow(&mut arm, 0, 1, &mut r, "test"));
        let last = arm.agents[1].body.wounds.last().unwrap();
        assert_eq!(last.part, Part::TORSO);
        last.severity
    };
    let (old, new, other, clear) = (hit(&w), hit(&fresh), hit(&elsewhere), hit(&resolved));
    println!("same-part severity old={old:.6} fresh={new:.6} other={other:.6} cleared={clear:.6}");
    assert_eq!(old, new);
    assert_eq!(other, clear);
    assert!((old - clear - 0.125).abs() < 0.00001);
}
