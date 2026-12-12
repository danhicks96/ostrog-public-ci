//! Replay the first discretionary exploration with and without that one deviation.
//! Both branches run the identical enhanced policy for all subsequent ticks.
use hf_sim::{
    agents::Species, digest::digest, policy::DecisionPolicy, world::gen::GenParams, World,
};
use std::collections::BTreeMap;

fn events(w: &World, counts: &mut BTreeMap<&'static str, usize>) {
    for e in &w.last_events {
        *counts.entry(e.kind_name()).or_default() += 1;
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed = args.next().expect("seed").parse().expect("numeric seed");
    let ticks: u64 = args.next().expect("ticks").parse().expect("numeric ticks");
    let mut original = World::generate(seed, GenParams::small());
    let founders = original.found_party(12);
    original.policy = match args.next().as_deref() {
        Some("previous") => DecisionPolicy::previous(),
        Some("v3") => DecisionPolicy::v3(),
        Some("v4") => DecisionPolicy::v4(),
        None | Some("enhanced") => DecisionPolicy::enhanced(),
        _ => panic!("usage: autonomy_fork SEED TICKS [previous|v3|v4|enhanced]"),
    };
    original.autonomy_metrics.enabled = true;
    let mut scout = original.clone();
    for _ in 0..ticks {
        scout.step();
        if scout.autonomy_metrics.explored > 0 {
            break;
        }
    }
    if scout.autonomy_metrics.explored != 1 {
        println!("No isolated exploration found in the first {ticks} ticks.");
        return;
    }
    original.run(scout.tick() - original.tick() - 1);
    let mut other = original.clone();
    println!(
        "Seed {seed}, tick {}, shared state {}",
        original.tick(),
        digest(&original)
    );
    assert_eq!(digest(&original), digest(&other));
    original.step();
    assert_eq!(digest(&original), digest(&scout));
    other.policy.exploration = false;
    other.step();
    other.policy.exploration = true;
    assert_eq!(original.policy, other.policy);
    let mut changed = 0;
    for (a, b) in original.agents.iter().zip(&other.agents) {
        assert_eq!(a.id, b.id);
        let target = |t: hf_sim::intent::Tactic| t.target;
        let choices = (a.intent.active.map(target), b.intent.active.map(target));
        if choices.0 != choices.1 {
            changed += 1;
            for (branch, target) in [(&original, choices.0), (&other, choices.1)] {
                if let Some(t) = target.filter(|t| t.purpose == hf_sim::intent::Purpose::Work) {
                    if let Some(d) = branch.designations.iter().find(|d| Some(d.id.0) == t.id) {
                        println!("Order {} · {}", d.id.0, d.label());
                    }
                }
            }
            println!(
                "At tick {} {} #{} chose {:?} versus {:?}",
                original.tick(),
                a.name,
                a.id.0,
                choices.0,
                choices.1
            );
        }
    }
    println!("Changed active targets on that tick: {changed}");
    let mut counts = [BTreeMap::new(), BTreeMap::new()];
    loop {
        for (index, branch) in [&original, &other].into_iter().enumerate() {
            events(branch, &mut counts[index]);
            for event in &branch.last_events {
                if matches!(
                    event.kind,
                    hf_sim::events::EventKind::Taught { .. }
                        | hf_sim::events::EventKind::CustomFormed { .. }
                ) {
                    println!(
                        "{} tick {} {:?}",
                        ["Original", "Alternative"][index],
                        event.tick,
                        event.kind
                    );
                }
            }
        }
        if original.tick() == ticks || original.tick().is_multiple_of(hf_sim::time::TICKS_PER_DAY) {
            let mut different = Vec::new();
            let mut present = 0;
            for a in original
                .agents
                .iter()
                .filter(|p| p.species == Species::Person && founders.contains(&p.id) && p.alive)
            {
                if let Some(b) = other.agents.iter().find(|p| p.id == a.id && p.alive) {
                    present += 1;
                    if a.pos != b.pos || a.activity.name() != b.activity.name() {
                        different.push(a.name.as_str())
                    }
                }
            }
            println!("Tick {} · {} of {present} founders present in both differ in location or activity · {}",original.tick(),different.len(),different.join(", "));
        }
        if original.tick() >= ticks {
            break;
        }
        original.step();
        other.step();
    }
    for kind in [
        "built",
        "crafted",
        "foraged",
        "talked",
        "taught",
        "learned_by_watching",
        "role",
        "custom_formed",
    ] {
        println!(
            "{kind} {} / {}",
            counts[0].get(kind).unwrap_or(&0),
            counts[1].get(kind).unwrap_or(&0)
        );
    }
    println!("Original {}", digest(&original));
    println!("Alternative {}", digest(&other));
}
