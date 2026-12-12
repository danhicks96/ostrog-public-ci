//! The census behind OST-545 (a run of good days inspires a skilled maker): over opening runs,
//! how often someone becomes `Inspired`, per 100 person-days. Read-only: it only looks at the
//! world, it changes nothing (not a sim change).
//!
//! Run: cargo run --release -p hf-sim --example inspired_census [days] [seeds, e.g. 1,2,3,4]
//!
//! `Inspired` is a thought with no event of its own, so each hour the census looks at every
//! living person and counts the hours where they hold it and did not at the last look. The
//! thought lasts a day and the run of good days starts again once it is given. The rule gives it
//! at 05:00:13 and the first look after is at 06:00, so a grant lost in between (a death, say) is
//! not counted: the rate is a lower bound. Person-days are counted at each midnight: every living person (`person_days`)
//! and those of age (`adult_days`), the only ones the rule considers. `skilled_days` are adult
//! days at making or building level 8 or more (`moods::INSPIRED_SKILL`).
//!
//! One line per seed: transitions, the people they came to, person-days and the rates.
use hf_sim::agents::Species;
use hf_sim::ids::AgentId;
use hf_sim::mind::{Skill, ThoughtKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;
use std::collections::BTreeSet;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(600);
    let seeds: Vec<u64> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![1, 2, 3, 4]);
    for seed in seeds {
        let mut w = World::opening_world(seed);
        let mut held: BTreeSet<AgentId> = BTreeSet::new();
        let mut people: BTreeSet<AgentId> = BTreeSet::new();
        let (mut inspired, mut person_days, mut adult_days, mut skilled_days) =
            (0u64, 0u64, 0u64, 0u64);
        for _ in 0..days * TICKS_PER_DAY {
            w.step();
            let tick = w.meta.tick;
            if tick.is_multiple_of(TICKS_PER_HOUR) {
                let mut now: BTreeSet<AgentId> = BTreeSet::new();
                for a in w
                    .agents
                    .iter()
                    .filter(|a| a.alive && a.species == Species::Person)
                {
                    if a.thoughts.has(ThoughtKind::Inspired) {
                        now.insert(a.id);
                        if !held.contains(&a.id) {
                            inspired += 1;
                            people.insert(a.id);
                        }
                    }
                }
                held = now;
            }
            if tick.is_multiple_of(TICKS_PER_DAY) {
                for a in w
                    .agents
                    .iter()
                    .filter(|a| a.alive && a.species == Species::Person)
                {
                    person_days += 1;
                    if a.of_age(tick) {
                        adult_days += 1;
                        let skill = a
                            .skills
                            .level(Skill::Crafting)
                            .max(a.skills.level(Skill::Construction));
                        if skill >= hf_sim::systems::moods::INSPIRED_SKILL {
                            skilled_days += 1;
                        }
                    }
                }
            }
        }
        let per100 = |d: u64| {
            if d == 0 {
                0.0
            } else {
                inspired as f64 * 100.0 / d as f64
            }
        };
        println!(
            "seed {seed} days {days} inspired {inspired} people {} person_days {person_days} adult_days {adult_days} skilled_days {skilled_days} per_100_person_days {:.3} per_100_adult_days {:.3} per_100_skilled_days {:.3} digest {}",
            people.len(),
            per100(person_days),
            per100(adult_days),
            per100(skilled_days),
            hf_sim::digest::digest(&w)
        );
    }
}
