//! Inspect how a practice spread in one small founding party. The final digest
//! must match the corresponding paired arm even though the observer differs.
use hf_sim::digest::digest;
use hf_sim::events::EventKind as E;
use hf_sim::policy::DecisionPolicy;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn main() {
    let mut args = std::env::args().skip(1);
    let seed = args.next().expect("seed").parse().expect("numeric seed");
    let ticks: u64 = args.next().expect("ticks").parse().expect("numeric ticks");
    let policy = match args.next().as_deref() {
        Some("baseline") => DecisionPolicy::baseline(),
        Some("enhanced") => DecisionPolicy::enhanced(),
        Some("previous") => DecisionPolicy::previous(),
        Some("v3") => DecisionPolicy::v3(),
        Some("v4") => DecisionPolicy::v4(),
        _ => panic!("usage: autonomy_story SEED TICKS baseline|previous|v3|v4|enhanced"),
    };
    let mut world = World::generate(seed, GenParams::small());
    world.found_party(12);
    world.policy = policy;
    for _ in 0..ticks {
        world.step();
        for event in &world.last_events {
            match &event.kind {
                E::Chose { what, .. }
                    if !what.contains("proposed")
                        && !what.contains("introduced")
                        && !what.contains("apologised") =>
                {
                    continue
                }
                E::AimTaken { .. }
                | E::Taught { .. }
                | E::LearnedByWatching { .. }
                | E::Chose { .. }
                | E::Crafted { .. }
                | E::Built { .. }
                | E::RoleTaken { .. }
                | E::CustomFormed { .. }
                | E::Died { .. } => {}
                _ => continue,
            }
            println!(
                "{} #{} {:?} {:?}",
                event.tick, event.id.0, event.at, event.kind
            );
        }
    }
    for a in world
        .agents
        .iter()
        .filter(|a| a.species == hf_sim::agents::Species::Person)
    {
        println!("#{} {}", a.id.0, a.name);
    }
    println!("digest {}", digest(&world));
}
