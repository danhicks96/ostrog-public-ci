//! What a person is reaching for (OST-324 and the slices after it): up to three wants held at
//! once, each formed from a recorded cause (never from dice alone), each with a deadline,
//! scored through the decision policy when enabled. A want is one person's
//! own, so it lives on the agent and is lost with them.
//!
//! Generation runs once a game day (`step`); `progress` is a pure reading of world state.

use crate::agents::Species;
use crate::events::{EventKind, Severity};
use crate::ids::AgentId;
use crate::mind::skills::Skill;
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::work::DesignationKind;
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Minute of the day the wants are looked at, a little after the community's proposals.
pub const AT: u64 = 8 * TICKS_PER_HOUR + 41;
pub const MAX_WANTS: usize = 3;
pub const MAX_DONE: usize = 8;

/// What is wanted. Append-only: saves name the variants.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AimKind {
    /// A bed of their own, after nights on the ground.
    OwnBed,
    /// To win over someone liked who is also unpaired.
    Win(AgentId),
    /// To get even with someone who did them a lasting wrong.
    GetEven(AgentId),
    /// To make something fine in a craft they are already good at.
    MakeFine(Skill),
    SecureFood,
    Belong,
    CareFor(AgentId),
    Reconcile(AgentId),
    Train(u32),
    Master(Skill),
    Finish(crate::work::DesignationId),
    Understand(crate::ids::ItemId),
    NearFamily(crate::ids::TilePos),
    Household,
    GatheringPlace,
    Revisit(crate::ids::TilePos),
    Carve,
    EarnRole,
}

impl AimKind {
    pub fn name(self) -> &'static str {
        match self {
            AimKind::OwnBed => "own_bed",
            AimKind::Win(_) => "win",
            AimKind::GetEven(_) => "get_even",
            AimKind::MakeFine(_) => "make_fine",
            AimKind::SecureFood => "secure_food",
            AimKind::Belong => "belong",
            AimKind::CareFor(_) => "care_for",
            AimKind::Reconcile(_) => "reconcile",
            AimKind::Train(_) => "train",
            AimKind::Master(_) => "master",
            AimKind::Finish(_) => "finish",
            AimKind::Understand(_) => "understand",
            AimKind::NearFamily(_) => "near_family",
            AimKind::Household => "household",
            AimKind::GatheringPlace => "gathering_place",
            AimKind::Revisit(_) => "revisit",
            AimKind::Carve => "carve",
            AimKind::EarnRole => "earn_role",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AimState {
    Active,
    Met,
    Expired,
}

impl AimState {
    pub fn name(self) -> &'static str {
        match self {
            AimState::Active => "active",
            AimState::Met => "met",
            AimState::Expired => "expired",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Aim {
    pub kind: AimKind,
    pub since: u64,
    pub deadline: u64,
    pub state: AimState,
}

/// Three active wants at most and the last eight ended: bounded however long they live.
#[derive(Clone, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct Aims {
    pub wants: Vec<Aim>,
    pub done: Vec<Aim>,
}

impl Aims {
    pub fn holds(&self, kind: AimKind) -> bool {
        self.wants.iter().any(|a| a.kind == kind)
    }

    /// Add a want if there is room and it is not already held. True when taken.
    pub fn take(&mut self, kind: AimKind, now: u64, days: u64) -> bool {
        if self.wants.len() >= MAX_WANTS || self.holds(kind) {
            return false;
        }
        self.wants.push(Aim {
            kind,
            since: now,
            deadline: now + days * TICKS_PER_DAY,
            state: AimState::Active,
        });
        true
    }

    /// End a want with a state; the ended list keeps the last `MAX_DONE`.
    pub fn end(&mut self, i: usize, state: AimState) {
        let mut a = self.wants.remove(i);
        a.state = state;
        self.done.push(a);
        while self.done.len() > MAX_DONE {
            self.done.remove(0);
        }
    }
}

/// How near a want is to being met, 0..1, from world state alone (OST-335): no RNG, no writes
/// (D55). Only the want's end reads 1; a reading short of it stays below 1, so the daily look
/// never closes a want that has not happened. Wants whose end is an event (getting even) read
/// 0 here; a later slice closes them from the record.
pub fn progress(w: &World, i: usize, aim: &Aim) -> f32 {
    let a = &w.agents[i];
    match aim.kind {
        AimKind::OwnBed => {
            // A sleeping place standing that is theirs (#1089). Until beds are claimed (#1090), a
            // night in a bed after the nights on the ground counts as well.
            let owned = w
                .structures
                .iter()
                .any(|s| s.owner == Some(a.id) && s.kind.is_sleeping_place() && s.progress >= 1.0);
            if owned || (!w.policy.projects && a.rough_nights == 0) {
                1.0
            } else {
                // Short of that: how much has been brought to an order of their own for one.
                w.designations
                    .iter()
                    .filter(|d| {
                        !d.done
                            && d.owner == Some(a.id)
                            && matches!(d.kind, DesignationKind::BuildStructure(k, _) if k.is_sleeping_place())
                    })
                    .map(brought)
                    .fold(0.0, f32::max)
                    .min(NEAR)
            }
        }
        AimKind::NearFamily(at) => f32::from(w.structures.iter().any(|s| {
            s.owner == Some(a.id)
                && s.kind.is_sleeping_place()
                && s.progress >= 1.
                && s.pos.dist(at) <= 5
        })),
        AimKind::Household => f32::from(w.structures.iter().any(|s| {
            s.owner == Some(a.id)
                && s.kind.is_sleeping_place()
                && s.progress >= 1.
                && crate::building::roofed(w, s.pos)
        })),
        AimKind::GatheringPlace => f32::from(
            a.community
                .and_then(|c| crate::systems::culture::hearth_of(w, c))
                .is_some(),
        ),
        AimKind::Revisit(at) => f32::from(a.pos.dist(at) <= 1),
        AimKind::Carve => f32::from(
            w.engravings
                .values()
                .any(|e| e.carver == a.id && e.carved >= aim.since),
        ),
        AimKind::EarnRole => {
            if a.role.is_some() {
                1.
            } else {
                (a.duties.minutes.iter().copied().max().unwrap_or(0) as f32
                    / crate::duties::DUTY_MINUTES as f32)
                    .min(NEAR)
            }
        }
        AimKind::Win(x) => {
            if a.partner == Some(x) {
                1.0
            } else {
                // How well the holder has come to know x, never x's hidden mind.
                let known = a.relationships.get(&x).map_or(0.0, |r| r.familiarity);
                (known / 0.8).clamp(0.0, NEAR)
            }
        }
        AimKind::GetEven(x) | AimKind::Reconcile(x) => {
            if w.policy.ambitions
                && a.relationships
                    .get(&x)
                    .is_some_and(|r| r.met > aim.since && r.opinion >= 0.0)
            {
                1.0
            } else {
                0.0
            }
        }
        AimKind::SecureFood => a.community.map_or(0., |c| {
            (crate::systems::settlement::food_days(w, c) / 2.).clamp(0., 1.)
        }),
        AimKind::Belong => a
            .relationships
            .values()
            .filter(|r| r.met > aim.since && r.opinion > 0.)
            .map(|r| (r.familiarity / 0.35).clamp(0., 1.))
            .fold(0., f32::max),
        // The child is well and their parent knows it (#1661): they have laid eyes on them since
        // taking the want up, or been told by someone who had, within the hour (the span in which
        // the want was formed from a sighting), so a child who got well where nobody looked, or is
        // well somewhere out of sight, leaves the want open. The world knowing is not the parent
        // knowing; and whoever tended the child, the parent is relieved by what they have learned.
        AimKind::CareFor(x) => {
            let now = w.meta.tick;
            let news = a
                .knowledge
                .get(crate::mind::Known::Agent(x))
                .is_some_and(|b| {
                    b.seen_tick > aim.since && now.saturating_sub(b.seen_tick) < TICKS_PER_HOUR
                });
            f32::from(
                news && w
                    .agents
                    .iter()
                    .any(|p| p.id == x && p.alive && !p.body.needs_care()),
            )
        }
        AimKind::Train(count) => f32::from(a.cooperation.taught >= count),
        AimKind::Master(skill) => (a.skills.level(skill) / 8.).clamp(0., 1.),
        AimKind::Finish(id) => w.designations.iter().find(|d| d.id == id).map_or_else(
            || {
                f32::from(a.intent.history.iter().any(|r| {
                    r.tick >= aim.since
                        && r.target.purpose == crate::intent::Purpose::Work
                        && r.target.id == Some(id.0)
                        && r.outcome == crate::intent::Outcome::Completed
                }))
            },
            |d| {
                if d.done {
                    1.
                } else {
                    (1. - d.work_left as f32 / d.work_total.max(1) as f32).clamp(0., NEAR)
                }
            },
        ),
        AimKind::Understand(id) => f32::from(
            w.items
                .iter()
                .find(|it| it.id == id)
                .and_then(|it| it.story.as_ref()?.teaches)
                .is_some_and(|t| a.techniques.knows(t)),
        ),
        // The finest piece they have made since taking the want up, against a piece fine
        // enough to be named (legend.rs). Only storied pieces carry their maker.
        AimKind::MakeFine(Skill::Crafting) => w
            .items
            .iter()
            .filter(|it| {
                it.story
                    .as_ref()
                    .is_some_and(|s| s.maker == Some(a.id) && s.made >= aim.since)
            })
            .map(|it| it.quality / crate::legend::FINE)
            .fold(0.0, f32::max)
            .clamp(0.0, 1.0),
        // Nothing records who cooked a meal or raised a wall: the skill stands in until it is.
        AimKind::MakeFine(s) => (a.skills.level(s) / 12.0).clamp(0.0, 1.0),
    }
}

/// The most a reading short of the want's end can be.
const NEAR: f32 = 0.95;

/// The share of an order's materials brought so far, 0..1.
fn brought(d: &crate::work::Designation) -> f32 {
    let (have, need) = d.requirements.iter().fold((0u32, 0u32), |(h, n), r| {
        (h + r.delivered.min(r.needed), n + r.needed)
    });
    if need == 0 {
        0.0
    } else {
        have as f32 / need as f32
    }
}

/// The census of wants at one moment (OST-326): who holds what, and how wants have ended.
/// Read-only, for the `aims_census` example and its test.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Census {
    /// Living grown people.
    pub adults: usize,
    /// Of them, those holding at least one want.
    pub holding: usize,
    /// Active wants by kind.
    pub by_kind: BTreeMap<&'static str, usize>,
    /// Days each active want has been held so far, sorted.
    pub days_held: Vec<u64>,
    /// Ended wants by how they ended.
    pub ended: BTreeMap<&'static str, usize>,
}

impl Census {
    /// Median days an active want has been held so far; 0 when none is held.
    pub fn median_days(&self) -> u64 {
        self.days_held
            .get(self.days_held.len() / 2)
            .copied()
            .unwrap_or(0)
    }
}

pub fn census(w: &World) -> Census {
    let now = w.meta.tick;
    let mut c = Census::default();
    for a in w.agents.iter().filter(|a| a.alive && a.of_age(now)) {
        c.adults += 1;
        if !a.aims.wants.is_empty() {
            c.holding += 1;
        }
        for aim in &a.aims.wants {
            *c.by_kind.entry(aim.kind.name()).or_default() += 1;
            c.days_held
                .push(now.saturating_sub(aim.since) / TICKS_PER_DAY);
        }
        for aim in &a.aims.done {
            *c.ended.entry(aim.state.name()).or_default() += 1;
        }
    }
    c.days_held.sort_unstable();
    c
}

pub fn step(w: &mut World) {
    // scaffold: forces daily aim pass at hour 8 plus 41 ticks.
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != AT {
        return;
    }
    let day = tick / TICKS_PER_DAY;
    for i in 0..w.agents.len() {
        {
            let a = &w.agents[i];
            if !a.alive
                || a.species != Species::Person
                || a.community.is_none()
                || a.caravan.is_some()
                || !a.of_age(tick)
            {
                continue;
            }
        }
        // Close what is met or out of time.
        let mut k = 0;
        while k < w.agents[i].aims.wants.len() {
            let aim = w.agents[i].aims.wants[k];
            if progress(w, i, &aim) >= 1.0 {
                w.agents[i].aims.end(k, AimState::Met);
            } else if tick >= aim.deadline {
                w.agents[i].aims.end(k, AimState::Expired);
            } else {
                k += 1;
            }
        }
        if w.agents[i].aims.wants.len() >= MAX_WANTS {
            continue;
        }
        let mut r = stream(
            w.meta.seed,
            &[purpose::AIMS, u64::from(w.agents[i].id.0), day],
        );
        if let Some((kind, days, because)) = form(w, i, &mut r) {
            if w.policy.ambitions
                && w.agents[i]
                    .aims
                    .done
                    .iter()
                    .any(|x| x.kind == kind && tick <= x.deadline.saturating_add(TICKS_PER_DAY))
            {
                continue;
            }
            if w.agents[i].aims.take(kind, tick, days) {
                let who = w.agents[i].id;
                let what = describe(w, i, kind);
                w.events.push(
                    tick,
                    Some(w.agents[i].pos),
                    Severity::Minor,
                    EventKind::AimTaken {
                        agent: who,
                        what,
                        because,
                    },
                );
            }
        }
    }
}

/// The first want a person's recorded past gives rise to today, if any (at most one a day).
fn form(w: &World, i: usize, r: &mut impl Rng) -> Option<(AimKind, u64, String)> {
    // scaffold: forces win candidates exclude existing partners.
    let a = &w.agents[i];
    let tick = w.meta.tick;
    // A bed of their own: two or more nights on the ground running.
    if a.rough_nights >= 2
        && !a.aims.holds(AimKind::OwnBed)
        && (!w.policy.ambitions
            || !w
                .structures
                .iter()
                .any(|s| s.owner == Some(a.id) && s.kind.is_sleeping_place() && s.progress >= 1.))
    {
        return Some((
            AimKind::OwnBed,
            10,
            format!("{} nights on the ground", a.rough_nights),
        ));
    }
    let d = a.dispositions.unwrap_or_default();
    // To get even: a lasting wrong remembered of a person, no love left, and a cold heart.
    let mut grudge: Option<(AgentId, f32)> = None;
    for m in &a.memories.long {
        if m.kind != crate::mind::memory::MemKind::Hardship || m.valence > -0.6 {
            continue;
        }
        if let crate::mind::memory::Subject::Person(x) = m.subject {
            if x != a.id
                && a.opinion_of(x) <= -0.3
                && a.partner != Some(x)
                && !a.children.contains(&x)
                && w.agents.iter().any(|o| o.id == x && o.alive)
                && !a.aims.holds(AimKind::GetEven(x))
                && grudge.is_none_or(|(_, v)| m.valence < v)
            {
                grudge = Some((x, m.valence));
            }
        }
    }
    if let Some((x, _)) = grudge {
        if d.warmth < 0.5
            && crate::check::check(
                w,
                "aims.form",
                None,
                &mut *r,
                crate::check::Mode::Float32(0.1 * (1.5 - d.warmth)),
            )
            .passed
        {
            return Some((
                AimKind::GetEven(x),
                30,
                "a wrong they have not forgiven".to_string(),
            ));
        }
    }
    // To win someone over: an unpaired neighbour liked well and known well.
    if a.partner.is_none() {
        let pick = w
            .agents
            .iter()
            .filter(|o| {
                o.alive
                    && o.id != a.id
                    && o.partner.is_none()
                    && o.community == a.community
                    && o.of_age(tick)
                    && a.opinion_of(o.id) >= 0.6
                    && !a.aims.holds(AimKind::Win(o.id))
                    && if w.policy.ambitions {
                        crate::systems::decide::suitable(w, i, o.id)
                    } else {
                        crate::systems::life::family_allows_pairing(w, a, o)
                    }
            })
            .max_by(|p, q| {
                a.opinion_of(p.id)
                    .partial_cmp(&a.opinion_of(q.id))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        if let Some(o) = pick {
            if crate::check::check(
                w,
                "aims.form.2",
                None,
                &mut *r,
                crate::check::Mode::Float32(0.1 * (0.5 + d.sociability)),
            )
            .passed
            {
                return Some((
                    AimKind::Win(o.id),
                    20,
                    "they think the world of them".into(),
                ));
            }
        }
    }
    // To make something fine: skilled already, and industrious.
    for s in [Skill::Crafting, Skill::Construction, Skill::Cooking] {
        if a.skills.level(s) >= 8.0
            && d.industry >= 0.6
            && !a.aims.holds(AimKind::MakeFine(s))
            && crate::check::check(
                w,
                "aims.form.3",
                None,
                &mut *r,
                crate::check::Mode::Float32(0.1),
            )
            .passed
        {
            return Some((AimKind::MakeFine(s), 30, "they are good at it".into()));
        }
    }
    if w.policy.ambitions {
        return additional(w, i);
    }
    None
}

// Daily, derived from recorded contacts, promises and work. Use the same
// capacity and deadlines as the older wants. Avoid cycling expired wants.
fn additional(w: &World, i: usize) -> Option<(AimKind, u64, String)> {
    use crate::mind::Known;
    use AimKind::*;
    let a = &w.agents[i];
    let now = w.meta.tick;
    let d = a.current_dispositions().unwrap_or_default();
    let available = |k| {
        !a.aims.holds(k)
            && !a
                .aims
                .done
                .iter()
                .any(|x| x.kind == k && now <= x.deadline.saturating_add(TICKS_PER_DAY))
    };
    let cid = a.community?;
    for &id in &a.children {
        if available(CareFor(id))
            && a.knowledge
                .get(Known::Agent(id))
                .is_some_and(|b| now.saturating_sub(b.seen_tick) < TICKS_PER_HOUR)
            && w.agents
                .iter()
                .any(|p| p.id == id && p.alive && p.community == Some(cid) && p.body.needs_care())
        {
            return Some((
                CareFor(id),
                2,
                "they saw that their child needed care".into(),
            ));
        }
    }
    if a.cooperation.promise.is_some_and(|p| {
        p.provider == a.id && matches!(p.service, crate::cooperation::Service::Lesson(_))
    }) && available(Train(a.cooperation.taught + 1))
    {
        return Some((
            Train(a.cooperation.taught + 1),
            2,
            "they agreed to teach a lesson".into(),
        ));
    }
    if d.industry > 0.5
        && available(SecureFood)
        && crate::systems::settlement::food_days(w, cid) < 1.0
    {
        return Some((SecureFood, 4, "less than a day of food in store".into()));
    }
    if d.warmth > 0.55 {
        for (&id, r) in &a.relationships {
            if r.familiarity > 0.4
                && r.opinion < 0.
                && r.opinion > -0.3
                && available(Reconcile(id))
                && !a.aims.holds(GetEven(id))
            {
                return Some((
                    Reconcile(id),
                    5,
                    "they had fallen out with someone familiar".into(),
                ));
            }
        }
    }
    if a.needs.social < 0.4 && available(Belong) {
        return Some((Belong, 4, "they were lonely".into()));
    }
    if d.curiosity > 0.6 {
        for (k, b) in a
            .knowledge
            .iter_kind(|k| matches!(k, Known::Item(_)))
            .take(16)
        {
            let Known::Item(id) = *k else { continue };
            if available(Understand(id))
                && b.confidence >= 0.9
                && w.items
                    .iter()
                    .find(|it| it.id == id)
                    .and_then(|it| it.story.as_ref()?.teaches)
                    .is_some_and(|t| !a.techniques.knows(t))
            {
                return Some((
                    Understand(id),
                    4,
                    "they had seen a piece of unfamiliar craft".into(),
                ));
            }
        }
    }
    if d.industry > 0.55 {
        for job in &w.designations {
            if job.community == Some(cid)
                && job.owner.is_none()
                && !job.done
                && job.work_left < job.work_total
                && now.saturating_sub(job.created) > TICKS_PER_DAY
                && a.pos.dist(job.pos) < 10
                // Only a job they can see is one they know of (#1656): nothing tells a settler
                // of work behind rock.
                && a.pos.z == job.pos.z
                && crate::mind::perception::line_of_sight(&w.grid, a.pos, job.pos)
                && available(Finish(job.id))
            {
                return Some((
                    Finish(job.id),
                    3,
                    "unfinished work nearby had stood for a day".into(),
                ));
            }
        }
    }
    for skill in [
        Skill::Crafting,
        Skill::Construction,
        Skill::Cooking,
        Skill::Farming,
    ] {
        if (4.0..8.).contains(&a.skills.level(skill))
            && d.curiosity > 0.65
            && available(Master(skill))
        {
            return Some((
                Master(skill),
                10,
                "practice had given them a grounding in the work".into(),
            ));
        }
    }
    // A sleeping site preference can refine an existing shelter project. A remembered
    // family location is fixed when forming the goal, never updated from a live position.
    if w.policy.projects && a.aims.holds(OwnBed) {
        if let Some(pos) = a
            .partner
            .and_then(|x| a.knowledge.get(Known::Agent(x)))
            .filter(|b| now.saturating_sub(b.seen_tick) < TICKS_PER_DAY)
            .map(|b| b.pos)
        {
            if available(NearFamily(pos))
                && !a.aims.wants.iter().any(|t| matches!(t.kind, NearFamily(_)))
            {
                return Some((
                    NearFamily(pos),
                    5,
                    "they wanted to sleep near their partner".into(),
                ));
            }
        }
        if d.independence > 0.65 && available(Household) {
            return Some((
                Household,
                8,
                "they wanted their own place under a roof".into(),
            ));
        }
    }
    if w.policy.projects
        && d.sociability > 0.65
        && available(GatheringPlace)
        && crate::systems::culture::hearth_of(w, cid).is_none()
        && a.community.is_some_and(|c| {
            w.communities
                .iter()
                .any(|site| site.id == c && site.home.dist(a.pos) <= 12)
        })
    {
        return Some((
            GatheringPlace,
            6,
            "there was no hearth at home to gather round".into(),
        ));
    }
    if d.curiosity > 0.5
        && available(Carve)
        && w.designations.iter().any(|job| {
            !job.done
                && job.community == Some(cid)
                && matches!(job.kind, DesignationKind::Engrave)
                && job.owner.is_none_or(|x| x == a.id)
        })
    {
        return Some((Carve, 4, "a wall was waiting to be carved".into()));
    }
    if d.industry > 0.6
        && a.role.is_none()
        && a.duties.minutes.iter().any(|&m| m >= 30)
        && available(EarnRole)
    {
        return Some((EarnRole, 6, "they had begun to contribute regularly".into()));
    }
    if d.curiosity > 0.6 {
        // Only a move the agent can remember through a known landmark nearby.
        for site in w.left_sites.iter().rev().take(4) {
            if site.community == cid
                && site.left >= a.came
                && site.left > now.saturating_sub(5 * TICKS_PER_DAY)
                && (6..=40).contains(&a.pos.dist(site.home))
                && available(Revisit(site.home))
                && a.knowledge
                    .iter_kind(|k| matches!(k, Known::Structure(_)))
                    .any(|(_, b)| b.seen_tick <= site.left && b.pos.dist(site.home) <= 5)
            {
                return Some((
                    Revisit(site.home),
                    4,
                    "they remembered the camp they left".into(),
                ));
            }
        }
    }
    None
}

fn describe(w: &World, i: usize, kind: AimKind) -> String {
    let name = |x: AgentId| {
        w.agents
            .iter()
            .find(|o| o.id == x)
            .map_or_else(|| "someone".to_string(), |o| o.name.clone())
    };
    match kind {
        AimKind::OwnBed => "a bed of their own".to_string(),
        AimKind::Win(x) => format!("to win {}", name(x)),
        AimKind::GetEven(x) => format!("to get even with {}", name(x)),
        AimKind::MakeFine(s) => format!("to make something fine ({s:?})"),
        AimKind::SecureFood => "two days of food in store".into(),
        AimKind::Belong => "to make a friend".into(),
        AimKind::CareFor(x) => format!("to look after {}", name(x)),
        AimKind::Reconcile(x) => format!("to make peace with {}", name(x)),
        AimKind::Train(_) => "to pass on a craft".into(),
        AimKind::Master(s) => format!("to become proficient in {s:?}"),
        AimKind::Finish(id) => format!("to finish work #{}", id.0),
        AimKind::Understand(id) => {
            // Record only the kind the learner recognized at the time. The item's
            // hidden technique, maker and later whereabouts are not part of the aim.
            let belief = w.agents[i]
                .knowledge
                .get(crate::mind::knowledge::Known::Item(id));
            let item = w.items.iter().find(|it| it.id == id && it.count > 0);
            match (belief, item) {
                (Some(b), Some(it)) if b.confidence >= 0.9 && b.tag == it.kind as u16 => {
                    format!("studying the {}", it.kind.label_for_count(1))
                }
                _ => "studying an unfamiliar object".into(),
            }
        }
        AimKind::NearFamily(at) => format!("a sleeping place near family at {at}"),
        AimKind::Household => "a place of their own under a roof".into(),
        AimKind::GatheringPlace => "a hearth where people can gather".into(),
        AimKind::Revisit(at) => format!("to revisit their former camp at {at}"),
        AimKind::Carve => "to carve something beautiful".into(),
        AimKind::EarnRole => "to earn a role in the community".into(),
    }
}

// The chance that a want slips from mind on a given day, and the chance that something brings
// it back. Kept from the retired `mind/intentions.rs` (OST-325; the rest of it is in git history
// at 9056d7e); nothing calls them yet. Forgetting itself is OST-343.

/// Calculate the chance of slipping (forgetting) an intention.
///
/// Factors:
/// - fatigue: 1.0 - rest (lower rest = higher fatigue)
/// - stress: worst need pressure (higher = more stress)
/// - distraction: number of active problems (more = more distracted)
/// - disposition: traits that affect attention (e.g., absentminded)
pub fn slip_chance(
    fatigue: f32,
    stress: f32,
    distraction: f32,
    disposition: f32,
    intention_strength: f32,
) -> f32 {
    // Base slip chance: small (1% for a rested, unstressed person)
    let base = 0.01;

    // Fatigue effect: tired people forget more
    let fatigue_factor = 1.0 + fatigue * 2.0;

    // Stress effect: stressed people forget more
    let stress_factor = 1.0 + stress * 1.5;

    // Distraction effect: busy people forget more
    let distraction_factor = 1.0 + distraction * 0.5;

    // Disposition effect: absentminded people forget more
    let disposition_factor = 1.0 + disposition * 1.0;

    // Intention strength: stronger intentions are harder to forget
    let strength_factor = 1.0 - intention_strength * 0.5;

    let chance = base * fatigue_factor * stress_factor * distraction_factor * disposition_factor;

    // Cap at a reasonable maximum (10% for a very bad day), then let a strong intention
    // lower it, so the strength still matters on the worst days.
    chance.min(0.10) * strength_factor
}

/// Calculate the chance of being reminded about an intention.
///
/// Factors:
/// - proximity to trigger: closer to trigger = more likely to be reminded
/// - stimulus strength: stronger stimuli are more likely to trigger memory
/// - intention strength: stronger intentions are more likely to be remembered
pub fn remind_chance(
    proximity_to_trigger: f32,
    stimulus_strength: f32,
    intention_strength: f32,
) -> f32 {
    let base = 0.07;
    let proximity_factor = proximity_to_trigger;
    let stimulus_factor = 1.0 + stimulus_strength * 0.5;
    let strength_factor = 1.0 + intention_strength * 0.3;

    let chance = base * proximity_factor * stimulus_factor * strength_factor;
    chance.min(0.50)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::TilePos;
    use crate::items::{ItemKind, ItemPlace};
    use crate::structures::StructureKind;
    use crate::world::gen::GenParams;
    use crate::world::Material;

    /// Three founders on flat ground; their indices.
    fn party() -> (World, Vec<usize>) {
        let mut w = World::generate(1901, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.founding_site = TilePos::new(30, 30, 2);
        w.rebuild_caches();
        let ids = w.found_party(3);
        let ix = ids
            .iter()
            .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
            .collect();
        (w, ix)
    }

    fn want(kind: AimKind, since: u64) -> Aim {
        Aim {
            kind,
            since,
            deadline: since + 30 * TICKS_PER_DAY,
            state: AimState::Active,
        }
    }

    /// A storied piece of `quality` made by person `i` at `tick`.
    fn piece(w: &mut World, i: usize, quality: f32, tick: u64) {
        let now = w.meta.tick;
        w.meta.tick = tick;
        let at = w.agents[i].pos;
        let id = w.create_lone_item(ItemKind::Tool, 1, ItemPlace::Ground(at), quality, "test");
        crate::legend::ensure(w, id, Some(i), "");
        w.meta.tick = now;
    }

    #[test]
    fn progress_of_own_bed_is_one_when_owned() {
        let (mut w, ix) = party();
        let (me, other) = (ix[0], ix[1]);
        w.agents[me].rough_nights = 3;
        let aim = want(AimKind::OwnBed, w.meta.tick);
        assert_eq!(progress(&w, me, &aim), 0.0);
        let at = w.agents[me].pos;
        w.place_structure(StructureKind::Bed, at, Material::WOOD, false);
        let s = w.structures.len() - 1;
        // A bed that is someone else's is not theirs, nor one half built.
        w.structures[s].owner = Some(w.agents[other].id);
        assert_eq!(progress(&w, me, &aim), 0.0);
        w.structures[s].owner = Some(w.agents[me].id);
        w.structures[s].progress = 0.5;
        assert_eq!(progress(&w, me, &aim), 0.0);
        w.structures[s].progress = 1.0;
        assert_eq!(progress(&w, me, &aim), 1.0);
        // Gone, it is a want again; an order of their own for one reads what has been brought.
        w.structures.remove(s);
        assert_eq!(progress(&w, me, &aim), 0.0);
        let mut d = crate::systems::settlement::make(
            &mut w,
            DesignationKind::BuildStructure(StructureKind::Bed, Material::WOOD),
            at,
            5,
        );
        d.owner = Some(w.agents[me].id);
        // Two planks of four brought.
        d.requirements = vec![crate::work::Requirement {
            kind: ItemKind::Plank,
            needed: 4,
            lots: Vec::new(),
            delivered: 2,
            material: Material::WOOD,
            want: None,
            quality: 0.5,
        }];
        w.designations.push(d);
        assert_eq!(progress(&w, me, &aim), 0.5);
        // Every last thing brought is still not a bed.
        for r in &mut w.designations.last_mut().unwrap().requirements {
            r.delivered = r.needed;
        }
        assert_eq!(progress(&w, me, &aim), NEAR);
    }

    #[test]
    fn progress_of_make_fine_tracks_best_quality() {
        let (mut w, ix) = party();
        let (me, other) = (ix[0], ix[1]);
        w.meta.tick = 40 * TICKS_PER_DAY;
        let since = w.meta.tick;
        let aim = want(AimKind::MakeFine(Skill::Crafting), since);
        // Skill alone is not a fine piece.
        w.agents[me].skills.practise(Skill::Crafting, 10_000.0);
        assert_eq!(progress(&w, me, &aim), 0.0);
        // A fine piece made before the want, or by someone else, does not count.
        piece(&mut w, me, 1.0, since - TICKS_PER_DAY);
        piece(&mut w, other, 1.0, since + 1);
        assert_eq!(progress(&w, me, &aim), 0.0);
        let half = crate::legend::FINE / 2.0;
        piece(&mut w, me, half, since + 2);
        assert!((progress(&w, me, &aim) - 0.5).abs() < 1e-5);
        // The best piece is read, not the last.
        piece(&mut w, me, 0.1, since + 3);
        assert!((progress(&w, me, &aim) - 0.5).abs() < 1e-5);
        piece(&mut w, me, crate::legend::FINE, since + 4);
        assert_eq!(progress(&w, me, &aim), 1.0);
    }

    #[test]
    fn progress_of_win_is_one_when_paired() {
        let (mut w, ix) = party();
        let (me, them) = (ix[0], w.agents[ix[1]].id);
        let aim = want(AimKind::Win(them), w.meta.tick);
        w.agents[me]
            .relationships
            .entry(them)
            .or_default()
            .familiarity = 1.0;
        let known = progress(&w, me, &aim);
        assert!(
            known < 1.0,
            "knowing them well is not winning them: {known}"
        );
        w.agents[me].partner = Some(them);
        assert_eq!(progress(&w, me, &aim), 1.0);
    }

    #[test]
    fn progress_of_win_reads_only_the_holders_familiarity() {
        let (mut w, ix) = party();
        let (me, them) = (ix[0], ix[1]);
        let (me_id, them_id) = (w.agents[me].id, w.agents[them].id);
        let aim = want(AimKind::Win(them_id), w.meta.tick);
        w.agents[me]
            .relationships
            .entry(them_id)
            .or_default()
            .familiarity = 0.4;
        let p = progress(&w, me, &aim);
        assert!((p - 0.5).abs() < 1e-5, "{p}");
        // The holder's liking, and the other's hidden mind, change nothing.
        w.agents[me]
            .relationships
            .entry(them_id)
            .or_default()
            .opinion = 1.0;
        let r = w.agents[them].relationships.entry(me_id).or_default();
        r.opinion = 1.0;
        r.familiarity = 1.0;
        assert_eq!(progress(&w, me, &aim), p);
    }

    #[test]
    fn progress_of_get_even_is_zero() {
        let (mut w, ix) = party();
        let (me, them) = (ix[0], w.agents[ix[1]].id);
        let aim = want(AimKind::GetEven(them), w.meta.tick);
        assert_eq!(progress(&w, me, &aim), 0.0);
        let r = w.agents[me].relationships.entry(them).or_default();
        r.opinion = -1.0;
        r.familiarity = 1.0;
        assert_eq!(progress(&w, me, &aim), 0.0);
    }

    #[test]
    fn progress_is_pure_and_does_not_touch_rng() {
        let (mut w, ix) = party();
        let me = ix[0];
        let them = w.agents[ix[1]].id;
        let since = w.meta.tick;
        w.agents[me]
            .relationships
            .entry(them)
            .or_default()
            .familiarity = 0.3;
        piece(&mut w, me, 0.5, since);
        let aims = [
            AimKind::OwnBed,
            AimKind::Win(them),
            AimKind::GetEven(them),
            AimKind::MakeFine(Skill::Crafting),
            AimKind::MakeFine(Skill::Cooking),
        ]
        .map(|k| want(k, since));
        // The whole saved state (and with it every seed the streams are drawn from) is the same
        // after reading every kind twice, and so is each reading.
        let before = crate::digest::digest(&w);
        let first: Vec<f32> = aims.iter().map(|a| progress(&w, me, a)).collect();
        let again: Vec<f32> = aims.iter().map(|a| progress(&w, me, a)).collect();
        assert_eq!(first, again);
        assert_eq!(crate::digest::digest(&w), before);
    }

    #[test]
    fn slip_chance_is_bounded() {
        // Rested, unstressed, not distracted, normal disposition, weak intention
        let chance = slip_chance(0.0, 0.0, 0.0, 0.0, 0.0);
        assert_eq!(chance, 0.01);

        // Very tired, stressed, distracted, absentminded, weak intention
        let chance = slip_chance(1.0, 1.0, 1.0, 1.0, 0.0);
        assert!(chance > 0.01);
        assert!(chance <= 0.10);

        // Strong intention is harder to forget
        let chance_strong = slip_chance(1.0, 1.0, 1.0, 1.0, 1.0);
        let chance_weak = slip_chance(1.0, 1.0, 1.0, 1.0, 0.0);
        assert!(chance_strong < chance_weak);
    }

    #[test]
    fn remind_chance_is_bounded() {
        // Low proximity, weak stimulus, weak intention
        let chance = remind_chance(0.1, 0.1, 0.1);
        assert!(chance > 0.0);
        assert!(chance < 0.50);

        // High proximity, strong stimulus, strong intention
        let chance = remind_chance(1.0, 1.0, 1.0);
        assert!(chance > 0.1);
        assert!(chance <= 0.50);
    }

    #[test]
    fn an_item_goal_preserves_only_the_kind_the_learner_recognized() {
        use crate::mind::knowledge::Known;
        let mut w = World::generate(1087, crate::world::gen::GenParams::small());
        let at = w.grid.surface(20, 20);
        let who = w.spawn_agent(Species::Person, at);
        let i = w.agents.iter().position(|a| a.id == who).unwrap();
        let id = w.create_item(ItemKind::Vessel, 1, ItemPlace::Ground(at), 0.6, "test");
        let kind = AimKind::Understand(id);
        let unknown = "studying an unfamiliar object";
        assert_eq!(describe(&w, i, kind), unknown);
        w.agents[i]
            .knowledge
            .note(Known::Item(id), at, w.meta.tick, ItemKind::Hammer as u16);
        assert_eq!(describe(&w, i, kind), unknown);
        w.agents[i].knowledge.note(
            Known::Item(id),
            at,
            w.meta.tick + 1,
            ItemKind::Vessel as u16,
        );
        let what = describe(&w, i, kind);
        assert_eq!(what, "studying the pot");
        w.items.retain(|it| it.id != id);
        assert_eq!(describe(&w, i, kind), unknown);
        let line = |what: String| {
            let event = crate::events::Event {
                id: crate::ids::EventId(1),
                tick: w.meta.tick,
                at: Some(at),
                severity: Severity::Minor,
                kind: EventKind::AimTaken {
                    agent: who,
                    what,
                    because: "it was unfamiliar".into(),
                },
            };
            crate::view::narrate::line(&w, &event)
        };
        assert!(line(what).contains("set their mind on studying the pot"));
        let old = line("to learn from item #18".into());
        assert!(old.contains(unknown) && !old.contains('#'));
    }
}
