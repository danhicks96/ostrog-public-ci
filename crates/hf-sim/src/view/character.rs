//! OST-230: a census of how far people's characters have changed (read-only). Reads each living
//! person's record of lasting changes (`mind::core_shift`): the largest drift on any axis, how
//! many have moved by at least a given amount, and what caused the changes.

use std::collections::BTreeMap;

use crate::agents::Species;
use crate::mind::core_shift::Cause;
use crate::world_state::World;

/// The drift that counts as a person having changed (OST-229's target line).
pub const MOVED: f32 = 0.1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CharacterCensus {
    /// Living people counted.
    pub people: usize,
    /// How many have an axis moved by `MOVED` or more.
    pub moved: usize,
    /// How many have any recorded change at all.
    pub changed: usize,
    /// The largest drift on any axis of anyone.
    pub max: f32,
    /// Records kept, by cause.
    pub causes: BTreeMap<String, usize>,
    /// People with a drift on each axis (any amount), by axis name.
    pub axes: BTreeMap<String, usize>,
}

impl CharacterCensus {
    /// Share of people who have moved by `MOVED` or more, in percent.
    pub fn moved_percent(&self) -> f32 {
        100.0 * self.moved as f32 / self.people.max(1) as f32
    }

    /// One line, for a table of years.
    pub fn line(&self) -> String {
        format!(
            "people {}, changed {}, moved >= {:.1}: {} ({:.0}%), max {:.2}, causes {:?}, axes {:?}",
            self.people,
            self.changed,
            MOVED,
            self.moved,
            self.moved_percent(),
            self.max,
            self.causes,
            self.axes
        )
    }
}

fn cause_name(c: Cause) -> &'static str {
    match c {
        Cause::Grief => "grief",
        Cause::Attacked => "attacked",
        Cause::Fright => "fright",
        Cause::Captivity => "captivity",
    }
}

pub fn census(w: &World) -> CharacterCensus {
    let mut c = CharacterCensus::default();
    for a in w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Person)
    {
        c.people += 1;
        let mut latest: BTreeMap<String, f32> = BTreeMap::new();
        for s in &a.core_shifts {
            *c.causes.entry(cause_name(s.why).to_string()).or_default() += 1;
            latest.insert(format!("{:?}", s.axis).to_lowercase(), s.total);
        }
        if !a.core_shifts.is_empty() {
            c.changed += 1;
        }
        let top = latest.values().fold(0.0f32, |m, t| m.max(t.abs()));
        for (axis, t) in &latest {
            if t.abs() >= 0.001 {
                *c.axes.entry(axis.clone()).or_default() += 1;
            }
        }
        if top >= MOVED {
            c.moved += 1;
        }
        c.max = c.max.max(top);
    }
    c
}
