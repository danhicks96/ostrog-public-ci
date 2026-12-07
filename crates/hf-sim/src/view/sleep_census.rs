//! When people lie down and rise, and how differently they sleep (OST-261). Read-only: it looks
//! at the world and its events and changes nothing.
//!
//! - Wakings and bedtimes come from `EventKind::Slept` rows, given when a sleeper rises: the row's
//!   tick is the waking, and the waking less the hours slept is the bedtime. Only people (not
//!   animals) who belong to a community are counted, as `examples/night_awake.rs` counts them.
//!   Day-folk and nocturnal peoples (`SpeciesDef::nocturnal`) are tallied apart: the nocturnal lie
//!   down at dawn by nature, and mixed in they would read as day-folk going to bed at 08:00.
//! - A waking falls in one of the day's 288 five-minute windows (00:00-00:04, 00:05-00:09, ...);
//!   the busiest window's share of all wakings is the bunching figure.
//! - Bedtimes are tallied by hour of the day, for every sleep and for sleeps of five hours or more
//!   (a night, not a nap).
//! - Each person's sleeping share is the share of their hourly samples (`observe_hour`) in which
//!   they are asleep. The report gives the mean and population s.d. of that share over people
//!   sampled at least `min_hours` hours: day-folk light sleepers (`Trait::LightSleeper`), the
//!   other day-folk, and the nocturnal.

use std::collections::BTreeMap;

use crate::agents::{Agent, Species};
use crate::events::{Event, EventKind};
use crate::ids::AgentId;
use crate::mind::traits::Trait;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world_state::World;

/// Ticks in one five-minute window.
pub const WINDOW_TICKS: u64 = TICKS_PER_HOUR / 12;
/// Five-minute windows in a day.
pub const WINDOWS: usize = (TICKS_PER_DAY / WINDOW_TICKS) as usize;
/// A sleep this long or longer is a night's sleep in `bedtimes_long`.
pub const NIGHT_HOURS: f32 = 5.0;

/// The wakings and bedtimes of one kind of sleeper (day-folk or nocturnal).
#[derive(Clone, Debug)]
struct Rhythm {
    wake_windows: Vec<u32>,
    bedtimes: [u32; 24],
    bedtimes_long: [u32; 24],
}

impl Default for Rhythm {
    fn default() -> Self {
        Rhythm {
            wake_windows: vec![0; WINDOWS],
            bedtimes: [0; 24],
            bedtimes_long: [0; 24],
        }
    }
}

impl Rhythm {
    fn report(&self) -> RhythmReport {
        let wakings: u32 = self.wake_windows.iter().sum();
        // The first of the busiest windows, so a tie reads the earlier one.
        let (busiest, &most) = self
            .wake_windows
            .iter()
            .enumerate()
            .rev()
            .max_by_key(|(_, n)| **n)
            .unwrap_or((0, &0));
        RhythmReport {
            wakings,
            busiest_minute: busiest as u64 * 5,
            busiest_share: if wakings == 0 {
                0.0
            } else {
                f64::from(most) / f64::from(wakings)
            },
            bedtimes: self.bedtimes,
            bedtimes_long: self.bedtimes_long,
        }
    }
}

/// What the census has seen so far.
#[derive(Clone, Debug, Default)]
pub struct SleepCensus {
    day: Rhythm,
    nocturnal: Rhythm,
    /// Per person: (hours sampled, hours asleep, light sleeper, nocturnal), the flags as at the
    /// latest sample.
    hours: BTreeMap<AgentId, (u32, u32, bool, bool)>,
}

/// The mean and population s.d. of the sleeping share over `people` people.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spread {
    pub people: u32,
    pub mean: f64,
    pub sd: f64,
}

/// One kind of sleeper's wakings and bedtimes.
#[derive(Clone, Debug, PartialEq)]
pub struct RhythmReport {
    pub wakings: u32,
    /// The busiest five-minute window, as minutes after midnight at its start, and its share of
    /// all wakings (0.0 with no wakings).
    pub busiest_minute: u64,
    pub busiest_share: f64,
    /// Sleeps begun in each hour of the day: all of them, and those of `NIGHT_HOURS` or more.
    pub bedtimes: [u32; 24],
    pub bedtimes_long: [u32; 24],
}

/// The census read out.
#[derive(Clone, Debug, PartialEq)]
pub struct SleepReport {
    pub day: RhythmReport,
    pub nocturnal: RhythmReport,
    /// The sleeping share of day-folk light sleepers, the other day-folk, and the nocturnal.
    pub light: Spread,
    pub other: Spread,
    pub nocturnal_share: Spread,
}

fn counted(a: &Agent) -> bool {
    a.species == Species::Person && a.community.is_some()
}

impl SleepCensus {
    /// Count the wakings and bedtimes of the `Slept` rows among `events`.
    pub fn observe_events(&mut self, w: &World, events: &[Event]) {
        for e in events {
            let EventKind::Slept { agent, hours, .. } = &e.kind else {
                continue;
            };
            let Some(a) = w.agents.iter().find(|a| a.id == *agent) else {
                continue;
            };
            if !counted(a) {
                continue;
            }
            let r = if a.species_def().nocturnal() {
                &mut self.nocturnal
            } else {
                &mut self.day
            };
            let woke = e.tick % TICKS_PER_DAY;
            r.wake_windows[(woke / WINDOW_TICKS) as usize] += 1;
            let slept = (f64::from(hours.max(0.0)) * TICKS_PER_HOUR as f64) as u64;
            let lay = (e.tick.saturating_sub(slept) % TICKS_PER_DAY) / TICKS_PER_HOUR;
            r.bedtimes[lay as usize] += 1;
            if *hours >= NIGHT_HOURS {
                r.bedtimes_long[lay as usize] += 1;
            }
        }
    }

    /// Sample this hour: whether each living person of a community is asleep.
    pub fn observe_hour(&mut self, w: &World) {
        for a in w.agents.iter().filter(|a| a.alive && counted(a)) {
            let h = self.hours.entry(a.id).or_default();
            h.0 += 1;
            h.1 += u32::from(a.activity.is_asleep());
            h.2 = a.traits.has(Trait::LightSleeper);
            h.3 = a.species_def().nocturnal();
        }
    }

    /// The figures so far. The sleeping-share spreads read people sampled `min_hours` or more.
    pub fn report(&self, min_hours: u32) -> SleepReport {
        let spread = |keep: &dyn Fn(bool, bool) -> bool| {
            let shares: Vec<f64> = self
                .hours
                .values()
                .filter(|(n, _, light, noct)| *n >= min_hours.max(1) && keep(*light, *noct))
                .map(|(n, asleep, _, _)| f64::from(*asleep) / f64::from(*n))
                .collect();
            if shares.is_empty() {
                return Spread::default();
            }
            let k = shares.len() as f64;
            let mean = shares.iter().sum::<f64>() / k;
            let var = shares.iter().map(|s| (s - mean).powi(2)).sum::<f64>() / k;
            Spread {
                people: shares.len() as u32,
                mean,
                sd: var.sqrt(),
            }
        };
        SleepReport {
            day: self.day.report(),
            nocturnal: self.nocturnal.report(),
            light: spread(&|light, noct| light && !noct),
            other: spread(&|light, noct| !light && !noct),
            nocturnal_share: spread(&|_, noct| noct),
        }
    }
}
