//! A policy belongs to a world. Never consult process settings during a decision.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct DecisionPolicy {
    pub version: u16,
    pub multiple_targets: bool,
    pub soft_gates: bool,
    pub ambitions: bool,
    pub intentions: bool,
    pub anticipation: bool,
    pub learning: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub senses: bool,
    pub cooperation: bool,
    pub projects: bool,
    pub exploration: bool,
    pub culture: bool,
    pub personality: bool,
    pub repair: f32,
    pub sweeping: f32,
    pub study: f32,
    pub wander: f32,
    pub loiter: f32,
    pub unsecured: f32,
    pub work_priority: f32,
    pub familiar: f32,
    pub unfamiliar: f32,
    pub hearsay: f32,
    pub distance_scale: f32,
    pub kinship: f32,
    pub ambition_weight: f32,
    pub commitment_weight: f32,
    pub risk_weight: f32,
    pub temperature: f32,
}
impl Default for DecisionPolicy {
    fn default() -> Self {
        Self::baseline()
    }
}
impl DecisionPolicy {
    pub const fn baseline() -> Self {
        Self {
            version: 1,
            multiple_targets: false,
            soft_gates: false,
            ambitions: false,
            intentions: false,
            anticipation: false,
            learning: false,
            senses: false,
            cooperation: false,
            projects: false,
            exploration: false,
            culture: false,
            personality: false,
            repair: 0.25,
            sweeping: 0.25,
            study: 0.25,
            wander: 0.35,
            loiter: 0.20,
            unsecured: crate::systems::decide::LEISURE_UNSECURED,
            work_priority: 0.12,
            familiar: 1.5,
            unfamiliar: 0.8,
            hearsay: 0.6,
            distance_scale: 40.0,
            kinship: 0.4,
            ambition_weight: 0.8,
            commitment_weight: 0.5,
            risk_weight: 0.9,
            temperature: 0.05,
        }
    }
    pub const fn enhanced() -> Self {
        Self {
            version: 5,
            ..Self::v4()
        }
    }
    pub fn traditions(&self) -> bool {
        self.version >= 5 && self.culture && self.learning
    }
    /// Replay the policy with sensory appraisal and immediate hearth customs.
    pub const fn v4() -> Self {
        Self {
            version: 4,
            ..Self::v3()
        }
    }
    /// Replay the first sensory policy without changing its decision stream.
    pub const fn v3() -> Self {
        Self {
            version: 3,
            senses: true,
            ..Self::previous()
        }
    }

    /// Reproduce the first enhanced build, including its saved worlds.
    pub const fn previous() -> Self {
        Self {
            version: 2,
            multiple_targets: true,
            soft_gates: true,
            ambitions: true,
            intentions: true,
            anticipation: true,
            learning: true,
            cooperation: true,
            projects: true,
            exploration: true,
            culture: true,
            personality: true,
            repair: 0.35,
            sweeping: 0.30,
            study: 0.35,
            unsecured: 0.10,
            familiar: 1.4,
            unfamiliar: 0.9,
            ..Self::baseline()
        }
    }
    pub fn remembers_senses(&self) -> bool {
        self.version >= 3 && self.learning && self.senses
    }
    pub fn is_baseline(&self) -> bool {
        *self == Self::baseline()
    }
    pub fn validate(&self) -> Result<(), &'static str> {
        if !(1..=5).contains(&self.version) {
            return Err("unknown decision policy version");
        }
        if !(1.0..=512.0).contains(&self.distance_scale) {
            return Err("distance_scale outside 1..512");
        }
        if ![self.hearsay, self.unsecured, self.temperature]
            .into_iter()
            .all(|v| (0.0..=1.0).contains(&v))
        {
            return Err("confidence, leisure and temperature must be fractions");
        }
        if ![
            self.repair,
            self.sweeping,
            self.study,
            self.wander,
            self.loiter,
            self.work_priority,
            self.familiar,
            self.unfamiliar,
            self.kinship,
            self.ambition_weight,
            self.commitment_weight,
            self.risk_weight,
        ]
        .into_iter()
        .all(|v| (0.0..=3.0).contains(&v))
        {
            return Err("decision weights must be finite and in 0..3");
        }
        Ok(())
    }
}
pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<DecisionPolicy, D::Error> {
    let p = DecisionPolicy::deserialize(d)?;
    p.validate().map_err(serde::de::Error::custom)?;
    Ok(p)
}
