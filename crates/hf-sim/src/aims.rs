//! What a person is reaching for (OST-324 and the slices after it): up to three wants held at
//! once, each formed from a recorded cause (never from dice alone), each with a deadline,
//! none of them pursued yet (pursuit and outcomes are separate slices). A want is one person's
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
}

impl AimKind {
    pub fn name(self) -> &'static str {
        match self {
            AimKind::OwnBed => "own_bed",
            AimKind::Win(_) => "win",
            AimKind::GetEven(_) => "get_even",
            AimKind::MakeFine(_) => "make_fine",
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
            if owned || a.rough_nights == 0 {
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
        AimKind::Win(x) => {
            if a.partner == Some(x) {
                1.0
            } else {
                // How well the holder has come to know x, never x's hidden mind.
                let known = a.relationships.get(&x).map_or(0.0, |r| r.familiarity);
                (known / 0.8).clamp(0.0, NEAR)
            }
        }
        AimKind::GetEven(_) => 0.0,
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
            if w.agents[i].aims.take(kind, tick, days) {
                let who = w.agents[i].id;
                let what = describe(w, kind);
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
    let a = &w.agents[i];
    let tick = w.meta.tick;
    // A bed of their own: two or more nights on the ground running.
    if a.rough_nights >= 2 && !a.aims.holds(AimKind::OwnBed) {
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
        if d.warmth < 0.5 && r.gen::<f32>() < 0.1 * (1.5 - d.warmth) {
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
            })
            .max_by(|p, q| {
                a.opinion_of(p.id)
                    .partial_cmp(&a.opinion_of(q.id))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        if let Some(o) = pick {
            if r.gen::<f32>() < 0.1 * (0.5 + d.sociability) {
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
            && r.gen::<f32>() < 0.1
        {
            return Some((AimKind::MakeFine(s), 30, "they are good at it".into()));
        }
    }
    None
}

fn describe(w: &World, kind: AimKind) -> String {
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
}
