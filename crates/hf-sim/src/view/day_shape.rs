//! The day's shape (#926): what the hours spent `loitering` and `working` actually were, by
//! hour of day. `Activity::name()` alone cannot say whether a loitering hour is the hearth
//! evening, the end of a purposeful walk, or a failed attempt at something else; the goal that
//! was last chosen for a person is read alongside it.
//!
//! Read-only (D7): no rng, no wall clock, no map with an unstable order, and nothing here
//! changes what anyone does, so no digest moves. Fed by a caller (the `day_shape` example, or a
//! test): `observe_decision` whenever a goal is chosen (`debuglog::decision`'s `chose`, read
//! from the agent id and the choice as a string), `observe_tick` once a tick for every agent
//! whose hour should be counted.
//!
//! What a failure costs (#436): `observe_failure` whenever a start or a walk fails (a debug log
//! `abandoned` row or a `PlanFailed` event, by its reason). Every blocked, waiting, loitering or idle tick that
//! person spends before their next decision or their next other activity is counted against that
//! reason, apart from the hour-of-day rows.

use std::collections::BTreeMap;

use crate::agents::Species;
use crate::ids::AgentId;
use crate::mind::Activity;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

/// What the run has shown so far, by hour of day (0-23): see the module doc.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayShape {
    /// The latest goal chosen for a person (`observe_decision`'s `chose`), read into the label
    /// for their next `Loitering` or `Working` hour. Not cleared between hours: a person's goal
    /// stays "theirs" until a later decision replaces it.
    last_chosen: BTreeMap<AgentId, String>,
    /// The reason of a person's latest failed start or walk, held while they are blocked,
    /// waiting for work, loitering or idle. A decision or another activity clears it.
    failed: BTreeMap<AgentId, String>,
    /// Hours after a failure, by reason and activity name.
    after_failure: BTreeMap<(String, &'static str), f64>,
    /// Per hour of day: hours (ticks over `TICKS_PER_HOUR`) seen under each label.
    hours: [BTreeMap<String, f64>; 24],
}

impl DayShape {
    pub fn new() -> Self {
        Self::default()
    }

    /// A goal was chosen for `agent` (#926): read it as `chose`'s `Debug` string, or whatever
    /// label the caller passes; kept until the next call for the same agent.
    pub fn observe_decision(&mut self, agent: AgentId, chose: &str) {
        self.last_chosen.insert(agent, chose.to_string());
        self.failed.remove(&agent);
    }

    /// A start or a walk failed for `agent` (#436), for `reason`: the blocked, waiting, loitering and idle ticks
    /// that follow, until the next decision or other activity, are counted against it.
    pub fn observe_failure(&mut self, agent: AgentId, reason: &str) {
        self.failed.insert(agent, reason.to_string());
    }

    /// Sample this tick: every living person who belongs to a community is counted under the
    /// hour of day their tick falls in (`tick % TICKS_PER_DAY / TICKS_PER_HOUR`), by a label that
    /// is their activity's name, except for `Loitering` and `Working`, which are
    /// `"{activity}:{goal}"` with the goal last chosen for them (`"{activity}:unknown"` if none
    /// was).
    pub fn observe_tick(&mut self, w: &World) {
        let hour = ((w.meta.tick % TICKS_PER_DAY) / TICKS_PER_HOUR) as usize;
        for a in w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person && a.community.is_some())
        {
            let name = a.activity.name();
            let label = match a.activity {
                Activity::Loitering { .. } | Activity::Working { .. } => {
                    let goal = self
                        .last_chosen
                        .get(&a.id)
                        .map(String::as_str)
                        .unwrap_or("unknown");
                    format!("{name}:{goal}")
                }
                _ => name.to_string(),
            };
            *self.hours[hour].entry(label).or_default() += 1.0 / TICKS_PER_HOUR as f64;
            if let Some(reason) = self.failed.get(&a.id) {
                // A social wait can also be called "waiting". Attribute only a failed start.
                let paused = match a.activity {
                    Activity::Loitering { .. } | Activity::Idle => true,
                    Activity::Staying {
                        why: crate::mind::Stay::NoWayThrough,
                        ..
                    } => true,
                    Activity::Staying {
                        why: crate::mind::Stay::Waiting,
                        ..
                    } => {
                        matches!(reason.as_str(), "work busy" | "work not planned")
                    }
                    _ => false,
                };
                if paused {
                    *self
                        .after_failure
                        .entry((reason.clone(), name))
                        .or_default() += 1.0 / TICKS_PER_HOUR as f64;
                } else {
                    self.failed.remove(&a.id);
                }
            }
        }
    }

    /// The 24 rows, one per hour of day, each the hours seen under every label that hour.
    pub fn report(&self) -> DayShapeReport {
        DayShapeReport {
            hours: self
                .hours
                .iter()
                .map(|m| m.iter().map(|(k, v)| (k.clone(), *v)).collect())
                .collect(),
            after_failure: self
                .after_failure
                .iter()
                .map(|((reason, activity), h)| (reason.clone(), activity.to_string(), *h))
                .collect(),
        }
    }
}

/// `DayShape::report()`'s result: 24 rows, each a label's hours for that hour of day.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DayShapeReport {
    pub hours: Vec<Vec<(String, f64)>>,
    /// Hours blocked, waiting for work, loitering or idle after a failure (#436): (reason, activity name, hours).
    pub after_failure: Vec<(String, String, f64)>,
}

impl DayShapeReport {
    /// The hours seen under `label` at `hour`; 0.0 if that hour never saw it.
    pub fn get(&self, hour: usize, label: &str) -> f64 {
        self.hours[hour]
            .iter()
            .find(|(k, _)| k == label)
            .map(|(_, v)| *v)
            .unwrap_or(0.0)
    }

    /// The hours seen at `hour` under every label, pooled.
    pub fn total(&self, hour: usize) -> f64 {
        self.hours[hour].iter().map(|(_, v)| v).sum()
    }

    /// The hours seen under `activity` (its name, or the prefix of its `"{activity}:{goal}"`
    /// label) over the whole day.
    pub fn all_day(&self, activity: &str) -> f64 {
        self.hours
            .iter()
            .flatten()
            .filter(|(k, _)| k.split(':').next() == Some(activity))
            .map(|(_, v)| v)
            .sum()
    }

    /// The hours spent as `activity` after a failure for `reason`; 0.0 if none were.
    pub fn after_failure(&self, reason: &str, activity: &str) -> f64 {
        self.after_failure
            .iter()
            .find(|(r, a, _)| r == reason && a == activity)
            .map(|(_, _, h)| *h)
            .unwrap_or(0.0)
    }
}
