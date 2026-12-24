//! OST-256. Compare complete calendar days in the same territory, starting at the first
//! midnight after setup. Count events throughout each day and sample the people on the
//! hour. A raid just before midnight still marks that whole day, only once.
//!
//! cargo run --release -p hf-sim --example fear_census -- [days [first_seed [last_seed]]]
//!
//! Threat means a Raided, Besieged, Attacked or FireStarted row. Also show the narrower
//! raid or siege comparison for OST-255. These are days with events, not a measure of
//! who heard them or how long a siege lasted.

use hf_sim::events::EventKind;
use hf_sim::families::present;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;

#[derive(Default)]
pub struct Hours {
    pub present: u64,
    pub awake: u64,
    pub distance: u64,
    pub wandering: u64,
    pub alone: u64,
}

impl Hours {
    /// Sample residents of every age against their own current home. Anyone else
    /// physically present, even asleep, can be company. Animals and absent travellers
    /// cannot. TilePos::dist includes the cost of changing levels.
    pub fn sample(&mut self, w: &World) {
        let people: Vec<_> = w.agents.iter().filter(|a| present(a)).collect();
        for a in &people {
            let Some(c) = w
                .communities
                .iter()
                .find(|c| Some(c.id) == a.community && !c.dissolved)
            else {
                continue;
            };
            self.present += 1;
            if a.activity.is_asleep() {
                continue;
            }
            self.awake += 1;
            self.distance += a.pos.dist(c.home) as u64;
            self.wandering += u64::from(matches!(a.activity, Activity::Wandering { .. }));
            if !people
                .iter()
                .any(|b| b.id != a.id && a.pos.dist(b.pos) <= 6)
            {
                self.alone += 1;
            }
        }
    }
}

#[derive(Default)]
pub struct Day {
    pub hours: Hours,
    pub raid_or_siege: bool,
    pub threat: bool,
}

impl Day {
    pub fn note(&mut self, event: &EventKind) {
        match event {
            EventKind::Raided { .. } | EventKind::Besieged { .. } => {
                self.raid_or_siege = true;
                self.threat = true;
            }
            EventKind::Attacked { .. } | EventKind::FireStarted { .. } => self.threat = true,
            _ => {}
        }
    }
}

pub fn run(w: &mut World, days: u64) -> Vec<Day> {
    // step increments the clock before events occur. Stop just before 00:00.
    let next = w.tick() + 1;
    w.run(next.next_multiple_of(TICKS_PER_DAY) - next);
    (0..days)
        .map(|_| {
            let mut day = Day::default();
            for _ in 0..TICKS_PER_DAY {
                w.step();
                for row in &w.last_events {
                    day.note(&row.kind);
                }
                if w.tick().is_multiple_of(TICKS_PER_HOUR) {
                    day.hours.sample(w);
                }
            }
            day
        })
        .collect()
}

// Pool hours, so a nearly empty settlement has proportionate weight. Keep the
// original all-hours wandering share as well as the waking share.
#[cfg(not(test))]
fn report<'a>(seed: u64, group: &str, days: impl Iterator<Item = &'a Day>) {
    let mut count = 0;
    let mut sum = Hours::default();
    for d in days {
        count += 1;
        sum.present += d.hours.present;
        sum.awake += d.hours.awake;
        sum.distance += d.hours.distance;
        sum.wandering += d.hours.wandering;
        sum.alone += d.hours.alone;
    }
    let mean = |value: u64, total: u64| {
        if total == 0 {
            "NA".to_string()
        } else {
            format!("{:.6}", value as f64 / total as f64)
        }
    };
    println!(
        "{seed},{group},{count},{},{},{},{},{},{}",
        sum.present,
        sum.awake,
        mean(sum.distance, sum.awake),
        mean(sum.wandering, sum.present),
        mean(sum.wandering, sum.awake),
        mean(sum.alone, sum.awake)
    );
}

#[cfg(not(test))]
fn main() {
    let mut args = std::env::args()
        .skip(1)
        .map(|s| s.parse::<u64>().expect("expected a nonnegative integer"));
    let days = args.next().unwrap_or(300);
    let from = args.next();
    let to = args.next().or(from).unwrap_or(8);
    let from = from.unwrap_or(1);
    assert!(
        days > 0 && from <= to && args.next().is_none(),
        "expected days [first_seed [last_seed]]"
    );
    println!("seed,group,days,present_hours,awake_hours,mean_distance_awake,wander_all,wander_awake,alone_awake");
    for seed in from..=to {
        let mut w = World::from_setup(&hf_sim::setup::WorldSetup::new(seed));
        let rows = run(&mut w, days);
        report(seed, "threat", rows.iter().filter(|d| d.threat));
        report(seed, "calm", rows.iter().filter(|d| !d.threat));
        report(
            seed,
            "raid_or_siege",
            rows.iter().filter(|d| d.raid_or_siege),
        );
        report(
            seed,
            "no_raid_or_siege",
            rows.iter().filter(|d| !d.raid_or_siege),
        );
    }
}
