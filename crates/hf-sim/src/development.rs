//! The lifetime counter only advances on credited work. Practice restores
//! readiness separately, so losing a skill and recovering it never pays twice.
use crate::agents::{Agent, Species};
use crate::mind::{skills::ALL, Skill};
use crate::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
use crate::vocation::{Career, Trade};
use crate::World;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct Track {
    pub bought: u8,
    pub rust: f32,
    pub last: u64,
    observed: f32,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Growth {
    pub tracks: [Track; 9],
    pub attributes: [Track; 3],
    pub earned: u32,
    pub points: u32,
    pub progress: u32,
    pub last_choice: String,
}
const NAMES: [&str; 3] = ["Strength", "Dexterity", "Reasoning"];
pub fn attribute(s: Skill) -> usize {
    match s {
        Skill::Hauling | Skill::Mining | Skill::Construction => 0,
        Skill::Crafting | Skill::Foraging | Skill::Farming => 1,
        _ => 2,
    }
}
impl Growth {
    pub fn effective(&self, s: Skill, base: f32) -> f32 {
        let t = self.tracks[s as usize];
        let a = self.attributes[attribute(s)];
        let conditioning = a.bought as f32 * 0.25 * (1.0 - a.rust);
        ((base + t.bought as f32 * 0.5) * (1.0 - t.rust) + conditioning).min(20.0)
    }
    pub fn cost(&self) -> u32 {
        20 + self.earned / 10 * 5
    }
    fn recover(&mut self, s: Skill, now: u64, hours: f32) {
        let t = &mut self.tracks[s as usize];
        t.last = now;
        t.rust = (t.rust - hours * 0.08).max(0.0);
        let a = &mut self.attributes[attribute(s)];
        a.last = now;
        a.rust = (a.rust - hours * 0.04).max(0.0);
    }
    pub fn spend(&mut self, s: Skill, level: f32, aptitude: f32, broad: bool) {
        let j = attribute(s);
        let a = self.attributes[j].bought;
        let k = s as usize;
        let b = self.tracks[k].bought;
        let general = broad && a < 8;
        let base = if general {
            [8, 10, 15][j] + a as u32 * 4
        } else {
            [1, 2, 3, 5, 4, 5, 3, 1, 4][k] + b as u32 + level as u32 / 4
        };
        let price = ((base as f32 / aptitude.clamp(0.6, 1.5)).ceil() as u32).max(1);
        if self.points < price || level >= 20.0 || (!general && b >= 12) {
            return;
        }
        self.points -= price;
        let name = if general {
            self.attributes[j].bought += 1;
            NAMES[j].to_owned()
        } else {
            self.tracks[k].bought += 1;
            format!("{s:?}")
        };
        self.last_choice = format!("{name} after {s:?} practice ({price} SP)");
    }
    pub fn describe(&self) -> String {
        let mut text = format!(
            "Life level {}.{} · {}/{} XP to next point · {} SP saved",
            1 + self.earned / 10,
            self.earned % 10,
            self.progress,
            self.cost(),
            self.points
        );
        if !self.last_choice.is_empty() {
            text += &format!("\nLast investment · {}", self.last_choice);
        }
        for (a, name) in self.attributes.iter().zip(NAMES) {
            if a.bought > 0 {
                text += &format!(
                    "\n{name} +{:.2} · {:.0}% conditioning",
                    a.bought as f32 * 0.25,
                    (1.0 - a.rust) * 100.0
                );
            }
        }
        for s in ALL {
            let t = self.tracks[s as usize];
            if t.bought > 0 || t.rust > 0.005 {
                text += &format!(
                    "\n{s:?} +{:.1} · {:.0}% readiness",
                    t.bought as f32 * 0.5,
                    (1.0 - t.rust) * 100.0
                );
            }
        }
        text
    }
}
pub fn credit(a: &mut Agent, c: &Career, now: u64, t: Trade) {
    let s = t.skill();
    let k = s as usize;
    let state = *a.skills.get(s);
    let training = a.skills.growth.get_or_insert_with(Default::default);
    let track = training.tracks[k];
    let level = training.effective(s, state.level);
    let work = c.work.get(&t).copied().unwrap_or_default();
    let diversity = c
        .work
        .keys()
        .filter(|t| attribute(t.skill()) == attribute(s))
        .map(|t| t.skill())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    // Familiar tasks pay less. An initial discovery and harder tasks pay more.
    let xp = (t.cost() as u32 * if work <= 2 { 3 } else { 2 }) / (1 + (work / 12).min(6) as u32);
    training.progress += xp.max(1);
    training.recover(s, now, 0.12);
    while training.progress >= training.cost() {
        training.progress -= training.cost();
        training.earned += 1;
        training.points += 1;
    }
    // A generalist saves for conditioning shared across related activities.
    let broad = diversity >= 2
        && (a.genome.loci[crate::genetics::locus::CURIOSITY] > 145 || track.bought >= 3);
    if track.rust <= 0.005 {
        training.spend(s, level, state.aptitude, broad);
    }
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if w.meta.lives.is_none() || !tick.is_multiple_of(TICKS_PER_DAY) {
        return;
    }
    for a in &mut w.agents {
        if !a.alive || a.species != Species::Person {
            continue;
        }
        let g = a.skills.growth.get_or_insert_with(Default::default);
        for s in ALL {
            let k = s as usize;
            let state = a.skills.states[k];
            let t = g.tracks[k];
            if t.last == 0 || state.xp > t.observed {
                let hours = if t.last == 0 {
                    0.0
                } else {
                    (state.xp - t.observed) / state.aptitude.max(0.1)
                };
                g.recover(s, tick, hours);
                g.tracks[k].observed = state.xp;
            } else if state.level > 0.0 || t.bought > 0 {
                let idle = tick.saturating_sub(t.last) as f32 * a.age_scale / TICKS_PER_YEAR as f32;
                let delay = match s {
                    Skill::Hauling => 0.1,
                    Skill::Social => 0.75,
                    _ => 0.35,
                };
                if idle > delay {
                    g.tracks[k].rust += (0.55 - t.rust) * (0.008 * a.age_scale).min(1.0);
                }
            }
        }
        for (j, t) in g.attributes.iter_mut().enumerate() {
            if t.bought > 0
                && tick.saturating_sub(t.last) as f32 * a.age_scale / TICKS_PER_YEAR as f32
                    > [0.08, 0.2, 1.0][j]
            {
                t.rust += (0.65 - t.rust) * ([0.025, 0.012, 0.005][j] * a.age_scale).min(1.0);
            }
        }
    }
}
