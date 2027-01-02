//! Beliefs with sources (design-organic.md section 2).
//!
//! A belief is a stance on a topic (past.rs `Topic`: drink, violence, fire, hunger, strangers,
//! death, trust) with a confidence and the sources it came from: the chronicle events that
//! formed or moved it, and the people who told them. Beliefs weight choices; they never decide
//! them. `weight` is capped to 0.6..1.4 of a choice's utility, so a frightened person can still
//! be brave on a good day.
//!
//! Beliefs move. Talking spreads them, more from people one trusts and less to people already
//! sure. Outcomes confirm or shake them: someone who believed fire is fought and saw it work
//! holds that harder. A child starts with their parents' beliefs, held lightly.

use crate::ids::{AgentId, EventId};
pub use crate::past::Topic;
use serde::{Deserialize, Serialize};

pub const MAX_SOURCES: usize = 6;
/// The most a belief can move a choice: ×(1 ± CAP).
pub const CAP: f32 = 0.4;
/// #1941: how much of its pull a retelling by a teller already heard from keeps.
pub const ECHO_PULL: f32 = 0.25;
/// #1941: the least of a belief that stays open to being told otherwise, however sure.
pub const MIN_OPEN: f32 = 0.1;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Source {
    /// Something that happened (a chronicle event).
    Event(EventId),
    /// Someone who told them.
    Person(AgentId),
    /// What their people held when they came through (chosen at the start; the event records
    /// that choice).
    Ideology(EventId),
    /// What their kind leans toward (P7): the species' temperament, faintly held.
    Species(crate::species::SpeciesId),
    /// What their culture holds (P7): the realm culture's index.
    Culture(u32),
}

/// One experience that still supports a held position. It need not be the
/// only input. The date is when it contributed, not the first day of belief.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct Experience {
    pub event: EventId,
    pub known: u64,
}

/// What the speaker said, frozen before anyone hears it.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Account {
    Lesson {
        topic: Topic,
        stance: f32,
        confidence: f32,
        last_input: u64,
        support: Experience,
    },
    /// A personal past reference, available on arrival. No stance attached.
    Recollection { event: EventId, arrived: u64 },
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub enum Reception {
    Repeat,
    Recollection,
    /// Stance and confidence on each side of this one hearing. The
    /// listener can remain opposed or come away with no position.
    Considered {
        trust: f32,
        before: Option<(f32, f32)>,
        after: Option<(f32, f32)>,
    },
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Hearing {
    pub teller: AgentId,
    pub listener: AgentId,
    pub telling: EventId,
    pub tick: u64,
    pub account: Account,
    pub reception: Reception,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Revision {
    /// Latest contributing input, separate from the start of the belief.
    pub at: u64,
    /// One directly held position can cite its actual source. If several
    /// inputs have changed it the source list alone cannot identify one.
    pub direct: Option<Source>,
    /// A supporting experience in a blend. Never inferred from an undated list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub support: Option<Experience>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Belief {
    pub topic: Topic,
    /// -1..1, meaning per `Topic`.
    pub stance: f32,
    /// 0..1: how sure.
    pub confidence: f32,
    /// Newest last, at most MAX_SOURCES.
    pub sources: Vec<Source>,
    pub since: u64,
    /// Unknown in older saves. Keep the belief without inventing its cause.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<Revision>,
}

impl Belief {
    pub(crate) fn position(&self, holder: AgentId) -> hf_preference::advocacy::Position {
        hf_preference::advocacy::Position {
            holder: holder.0,
            held_since: self.since,
            last_input: self.revision.as_ref().map(|r| r.at),
            stance: self.stance,
            confidence: self.confidence,
        }
    }

    pub fn direct_source(&self) -> Option<Source> {
        self.revision
            .as_ref()?
            .direct
            .filter(|s| self.sources.contains(s))
    }

    pub fn supporting_experience(&self) -> Option<Experience> {
        let r = self.revision.as_ref()?;
        let experience = match r.direct {
            Some(Source::Event(event)) => Experience { event, known: r.at },
            None => r.support?,
            _ => return None,
        };
        (self.confidence > 0.0
            && self.stance != 0.0
            && (self.since..=r.at).contains(&experience.known)
            && self.sources.contains(&Source::Event(experience.event)))
        .then_some(experience)
    }

    fn blended(&mut self, before: (f32, f32), now: u64) {
        let at = self.revision.as_ref().map_or(now, |r| r.at.max(now));
        let support = if before.1 > 0.0 && before.0 * self.stance > 0.0 {
            self.supporting_experience()
        } else {
            None
        };
        self.revision = Some(Revision {
            at,
            direct: None,
            support,
        });
    }

    fn changed(&mut self, before: (f32, f32), now: u64) {
        if before != (self.stance, self.confidence) {
            self.blended(before, now);
        }
    }
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Beliefs {
    pub list: Vec<Belief>,
}

impl Beliefs {
    pub fn get(&self, t: Topic) -> Option<&Belief> {
        self.list.iter().find(|b| b.topic == t)
    }

    /// Signed strength -1..1 (stance × confidence), 0 if they hold no belief.
    pub fn lean(&self, t: Topic) -> f32 {
        self.get(t).map(|b| b.stance * b.confidence).unwrap_or(0.0)
    }

    /// Multiplier on a choice that a positive stance on `t` favours (`dir` +1) or disfavours
    /// (`dir` -1): 1 ± CAP × lean, so always within 0.6..1.4.
    pub fn weight(&self, t: Topic, dir: f32) -> f32 {
        (1.0 + CAP * self.lean(t) * dir.signum()).clamp(1.0 - CAP, 1.0 + CAP)
    }

    fn add_source(b: &mut Belief, s: Source) {
        if b.sources.last() != Some(&s) {
            b.sources.push(s);
            if b.sources.len() > MAX_SOURCES {
                b.sources.remove(0);
                if let Some(revision) = &mut b.revision {
                    revision.direct = revision.direct.filter(|s| b.sources.contains(s));
                    revision.support = revision
                        .support
                        .filter(|e| b.sources.contains(&Source::Event(e.event)));
                }
            }
        }
    }

    /// Form or overwrite a belief outright (from a past answer or an ideology).
    pub fn hold(&mut self, t: Topic, stance: f32, confidence: f32, source: Source, now: u64) {
        let stance = stance.clamp(-1.0, 1.0);
        let confidence = confidence.clamp(0.0, 1.0);
        if let Some(b) = self.list.iter_mut().find(|b| b.topic == t) {
            b.stance = stance;
            b.confidence = confidence;
            b.revision = Some(Revision {
                at: now,
                direct: Some(source),
                support: None,
            });
            Self::add_source(b, source);
        } else {
            self.list.push(Belief {
                topic: t,
                stance,
                confidence,
                sources: vec![source],
                since: now,
                revision: Some(Revision {
                    at: now,
                    direct: Some(source),
                    support: None,
                }),
            });
            self.list.sort_by_key(|b| b.topic);
        }
    }

    /// A founding declaration can supply a new position by itself. When
    /// someone already has a view, keep both inputs in the history. The
    /// declaration may even have argued against the resulting position.
    pub(crate) fn join_ideology(&mut self, t: Topic, stance: f32, choice: EventId, now: u64) {
        let source = Source::Ideology(choice);
        let Some(b) = self.list.iter_mut().find(|b| b.topic == t) else {
            self.hold(t, stance, 0.6, source, now);
            return;
        };
        let c = b.confidence;
        let before = (b.stance, c);
        b.stance = ((b.stance * c + stance * 0.6) / (c + 0.6)).clamp(-1.0, 1.0);
        b.confidence = (c + 0.6).min(0.9).clamp(0.0, 1.0);
        b.blended(before, now);
        Self::add_source(b, source);
    }

    /// Something happened that bears on `t`, pointing toward `toward` (-1..1) with `force`
    /// (0..1). A belief nudged the way it already leans grows surer; nudged against, it bends
    /// and loses some certainty. With no belief yet, one forms, weakly.
    pub fn experience(&mut self, t: Topic, toward: f32, force: f32, source: Source, now: u64) {
        let toward = toward.clamp(-1.0, 1.0);
        let force = force.clamp(0.0, 1.0);
        match self.list.iter_mut().find(|b| b.topic == t) {
            Some(b) => {
                let before = (b.stance, b.confidence);
                let agrees = (b.stance >= 0.0) == (toward >= 0.0);
                b.stance = (b.stance + (toward - b.stance) * force * (1.0 - 0.5 * b.confidence))
                    .clamp(-1.0, 1.0);
                b.confidence = if agrees {
                    (b.confidence + 0.15 * force).min(1.0)
                } else {
                    (b.confidence - 0.2 * force).max(0.05)
                };
                if before != (b.stance, b.confidence) {
                    b.blended(before, now);
                    // A contrary event may weaken a view without explaining
                    // why the holder takes the opposite side.
                    if let (Source::Event(event), Some(r)) = (source, &mut b.revision) {
                        if force > 0.0 && toward * b.stance > 0.0 && now >= b.since && now == r.at {
                            r.support = Some(Experience { event, known: now });
                        }
                    }
                }
                Self::add_source(b, source);
            }
            None => self.hold(t, toward * force.sqrt(), 0.2 + 0.3 * force, source, now),
        }
    }

    /// Being told by someone: the listener moves toward the teller's stance by how much they
    /// trust them (`trust` 0..1) and how unsure they are themselves.
    pub fn hear(&mut self, t: Topic, teller_stance: f32, teller: AgentId, trust: f32, now: u64) {
        let trust = trust.clamp(0.0, 1.0);
        match self.list.iter_mut().find(|b| b.topic == t) {
            Some(b) => {
                // #1941: a teller already among the sources is an echo, not new evidence. The
                // retelling still leans the listener a little, but cannot make them surer, so
                // one trusted voice cannot talk a belief up to certainty on its own.
                let before = (b.stance, b.confidence);
                let echo = b.sources.contains(&Source::Person(teller));
                // Certainty never shuts out credible contrary testimony entirely.
                let open = (1.0 - b.confidence).max(MIN_OPEN);
                let pull = 0.25 * trust * open * if echo { ECHO_PULL } else { 1.0 };
                b.stance = (b.stance + (teller_stance - b.stance) * pull).clamp(-1.0, 1.0);
                if !echo && (b.stance >= 0.0) == (teller_stance >= 0.0) {
                    b.confidence = (b.confidence + 0.03 * trust).min(1.0);
                }
                b.changed(before, now);
                Self::add_source(b, Source::Person(teller));
            }
            None if trust > 0.2 => self.hold(
                t,
                teller_stance * 0.6 * trust,
                0.15 + 0.2 * trust,
                Source::Person(teller),
                now,
            ),
            None => {}
        }
    }

    /// A descriptive maximum. It does not account for the listener or
    /// authorize an utterance.
    pub fn strongest(&self) -> Option<&Belief> {
        self.list.iter().max_by(|a, b| {
            (a.stance.abs() * a.confidence)
                .partial_cmp(&(b.stance.abs() * b.confidence))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    }

    /// What a child starts with: each parent's beliefs, held lightly, sourced to that parent.
    pub fn inherit(parents: &[(AgentId, &Beliefs)], now: u64) -> Beliefs {
        let mut out = Beliefs::default();
        for (who, b) in parents {
            for x in &b.list {
                out.hear(x.topic, x.stance, *who, 0.5 + 0.4 * x.confidence, now);
            }
        }
        for b in out.list.iter_mut() {
            b.confidence = b.confidence.min(0.35);
        }
        out
    }
}

/// How a belief reads in a sentence ("fire is something you fight").
pub fn phrase(t: Topic, stance: f32) -> &'static str {
    match (t, stance < 0.0) {
        (Topic::Drink, true) => "drink is ruin",
        (Topic::Drink, false) => "drink eases things",
        (Topic::Violence, true) => "you never raise a hand",
        (Topic::Violence, false) => "a fist settles things",
        (Topic::Fire, true) => "a fire is something you fight",
        (Topic::Fire, false) => "a fire is something you run from",
        (Topic::Hunger, true) => "in hunger you share",
        (Topic::Hunger, false) => "in hunger you keep what you have",
        (Topic::Strangers, true) => "strangers are welcome",
        (Topic::Strangers, false) => "strangers bring harm",
        (Topic::Death, true) => "grief is borne alone",
        (Topic::Death, false) => "the living must be held close",
        (Topic::Trust, true) => "people deserve forgiving",
        (Topic::Trust, false) => "trust is earned slowly",
        (Topic::Kill, true) => "killing outside a fight is abhorrent",
        (Topic::Kill, false) => "some deserve killing",
        (Topic::EatDead, true) => "eating the dead is abhorrent",
        (Topic::EatDead, false) => "the dead may feed the living",
        (Topic::Theft, true) => "taking what is another's is wrong",
        (Topic::Theft, false) => "what lies about is anyone's",
        (Topic::CutLivingTree, true) => "a living tree is not to be cut",
        (Topic::CutLivingTree, false) => "a tree is timber",
        (Topic::Burial, true) => "how the dead are kept matters little",
        (Topic::Burial, false) => "the dead must be given their rite",
        (Topic::OtherRaces, true) => "other kinds are best kept apart",
        (Topic::OtherRaces, false) => "any kind may live among us",
        (Topic::DeitySigns, true) => "signs are only weather",
        (Topic::DeitySigns, false) => "the signs must be heeded",
        (Topic::DeepDigging, true) => "the deep is not to be dug",
        (Topic::DeepDigging, false) => "the deep is there to be dug",
        (Topic::KeepingBeasts, true) => "beasts should run free",
        (Topic::KeepingBeasts, false) => "beasts are for keeping",
        (Topic::Tradition, true) => "the old ways bind no one",
        (Topic::Tradition, false) => "the old ways are to be kept",
        (Topic::Family, true) => "kin are no closer than anyone",
        (Topic::Family, false) => "kin come first",
        (Topic::Craftsmanship, true) => "a thing need only work",
        (Topic::Craftsmanship, false) => "a thing well made is worth the making",
        (Topic::Knowledge, true) => "some things are better not known",
        (Topic::Knowledge, false) => "what can be learned should be",
        (Topic::Commerce, true) => "trading is for the greedy",
        (Topic::Commerce, false) => "a fair trade helps both",
        (Topic::Nature, true) => "the wild is to be tamed",
        (Topic::Nature, false) => "the wild is to be left be",
        (Topic::Peace, true) => "peace is for the weak",
        (Topic::Peace, false) => "peace is worth keeping",
        (Topic::MartialProwess, true) => "fighting is no one's pride",
        (Topic::MartialProwess, false) => "skill at arms is to be honoured",
        (Topic::Merriment, true) => "merriment is idleness",
        (Topic::Merriment, false) => "a merry night is good for everyone",
        (Topic::Tranquility, true) => "noise is the sound of living",
        (Topic::Tranquility, false) => "quiet is precious",
        (Topic::Hospitality, true) => "a guest is a burden",
        (Topic::Hospitality, false) => "a guest is to be fed",
    }
}
