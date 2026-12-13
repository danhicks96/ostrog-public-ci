//! Personal associations. Read the person's evidence only, never the live
//! item, the source of a noise or the identity of somebody behind a wall.
use crate::agents::Agent;
use crate::ids::{ItemId, TilePos};
use crate::intent::{Purpose as P, Target};
use crate::items::ItemKind;
use crate::mind::feelings::FeelingKind as F;
use crate::mind::{Dispositions, Known, ObservationKind as O, Reading, SoundKind, Subject};
use crate::time::{TICKS_PER_DAY as DAY, TICKS_PER_HOUR as HOUR, TICKS_PER_MINUTE as MINUTE};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Sense {
    Cooking,
    Stench,
    WetGround,
    Taste(ItemKind),
    Bed,
    HardGround,
}

impl Sense {
    fn words(self) -> &'static str {
        match self {
            Self::Cooking => "smelled a meal",
            Self::Stench => "noticed a stench",
            Self::WetGround => "felt water underfoot",
            Self::Taste(_) => "remembered the taste",
            Self::Bed => "remembered a comfortable bed",
            Self::HardGround => "remembered sleeping on the ground",
        }
    }
    fn lifetime(self) -> u64 {
        match self {
            Self::Cooking => 15 * MINUTE,
            Self::Stench => 3 * HOUR,
            Self::WetGround => 6 * HOUR,
            Self::Taste(_) => 2 * DAY,
            Self::Bed | Self::HardGround => 3 * DAY,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub(super) struct Impression {
    sense: Sense,
    at: TilePos,
    tick: u64,
    value: f32,
}

pub(crate) fn notice(a: &mut Agent, tick: u64, sense: Sense, at: TilePos, value: f32) {
    let list = &mut a.experience.impressions;
    // One persistent smell is one impression. More recent tastes can
    // correct a preference, even at a different table.
    list.retain(|r| {
        tick.saturating_sub(r.tick) < r.sense.lifetime()
            && (sense != r.sense || (r.at != at && !matches!(sense, Sense::Taste(_))))
    });
    super::push(
        list,
        Impression {
            sense,
            at,
            tick,
            value: value.clamp(-1., 1.),
        },
        16,
    );
}

pub(super) fn explain(a: &Agent, now: u64, lines: &mut Vec<String>) {
    for r in a
        .experience
        .impressions
        .iter()
        .rev()
        .filter(|r| now.saturating_sub(r.tick) < r.sense.lifetime())
        .take(3)
    {
        let detail = match r.sense {
            Sense::Taste(kind) => format!(
                " of {} ({})",
                kind.label(),
                if r.value > 0.1 {
                    "pleasant"
                } else if r.value < -0.1 {
                    "unpleasant"
                } else {
                    "neutral"
                }
            ),
            _ => String::new(),
        };
        lines.push(format!(
            "{} min ago · {}{} at {}",
            now.saturating_sub(r.tick) / MINUTE,
            r.sense.words(),
            detail,
            r.at
        ));
    }
}

/// The strongest relevant cue in each channel counts. Seeing a dozen
/// similar signs in one walk cannot drown out a different sense.
#[derive(Default, Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Influence {
    pub label: &'static str,
    pub tick: u64,
    pub weight: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<TilePos>,
}
impl Influence {
    fn offer(&mut self, label: &'static str, tick: u64, weight: f32, at: Option<TilePos>) {
        if weight.abs() > self.weight.abs() {
            *self = Self {
                label,
                tick,
                weight,
                at,
            };
        }
    }
}

/// Assess the personal evidence available to a possible target, before
/// survival checks and caps on the final contribution.
pub fn recall(a: &Agent, now: u64, target: Target, d: Dispositions) -> Influence {
    recall_for(a, now, target, d, true)
}

pub(crate) fn recall_for(
    a: &Agent,
    now: u64,
    target: Target,
    d: Dispositions,
    current: bool,
) -> Influence {
    let p = target.purpose;
    let near = |at: TilePos| target.at.z == at.z && target.at.dist(at) <= 2;
    let social = matches!(p, P::AnswerCry | P::GiveFood | P::Talk | P::Tell | P::Tend);
    let food = if p == P::Eat {
        target
            .id
            .and_then(|id| a.knowledge.get(Known::Item(ItemId(id))))
            .map(|b| b.tag)
    } else {
        None
    };
    let mut cues = [Influence::default(); 6];
    for r in a.experience.impressions.iter().rev() {
        let age = now.saturating_sub(r.tick);
        if age >= r.sense.lifetime() {
            continue;
        }
        let (channel, bias) = match r.sense {
            Sense::Taste(k) if food == Some(k as u16) => (0, 0.24),
            Sense::Cooking if food == Some(ItemKind::Meal as u16) && target.at == r.at => {
                (1, 0.16 * (1. - a.needs.hunger))
            }
            Sense::Stench if near(r.at) => (1, 0.13),
            Sense::WetGround if near(r.at) => (2, 0.08 + 0.1 * d.caution),
            Sense::Bed | Sense::HardGround if target.at == r.at && p == P::Sleep => (2, 0.16),
            _ => continue,
        };
        cues[channel].offer(
            r.sense.words(),
            r.tick,
            r.value * bias * (1. - age as f32 / r.sense.lifetime() as f32),
            Some(r.at),
        );
    }
    for o in a
        .learning
        .observations
        .iter()
        .rev()
        .take(if current { usize::MAX } else { 16 })
    {
        if !near(o.pos) {
            continue;
        }
        let (label, bias, span) = match (o.kind, o.reading) {
            (O::Noise, Some(Reading::Heard(SoundKind::Workshop))) => {
                ("heard work nearby", 0.15 * d.curiosity, 15 * MINUTE)
            }
            (O::Noise, reading)
                if !current || reading == Some(Reading::Heard(SoundKind::Scream)) =>
            {
                (
                    "heard a cry nearby",
                    if p == P::Observe {
                        0.16 * d.curiosity - 0.16 * d.caution
                    } else if matches!(p, P::Tend | P::Investigate) {
                        0.18 * d.warmth - 0.15 * d.caution
                    } else {
                        -0.18 * d.caution
                    },
                    HOUR,
                )
            }
            (O::Smoke | O::Fire | O::Flooding | O::StructuralWeakness, _) => {
                ("noticed danger nearby", -0.21 * d.caution, 2 * HOUR)
            }
            (O::Spoilage, _) if p == P::Eat => ("noticed spoilage", -0.2, 2 * HOUR),
            (O::Cold | O::Heat, _) => ("remembered discomfort", -0.1, HOUR),
            (O::Joint, _) if matches!(p, P::Work | P::Investigate | P::Mend) => {
                ("noticed unfinished work", 0.15 * d.industry, 3 * HOUR)
            }
            _ => continue,
        };
        let age = now.saturating_sub(o.tick);
        if age < span {
            cues[if o.kind == O::Noise { 3 } else { 4 }].offer(
                label,
                o.tick,
                bias * o.strength * (1. - age as f32 / span as f32),
                Some(o.pos),
            );
        }
    }
    let matches = |subject| match subject {
        Subject::Person(id) => social && target.id == Some(id.0),
        Subject::Place(pos) => pos == target.at,
        // Meal quality already influences long-term food preferences.
        Subject::Food(_) | Subject::None => false,
    };
    for m in a
        .memories
        .short
        .iter()
        .rev()
        .take(12)
        .filter(|m| matches(m.subject))
    {
        let age = now.saturating_sub(m.tick);
        if age < DAY {
            cues[5].offer(
                "recalled a recent experience",
                m.tick,
                0.14 * m.valence * m.salience * (1. - age as f32 / DAY as f32),
                if let Subject::Place(p) = m.subject {
                    Some(p)
                } else {
                    None
                },
            );
        }
    }
    for m in a.memories.long.iter().filter(|m| matches(m.subject)) {
        cues[5].offer(
            "recalled a lasting memory",
            m.last.max(m.formed),
            0.12 * m.valence * m.strength,
            if let Subject::Place(p) = m.subject {
                Some(p)
            } else {
                None
            },
        );
    }
    let mut result = Influence::default();
    let total = cues.iter().fold(0., |acc, cue| acc + cue.weight);
    for cue in cues {
        // A contrary cue must never be credited for the net effect.
        if current && cue.weight * total <= 0. {
            continue;
        }
        result.offer(cue.label, cue.tick, cue.weight, cue.at);
    }
    // The existing emotion multipliers still apply. Current feelings
    // also modulate how strongly reassuring or unpleasant evidence weighs.
    let mut gain = 1.;
    for f in &a.feelings.list {
        if f.about
            .is_some_and(|id| (current && !social) || (social && target.id != Some(id.0)))
        {
            continue;
        }
        gain += f.strength
            * match f.kind {
                F::Fear | F::Anger if total < 0. => 0.30,
                F::Grief | F::Shame if social => {
                    if total < 0. {
                        0.2
                    } else {
                        -0.2
                    }
                }
                F::Joy | F::Awe if total > 0. => 0.25,
                _ => 0.,
            };
    }
    result.weight = (total * gain.clamp(0.6_f32, 1.6)).clamp(-0.30, 0.30);
    result
}
