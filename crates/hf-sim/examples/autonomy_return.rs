//! Counterfactual audit of naturally occurring decisions. At an idle evening
//! decision with personal hearth evidence, fork a single tick without that
//! person's hearth records. Never feed a fork back into the observed world.
use anyhow::{ensure, Result};
use hf_sim::{
    culture::CustomKind::HearthNight,
    digest::digest,
    mind::Activity,
    policy::DecisionPolicy,
    systems::culture::HEARTH_HOURS,
    time::{Calendar, TICKS_PER_DAY},
    traditions,
    why::Cycle,
    world::gen::GenParams,
    World,
};
use serde_json::{json, Value};

fn hearth(c: &Cycle) -> Option<f32> {
    c.options
        .iter()
        .find(|o| o.cycle == "hearth" && o.rejected.is_none())
        .map(|o| o.score)
}

fn describe(c: &Cycle) -> Value {
    json!({"choice":c.chosen,"hearth":hearth(c),"score":c.options.iter().find(|o|o.chosen).map(|o|o.score)})
}

fn probe(w: &World, i: usize) -> Result<Option<(Value, bool)>> {
    let a = &w.agents[i];
    let mut actual = w.clone();
    actual.trace_why(Some(a.id));
    actual.step();
    let Some(choice) = actual.why.as_ref().and_then(|t| t.latest()) else {
        return Ok(None);
    };
    let Some(score) = hearth(choice) else {
        return Ok(None);
    };
    let mut other = w.clone();
    // Use the named save representation so this experiment adds no mutation
    // API or policy toggle to the game. Preserve all unrelated experiences.
    let mut edited = serde_json::to_value(&a.experience)?;
    let entries = edited["gatherings"].as_array_mut().unwrap();
    entries.retain(|v| {
        !(v["community"] == json!(a.community)
            && matches!(v["role"].as_str(), Some("Told" | "Listened")))
    });
    if entries.is_empty() {
        edited.as_object_mut().unwrap().remove("gatherings");
    }
    other.agents[i].experience = serde_json::from_value(edited.clone())?;
    ensure!(edited == serde_json::to_value(&other.agents[i].experience)?);
    ensure!(
        traditions::evidence(&other.agents[i], &HearthNight, w.tick())
            .next()
            .is_none()
    );
    other.trace_why(Some(a.id));
    other.step();
    let Some(alternative) = other.why.as_ref().and_then(|t| t.latest()) else {
        return Ok(None);
    };
    let Some(counter) = hearth(alternative) else {
        return Ok(None);
    };
    let changed = choice.chosen != alternative.chosen
        && [choice, alternative]
            .iter()
            .any(|c| c.options.iter().any(|o| o.cycle == "hearth" && o.chosen));
    let row = if changed {
        json!({"tick":choice.tick,"person":a.id,"name":a.name,
            "with_memory":describe(choice),"without_memory":describe(alternative),
            "pull":traditions::influence(w,a,&HearthNight),
            "encounters":traditions::evidence(a,&HearthNight,w.tick()).collect::<Vec<_>>()})
    } else {
        Value::Null
    };
    Ok(Some((row, score != counter)))
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let seed = args.next().expect("seed").parse()?;
    let days: u64 = args.next().expect("days").parse()?;
    let mut w = World::generate(seed, GenParams::small());
    w.found_party(12);
    w.policy = DecisionPolicy::enhanced();
    let mut compared = 0;
    let mut moved = 0;
    let mut changed = 0;
    let mut examples = Vec::new();
    for _ in 0..days.checked_mul(TICKS_PER_DAY).expect("too many days") {
        if HEARTH_HOURS.contains(&Calendar::from_tick(w.tick() + 1).hour) {
            for (i, a) in w.agents.iter().enumerate() {
                if a.alive
                    && matches!(a.activity, Activity::Idle)
                    && traditions::evidence(a, &HearthNight, w.tick())
                        .next()
                        .is_some()
                {
                    if let Some((row, delta)) = probe(&w, i)? {
                        compared += 1;
                        moved += usize::from(delta);
                        if !row.is_null() {
                            changed += 1;
                            if examples.len() < 8 {
                                examples.push(row);
                            }
                        }
                    }
                }
            }
        }
        w.step();
    }
    println!(
        "{}",
        json!({"seed":seed,"days":days,"comparisons":compared,"changed_score":moved,
        "changed_choice":changed,"examples":examples,"digest":digest(&w)})
    );
    Ok(())
}
