//! Personal expectations about a route or a resource. These are evidence for a
//! future choice, never permission to bypass the physical checks in act or work.
//! No contact with the authoritative entity list is needed to evaluate them.

pub mod senses;
use crate::agents::Agent;
use crate::ids::{AgentId, TilePos};
use crate::mind::knowledge::{Belief, Known};
use crate::mind::{
    Activity, Evidence, Observation, ObservationKind, OutcomeKind, ProblemKind, ReactionAttempt,
    ReactionKind, Skill,
};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE, TICKS_PER_YEAR};
use crate::World;
use serde::{Deserialize, Serialize};

const PLACES: usize = 16;
const REPORTS: usize = 12;
const ADVISERS: usize = 8;

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
enum ResultAt {
    Blocked,
    NoFood,
    NoWater,
    Gathered,
    Drank,
    Worked,
    UnsafeFood,
}

impl ResultAt {
    fn label(self) -> &'static str {
        match self {
            Self::Blocked => "could not reach",
            Self::NoFood => "found no food at",
            Self::NoWater => "could not drink at",
            Self::Gathered => "gathered food at",
            Self::Drank => "drank at",
            Self::Worked => "finished work at",
            Self::UnsafeFood => "mistook a plant for food at",
        }
    }

    fn good(self) -> bool {
        matches!(self, Self::Gathered | Self::Drank | Self::Worked)
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Attempt {
    pos: TilePos,
    result: ResultAt,
    tick: u64,
    streak: u8,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Report {
    key: Known,
    seen: u64,
    origin: AgentId,
    via: AgentId,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Advice {
    by: AgentId,
    water: bool,
    last: u64,
    successes: u8,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
struct Practice {
    place: TilePos,
    skill: Skill,
    last: u64,
    days: u8,
}

/// Kept separately from sightings so looking at a place does not undo a
/// lesson about the route. Each list is in order of last update.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Experience {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub(crate) gatherings: Vec<crate::traditions::Participation>,
    attempts: Vec<Attempt>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    practices: Vec<Practice>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    impressions: Vec<senses::Impression>,
    reports: Vec<Report>,
    advice: Vec<Advice>,
    last_question: Option<u64>,
    checked: Vec<(TilePos, u64)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    trail: Vec<(TilePos, u64)>,
}

fn push<T>(list: &mut Vec<T>, value: T, limit: usize) {
    if list.len() >= limit {
        list.remove(0);
    }
    list.push(value);
}

impl Experience {
    pub fn is_empty(&self) -> bool {
        self.gatherings.is_empty()
            && self.attempts.is_empty()
            && self.practices.is_empty()
            && self.impressions.is_empty()
            && self.reports.is_empty()
            && self.advice.is_empty()
            && self.last_question.is_none()
            && self.checked.is_empty()
            && self.trail.is_empty()
    }

    // Record actual visits, never intentions. Lingering in one patch
    // refreshes its age without evicting the rest of the walk.
    pub(crate) fn visit(&mut self, pos: TilePos, now: u64) {
        if let Some((_, seen)) = self.trail.last_mut().filter(|(p, _)| p.dist(pos) <= 2) {
            *seen = now;
            return;
        }
        if let Some(index) = self.trail.iter().position(|(p, _)| p.dist(pos) <= 2) {
            self.trail.remove(index);
        }
        push(&mut self.trail, (pos, now), 48);
    }

    pub(crate) fn freshness(&self, pos: TilePos, now: u64) -> f32 {
        let span = 6 * TICKS_PER_HOUR;
        let mut fresh = 1_f32;
        for &(p, t) in self.trail.iter().rev() {
            let age = now.saturating_sub(t);
            if age >= span {
                break;
            }
            if p.z == pos.z {
                let distance = p.dist(pos) as f32;
                fresh = fresh.min((distance / 9.).max(age as f32 / span as f32));
            }
        }
        fresh
    }

    fn record(&mut self, pos: TilePos, result: ResultAt, tick: u64) {
        let mut streak = 1;
        if let Some(n) = self.attempts.iter().position(|a| a.pos == pos) {
            let past = self.attempts.remove(n);
            if past.result == result && tick.saturating_sub(past.tick) < TICKS_PER_DAY {
                streak = past.streak.saturating_add(1).min(3);
            }
        }
        push(
            &mut self.attempts,
            Attempt {
                pos,
                result,
                tick,
                streak,
            },
            PLACES,
        );
    }

    // Only credit fresh, useful tips, once each. Someone else picking a bush
    // clean, or a frozen stream, says nothing about the teller's honesty.
    fn verify(&mut self, key: Known, now: u64) {
        let Some(n) = self.reports.iter().position(|r| r.key == key) else {
            return;
        };
        let report = self.reports.remove(n);
        let water = matches!(key, Known::Water(_));
        if now.saturating_sub(report.seen) > lifetime(key) {
            return;
        }
        let by = report.via;
        let mut successes = 1;
        if let Some(n) = self
            .advice
            .iter()
            .position(|r| r.by == by && r.water == water)
        {
            let old = self.advice.remove(n);
            if now.saturating_sub(old.last) < 3 * TICKS_PER_DAY {
                successes = old.successes.saturating_add(1).min(3);
            }
        }
        push(
            &mut self.advice,
            Advice {
                by,
                water,
                last: now,
                successes,
            },
            ADVISERS,
        );
    }

    fn trust(&self, by: AgentId, key: Known, now: u64) -> f32 {
        let water = matches!(key, Known::Water(_));
        self.advice
            .iter()
            .find(|r| r.by == by && r.water == water)
            .map_or(0.0, |r| {
                let age = now.saturating_sub(r.last) as f32 / (3 * TICKS_PER_DAY) as f32;
                0.04 * r.successes as f32 * (1.0 - age).max(0.0)
            })
    }

    pub(crate) fn reported(&self, key: Known) -> bool {
        self.reports.iter().any(|r| r.key == key)
    }

    /// Reports about a place already checked and found empty cannot be revived
    /// by someone retelling an older sighting.
    pub(crate) fn contradicted(&self, key: Known, b: &Belief) -> bool {
        self.attempts.iter().any(|a| {
            a.pos == b.pos
                && a.tick >= b.seen_tick
                && matches!(
                    (key, a.result),
                    (
                        Known::FoodPlant(_),
                        ResultAt::NoFood | ResultAt::UnsafeFood | ResultAt::Gathered
                    ) | (Known::Water(_), ResultAt::NoWater)
                )
        })
    }
}

fn lifetime(key: Known) -> u64 {
    match key {
        Known::Agent(_) => 8 * TICKS_PER_MINUTE,
        Known::Item(_) => 45 * TICKS_PER_MINUTE,
        Known::FoodPlant(_) => 3 * TICKS_PER_HOUR,
        Known::Water(_) => 3 * TICKS_PER_DAY,
        Known::Structure(_) => 5 * TICKS_PER_DAY,
        // How the water looked goes stale in hours, not days (W691-S10).
        Known::Crossing(_) => 6 * TICKS_PER_HOUR,
    }
}

/// Discount on read, without rewriting every map entry every tick. Preserve a
/// floor so a distant memory can still serve somebody who has no better option.
pub fn confidence(w: &World, kind: Known, b: &Belief) -> f32 {
    if !w.policy.learning {
        return b.confidence;
    }
    let age = w.meta.tick.saturating_sub(b.seen_tick);
    b.confidence * (1.0 / (1.0 + age as f32 / lifetime(kind) as f32)).max(0.15)
}

pub fn source(w: &World, i: usize, kind: Known) -> Option<AgentId> {
    let a = &w.agents[i];
    let belief = a.knowledge.get(kind)?;
    a.experience
        .reports
        .iter()
        .find(|r| r.key == kind && r.seen == belief.seen_tick)
        .map(|r| r.origin)
}

/// How sure `listener` would be of what `via` tells them: hearsay, a little surer from someone
/// whose advice has held, and never surer than the teller is.
pub(crate) fn hearsay(
    w: &World,
    via: AgentId,
    listener: &crate::agents::Agent,
    key: Known,
    b: &Belief,
) -> f32 {
    if !w.policy.learning {
        return w.policy.hearsay;
    }
    (w.policy.hearsay + listener.experience.trust(via, key, w.meta.tick)).min(b.confidence)
}

pub(crate) fn tell(w: &mut World, teller: usize, listener: usize, key: Known, b: Belief) {
    let via = w.agents[teller].id;
    let origin = source(w, teller, key).unwrap_or(via);
    let weight = hearsay(w, via, &w.agents[listener], key, &b);
    let a = &mut w.agents[listener];
    if w.policy.learning && (origin == a.id || a.experience.contradicted(key, &b)) {
        return;
    }
    // News of food at a place, newer than their own note that they found it bare, clears the
    // note (#1950): the food has come back, or was never gone from where the teller stood.
    if matches!(key, Known::FoodPlant(_)) {
        a.empty_meal_sites
            .retain(|(p, found)| *p != b.pos || *found >= b.seen_tick);
    }
    if a.knowledge
        .note_heard(key, b.pos, b.seen_tick, b.tag, weight)
        && w.policy.learning
    {
        let reports = &mut a.experience.reports;
        reports.retain(|r| r.key != key);
        push(
            reports,
            Report {
                key,
                origin,
                via,
                seen: b.seen_tick,
            },
            REPORTS,
        );
    }
}

/// A recent failed search can make a practical question worth a conversation,
/// even when company itself is not a high priority.
pub fn asking(w: &World, i: usize) -> f32 {
    if !w.policy.learning {
        return 0.0;
    }
    let a = &w.agents[i];
    let now = w.meta.tick;
    if a.experience
        .last_question
        .is_some_and(|t| now.saturating_sub(t) < TICKS_PER_HOUR)
    {
        return 0.0;
    }
    let mut food = false;
    let mut water = false;
    for attempt in a.experience.attempts.iter().rev() {
        if now.saturating_sub(attempt.tick) > TICKS_PER_HOUR {
            break;
        }
        match attempt.result {
            ResultAt::NoFood | ResultAt::UnsafeFood => food = true,
            ResultAt::NoWater => water = true,
            _ => {}
        }
    }
    if (food && a.needs.hunger < 0.7) || (water && a.needs.thirst < 0.55) {
        0.35 * (1.2 - 0.4 * a.dispositions.unwrap_or_default().independence)
    } else {
        0.0
    }
}

pub(crate) fn question(w: &mut World, i: usize) -> bool {
    if asking(w, i) > 0.0 {
        w.agents[i].experience.last_question = Some(w.meta.tick);
        true
    } else {
        false
    }
}

/// A bounded additive score. Each contrary outcome replaces the last
/// streak immediately, and a day without trying the place removes its bias.
pub fn adjustment(w: &World, i: usize, target: TilePos) -> f32 {
    if !w.policy.learning {
        return 0.0;
    }
    let a = &w.agents[i];
    let Some(p) = a.experience.attempts.iter().rev().find(|a| a.pos == target) else {
        return 0.0;
    };
    let age = w.meta.tick.saturating_sub(p.tick) as f32 / TICKS_PER_DAY as f32;
    let d = a.dispositions.unwrap_or_default();
    let factor = if p.result.good() {
        0.02 * (1.0 - 0.25 * d.curiosity)
    } else {
        -0.06 * (0.5 + 0.5 * d.caution)
    };
    p.streak as f32 * factor * (1.0 - age).max(0.0)
}

/// A failed approach concerns this traveller and this destination, even
/// when several different work orders draw on the same supply stack.
pub(crate) fn avoiding(w: &World, a: &Agent, pos: TilePos) -> bool {
    w.policy.version >= 3
        && w.policy.learning
        && a.pos != pos
        && a.experience.attempts.iter().rev().any(|r| {
            r.pos == pos
                && r.result == ResultAt::Blocked
                && w.meta.tick.saturating_sub(r.tick)
                    < TICKS_PER_HOUR
                        * match r.streak {
                            1 => 1,
                            2 => 4,
                            _ => 12,
                        }
        })
}

const PRACTICE_SPAN: u64 = 2 * TICKS_PER_YEAR;
impl Practice {
    fn nearby(&self, skill: Skill, pos: TilePos) -> bool {
        self.skill == skill && self.place.z == pos.z && self.place.dist(pos) <= 3
    }

    fn weight(&self, now: u64) -> f32 {
        let age = now.saturating_sub(self.last) as f32 / PRACTICE_SPAN as f32;
        0.025 * self.days.saturating_sub(1) as f32 * (1.0 - age).max(0.0)
    }
}

/// One reinforcement per calendar day, anchored to the original site.
/// A burst of identical orders in one shift cannot create a lasting habit.
pub(crate) fn practiced(w: &mut World, i: usize, pos: TilePos, skill: Skill) {
    if w.policy.version < 3 || !w.policy.learning {
        return;
    }
    let now = w.meta.tick;
    let list = &mut w.agents[i].experience.practices;
    let mut entry = Practice {
        place: pos,
        skill,
        last: now,
        days: 1,
    };
    if let Some(n) = list.iter().rposition(|r| r.nearby(skill, pos)) {
        let past = list.remove(n);
        if now.saturating_sub(past.last) < PRACTICE_SPAN {
            entry.place = past.place;
            entry.days = past
                .days
                .saturating_add(u8::from(now / TICKS_PER_DAY != past.last / TICKS_PER_DAY))
                .min(5);
        }
    }
    push(list, entry, 12);
}

pub fn familiarity(w: &World, i: usize, pos: TilePos, skill: Skill) -> f32 {
    if w.policy.version < 3 || !w.policy.learning {
        return 0.0;
    }
    w.agents[i]
        .experience
        .practices
        .iter()
        .filter(|r| r.nearby(skill, pos))
        .map(|r| r.weight(w.meta.tick))
        .fold(0.0, f32::max)
}

pub fn blocked(w: &mut World, i: usize, target: TilePos) {
    if w.policy.learning {
        w.agents[i]
            .experience
            .record(target, ResultAt::Blocked, w.meta.tick);
    }
}

pub fn worked(w: &mut World, i: usize, target: TilePos) {
    if w.policy.learning {
        w.agents[i]
            .experience
            .record(target, ResultAt::Worked, w.meta.tick);
    }
}

pub(crate) fn gathered(w: &mut World, i: usize, at: TilePos) {
    if !w.policy.learning {
        return;
    }
    let a = &mut w.agents[i];
    let now = w.meta.tick;
    a.experience.record(at, ResultAt::Gathered, now);
    a.experience.verify(Known::FoodPlant(at), now);
    if a.problems
        .records
        .iter()
        .any(|p| p.kind == ProblemKind::ResourceDepletion && p.pos == at)
    {
        search_result(a, at, now, true);
    }
    if a.learning.lessons.iter().any(|l| {
        l.cue == ObservationKind::ResourceDepletion
            && l.pos == Some(at)
            && l.outcome == OutcomeKind::Loss
    }) {
        a.learning.learn(
            ObservationKind::ResourceDepletion,
            OutcomeKind::Loss,
            Some(at),
            false,
            now,
            None,
        );
    }
}

pub(crate) fn drank(w: &mut World, i: usize, at: TilePos, source: crate::water::DrinkSource) {
    if !w.policy.learning {
        return;
    }
    let a = &mut w.agents[i];
    a.experience.record(at, ResultAt::Drank, w.meta.tick);
    if let crate::water::DrinkSource::OpenWater(p) = source {
        if !w.waters.foul.contains_key(&p) {
            a.experience.verify(Known::Water(p), w.meta.tick);
        }
    }
}

pub(crate) fn unsafe_food(w: &mut World, i: usize, at: TilePos) {
    if w.policy.learning {
        w.agents[i]
            .experience
            .record(at, ResultAt::UnsafeFood, w.meta.tick);
    }
}

pub(crate) fn depleted(a: &mut Agent, tick: u64, key: Known, pos: TilePos) {
    let result = if matches!(key, Known::Water(_)) {
        ResultAt::NoWater
    } else {
        ResultAt::NoFood
    };
    if a.experience
        .attempts
        .iter()
        .any(|p| p.pos == pos && p.tick == tick && p.result == result)
    {
        return;
    }
    a.experience.record(pos, result, tick);
    a.experience.reports.retain(|r| r.key != key);
    if matches!(key, Known::FoodPlant(_)) {
        if matches!(a.activity,Activity::Foraging {plant,..} if plant==pos) {
            search_result(a, pos, tick, false);
        }
        a.learning.observe(Observation {
            tick,
            pos,
            kind: ObservationKind::ResourceDepletion,
            strength: 1.0,
            evidence: Evidence::Direct,
            event: None,
            full: false,
            reading: None,
        });
        a.learning.learn(
            ObservationKind::ResourceDepletion,
            OutcomeKind::Loss,
            Some(pos),
            true,
            tick,
            None,
        );
    }
}

/// A look from a distance can correct a belief. Only a real attempt goes
/// into the reaction ledger. Do not leave a pending reaction that could
/// interfere with the urgent hazard system.
fn search_result(a: &mut Agent, pos: TilePos, tick: u64, success: bool) {
    let id = a.problems.observe(
        ProblemKind::ResourceDepletion,
        pos,
        Evidence::Direct,
        1.0 - a.needs.hunger,
        tick,
        None,
    );
    let result = if success {
        OutcomeKind::Benefit
    } else {
        OutcomeKind::NoChange
    };
    a.problems.record_attempt(
        id,
        ReactionAttempt {
            tick,
            reaction: ReactionKind::SearchResources,
            expected: Some(OutcomeKind::Benefit),
            actual: Some(result),
            success,
            event: None,
            target: Some(pos),
        },
    );
    a.problems.resolve(id, result, success, tick);
}

/// Format only on demand. No stories are inferred from guesses about intent.
pub fn explain(w: &World, i: usize) -> Vec<String> {
    let Some(a) = w.agents.get(i) else {
        return Vec::new();
    };
    let mut lines: Vec<String> = a
        .experience
        .attempts
        .iter()
        .rev()
        .take(4)
        .map(|at| {
            format!(
                "Day {} · {} {} ({} consecutive)",
                at.tick.saturating_sub(w.meta.epoch) / TICKS_PER_DAY + 1,
                at.result.label(),
                at.pos,
                at.streak
            )
        })
        .collect();
    for r in a
        .experience
        .practices
        .iter()
        .rev()
        .filter(|r| r.weight(w.meta.tick) > 0.0)
        .take(2)
    {
        lines.push(format!(
            "Day {} · {:?} near {} on {} separate days{}",
            r.last.saturating_sub(w.meta.epoch) / TICKS_PER_DAY + 1,
            r.skill,
            r.place,
            r.days,
            if r.days == 5 { " or more" } else { "" }
        ));
    }
    senses::explain(a, w.meta.tick, &mut lines);
    crate::traditions::explain(w, a, &mut lines);
    for advice in a.experience.advice.iter().rev().take(2) {
        let what = if advice.water { "water" } else { "food" };
        let by = crate::view::experience::teller_name(w, advice.by).unwrap_or("someone");
        lines.push(format!(
            "Day {} · used {by}’s advice about {what}",
            advice.last.saturating_sub(w.meta.epoch) / TICKS_PER_DAY + 1
        ));
    }
    lines
}

/// Personally heard or reported places warrant a look, not an automatic
/// discovery. Reaching the tile gives the normal perception stripe a chance
/// to collect evidence. The decision pass still checks navigation.
pub fn investigate(w: &World, i: usize) -> Option<(TilePos, f32)> {
    investigation(w, i).map(|(p, s, _)| (p, s))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Response {
    Ignore,
    Check,
    Observe,
    Concern,
}

impl Response {
    pub fn words(self) -> &'static str {
        match self {
            Self::Ignore => "leave the cry alone",
            Self::Check => "check the report",
            Self::Observe => "look toward the cry out of curiosity",
            Self::Concern => "check whether someone needs help",
        }
    }
}

/// Interest and concern are different motives. A noise reveals no
/// identity, injury, relationship or obligation. Those require contact.
pub fn appraisal(a: &Agent, personality: bool) -> (Response, f32) {
    let d = if personality {
        a.current_dispositions().unwrap_or_default()
    } else {
        Default::default()
    };
    let fear = a.feelings.of(crate::mind::feelings::FeelingKind::Fear);
    let concern = 0.63 * d.warmth;
    let curiosity = 0.55 * d.curiosity * (1. - d.warmth);
    let interest = concern + curiosity - 0.22 * d.caution - 0.30 * fear;
    if interest <= 0.08 {
        (Response::Ignore, 0.)
    } else if curiosity > concern {
        (Response::Observe, interest)
    } else {
        (Response::Concern, interest)
    }
}

pub(crate) fn investigation(w: &World, i: usize) -> Option<(TilePos, f32, Response)> {
    if !w.policy.learning {
        return None;
    }
    let a = &w.agents[i];
    let now = w.meta.tick;
    if !a.of_age(now)
        || a.needs.rest < 0.4
        || a.needs.hunger < 0.35
        || a.needs.thirst < 0.4
        || a.needs.warmth < 0.45
        || a.rest_time_at(now)
    {
        return None;
    }
    let d = a.current_dispositions().unwrap_or_default();
    let mut best = None;
    let mut offer = |pos: TilePos, evidence: u64, weight: f32, response: Response| {
        let distance = a.pos.dist(pos);
        if (w.policy.version >= 4 && weight <= 0.)
            || !(3..=16).contains(&distance)
            || a.pos.z != pos.z
            || a.experience
                .checked
                .iter()
                .any(|&(at, t)| at == pos && t >= evidence)
            || !w.grid.in_bounds(pos)
            || (w.policy.version >= 4
                && (avoiding(w, a, pos) || w.nav.as_ref().is_some_and(|n| !n.reach(a.pos, pos))))
            || !w.grid.walkable(pos)
            || crate::systems::decide::unsafe_ground(w, pos)
            || w.fires.iter().any(|fire| fire.pos.dist(pos) <= 1)
        {
            return;
        }
        // The ordinary scoring pass applies distance once to this weight.
        if best.is_none_or(|(_, v, _)| weight > v) {
            best = Some((pos, weight, response));
        }
    };
    // Refreshes update timestamps in place. Check the bounded evidence
    // list in v4, since insertion order can hide today's loudest cue.
    // Noise carries no privileged
    // information about who made it or what caused it.
    for ob in a
        .learning
        .observations
        .iter()
        .rev()
        .take(if w.policy.version >= 4 { usize::MAX } else { 8 })
    {
        let age = now.saturating_sub(ob.tick);
        match ob.kind {
            ObservationKind::Noise if age < 15 * TICKS_PER_MINUTE => {
                let mut response = Response::Check;
                let interest = if w.policy.version >= 4 {
                    use crate::mind::learning::{Reading, SoundKind};
                    let interest = match ob.reading {
                        Some(Reading::Heard(SoundKind::Workshop)) => {
                            0.12 + 0.17 * d.curiosity + 0.10 * d.industry
                        }
                        Some(Reading::Heard(SoundKind::Scream)) => {
                            let (reason, value) = appraisal(a, w.policy.personality);
                            response = reason;
                            value
                        }
                        _ => continue,
                    };
                    interest * (1. - age as f32 / (15 * TICKS_PER_MINUTE) as f32)
                } else {
                    0.22 + 0.25 * d.warmth + 0.19 * d.curiosity - 0.16 * d.caution
                };
                offer(ob.pos, ob.tick, interest * ob.strength, response);
            }
            ObservationKind::Joint if age < TICKS_PER_HOUR => {
                offer(
                    ob.pos,
                    ob.tick,
                    (0.17 + 0.23 * d.industry + 0.15 * d.curiosity) * ob.strength,
                    Response::Check,
                );
            }
            _ => {}
        }
    }
    for r in a.experience.reports.iter().rev().take(4) {
        if let Known::FoodPlant(pos) = r.key {
            if let Some(b) = a
                .knowledge
                .get(r.key)
                .filter(|b| b.seen_tick == r.seen && now.saturating_sub(r.seen) < lifetime(r.key))
                .filter(|b| !crate::plants::recognizes_danger(a, b.tag))
            {
                offer(
                    pos,
                    b.seen_tick,
                    (0.15 + 0.25 * d.curiosity + 0.1 * d.caution) * confidence(w, r.key, b),
                    Response::Check,
                );
            }
        }
    }
    best
}

pub(crate) fn checked(a: &mut Agent, at: TilePos, tick: u64, current: bool) {
    if a.experience
        .reports
        .iter()
        .any(|r| r.key == Known::FoodPlant(at))
        || a.learning
            .observations
            .iter()
            .rev()
            .take(if current { usize::MAX } else { 8 })
            .any(|o| {
                o.pos == at && matches!(o.kind, ObservationKind::Noise | ObservationKind::Joint)
            })
    {
        a.experience.checked.retain(|&(p, _)| p != at);
        push(&mut a.experience.checked, (at, tick), 12);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{agents::Species, ids::TilePos, world::gen::GenParams};

    #[test]
    fn news_newer_than_the_note_clears_it_and_older_news_does_not() {
        let mut w = World::generate(7, GenParams::small());
        let site = TilePos::new(30, 30, 2);
        let teller = w.spawn_agent(Species::Person, site);
        let _ = teller;
        w.spawn_agent(Species::Person, site);
        w.agents[1].empty_meal_sites.push((site, 1000));
        let belief = |seen| Belief {
            pos: site,
            seen_tick: seen,
            tag: 0,
            confidence: 1.0,
        };
        let key = Known::FoodPlant(site);
        tell(&mut w, 0, 1, key, belief(900));
        assert_eq!(w.agents[1].empty_meal_sites.len(), 1, "older news: kept");
        tell(&mut w, 0, 1, key, belief(2000));
        assert!(
            w.agents[1].empty_meal_sites.is_empty(),
            "newer news: cleared"
        );
    }
}
