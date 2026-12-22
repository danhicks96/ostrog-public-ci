//! #984 • Can relief alone cross the high-mood threshold?
//! Pinned main 6f5a3e21902e676174a1ea53ba4458b88644d93e. A staged response on
//! snapshots, not a causal estimate of the 600-day change. Never advance a treated copy.
//!
//! cargo build --locked -p hf-sim
//! rustc --edition=2021 -O evidence/i984/fire_relief.rs -L dependency=target/debug/deps --extern hf_sim=target/debug/libhf_sim.rlib -o /tmp/fire_relief
//! RAYON_NUM_THREADS=1 /tmp/fire_relief 4
//!
//! For seed 4 expect 2,076 person-hours, zero naturally high, six crossings
//! of 0.90 (one person, six hours), one of 0.995. Seeds 1–3 had no crossings.
use hf_sim::{
    agents::{Agent, Species},
    engine::Engine,
    events::{EventKind, Severity},
    mind::ThoughtKind::{Relieved, SawFire},
    setup::WorldSetup,
    systems::{feel, needs::mood_terms},
    time::TICKS_PER_HOUR,
    view::alive::AliveTally,
    World,
};

fn member(a: &Agent) -> bool {
    a.alive && a.species == Species::Person && a.community.is_some()
}
fn mood(a: &Agent, t: u64) -> f32 {
    mood_terms(a, t).iter().sum::<f32>().clamp(-1.0, 1.0)
}

fn fire_out(w: &mut World) {
    let at = w.meta.founding_site;
    let id = w.events.push(
        w.tick(),
        Some(at),
        Severity::Major,
        EventKind::FireOut { at, burned: 4 },
    );
    let event = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![event];
    feel::observe(w);
}

fn main() {
    let seed: u64 = std::env::args().nth(1).expect("seed 1..4").parse().unwrap();
    assert!((1..=4).contains(&seed));
    let mut setup = WorldSetup::new(seed);
    setup.engine = Engine::Steady;
    let mut world = World::from_setup(&setup);
    let mut actual = AliveTally::default();
    let (mut total, mut clear_high, mut treated_high, mut crossed, mut clamp_crossed) =
        (0, 0, 0, 0, 0);
    for hour in 1..=240 {
        world.run(TICKS_PER_HOUR);
        let tick = world.tick();
        actual.observe_hour(&world);
        let mut unexposed = world.clone();
        for a in &mut unexposed.agents {
            a.thoughts.drop_kind(SawFire);
            a.thoughts.drop_kind(Relieved);
        }
        let mut exposed = unexposed.clone();
        for a in &mut exposed.agents {
            if member(a) {
                a.thoughts.add(SawFire, tick, None);
            }
        }
        fire_out(&mut unexposed);
        fire_out(&mut exposed);
        for (a, other) in exposed.agents.iter().zip(&unexposed.agents) {
            if !member(a) {
                continue;
            }
            assert_eq!(a.id, other.id);
            assert!(a.thoughts.has(Relieved) && !a.thoughts.has(SawFire));
            assert!(!other.thoughts.has(Relieved));
            let mut clear = a.clone();
            clear.thoughts.drop_kind(Relieved);
            let without = mood(&clear, tick);
            let with = mood(a, tick);
            assert!(
                (without - mood(other, tick)).abs() < 1e-5,
                "other effects in control"
            );
            total += 1;
            clear_high += usize::from(without >= 0.90);
            treated_high += usize::from(with >= 0.90);
            clamp_crossed += usize::from(without < 0.995 && with >= 0.995);
            if without < 0.90 && with >= 0.90 {
                crossed += 1;
                println!(
                    "hour={hour} person={} cleared={without:.6} relieved={with:.6}",
                    a.id.0
                );
            }
        }
    }
    assert_eq!(total, actual.mood_samples());
    let actual_high = actual.report().get("mood_hi").unwrap();
    println!("seed={seed} hours={total} natural_share={actual_high:.6} clear_high={clear_high} treated_high={treated_high} crossed={crossed} clamp_crossed={clamp_crossed}");
}
