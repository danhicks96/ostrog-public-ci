//! Voluntary conversations and apprenticeships. A promise is a pair of matching,
//! expiring records. It creates a reason to meet, never an order, path or lease.
//! A lesson requires a second successful conversation or seeing the work done.

use crate::agents::{Agent, Species};
use crate::aims::AimKind;
use crate::culture::CustomKind;
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId, EventId, TilePos};
use crate::mind::perception::line_of_sight;
use crate::mind::techniques::{Learned, Technique, CRAFTS};
use crate::mind::{Activity, Known, MemKind, Skill, Subject};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use crate::World;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const HISTORY: usize = 8;
const RECONSIDER: u64 = 2 * TICKS_PER_HOUR;
const PARTNERS: usize = 24;
const GRATITUDE: u64 = 2 * crate::time::TICKS_PER_YEAR;
const PREPARE: u64 = 5 * TICKS_PER_MINUTE;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Service {
    Lesson(Technique),
    BringFood,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Promise {
    pub provider: AgentId,
    pub recipient: AgentId,
    pub service: Service,
    pub community: CommunityId,
    pub made: u64,
    pub expires: u64,
}

impl Promise {
    fn partner(self, me: AgentId) -> AgentId {
        if self.provider == me {
            self.recipient
        } else {
            self.provider
        }
    }

    /// Whether this end is still here to hold the promise, due or not.
    fn held(self, a: &Agent) -> bool {
        a.cooperation.promise == Some(self) && present(a) && a.community == Some(self.community)
    }

    /// Whether the recipient has what was promised, whoever it came from.
    fn met(self, recipient: &Agent) -> bool {
        match self.service {
            Service::Lesson(t) => recipient.techniques.knows(t),
            Service::BringFood => recipient.needs.hunger >= 0.60,
        }
    }

    fn valid(self, a: &Agent, now: u64) -> bool {
        now < self.expires
            && self.held(a)
            && ((a.id == self.provider
                && match self.service {
                    Service::Lesson(t) => a.techniques.knows(t),
                    Service::BringFood => true,
                })
                || (a.id == self.recipient && !self.met(a)))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Reason {
    Busy,
    Needs,
    Obligation,
    Unwilling,
    Distrust,
    NotInterested,
}
impl Reason {
    fn words(self) -> &'static str {
        match self {
            Self::Busy => "occupied elsewhere",
            Self::Needs => "more pressing needs",
            Self::Obligation => "another promise to keep",
            Self::Unwilling => "the cost outweighed the benefit",
            Self::Distrust => "did not trust the other person",
            Self::NotInterested => "unwilling to study together",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum Outcome {
    Declined(Reason),
    TurnedDown(Reason),
    Taught(Technique),
    Learned(Technique),
    Lapsed(Service),
    GaveFood,
    ReceivedFood,
    Apologised(bool),
    HeardApology(bool),
    Introduced(AgentId, Technique),
    MetThrough(AgentId, Technique),
    LentRecord(crate::ids::ItemId),
    ReturnedRecord(crate::ids::ItemId),
    /// Appended: the need was met some other way, so nobody broke the promise.
    Unneeded(Service),
}

/// A refusal controls when this particular person can be asked again. A
/// missed encounter affects only the person who made the trip.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Retry {
    who: AgentId,
    at: u64,
    until: u64,
    streak: u8,
    reason: Option<Reason>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Favour {
    who: AgentId,
    at: u64,
    service: Service,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cooperation {
    pub promise: Option<Promise>,
    pub accepted: u32,
    pub refused: u32,
    pub fulfilled: u32,
    pub lapsed: u32,
    pub taught: u32,
    pub learned: u32,
    /// One receipt per retained judgement (JUDGEMENT_CAP).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    addressed: Vec<(AgentId, u64)>,
    history: Vec<(u64, AgentId, Outcome)>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    retries: Vec<Retry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    favours: Vec<Favour>,
}

impl Cooperation {
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    fn record(&mut self, tick: u64, other: AgentId, outcome: Outcome) {
        if self.history.len() >= HISTORY {
            self.history.remove(0);
        }
        self.history.push((tick, other, outcome));
    }

    fn defer(&mut self, who: AgentId, now: u64, reason: Option<Reason>) {
        let mut streak = 1;
        if let Some(i) = self.retries.iter().position(|r| r.who == who) {
            let last = self.retries.remove(i);
            if now.saturating_sub(last.at) < TICKS_PER_DAY {
                streak = last.streak.saturating_add(1).min(3);
            }
        }
        // A busy partner who already agreed to meet deserves a chance to
        // finish before the appointment expires. Repeated refusals last longer.
        let promised = self
            .promise
            .is_some_and(|p| p.provider == who || p.recipient == who);
        let delay = if promised {
            15 * TICKS_PER_MINUTE
        } else if reason.is_none() {
            TICKS_PER_HOUR
        } else {
            RECONSIDER
        };
        if self.retries.len() >= PARTNERS {
            self.retries.remove(0);
        }
        self.retries.push(Retry {
            who,
            at: now,
            until: now + delay * (1u64 << (streak - 1)),
            streak,
            reason,
        });
    }

    fn recall_help(&mut self, who: AgentId, at: u64, service: Service) {
        self.favours
            .retain(|f| f.who != who && at.saturating_sub(f.at) < GRATITUDE);
        if self.favours.len() >= PARTNERS {
            self.favours.remove(0);
        }
        self.favours.push(Favour { who, at, service });
    }

    fn gratitude(&self, who: AgentId, now: u64) -> f32 {
        self.favours.iter().find(|f| f.who == who).map_or(0., |f| {
            1. - now.saturating_sub(f.at).min(GRATITUDE) as f32 / GRATITUDE as f32
        })
    }

    fn cooling(&self, other: AgentId, now: u64, per_partner: bool) -> bool {
        if per_partner {
            if let Some(retry) = self.retries.iter().find(|r| r.who == other) {
                return retry.until > now;
            }
        }
        self.history.iter().rev().any(|&(at, who, outcome)| {
            who == other
                && now.saturating_sub(at) < RECONSIDER
                && matches!(
                    outcome,
                    Outcome::TurnedDown(_) | Outcome::Declined(_) | Outcome::Lapsed(_)
                )
        })
    }
}

fn present(a: &Agent) -> bool {
    a.alive && a.species == Species::Person && !a.leaving && a.caravan.is_none()
}

fn free(a: &Agent, other: AgentId) -> bool {
    a.activity.is_free_to_walk_off()
        || matches!(a.activity, Activity::Talking{with,..} if with == other)
}

fn cost(a: &Agent) -> f32 {
    let n = &a.needs;
    1.0 - n
        .hunger
        .min(n.rest)
        .min(n.thirst)
        .min(n.warmth)
        .clamp(0.0, 1.0)
}

/// Read the recipient's own evidence. A favour already received and a grudge
/// affect the next request in opposite directions. Never create a reciprocal debt here.
pub fn willingness(a: &Agent, other: AgentId, urgency: f32, benefit: f32, now: u64) -> f32 {
    let warmth = a.current_dispositions().unwrap_or_default().warmth;
    let relationship = 0.5 + 0.5 * a.opinion_of(other);
    let owes = f32::from(a.owes.iter().any(|&(id, _)| id == other));
    let other_promise = f32::from(
        a.cooperation
            .promise
            .is_some_and(|p| p.partner(a.id) != other),
    );
    (0.30 * warmth
        + 0.25 * relationship
        + 0.20 * urgency.clamp(0., 1.)
        + 0.15 * owes
        + 0.10 * benefit.clamp(0., 1.)
        - 0.30 * cost(a)
        - 0.20 * other_promise)
        * a.conscience.help_toward(other, now)
}

// One real lesson or portion can make a person more generous later. The
// inclination never stacks. Giving back uses it up without creating a new debt.
fn helped(w: &mut World, giver: usize, taker: usize, service: Service) {
    if w.policy.version < 3 || !w.policy.cooperation {
        return;
    }
    let (by, to) = (w.agents[giver].id, w.agents[taker].id);
    let now = w.meta.tick;
    let giving = &mut w.agents[giver].cooperation;
    let returning = giving.gratitude(to, now) > 0.;
    giving.favours.retain(|f| f.who != to);
    if !returning {
        w.agents[taker].cooperation.recall_help(by, now, service);
    }
}

fn decline(w: &mut World, by: usize, to: usize, reason: Reason) {
    let now = w.meta.tick;
    let (a, b) = (w.agents[by].id, w.agents[to].id);
    if w.policy.version >= 3 && w.policy.cooperation {
        w.agents[by].cooperation.defer(b, now, Some(reason));
        w.agents[to].cooperation.defer(a, now, Some(reason));
    }
    let state = &mut w.agents[by].cooperation;
    state.refused = state.refused.saturating_add(1);
    state.record(now, b, Outcome::Declined(reason));
    w.agents[to]
        .cooperation
        .record(now, a, Outcome::TurnedDown(reason));
}

/// Only a remembered refusal is usable in target selection. A new refusal
/// (e.g. the intended partner has started work) is discovered on arrival.
pub fn welcomes(w: &World, i: usize, other: &Agent) -> bool {
    !w.policy.cooperation
        || !w.agents[i]
            .cooperation
            .cooling(other.id, w.meta.tick, w.policy.version >= 3)
}

/// Only a current sighting can tell the caller that someone is occupied.
/// Otherwise travel to a recent remembered location, never a hidden live one.
pub(crate) fn visit(
    w: &World,
    i: usize,
    other: &Agent,
    max_age: u64,
    range: i32,
) -> Option<TilePos> {
    let a = &w.agents[i];
    let now = w.meta.tick;
    if !welcomes(w, i, other)
        || !present(a)
        || other.id == a.id
        || a.cooperation
            .promise
            .is_some_and(|p| p.partner(a.id) != other.id && p.valid(a, now))
    {
        return None;
    }
    let sight = crate::systems::perceive::sight_radius(w, a, now);
    let visible = a.pos.z == other.pos.z
        && a.pos.dist(other.pos) <= sight
        && line_of_sight(&w.grid, a.pos, other.pos);
    let pos = if visible {
        if !present(other) || !free(other, a.id) {
            return None;
        }
        other.pos
    } else {
        let belief = a.knowledge.get(Known::Agent(other.id))?;
        if now.saturating_sub(belief.seen_tick) > max_age {
            return None;
        }
        // Don't return to a place we can see they have already left.
        if belief.pos.z == a.pos.z
            && belief.pos.dist(a.pos) <= sight
            && line_of_sight(&w.grid, a.pos, belief.pos)
        {
            return None;
        }
        belief.pos
    };
    if a.pos.dist(pos) > range {
        return None;
    }
    if w.policy.version >= 4 {
        if visible && a.pos.dist(pos) <= 2 {
            return Some(a.pos);
        }
        let mut best = None;
        for dx in -1..=1 {
            for dy in -1..=1 {
                let p = pos.offset(dx, dy, 0);
                if !w.grid.in_bounds(p)
                    || !w.grid.walkable(p)
                    || crate::systems::decide::unsafe_ground(w, p)
                    || w.nav.as_ref().is_some_and(|n| !n.reach(a.pos, p))
                    || crate::experience::avoiding(w, a, p)
                    || !line_of_sight(&w.grid, p, pos)
                {
                    continue;
                }
                let cost = (p == pos, a.pos.dist(p));
                if best.is_none_or(|(_, c)| cost < c) {
                    best = Some((p, cost));
                }
            }
        }
        return best.map(|(p, _)| p);
    }
    if a.pos.dist(pos) <= 1 && visible {
        return Some(a.pos);
    }
    let adj = pos.offset(0, 1, 0);
    Some(if w.grid.walkable(adj) { adj } else { pos })
}

pub(crate) fn familiar_help(w: &World, i: usize, who: AgentId) -> f32 {
    if w.policy.version >= 3 && w.policy.cooperation {
        1. + 0.25 * w.agents[i].cooperation.gratitude(who, w.meta.tick)
    } else {
        1.
    }
}

/// The visitor experienced a missed encounter. A listener elsewhere
/// could not have witnessed the attempt and does not remember it.
pub(crate) fn missed(w: &mut World, i: usize, who: AgentId) {
    let a = &w.agents[i];
    if w.policy.version >= 3
        && w.policy.cooperation
        && who != a.id
        && present(a)
        && !a.cooperation.cooling(who, w.meta.tick, true)
    {
        w.agents[i].cooperation.defer(who, w.meta.tick, None);
    }
}

pub(crate) fn consent(w: &mut World, i: usize, j: usize) -> Result<(), &'static str> {
    let (a, b) = (&w.agents[i], &w.agents[j]);
    if i == j
        || !present(a)
        || !present(b)
        || !welcomes(w, i, b)
        || !line_of_sight(&w.grid, a.pos, b.pos)
    {
        let who = b.id;
        missed(w, i, who);
        return Err("conversation unavailable");
    }
    // Recheck safety but do not repeatedly ask an already willing partner.
    if matches!(b.activity, Activity::Talking {with, ..} if with == a.id) {
        return (cost(b) <= 0.92 && cost(a) <= 0.92)
            .then_some(())
            .ok_or("conversation interrupted");
    }
    // The listener may already have tried to meet the visitor unsuccessfully.
    // Check their own readiness at contact, before enrolling either side.
    let reason = if w.policy.version >= 3 && b.cooperation.cooling(a.id, w.meta.tick, true) {
        Reason::Unwilling
    } else if !free(b, a.id) {
        Reason::Busy
    } else if cost(b) > 0.82 {
        Reason::Needs
    } else if b
        .cooperation
        .promise
        .is_some_and(|p| p.partner(b.id) != a.id)
    {
        Reason::Obligation
    } else if b.cooperation.promise.is_some() {
        return Ok(());
    } else if willingness(
        b,
        a.id,
        1.0 - a.needs.social,
        1.0 - b.needs.social,
        w.meta.tick,
    ) * b.talk_weight()
        * b.cheer_weight()
        < 0.14
    {
        Reason::Unwilling
    } else {
        return Ok(());
    };
    decline(w, j, i, reason);
    Err("conversation declined")
}

/// A commitment competes with other choices. No peeking at a partner's live
/// position. If nobody has seen them recently the meeting may have to wait.
pub fn appointment(w: &World, i: usize) -> Option<(AgentId, TilePos, f32)> {
    let a = &w.agents[i];
    let promise = a.cooperation.promise?;
    let now = w.meta.tick;
    let other = promise.partner(a.id);
    let age = now.saturating_sub(promise.made);
    if !w.policy.cooperation
        || !promise.valid(a, now)
        || age < PREPARE
        || cost(a) > 0.65
        || a.cooperation.cooling(other, now, w.policy.version >= 3)
    {
        return None;
    }
    let food = promise.service == Service::BringFood;
    if food && (a.id != promise.provider || portion(w, a.id).is_none()) {
        return None;
    }
    let belief = a.knowledge.map.get(&Known::Agent(other))?;
    let recent = if food {
        TICKS_PER_HOUR
    } else {
        10 * TICKS_PER_MINUTE
    };
    if now.saturating_sub(belief.seen_tick) > recent || a.pos.dist(belief.pos) > 14 {
        return None;
    }
    let at = if w.policy.version >= 3 {
        let partner = w
            .agents
            .get(other.0 as usize)
            .filter(|b| b.id == other)
            .or_else(|| w.agents.iter().find(|b| b.id == other))?;
        visit(w, i, partner, recent, 14)?
    } else {
        let at = belief.pos.offset(0, 1, 0);
        if w.grid.walkable(at) {
            at
        } else {
            belief.pos
        }
    };
    let urgency = (age as f32 / TICKS_PER_DAY as f32).min(1.);
    Some((
        other,
        at,
        (if food { 1.8 } else { 1.0 + 0.5 * urgency }) * belief.confidence,
    ))
}

/// Once a minute build one index of active promises. This covers removal,
/// travel, death, changing communities, missed meetings and independent learning.
pub fn step(w: &mut World) {
    let now = w.meta.tick;
    if !w.policy.cooperation || !now.is_multiple_of(TICKS_PER_MINUTE) {
        return;
    }
    let mut active = BTreeMap::new();
    // Ends still held here, with whether that end's need is already met.
    let mut held = BTreeMap::new();
    for a in &w.agents {
        let Some(p) = a.cooperation.promise else {
            continue;
        };
        if p.valid(a, now) {
            active.insert(a.id, p);
        }
        if p.held(a) {
            held.insert(a.id, (p, a.id == p.recipient && p.met(a)));
        }
    }
    // Someone just removed to an away roster cannot keep a local appointment.
    for a in w.agents.iter_mut().chain(w.overworld.away.iter_mut()) {
        if w.policy.version >= 3 {
            a.cooperation
                .retries
                .retain(|r| now.saturating_sub(r.at) < TICKS_PER_DAY);
            a.cooperation
                .favours
                .retain(|f| now.saturating_sub(f.at) < GRATITUDE);
        }
        let Some(p) = a.cooperation.promise else {
            continue;
        };
        if active.get(&a.id) != Some(&p) || active.get(&p.partner(a.id)) != Some(&p) {
            a.cooperation.promise = None;
            // Met by any route while both are still here: release it, with no
            // lapse against the provider and no cooling for either of them.
            let outcome = if held.get(&p.recipient) == Some(&(p, true))
                && held.get(&p.provider) == Some(&(p, false))
            {
                Outcome::Unneeded(p.service)
            } else {
                if p.provider == a.id {
                    a.cooperation.lapsed = a.cooperation.lapsed.saturating_add(1);
                }
                Outcome::Lapsed(p.service)
            };
            a.cooperation.record(now, p.partner(a.id), outcome);
        }
    }
}

fn tradition(w: &World, a: &Agent) -> f32 {
    if w.policy.version >= 5 {
        return crate::traditions::influence(w, a, &CustomKind::Apprenticeship);
    }
    if !w.policy.culture {
        return 0.;
    }
    w.customs
        .iter()
        .find(|c| {
            !c.lapsed
                && Some(c.community) == a.community
                && c.kind == CustomKind::Apprenticeship
                && c.adopted_by.contains(&a.id)
        })
        .map_or(0., |c| c.intensity)
}

/// A scarce craft is offered by its holder. A learner can also ask about a craft
/// in person. Neither party can delegate a promise or accept two appointments.
pub fn offer(w: &mut World, teacher: usize, pupil: usize, craft: Technique, scarce: bool) -> bool {
    let now = w.meta.tick;
    let (a, b) = (&w.agents[teacher], &w.agents[pupil]);
    let Some(community) = a.community else {
        return false;
    };
    if !w.policy.cooperation
        || teacher == pupil
        || !present(a)
        || !present(b)
        || b.community != Some(community)
        || !a.of_age(now)
        || !b.of_age(now)
        || a.pos.dist(b.pos) > 2
        || !line_of_sight(&w.grid, a.pos, b.pos)
        || !CRAFTS.contains(&craft)
        || !a.techniques.knows(craft)
        || b.techniques.knows(craft)
        || !welcomes(w, teacher, b)
        || !welcomes(w, pupil, a)
    {
        return false;
    }
    let (aid, bid) = (a.id, b.id);
    if a.cooperation
        .promise
        .is_some_and(|p| p.recipient == bid && p.service == Service::Lesson(craft))
    {
        return false;
    }
    for (i, j) in [(teacher, pupil), (pupil, teacher)] {
        let who = &w.agents[i];
        let other = w.agents[j].id;
        let reason = if who.cooperation.promise.is_some() {
            Reason::Obligation
        } else if !free(who, other) {
            Reason::Busy
        } else if cost(who) > 0.68 {
            Reason::Needs
        } else if who.opinion_of(other) < -0.2
            || crate::feuds::across(w, who.id, other)
            || (w.policy.ambitions && who.aims.holds(AimKind::GetEven(other)))
        {
            Reason::Distrust
        } else if i == pupil && crate::systems::crafts::refuses(w, pupil, aid).is_some() {
            Reason::NotInterested
        } else {
            let interest = if i == teacher {
                a.techniques.skill(craft)
            } else if w.policy.ambitions && b.aims.holds(AimKind::MakeFine(Skill::Crafting)) {
                1.
            } else {
                b.current_dispositions().unwrap_or_default().curiosity
            };
            let urgency = if scarce { 1.0 } else { 0.3 };
            if willingness(who, other, urgency, interest, now) * familiar_help(w, i, other)
                + 0.08 * tradition(w, who)
                >= 0.24
            {
                continue;
            }
            Reason::Unwilling
        };
        decline(w, i, j, reason);
        return false;
    }
    let p = Promise {
        provider: aid,
        recipient: bid,
        community,
        service: Service::Lesson(craft),
        made: now,
        expires: now + TICKS_PER_DAY,
    };
    let pos = a.pos;
    let name = b.name.clone();
    agree(w, teacher, pupil, p);
    w.events.push(
        now,
        Some(pos),
        Severity::Minor,
        EventKind::Chose {
            agent: aid,
            what: format!("promised to teach {} to {name}", craft.name()),
            because: if scarce {
                "the only local practitioner of a craft in use"
            } else {
                "agreed to a lesson together"
            }
            .into(),
        },
    );
    true
}

fn agree(w: &mut World, provider: usize, recipient: usize, p: Promise) {
    for (i, other) in [(provider, recipient), (recipient, provider)] {
        let (id, at) = (w.agents[other].id, w.agents[other].pos);
        w.agents[i].cooperation.promise = Some(p);
        w.agents[i].knowledge.note(Known::Agent(id), at, p.made, 0);
    }
    let c = &mut w.agents[provider].cooperation;
    c.accepted = c.accepted.saturating_add(1);
}

fn teach(w: &mut World, teacher: usize, pupil: usize, p: Promise) {
    let Service::Lesson(craft) = p.service else {
        return;
    };
    let now = w.meta.tick;
    let from = format!("taught by {}", w.agents[teacher].name);
    let learner = &mut w.agents[pupil];
    learner.techniques.learn_from(
        craft,
        Learned::Taught,
        crate::systems::crafts::TAUGHT_SKILL,
        now,
        &from,
    );
    learner.cooperation.promise = None;
    learner.cooperation.learned = learner.cooperation.learned.saturating_add(1);
    learner.relate(p.provider, 0.15, 0.08, now);
    let mentor = &mut w.agents[teacher];
    mentor.cooperation.promise = None;
    mentor.cooperation.fulfilled = mentor.cooperation.fulfilled.saturating_add(1);
    mentor.cooperation.taught = mentor.cooperation.taught.saturating_add(1);
    let at = mentor.pos;
    let event = w.events.push(
        now,
        Some(at),
        Severity::Notable,
        EventKind::Taught {
            teacher: p.provider,
            pupil: p.recipient,
            craft: craft.name().into(),
        },
    );
    w.agents[pupil].remember(
        now,
        MemKind::Company,
        Subject::Person(p.provider),
        0.4,
        0.5,
        Some(event),
    );
    helped(w, teacher, pupil, p.service);
    if w.policy.culture {
        if w.policy.traditions() {
            crate::traditions::lesson(w, teacher, pupil, craft, event);
        } else if w.policy.version < 5 {
            renew(w, teacher, pupil, p, event);
        }
    }
    w.agents[teacher]
        .cooperation
        .record(now, p.recipient, Outcome::Taught(craft));
    w.agents[pupil]
        .cooperation
        .record(now, p.provider, Outcome::Learned(craft));
}

// Only repeated successful teaching forms a practice. Holders are participants
// and witnesses, followed by those who take it up at the hearth.
fn renew(w: &mut World, teacher: usize, pupil: usize, p: Promise, event: EventId) {
    let Service::Lesson(craft) = p.service else {
        return;
    };
    let now = w.meta.tick;
    let existing = w.customs.iter().position(|c| {
        !c.lapsed && c.community == p.community && c.kind == CustomKind::Apprenticeship
    });
    let index = if let Some(idx) = existing {
        idx
    } else {
        let mentor = &w.agents[teacher];
        let watched_as_child = w.policy.version >= 3
            && w.policy.learning
            && mentor.of_age(now)
            && mentor.techniques.list.iter().any(|k| {
                k.technique == craft && k.learned == Learned::Watched && !mentor.of_age(k.since)
            });
        if !watched_as_child
            && !mentor.cooperation.history.iter().any(|&(tick, _, r)| {
                now.saturating_sub(tick) < 5 * TICKS_PER_DAY
                    && matches!(r, Outcome::Learned(_) | Outcome::Taught(_))
            })
        {
            return;
        }
        let source = if watched_as_child {
            "watching it as a child"
        } else {
            "an earlier lesson"
        };
        let narrative = format!(
            "{} passed {} on to {} after {source}.",
            mentor.name,
            craft.name(),
            w.agents[pupil].name
        );
        crate::systems::culture::add_custom(
            w,
            p.community,
            CustomKind::Apprenticeship,
            event,
            now,
            narrative,
        );
        let idx = w.customs.len() - 1;
        w.customs[idx].adopted_by.clear();
        idx
    };
    let present = crate::mind::perception::witnesses(w, w.agents[teacher].pos, 4, true);
    let c = &mut w.customs[index];
    c.intensity = (c.intensity + 0.1).min(1.0);
    for idx in present {
        let a = &w.agents[idx];
        if a.community == Some(p.community)
            && !c.adopted_by.contains(&a.id)
            && (idx == teacher || idx == pupil || a.opinion_of(p.provider) >= 0.1)
        {
            c.adopted_by.push(a.id);
        }
    }
}

/// Working beside a willing trainee can fulfil the invitation before they
/// meet to discuss the craft again. Check sight and availability at the worksite.
pub(crate) fn demonstrate(w: &mut World, teacher: usize, craft: Technique) {
    let a = &w.agents[teacher];
    let Some(p) = a.cooperation.promise else {
        return;
    };
    let now = w.meta.tick;
    if p.service != Service::Lesson(craft)
        || p.provider != a.id
        || !p.valid(a, now)
        || now.saturating_sub(p.made) < PREPARE
    {
        return;
    }
    if let Some(pupil) = w.agents.iter().position(|b| {
        b.id == p.recipient
            && p.valid(b, now)
            && free(b, a.id)
            && cost(b) <= 0.8
            && a.pos.dist(b.pos) <= 4
            && line_of_sight(&w.grid, a.pos, b.pos)
    }) {
        teach(w, teacher, pupil, p);
    }
}

// Only their most recent quarrel with this person counts. The receipt is tied
// to that judgement, so rotating the short history cannot award amends twice.
fn apologise(w: &mut World, i: usize, j: usize) -> bool {
    use crate::mind::conscience::Stance;
    let now = w.meta.tick;
    let (a, b) = (&w.agents[i], &w.agents[j]);
    let Some(last) = a
        .conscience
        .judgements
        .iter()
        .rev()
        .find(|q| q.other == b.id)
    else {
        return false;
    };
    let Some((judged, Stance::Regret, found)) = last.judged else {
        return false;
    };
    let (by, to, at) = (a.id, b.id, last.at);
    if now.saturating_sub(judged) > 5 * TICKS_PER_DAY
        || a.cooperation.addressed.contains(&(to, at))
        || willingness(a, to, 0.5, 0.5, now) < 0.24
        || crate::feuds::across(w, by, to)
    {
        return false;
    }
    let accepts = b.opinion_of(by) >= -0.3
        && willingness(b, by, 0.25, 0.4, now) >= 0.22
        && !(w.policy.ambitions && b.aims.holds(AimKind::GetEven(by)));
    let event = w.events.push(
        now,
        Some(a.pos),
        Severity::Minor,
        EventKind::Chose {
            agent: by,
            what: format!("apologised to {}", b.name),
            because: format!(
                "regretted quarrelling after seeing {} was {}",
                b.name,
                found.words()
            ),
        },
    );
    let actor = &mut w.agents[i];
    actor.cooperation.addressed.retain(|&(id, at)| {
        actor
            .conscience
            .judgements
            .iter()
            .any(|q| q.other == id && q.at == at)
    });
    actor.cooperation.addressed.push((to, at));
    actor
        .cooperation
        .record(now, to, Outcome::Apologised(accepts));
    let recipient = &mut w.agents[j];
    recipient
        .cooperation
        .record(now, by, Outcome::HeardApology(accepts));
    if accepts {
        recipient.relate(by, 0.10, 0.02, now);
        recipient.remember(
            now,
            MemKind::Company,
            Subject::Person(by),
            0.3,
            0.4,
            Some(event),
        );
        // Restitution uses only the giver's spare, unclaimed food. A refused
        // apology never authorises a transfer or changes an opinion by itself.
        if !share_food(w, i, j, false) {
            request_food(w, i, j);
        }
    }
    true
}

// A past student can introduce a new one to a teacher they personally learned
// from. Knowing a name alone cannot locate an unseen or absent teacher.
fn introduce(w: &mut World, via: usize, learner: usize) -> bool {
    let now = w.meta.tick;
    let (a, b) = (&w.agents[via], &w.agents[learner]);
    if a.community.is_none()
        || a.community != b.community
        || !b.of_age(now)
        || a.opinion_of(b.id) < 0.
        || b.opinion_of(a.id) < 0.
        || cost(b) > 0.65
    {
        return false;
    }
    let Some((id, craft)) = a
        .cooperation
        .history
        .iter()
        .rev()
        .find_map(|&(at, who, r)| {
            let Outcome::Learned(t) = r else { return None };
            if who == b.id
                || b.techniques.knows(t)
                || now.saturating_sub(at) > 5 * TICKS_PER_DAY
                || a.opinion_of(who) < 0.1
                || b.relationships.get(&who).is_some_and(|r| r.met > 0)
                || !a.knowledge.get(Known::Agent(who)).is_some_and(|k| {
                    k.pos.dist(a.pos) <= 2
                        && now.saturating_sub(k.seen_tick) <= 10 * TICKS_PER_MINUTE
                })
            {
                return None;
            }
            Some((who, t))
        })
    else {
        return false;
    };
    let Some(teacher) = w.agents.iter().position(|o| o.id == id) else {
        return false;
    };
    let mentor = &w.agents[teacher];
    if !present(mentor)
        || mentor.community != a.community
        || mentor.cooperation.promise.is_some()
        || !free(mentor, a.id)
        || !mentor.techniques.knows(craft)
        || a.pos.dist(mentor.pos) > 2
        || b.pos.dist(mentor.pos) > 2
        || !line_of_sight(&w.grid, a.pos, mentor.pos)
        || !line_of_sight(&w.grid, b.pos, mentor.pos)
        || !welcomes(w, via, mentor)
        || !welcomes(w, learner, mentor)
        || crate::feuds::across(w, mentor.id, b.id)
    {
        return false;
    }
    for person in [mentor, b] {
        let interest = person.current_dispositions().unwrap_or_default().curiosity;
        if cost(person) > 0.65
            || person.opinion_of(a.id) < 0.
            || willingness(person, a.id, 0.25, interest, now) < 0.23
        {
            return false;
        }
    }
    let facilitator = a.id;
    let student = b.id;
    w.events.push(
        now,
        Some(a.pos),
        Severity::Minor,
        EventKind::Chose {
            agent: facilitator,
            what: format!("introduced {} to {}", b.name, mentor.name),
            because: format!("learned {} from {}", craft.name(), mentor.name),
        },
    );
    w.agents[via]
        .cooperation
        .record(now, student, Outcome::Introduced(id, craft));
    for (x, y) in [(learner, teacher), (teacher, learner)] {
        let (other, pos) = (w.agents[y].id, w.agents[y].pos);
        let person = &mut w.agents[x];
        person.knowledge.note(Known::Agent(other), pos, now, 0);
        person.relate(other, 0., 0.08, now);
        person.met(other, now);
        person
            .cooperation
            .record(now, other, Outcome::MetThrough(facilitator, craft));
    }
    true
}

/// A supervised loan lasts for this encounter. Only a single, unclaimed record
/// may change hands. Study can change knowledge but never consumes a record,
/// so the owner gets that exact object back whether the attempt works or fails.
fn lend_record(w: &mut World, giver: usize, reader: usize) -> bool {
    use crate::items::{ItemKind, ItemPlace};
    let (a, b) = (&w.agents[giver], &w.agents[reader]);
    let now = w.meta.tick;
    let Some(id) = b.aims.wants.iter().find_map(|goal| match goal.kind {
        AimKind::Understand(id) if goal.deadline > now => Some(id),
        _ => None,
    }) else {
        return false;
    };
    if !w.policy.ambitions
        || cost(a) > 0.65
        || cost(b) > 0.65
        || a.opinion_of(b.id) < 0.
        || b.opinion_of(a.id) < 0.
        || a.pos.dist(b.pos) > 1
        || !line_of_sight(&w.grid, a.pos, b.pos)
        || willingness(a, b.id, 0.3, 0.5, now) < 0.24
        || b.work_cooldowns
            .get(&(0x5700_0000 | (id.0 & 0x00FF_FFFF)))
            .is_some_and(|until| *until > now)
        || w.reservations
            .holder(crate::work::ResKey::Item(id))
            .is_some()
    {
        return false;
    }
    let Some(index) = w.items.iter().position(|it| {
        it.id == id
            && it.kind == ItemKind::Record
            && it.count == 1
            && it.kept_by.is_none()
            && it.place == ItemPlace::Carried(a.id)
            && it
                .story
                .as_ref()
                .and_then(|s| s.teaches)
                .is_some_and(|t| !b.techniques.knows(t))
    }) else {
        return false;
    };
    let (owner, borrower) = (a.id, b.id);
    w.items[index].place = ItemPlace::Carried(borrower);
    crate::systems::work::study(w, reader, id);
    w.items[index].place = ItemPlace::Carried(owner);
    w.agents[giver]
        .cooperation
        .record(now, borrower, Outcome::LentRecord(id));
    w.agents[reader]
        .cooperation
        .record(now, owner, Outcome::ReturnedRecord(id));
    true
}

/// Real warm conversations, not projected appointments, transmit knowledge.
pub(crate) fn on_talk(w: &mut World, i: usize, j: usize) {
    let now = w.meta.tick;
    for (teacher, pupil) in [(i, j), (j, i)] {
        let (a, b) = (&w.agents[teacher], &w.agents[pupil]);
        if let Some(p) = a
            .cooperation
            .promise
            .filter(|p| p.provider == a.id && p.recipient == b.id)
        {
            if p.service == Service::BringFood {
                if p.valid(a, now) && p.valid(b, now) && share_food(w, teacher, pupil, true) {
                    w.agents[pupil].cooperation.promise = None;
                    let c = &mut w.agents[teacher].cooperation;
                    c.promise = None;
                    c.fulfilled = c.fulfilled.saturating_add(1);
                }
                return;
            }
            if p.valid(a, now)
                && p.valid(b, now)
                && now.saturating_sub(p.made) >= PREPARE
                && a.pos.dist(b.pos) <= 2
                && cost(a) <= 0.8
                && cost(b) <= 0.8
            {
                teach(w, teacher, pupil, p);
            }
            return;
        }
    }
    if w.agents[i].cooperation.promise.is_none()
        && w.agents[j].cooperation.promise.is_none()
        && (apologise(w, i, j) || apologise(w, j, i))
    {
        return;
    }
    for (giver, taker) in [(i, j), (j, i)] {
        if share_food(w, giver, taker, false) || request_food(w, giver, taker) {
            return;
        }
    }
    if w.agents[i].cooperation.promise.is_some() || w.agents[j].cooperation.promise.is_some() {
        return;
    }
    if lend_record(w, i, j) || lend_record(w, j, i) || introduce(w, i, j) || introduce(w, j, i) {
        return;
    }
    // Start with the craft the teacher knows best. Stable tie break by CRAFTS order.
    for (teacher, pupil) in [(i, j), (j, i)] {
        let (a, b) = (&w.agents[teacher], &w.agents[pupil]);
        let best = CRAFTS
            .into_iter()
            .filter(|&t| a.techniques.knows(t) && !b.techniques.knows(t))
            .max_by(|&x, &y| a.techniques.skill(x).total_cmp(&a.techniques.skill(y)));
        if let Some(t) = best {
            offer(w, teacher, pupil, t, false);
            break;
        }
    }
}

fn portion(w: &World, by: AgentId) -> Option<usize> {
    w.items.iter().position(|it| {
        it.kind.is_food()
            && it.count > 0
            && it.place == crate::items::ItemPlace::Carried(by)
            && it.kept_by.is_none()
            && w.reservations
                .holder(crate::work::ResKey::Item(it.id))
                .is_none()
    })
}

/// Ask during a meeting. No place is reserved. Both can still eat elsewhere.
/// A provider with no remembered source makes no promise.
pub fn request_food(w: &mut World, giver: usize, taker: usize) -> bool {
    let now = w.meta.tick;
    let (a, b) = (&w.agents[giver], &w.agents[taker]);
    let Some(community) = a.community else {
        return false;
    };
    if !w.policy.cooperation
        || giver == taker
        || b.needs.hunger > 0.40
        || b.community != Some(community)
        || !a.of_age(now)
        || !present(a)
        || !present(b)
        || b.cooperation.promise.is_some()
        || !free(a, b.id)
        || !free(b, a.id)
        || a.pos.dist(b.pos) > 2
        || !line_of_sight(&w.grid, a.pos, b.pos)
        || !welcomes(w, taker, a)
        || b.opinion_of(a.id) < -0.2
        || crate::feuds::across(w, a.id, b.id)
        || !crate::plants::food_memories(a)
            .any(|(k, v)| a.pos.dist(v.pos) <= 14 && crate::experience::confidence(w, *k, v) >= 0.4)
    {
        return false;
    }
    let reason = if a.cooperation.promise.is_some() {
        Some(Reason::Obligation)
    } else if cost(a) > 0.45 || a.needs.hunger < 0.7 {
        Some(Reason::Needs)
    } else if willingness(
        a,
        b.id,
        1.0 - b.needs.hunger,
        a.skills.level(Skill::Foraging) / 20.,
        now,
    ) * familiar_help(w, giver, b.id)
        < 0.30
        || a.opinion_of(b.id) < -0.2
    {
        Some(Reason::Unwilling)
    } else {
        None
    };
    if let Some(reason) = reason {
        decline(w, giver, taker, reason);
        return false;
    }
    let promise = Promise {
        provider: a.id,
        recipient: b.id,
        service: Service::BringFood,
        community,
        made: now,
        expires: now + 2 * TICKS_PER_HOUR,
    };
    w.events.push(
        now,
        Some(a.pos),
        Severity::Minor,
        EventKind::Chose {
            agent: a.id,
            what: format!("promised to bring food to {}", b.name),
            because: "asked for help and remembered a place to gather".into(),
        },
    );
    agree(w, giver, taker, promise);
    true
}

/// Ask someone in the way of finished work to step over to `to`. The asker has to see them, be
/// heard, and be on terms to speak to them; whether they go is their own answer, by the same weights as
/// any other favour (`willingness`: their warmth, what they think of the asker and owe them,
/// their needs and promises). `urgency` is how much the work matters, `benefit` how much they
/// have to gain themselves. Someone asleep or busy is not asked, and someone who refused is let
/// be for a while. True if they set off; nobody is moved.
/// People can ask this of each other under any policy: it needs none of the appointments and
/// lessons that `policy.cooperation` turns on.
pub(crate) fn ask_to_make_way(
    w: &mut World,
    asker: usize,
    other: usize,
    to: TilePos,
    urgency: f32,
    benefit: f32,
) -> bool {
    let now = w.meta.tick;
    let (a, b) = (&w.agents[asker], &w.agents[other]);
    if asker == other
        || !present(a)
        || !present(b)
        || b.held.is_some()
        || !free(b, a.id)
        || a.pos.dist(b.pos) > crate::stirring::EARSHOT
        || !crate::systems::culture::can_hear(b)
        || !line_of_sight(&w.grid, a.pos, b.pos)
        || a.cooperation.cooling(b.id, now, w.policy.version >= 3)
        || !crate::mind::telling::willing(a, b.id, crate::feuds::across(w, a.id, b.id))
    {
        return false;
    }
    if willingness(b, a.id, urgency, benefit, now) < 0.30 {
        decline(w, other, asker, Reason::Unwilling);
        return false;
    }
    if !w.path_agent_to(other, to) {
        return false;
    }
    let name = w.agents[asker].name.clone();
    let b = &mut w.agents[other];
    b.set_activity(Activity::Going {
        to,
        then: Box::new(Activity::Loitering {
            ticks_left: 5 * TICKS_PER_MINUTE as u32,
        }),
    });
    let (agent, at) = (b.id, b.pos);
    w.events.push(
        now,
        Some(at),
        Severity::Minor,
        EventKind::Chose {
            agent,
            what: format!("made way for {name}"),
            because: "asked to, so that a wall could be finished".into(),
        },
    );
    true
}

/// The same gate is used at selection and harvest. New personal needs
/// take precedence. Once holding food, return rather than gather more.
pub fn gathering(w: &World, i: usize) -> bool {
    let a = &w.agents[i];
    w.policy.cooperation
        && a.cooperation.promise.is_some_and(|p| {
            p.provider == a.id
                && p.service == Service::BringFood
                && p.valid(a, w.meta.tick)
                && cost(a) <= 0.5
                && a.needs.hunger >= 0.60
                && portion(w, a.id).is_none()
        })
}

// Giving a meal moves a real, personal portion, never a leased stack or a
// store's inventory. The recipient can decide independently whether to eat.
fn share_food(w: &mut World, giver: usize, taker: usize, promised: bool) -> bool {
    let now = w.meta.tick;
    let (a, b) = (&w.agents[giver], &w.agents[taker]);
    if a.needs.hunger < if promised { 0.40 } else { 0.65 }
        || b.needs.hunger > if promised { 0.60 } else { 0.38 }
        || a.pos.dist(b.pos) > 1
        || a.opinion_of(b.id) < -0.2
        || b.opinion_of(a.id) < -0.2
        || (!promised
            && (willingness(a, b.id, 1.0 - b.needs.hunger, 0.0, now)
                * familiar_help(w, giver, b.id)
                < 0.30
                || a.cooperation.promise.is_some()))
        || crate::feuds::across(w, a.id, b.id)
    {
        return false;
    }
    let (by, to) = (a.id, b.id);
    let Some(ix) = portion(w, by) else {
        return false;
    };
    let pos = b.pos;
    let kind = w.items[ix].kind;
    let item = crate::social::give_portion(w, ix, to);
    w.agents[taker]
        .knowledge
        .note(Known::Item(item), pos, now, kind as u16);
    helped(w, giver, taker, Service::BringFood);
    w.agents[giver].owes.retain(|&(id, _)| id != to);
    w.agents[taker].relate(by, 0.2, 0.05, now);
    w.agents[giver]
        .cooperation
        .record(now, to, Outcome::GaveFood);
    w.agents[taker]
        .cooperation
        .record(now, by, Outcome::ReceivedFood);
    true
}

/// Read-only inspection is independent of decision and commitment maintenance.
pub fn explain(w: &World, i: usize) -> Vec<String> {
    let a = &w.agents[i];
    let mut lines = Vec::new();
    let name = |id: AgentId| crate::view::experience::teller_name(w, id).unwrap_or("someone");
    if let Some(p) = a.cooperation.promise {
        let other = name(p.partner(a.id));
        let action = match (p.service, p.provider == a.id) {
            (Service::Lesson(t), true) => format!("Promised {other} a lesson in {}", t.name()),
            (Service::Lesson(t), false) => format!("{other} promised a lesson in {}", t.name()),
            (Service::BringFood, true) => format!("Promised to bring food to {other}"),
            (Service::BringFood, false) => format!("{other} promised to bring food"),
        };
        lines.push(format!(
            "{action} · due day {}",
            1 + p.expires.saturating_sub(w.meta.epoch) / TICKS_PER_DAY
        ));
    }
    for r in a
        .cooperation
        .retries
        .iter()
        .rev()
        .filter(|r| r.until > w.meta.tick)
        .take(2)
    {
        let delay = (r.until - w.meta.tick).div_ceil(TICKS_PER_MINUTE);
        let reason = r.reason.map_or("missed encounter", Reason::words);
        lines.push(format!(
            "Waiting {delay} min before approaching {} again ({reason})",
            name(r.who)
        ));
    }
    for f in a
        .cooperation
        .favours
        .iter()
        .rev()
        .filter(|f| w.meta.tick.saturating_sub(f.at) < GRATITUDE)
        .take(3)
    {
        let help = match f.service {
            Service::Lesson(t) => format!("a lesson in {}", t.name()),
            Service::BringFood => "food".to_owned(),
        };
        lines.push(format!(
            "Remembers {} for {help} on day {} · inclined to help in return",
            name(f.who),
            1 + f.at.saturating_sub(w.meta.epoch) / TICKS_PER_DAY
        ));
    }
    for &(at, who, outcome) in a.cooperation.history.iter().rev() {
        let other = name(who);
        let what = match outcome {
            Outcome::Declined(r) => format!("Declined {other}’s request ({})", r.words()),
            Outcome::TurnedDown(r) => format!("{other} declined ({})", r.words()),
            Outcome::Taught(t) => format!("Taught {} to {other}", t.name()),
            Outcome::Learned(t) => format!("Learned {} from {other}", t.name()),
            Outcome::Lapsed(Service::Lesson(t)) => {
                format!("Lesson with {other} in {} lapsed", t.name())
            }
            Outcome::Lapsed(Service::BringFood) => format!("Food arrangement with {other} ended"),
            Outcome::Unneeded(Service::Lesson(t)) => {
                format!("Lesson with {other} in {} no longer needed", t.name())
            }
            Outcome::Unneeded(Service::BringFood) => {
                format!("Food arrangement with {other} no longer needed")
            }
            Outcome::Apologised(true) => format!("{other} accepted an apology"),
            Outcome::Apologised(false) => format!("{other} declined an apology"),
            Outcome::HeardApology(true) => format!("Accepted an apology from {other}"),
            Outcome::HeardApology(false) => format!("Declined an apology from {other}"),
            Outcome::Introduced(id, t) => {
                format!("Introduced {other} to {} for {}", name(id), t.name())
            }
            Outcome::MetThrough(id, t) => {
                format!("Met {other} through {} for {}", name(id), t.name())
            }
            Outcome::LentRecord(id) => format!("Lent record {} to {other} and got it back", id.0),
            Outcome::ReturnedRecord(id) => {
                format!("Studied and returned record {} to {other}", id.0)
            }
            Outcome::GaveFood => format!("Shared food with {other}"),
            Outcome::ReceivedFood => format!("Received food from {other}"),
        };
        lines.push(format!(
            "Day {} · {what}",
            1 + at.saturating_sub(w.meta.epoch) / TICKS_PER_DAY
        ));
    }
    lines
}
