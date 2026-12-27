//! Learned capability: level 0..20 with experience; separate from the genome by design.
use crate::fmath::Det;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Skill {
    Foraging,
    Farming,
    Cooking,
    Construction,
    Mining,
    Crafting,
    Social,
    Hauling,
    Animals,
}

pub const ALL: [Skill; 9] = [
    Skill::Foraging,
    Skill::Farming,
    Skill::Cooking,
    Skill::Construction,
    Skill::Mining,
    Skill::Crafting,
    Skill::Social,
    Skill::Hauling,
    Skill::Animals,
];

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct SkillState {
    pub level: f32,
    pub xp: f32,
    /// Innate aptitude 0.5..1.5 (from the genome later; random in Phase 3).
    pub aptitude: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Skills {
    pub states: [SkillState; 9],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub growth: Option<Box<crate::development::Growth>>,
}

impl Default for Skills {
    fn default() -> Self {
        Skills {
            growth: None,
            states: [SkillState {
                level: 0.0,
                xp: 0.0,
                aptitude: 1.0,
            }; 9],
        }
    }
}

impl Skills {
    pub fn get(&self, s: Skill) -> &SkillState {
        &self.states[s as usize]
    }
    pub fn level(&self, s: Skill) -> f32 {
        let base = self.states[s as usize].level;
        self.growth.as_ref().map_or(base, |g| g.effective(s, base))
    }
    /// Work speed multiplier: 0.6 at level 0 to 1.8 at level 20.
    pub fn speed(&self, s: Skill) -> f32 {
        0.6 + self.level(s) / 20.0 * 1.2
    }
    /// Practise: xp grows with aptitude, levels follow a soft curve.
    pub fn practise(&mut self, s: Skill, hours: f32) {
        let st = &mut self.states[s as usize];
        st.xp += hours * st.aptitude;
        // level = 4 * sqrt(xp) capped at 20: 25 h -> 20? No: 4*5=20 at 25 h is too fast,
        // so use 20 * (1 - exp(-xp/120)): ~half way after 83 hours of practice.
        st.level = 20.0 * (1.0 - (-st.xp / 120.0).d_exp());
    }
}

/// One practice credit. The XP delta includes aptitude and f32 rounding. The
/// levels include growth modifiers and can stay capped even while XP rises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkillGain {
    pub agent: crate::ids::AgentId,
    pub skill: Skill,
    pub xp_gained: f32,
    pub level_before: f32,
    pub level_after: f32,
}

impl crate::agents::Agent {
    /// Use the same practice path for local workers, learners and people away.
    pub(crate) fn practise(&mut self, skill: Skill, hours: f32, gains: &mut Vec<SkillGain>) {
        let xp = self.skills.get(skill).xp;
        let level_before = self.skills.level(skill);
        self.skills.practise(skill, hours);
        gains.push(SkillGain {
            agent: self.id,
            skill,
            xp_gained: self.skills.get(skill).xp - xp,
            level_before,
            level_after: self.skills.level(skill),
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{digest::digest, World};

    #[test]
    fn practice_events_measure_each_credit_without_changing_the_save() {
        let mut w = World::opening_world(174);
        let a = &mut w.agents[0];
        let skill = Skill::Mining;
        a.skills.states[skill as usize].aptitude = 1.5;
        let mut growth = crate::development::Growth::default();
        growth.tracks[skill as usize].rust = 0.25;
        a.skills.growth = Some(Box::new(growth));
        let mut control = a.skills.clone();
        for (index, hours) in [0.2, 0.5].into_iter().enumerate() {
            let before = control.level(skill);
            let xp = control.get(skill).xp;
            control.practise(skill, hours);
            a.practise(skill, hours, &mut w.skill_gains);
            assert_eq!(
                w.skill_gains[index],
                SkillGain {
                    agent: a.id,
                    skill,
                    xp_gained: control.get(skill).xp - xp,
                    level_before: before,
                    level_after: control.level(skill),
                }
            );
            assert_eq!(a.skills.get(skill).xp, control.get(skill).xp);
            assert_eq!(a.skills.level(skill), control.level(skill));
        }
        assert_eq!(w.skill_gains.len(), 2);
        let with_events = digest(&w);
        w.skill_gains.clear();
        assert_eq!(digest(&w), with_events);
    }
}
