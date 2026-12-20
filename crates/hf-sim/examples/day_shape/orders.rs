//! An observation is one living adult in a community at a daylight hour.
//! Report Idle and Loitering separately. An order's age is its age when
//! sampled, so repeatedly observed orders contribute more than once.
use hf_sim::{
    agents::Species,
    ids::CommunityId,
    mind::Activity,
    systems::decide,
    time::{Calendar, TICKS_PER_HOUR},
    work::{planner, ResKey},
    World,
};
use std::collections::BTreeMap;

#[derive(Default)]
struct Orders {
    open: u64,
    takeable: u64,
    excluded: [u64; 4],
    age_ticks: u64,
    oldest: u64,
}

impl Orders {
    fn count(&mut self, excluded: Option<usize>, age: u64) {
        self.open += 1;
        if let Some(reason) = excluded {
            self.excluded[reason] += 1;
        } else {
            self.takeable += 1;
        }
        self.age_ticks += age;
        self.oldest = self.oldest.max(age);
    }
}

#[derive(Default)]
struct Samples {
    hours: u64,
    totals: Orders,
    kinds: BTreeMap<String, Orders>,
}

#[derive(Default)]
pub struct Census {
    all: Samples,
    groups: BTreeMap<(CommunityId, &'static str), Samples>,
}

impl Census {
    pub fn observe(&mut self, w: &World) {
        let tick = w.tick();
        if !tick.is_multiple_of(TICKS_PER_HOUR) || Calendar::is_night(tick) {
            return;
        }
        for (i, a) in w.agents.iter().enumerate() {
            let Some(community) = a.community else {
                continue;
            };
            if !a.alive
                || a.species != Species::Person
                || a.is_child(tick)
                || !matches!(a.activity, Activity::Idle | Activity::Loitering { .. })
            {
                continue;
            }
            let group = self
                .groups
                .entry((community, a.activity.name()))
                .or_default();
            group.hours += 1;
            self.all.hours += 1;
            let eligible = decide::takeable(w, i);
            for d in &w.designations {
                if d.done || d.community.is_some_and(|c| c != community) {
                    continue;
                }
                // Exclusive snapshot buckets, in this order. No plan includes
                // unreachable sites, missing or unknown inputs and lost targets.
                // This diagnoses availability, not which gate ran first.
                let excluded = if eligible.contains(&d.id) {
                    None
                } else if !w.reservations.is_free_for(ResKey::Designation(d.id), a.id) {
                    Some(0)
                } else if a.work_cooldowns.get(&d.id.0).is_some_and(|t| *t > tick) {
                    Some(1)
                } else {
                    match planner::plan_for(w, a.id, d) {
                        None => Some(2),
                        Some(p) if p.keys.iter().any(|&k| !w.reservations.is_free_for(k, a.id)) => {
                            Some(0)
                        }
                        Some(_) => Some(3),
                    }
                };
                let age = tick.saturating_sub(d.created);
                for sample in [&mut self.all, &mut *group] {
                    sample.totals.count(excluded, age);
                    sample
                        .kinds
                        .entry(d.label())
                        .or_default()
                        .count(excluded, age);
                }
            }
        }
    }

    pub fn print(&self) {
        println!("group\tactivity\tkind\tadult_hours\topen\ttakeable\treserved\tcooldown\tno_plan\tother_filter\tmean_sampled_age_hours\toldest_hours");
        self.all.print("all", "all");
        for ((community, activity), sample) in &self.groups {
            sample.print(&community.0.to_string(), activity);
        }
    }
}

impl Samples {
    fn print(&self, group: &str, activity: &str) {
        let report = |label: &str, x: &Orders| {
            let (mean, max) = if x.open == 0 {
                ("-".to_owned(), "-".to_owned())
            } else {
                let hours = TICKS_PER_HOUR as f64;
                (
                    format!("{:.2}", x.age_ticks as f64 / x.open as f64 / hours),
                    format!("{:.2}", x.oldest as f64 / hours),
                )
            };
            let [reserved, cooldown, no_plan, other] = x.excluded;
            println!(
                "{group}\t{activity}\t{label}\t{}\t{}\t{}\t{reserved}\t{cooldown}\t{no_plan}\t{other}\t{mean}\t{max}",
                self.hours, x.open, x.takeable
            );
        };
        report("all", &self.totals);
        for (label, counts) in &self.kinds {
            report(label, counts);
        }
    }
}
