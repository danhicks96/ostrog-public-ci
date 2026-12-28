//! Thoughts: weighted, dated feelings about what happened, feeding mood and stress. Each
//! kind has a weight and a life; a mind holds a bounded list. Nothing here is invented:
//! every thought is added by `systems::strain::observe` from a recorded event or by a
//! system from a state the person is in.

use std::cmp::Ordering;

use serde::{Deserialize, Serialize};

use crate::ids::EventId;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum ThoughtKind {
    AteWell,
    Hungry,
    SleptInBed,
    SleptRough,
    Hurt,
    Sick,
    Tended,
    Quarrel,
    GoodTalk,
    LostSomeone,
    SawDeath,
    NewChild,
    Wedding,
    NewClothes,
    SawBreak,
    PartyHome,
    MadeSomething,
    Cold,
    SawFire,
    /// A cherished or named tool broke or was lost.
    LostTreasure,
    /// Below ground with no light to see by.
    Dark,
    /// In the hollow by the portal stone, where something is wrong.
    Uneasy,
    /// Slept in the hollow and did not rest.
    SleptUneasy,
    /// Appended (C34): shared ale or wine at the hearth.
    SharedDrink,
    /// Given a ring at their pairing, or gave one.
    GivenARing,
    /// Appended (C35): made the finest thing of their life in a fey mood.
    Masterwork,
    /// A fey mood passed with the work undone.
    FeyLost,
    /// Appended (P4): out in heat above what their kind is comfortable in.
    Hot,
    /// Appended (P7): one of theirs was laid to rest by another people's rite.
    RiteBroken,
    /// Saw a living tree felled, which their people hold wrong.
    TreeFelled,
    /// Glad someone of another kind has joined them.
    NewKindWelcome,
    /// Uneasy that someone of another kind has joined them.
    NewKindUneasy,
    /// Appended (P11): saw one of the restless dead at dusk.
    GhostSeen,
    /// Burned by the sun, as the Thirst burns those it holds.
    Glare,
    /// Saw the dead eaten, which their people hold abhorrent.
    SawTheDeadEaten,
    /// Their limbs stiffening, as the stone of the underworld takes them.
    Stiffening,
    /// Appended (#338): saw the dead laid to rest as it should be.
    FittingRite,
    /// Appended (feelings): a strong feeling carried (mind/feelings.rs).
    Afraid,
    Grieving,
    Angry,
    Glad,
    Awed,
    Ashamed,
    /// Appended (#297): kept the season's observance with their people.
    KeptObservance,
    /// Appended (#297): the season's observance was let lapse.
    ObservanceLapsed,
    /// Appended (#322): carried down into the deep and brought back.
    BroughtBack,
    /// Appended (#392): thrown through the portal into a land they do not know. Its weight
    /// and life are the person's own (`systems::strain::arrival_shock`).
    Arrival,
    /// Appended (#297): their community's shrine was lost.
    ShrineLost,
    /// Appended (#274): slept in a house walled with fine stone (marble and its like).
    FineHouse,
    /// Appended (#297): a relic of their community was lost.
    RelicLost,
    /// Appended (#297): went to the shrine or a relic in hard times and prayed there.
    Prayed,
    /// Appended (#395): the rest of the party is unaccounted for since the portal; a
    /// background dread of the missing over the first days.
    Missing,
    /// Appended (#879): parched, same gate as Hungry (`needs.thirst < 0.2`).
    Thirsty,
    /// Appended (OST-241): broke down; the cost is felt for days, not for one needs pass.
    Broke,
    /// Appended (OST-1101): awake with the social need run low.
    Lonely,
    /// Appended (OST-242): a night cut short, under six hours after a day awake.
    SleptBadly,
    /// Appended (OST-215): the weight of a loss that stays, set hourly from the bereavements.
    Mourning,
    /// Appended (OST-542): awake out of doors at night, away from any light.
    NightDark,
    /// Appended (OST-218): something brought the dead to mind (their grave, what they made or
    /// owned, their child).
    Reminded,
    /// Appended (OST-517): a host is camped against the valley.
    UnderSiege,
    /// Appended (OST-518): got out of rising water.
    FledTheWater,
    /// Appended (OST-519): the fright is over (a siege lifted, the water gone, a beast slain,
    /// a fire out).
    Relieved,
    /// Appended (OST-399): missing someone dear who is away or gone from the valley.
    Longing,
    /// Appended (OST-545): five good days in a row, and the skill to use them.
    Inspired,
    /// Appended (OST-431): someone dear was sent out of the valley.
    LovedOneExiled,
    /// Appended (OST-313): sat down to a meal at a table.
    AteAtTable,
    /// Appended (OST-313): ate off the ground though the community has a table.
    AteWithoutTable,
    /// Appended (OST-317): woke in a bed in a house with too little floor for the beds in it
    /// (`RoomStats::space` below `strain::CRAMPED_SPACE`, beds counted as sleepers).
    SleptCramped,
    /// Appended (OST-317): woke in a bed in a house worth being in (`impressiveness` above
    /// `strain::FINE_ROOM`).
    SleptInAFineRoom,
    /// Appended (OST-466): smelled a body left lying (`perceive`'s carrion smell, D116).
    Stench,
    /// Appended (OST-534): a person's reaction on entering a ford.
    WadedCold,
    SplashedThrough,
    /// Appended (#200): a limb taken to save them, or a break that healed crooked.
    Maimed,
    /// Appended (OST-477): pain from 0.4 to 0.7, the middle band of the body's one agreed pain
    /// (`strain::step`). `Hurt` is the lowest band and `Agony` the highest.
    InPain,
    /// Appended (OST-477): pain of 0.7 or more.
    Agony,
    /// Appended (OST-502): a partner, parent or child was carried off by a host.
    Taken,
}

impl ThoughtKind {
    /// (weight, days it lasts)
    pub fn shape(self) -> (f32, f32) {
        // scaffold: forces mourning thought lasts 1/12 day.
        // scaffold: forces lostSomeone default lasts seven days and can prevent pairing.
        match self {
            ThoughtKind::AteWell => (0.15, 1.0),
            ThoughtKind::Hungry => (-0.25, 0.5),
            ThoughtKind::SleptInBed => (0.1, 1.0),
            ThoughtKind::SleptRough => (-0.2, 1.0),
            ThoughtKind::Hurt => (-0.3, 0.5),
            ThoughtKind::Sick => (-0.3, 0.5),
            ThoughtKind::Tended => (0.3, 2.0),
            ThoughtKind::Quarrel => (-0.3, 2.0),
            ThoughtKind::GoodTalk => (0.15, 1.0),
            ThoughtKind::LostSomeone => (-0.6, 7.0),
            ThoughtKind::SawDeath => (-0.2, 2.0),
            ThoughtKind::NewChild => (0.5, 5.0),
            ThoughtKind::Wedding => (0.4, 3.0),
            ThoughtKind::NewClothes => (0.2, 2.0),
            ThoughtKind::SawBreak => (-0.1, 2.0),
            ThoughtKind::Afraid => (-0.12, 0.2),
            ThoughtKind::Grieving => (-0.15, 0.2),
            ThoughtKind::Angry => (-0.1, 0.2),
            ThoughtKind::Glad => (0.15, 0.2),
            ThoughtKind::Awed => (0.1, 0.2),
            ThoughtKind::Ashamed => (-0.12, 0.2), // halved in #237
            ThoughtKind::PartyHome => (0.15, 2.0),
            ThoughtKind::MadeSomething => (0.15, 1.0),
            ThoughtKind::Cold => (-0.3, 0.5),
            ThoughtKind::SawFire => (-0.25, 2.0),
            ThoughtKind::LostTreasure => (-0.35, 4.0),
            ThoughtKind::Dark => (-0.2, 0.3),
            ThoughtKind::Uneasy => (-0.15, 0.3),
            ThoughtKind::SleptUneasy => (-0.3, 1.0),
            ThoughtKind::SharedDrink => (0.15, 1.0),
            ThoughtKind::GivenARing => (0.3, 10.0),
            ThoughtKind::Masterwork => (0.5, 15.0),
            ThoughtKind::FeyLost => (-0.4, 5.0),
            ThoughtKind::Hot => (-0.15, 0.3),
            ThoughtKind::RiteBroken => (-0.35, 4.0),
            ThoughtKind::FittingRite => (0.25, 3.0),
            ThoughtKind::TreeFelled => (-0.2, 1.0),
            ThoughtKind::NewKindWelcome => (0.15, 2.0),
            ThoughtKind::NewKindUneasy => (-0.15, 3.0),
            ThoughtKind::GhostSeen => (-0.35, 3.0),
            ThoughtKind::Glare => (-0.3, 0.5),
            ThoughtKind::SawTheDeadEaten => (-0.4, 5.0),
            ThoughtKind::Stiffening => (-0.3, 1.0),
            ThoughtKind::Arrival => (-0.35, 3.5),
            ThoughtKind::KeptObservance => (0.2, 3.0),
            ThoughtKind::ObservanceLapsed => (-0.2, 3.0),
            ThoughtKind::BroughtBack => (-0.3, 30.0),
            ThoughtKind::ShrineLost => (-0.35, 5.0),
            ThoughtKind::FineHouse => (0.15, 1.0),
            ThoughtKind::RelicLost => (-0.3, 5.0),
            ThoughtKind::Prayed => (0.2, 2.0),
            ThoughtKind::Missing => (-0.2, 4.0),
            ThoughtKind::Thirsty => (-0.3, 0.5),
            ThoughtKind::Broke => (-0.25, 2.0),
            ThoughtKind::Lonely => (-0.15, 0.5),
            ThoughtKind::SleptBadly => (-0.15, 1.0),
            ThoughtKind::Mourning => (-0.45, 1.0 / 12.0),
            ThoughtKind::NightDark => (-0.1, 0.2),
            ThoughtKind::Reminded => (-0.2, 0.5),
            ThoughtKind::Longing => (-0.15, 1.5),
            ThoughtKind::Inspired => (0.35, 1.0),
            ThoughtKind::UnderSiege => (-0.35, 1.5),
            ThoughtKind::FledTheWater => (-0.3, 3.0),
            ThoughtKind::Relieved => (0.3, 2.0),
            ThoughtKind::LovedOneExiled => (-0.4, 8.0),
            ThoughtKind::AteAtTable => (0.05, 0.5),
            ThoughtKind::AteWithoutTable => (-0.05, 0.5),
            ThoughtKind::SleptCramped => (-0.1, 1.0),
            ThoughtKind::SleptInAFineRoom => (0.15, 1.0),
            ThoughtKind::Stench => (-0.1, 0.25),
            ThoughtKind::WadedCold => (-0.1, 0.25),
            ThoughtKind::SplashedThrough => (0.1, 0.25),
            ThoughtKind::Maimed => (-0.4, 10.0),
            ThoughtKind::InPain => (-0.5, 0.5),
            ThoughtKind::Agony => (-0.8, 0.5),
            ThoughtKind::Taken => (-0.6, 1.5),
        }
    }
    /// The everyday good things, which count for less the longer they go on (OST-210).
    pub fn routine(self) -> bool {
        matches!(
            self,
            ThoughtKind::AteWell
                | ThoughtKind::SleptInBed
                | ThoughtKind::GoodTalk
                | ThoughtKind::SharedDrink
                | ThoughtKind::FineHouse
        )
    }
    /// (copies held at once, what each further copy counts against the one before) (OST-209).
    /// A kind that holds one is refreshed by a repeat. `SawFire` holds one: it is added again
    /// on every fire step in sight, so its copies would be one fire counted over.
    pub fn stacking(self) -> (u8, f32) {
        match self {
            ThoughtKind::LostSomeone => (4, 0.7),
            ThoughtKind::Quarrel => (4, 0.5),
            ThoughtKind::SawDeath | ThoughtKind::GhostSeen => (3, 0.5),
            ThoughtKind::SawBreak => (2, 0.5),
            ThoughtKind::Taken => (4, 0.7),
            _ => (1, 0.0),
        }
    }
    /// For a kind counted person by person, how many copies about one person are held. Each
    /// person's copies fall off among themselves, and then the people's totals do.
    fn per_person(self) -> Option<u8> {
        match self {
            ThoughtKind::Quarrel => Some(3),
            ThoughtKind::Taken => Some(1),
            _ => None,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            ThoughtKind::AteWell => "ate well",
            ThoughtKind::Hungry => "hungry",
            ThoughtKind::SleptInBed => "slept in a bed",
            ThoughtKind::SleptRough => "slept on the ground",
            ThoughtKind::Hurt => "in pain",
            ThoughtKind::Sick => "feverish",
            ThoughtKind::Tended => "was looked after",
            ThoughtKind::Quarrel => "quarrelled",
            ThoughtKind::GoodTalk => "good company",
            ThoughtKind::LostSomeone => "grieving",
            ThoughtKind::SawDeath => "saw someone die",
            ThoughtKind::NewChild => "a new child",
            ThoughtKind::Wedding => "newly partnered",
            ThoughtKind::NewClothes => "new clothes",
            ThoughtKind::SawBreak => "saw someone break down",
            ThoughtKind::Afraid => "afraid",
            ThoughtKind::Grieving => "grieving",
            ThoughtKind::Angry => "angry",
            ThoughtKind::Glad => "glad",
            ThoughtKind::Awed => "in awe",
            ThoughtKind::Ashamed => "ashamed",
            ThoughtKind::PartyHome => "the party came home",
            ThoughtKind::MadeSomething => "made something",
            ThoughtKind::Cold => "cold to the bone",
            ThoughtKind::SawFire => "saw fire",
            ThoughtKind::LostTreasure => "lost something dear",
            ThoughtKind::Dark => "in the dark below",
            ThoughtKind::Uneasy => "uneasy by the stone",
            ThoughtKind::SleptUneasy => "slept badly by the stone",
            ThoughtKind::SharedDrink => "a drink at the hearth",
            ThoughtKind::GivenARing => "a ring, and what it means",
            ThoughtKind::Masterwork => "made the finest thing of their life",
            ThoughtKind::FeyLost => "the work that would not come",
            ThoughtKind::Hot => "the heat",
            ThoughtKind::RiteBroken => "the dead not given their rite",
            ThoughtKind::FittingRite => "the dead laid to rest as they should be",
            ThoughtKind::TreeFelled => "a living tree cut down",
            ThoughtKind::NewKindWelcome => "glad of a newcomer of another kind",
            ThoughtKind::NewKindUneasy => "uneasy about a newcomer of another kind",
            ThoughtKind::GhostSeen => "saw the restless dead",
            ThoughtKind::Glare => "the sun burns",
            ThoughtKind::SawTheDeadEaten => "saw the dead eaten",
            ThoughtKind::Stiffening => "limbs stiffening like stone",
            ThoughtKind::Arrival => "torn from the old world",
            ThoughtKind::KeptObservance => "kept the season's observance",
            ThoughtKind::ObservanceLapsed => "the season's observance let lapse",
            ThoughtKind::BroughtBack => "what was below, in the dark",
            ThoughtKind::ShrineLost => "the shrine lost",
            ThoughtKind::FineHouse => "slept under walls of fine stone",
            ThoughtKind::RelicLost => "a relic lost",
            ThoughtKind::Prayed => "prayed at the shrine in hard times",
            ThoughtKind::Missing => "the missing",
            ThoughtKind::Thirsty => "parched",
            ThoughtKind::Broke => "broke down",
            ThoughtKind::Lonely => "lonely",
            ThoughtKind::SleptBadly => "a broken night",
            ThoughtKind::Mourning => "mourning",
            ThoughtKind::NightDark => "out in the dark",
            ThoughtKind::Reminded => "reminded of them",
            ThoughtKind::Longing => "missing someone",
            ThoughtKind::Inspired => "inspired by a run of good days",
            ThoughtKind::UnderSiege => "under siege",
            ThoughtKind::FledTheWater => "fled the rising water",
            ThoughtKind::Relieved => "relieved it is over",
            ThoughtKind::LovedOneExiled => "someone dear was sent away",
            ThoughtKind::AteAtTable => "ate at a table",
            ThoughtKind::AteWithoutTable => "ate without a table",
            ThoughtKind::SleptCramped => "slept crowded in a cramped room",
            ThoughtKind::SleptInAFineRoom => "slept in a fine room",
            ThoughtKind::Stench => "a stench",
            ThoughtKind::WadedCold => "waded through cold water",
            ThoughtKind::SplashedThrough => "splashed through the ford",
            ThoughtKind::Maimed => "mourns what the wound took",
            ThoughtKind::InPain => "in great pain",
            ThoughtKind::Agony => "in agony",
            ThoughtKind::Taken => "someone dear carried off",
        }
    }
    /// The label with who the thought is about (OST-213): "quarrelled with Huflio", "grieving
    /// for Gooskge", "saw Rossa die". A kind with no place for a name keeps its label.
    pub fn label_about(self, name: &str) -> String {
        match self {
            ThoughtKind::Quarrel => format!("quarrelled with {name}"),
            ThoughtKind::LostSomeone | ThoughtKind::Grieving => format!("grieving for {name}"),
            ThoughtKind::SawDeath => format!("saw {name} die"),
            ThoughtKind::SawBreak => format!("saw {name} break down"),
            ThoughtKind::Afraid => format!("afraid of {name}"),
            ThoughtKind::Angry => format!("angry with {name}"),
            ThoughtKind::Glad => format!("glad of {name}"),
            ThoughtKind::Awed => format!("in awe of {name}"),
            ThoughtKind::Ashamed => format!("ashamed before {name}"),
            ThoughtKind::Mourning => format!("mourning {name}"),
            ThoughtKind::Reminded => format!("reminded of {name}"),
            ThoughtKind::Longing => format!("missing {name}"),
            ThoughtKind::Taken => format!("{name} was carried off"),
            _ => self.label().to_string(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Thought {
    pub kind: ThoughtKind,
    pub weight: f32,
    pub since: u64,
    pub until: u64,
    pub source: Option<EventId>,
    /// Who the thought is about, when it is about a person (a feeling's object, OST-211; the
    /// other side of a quarrel, OST-209).
    #[serde(default)]
    pub about: Option<crate::ids::AgentId>,
    /// When this run of the thought began (OST-210): a repeat moves `since` and leaves this,
    /// and so does a routine one's repeat up to `ROUTINE_GRACE` after it ran out. `None` in a
    /// save from before the field, and then read as `since`.
    #[serde(default)]
    pub held_since: Option<u64>,
}

/// How long after a routine good thought runs out a repeat still carries its run on (OST-210):
/// a night in bed or a warm talk a few hours later than yesterday's is the same routine.
pub const ROUTINE_GRACE: u64 = 6 * TICKS_PER_HOUR;

/// The run of a routine good thought that has run out (OST-210), kept for `ROUTINE_GRACE` so
/// that a repeat can carry it on. It is not a held thought: only the next add reads it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lapsed {
    pub kind: ThoughtKind,
    pub held_since: u64,
    /// When it ran out.
    pub until: u64,
}

impl Thought {
    /// Whether it is still held: on the tick `until` it has run out.
    pub fn live(&self, now: u64) -> bool {
        self.until > now
    }
    fn run_start(&self) -> u64 {
        self.held_since.unwrap_or(self.since)
    }
    /// The weight as it counts now, fading linearly over its life; nothing once it has run out.
    fn faded(&self, now: u64) -> f32 {
        if !self.live(now) {
            return 0.0;
        }
        let life = (self.until - self.since).max(1) as f32;
        let left = self.until.saturating_sub(now) as f32 / life;
        self.weight * (0.4 + 0.6 * left)
    }
    /// What a routine thought still counts for (OST-210): a sixth less for each day it has been
    /// held without running out, never under 0.3. Any other kind counts in full.
    fn habituation(&self, now: u64) -> f32 {
        if !self.kind.routine() {
            return 1.0;
        }
        let held = now.saturating_sub(self.run_start());
        (1.0 - held as f32 / (6 * TICKS_PER_DAY) as f32).max(0.3)
    }
}

/// What a copy counts for with `stronger` copies (or people) of its kind ahead of it.
fn falloff_after(kind: ThoughtKind, stronger: usize) -> f32 {
    let falloff = kind.stacking().1;
    (0..stronger).fold(1.0, |s, _| s * falloff)
}

pub const THOUGHT_CAP: usize = 24;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Thoughts {
    pub list: Vec<Thought>,
    /// Runs of routine good thoughts that ran out lately (OST-210).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lapsed: Vec<Lapsed>,
}

impl Thoughts {
    /// Add a thought about nobody in particular (see `add_about`).
    pub fn add(&mut self, kind: ThoughtKind, now: u64, source: Option<EventId>) {
        self.add_about(kind, None, now, source);
    }
    /// Add a thought. A kind that holds one copy is refreshed by a repeat; one that stacks
    /// (`ThoughtKind::stacking`) keeps each copy, the oldest giving way at a limit.
    pub fn add_about(
        &mut self,
        kind: ThoughtKind,
        about: Option<crate::ids::AgentId>,
        now: u64,
        source: Option<EventId>,
    ) {
        let (weight, days) = kind.shape();
        let until = now + (days * TICKS_PER_DAY as f32) as u64;
        // What has run out is neither refreshed nor counted under the limits, so the outcome
        // is the same whether or not the hourly prune got here first.
        self.prune(now);
        let limit = usize::from(kind.stacking().0);
        if limit == 1 {
            if let Some(t) = self.list.iter_mut().find(|t| t.kind == kind) {
                t.held_since = Some(t.run_start());
                t.until = until;
                t.since = now;
                t.source = source.or(t.source);
                t.about = about.or(t.about);
                return;
            }
        }
        if let Some(per) = kind.per_person() {
            self.make_room(usize::from(per), |t| t.kind == kind && t.about == about);
        }
        self.make_room(limit, |t| t.kind == kind);
        if self.list.len() >= THOUGHT_CAP {
            // Drop the weakest remaining thought.
            if let Some((i, _)) = self
                .list
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.weight.abs().total_cmp(&b.1.weight.abs()))
            {
                self.list.remove(i);
            }
        }
        // OST-210: a routine one that ran out within the grace carries its run on.
        let held_since = match self.lapsed.iter().position(|l| l.kind == kind) {
            Some(i) => self.lapsed.remove(i).held_since,
            None => now,
        };
        self.list.push(Thought {
            kind,
            weight,
            since: now,
            until,
            source,
            about,
            held_since: Some(held_since),
        });
    }
    /// Keep a held thought about `about` alive for its shaped life from `now` without moving
    /// `since` (OST-502: standing upkeep must not read as a fresh onset or jump the
    /// oldest-first eviction order) and without stacking a second copy for the same person.
    /// Returns false when no live copy of `(kind, about)` is held.
    pub fn refresh_about(
        &mut self,
        kind: ThoughtKind,
        about: Option<crate::ids::AgentId>,
        now: u64,
        source: Option<EventId>,
    ) -> bool {
        let (_, days) = kind.shape();
        let Some(t) = self
            .list
            .iter_mut()
            .find(|t| t.kind == kind && t.about == about && t.live(now))
        else {
            return false;
        };
        t.until = now + (days * TICKS_PER_DAY as f32) as u64;
        t.source = source.or(t.source);
        true
    }
    /// Drop the oldest of the thoughts `of` picks until one more fits under `limit`. A loop,
    /// because a save from before the limits may hold many more.
    fn make_room(&mut self, limit: usize, of: impl Fn(&Thought) -> bool) {
        while self.list.iter().filter(|t| of(t)).count() >= limit {
            let Some((i, _)) = self
                .list
                .iter()
                .enumerate()
                .filter(|(_, t)| of(t))
                .min_by_key(|(_, t)| t.since)
            else {
                break;
            };
            self.list.remove(i);
        }
    }
    /// Add a thought whose weight and life are the person's own rather than the kind's
    /// (#392: how hard the arrival hits and how long it lasts is temperament).
    pub fn add_shaped(&mut self, kind: ThoughtKind, weight: f32, days: f32, now: u64) {
        self.prune(now);
        self.list.retain(|t| t.kind != kind);
        if self.list.len() >= THOUGHT_CAP {
            if let Some((i, _)) = self
                .list
                .iter()
                .enumerate()
                .min_by(|a, b| a.1.weight.abs().total_cmp(&b.1.weight.abs()))
            {
                self.list.remove(i);
            }
        }
        self.list.push(Thought {
            kind,
            weight,
            since: now,
            until: now + (days * TICKS_PER_DAY as f32) as u64,
            source: None,
            about: None,
            held_since: Some(now),
        });
    }
    /// Name who a held thought is about.
    pub fn set_about(&mut self, kind: ThoughtKind, about: Option<crate::ids::AgentId>) {
        if let Some(t) = self.list.iter_mut().rev().find(|t| t.kind == kind) {
            t.about = about;
        }
    }
    /// Who a held thought is about, if it names someone.
    pub fn about_of(&self, kind: ThoughtKind) -> Option<crate::ids::AgentId> {
        self.list
            .iter()
            .rev()
            .find(|t| t.kind == kind)
            .and_then(|t| t.about)
    }
    /// Whether a live thought of this kind about `about` is held.
    pub fn has_about(
        &self,
        kind: ThoughtKind,
        about: Option<crate::ids::AgentId>,
        now: u64,
    ) -> bool {
        self.list
            .iter()
            .any(|t| t.kind == kind && t.about == about && t.live(now))
    }
    /// How much of a held thought's life is left, 0..1 (0 when not held).
    pub fn left(&self, kind: ThoughtKind, now: u64) -> f32 {
        self.list
            .iter()
            .find(|t| t.kind == kind)
            .map(|t| {
                let life = (t.until - t.since).max(1) as f32;
                (t.until.saturating_sub(now) as f32 / life).clamp(0.0, 1.0)
            })
            .unwrap_or(0.0)
    }
    /// Let go of what has run out. A routine good thought leaves its run behind for
    /// `ROUTINE_GRACE` (OST-210).
    pub fn prune(&mut self, now: u64) {
        let lapsed = &mut self.lapsed;
        self.list.retain(|t| {
            let live = t.live(now);
            if !live && t.kind.routine() {
                lapsed.retain(|l| l.kind != t.kind);
                lapsed.push(Lapsed {
                    kind: t.kind,
                    held_since: t.run_start(),
                    until: t.until,
                });
            }
            live
        });
        lapsed.retain(|l| now <= l.until + ROUTINE_GRACE);
    }
    /// The share of its weight the thought at `i` counts for (OST-209): all of it for the
    /// strongest copy of a kind, less for each weaker one. A kind counted person by person
    /// falls off so among one person's copies, and again from the person whose total is
    /// strongest to the next.
    pub fn share(&self, i: usize, now: u64) -> f32 {
        let me = &self.list[i];
        let own = self.share_among_own(i, now);
        if me.kind.per_person().is_none() {
            return own;
        }
        let mine = self.person_total(me.kind, me.about, now);
        // The other people ahead of this one, each counted at their first copy in the list.
        let ahead = self
            .list
            .iter()
            .enumerate()
            .filter(|&(j, t)| {
                t.kind == me.kind
                    && t.about != me.about
                    && !self.list[..j]
                        .iter()
                        .any(|e| e.kind == t.kind && e.about == t.about)
                    && match self.person_total(t.kind, t.about, now).total_cmp(&mine) {
                        Ordering::Greater => true,
                        Ordering::Equal => t.about < me.about,
                        Ordering::Less => false,
                    }
            })
            .count();
        own * falloff_after(me.kind, ahead)
    }
    /// The share of the thought at `i` against the other copies of its kind (those about the
    /// same person only, where the kind is counted person by person).
    fn share_among_own(&self, i: usize, now: u64) -> f32 {
        let me = &self.list[i];
        let strength = me.faded(now).abs();
        let stronger = self
            .list
            .iter()
            .enumerate()
            .filter(|&(j, t)| {
                j != i
                    && t.kind == me.kind
                    && (me.kind.per_person().is_none() || t.about == me.about)
                    && match t.faded(now).abs().total_cmp(&strength) {
                        Ordering::Greater => true,
                        Ordering::Equal => j < i,
                        Ordering::Less => false,
                    }
            })
            .count();
        falloff_after(me.kind, stronger)
    }
    /// What one person's copies of a kind come to, before people are set against each other.
    fn person_total(&self, kind: ThoughtKind, about: Option<crate::ids::AgentId>, now: u64) -> f32 {
        self.list
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == kind && t.about == about)
            .map(|(i, t)| t.faded(now).abs() * self.share_among_own(i, now))
            .sum()
    }
    /// What the thought at `i` adds with no habituation.
    fn unworn(&self, i: usize, now: u64) -> f32 {
        self.list[i].faded(now) * self.share(i, now)
    }
    /// What the thought at `i` adds to `sum`.
    fn counted(&self, i: usize, now: u64) -> f32 {
        self.unworn(i, now) * self.list[i].habituation(now)
    }
    /// Sum of weights, each fading linearly over its life and counted by its `share`; a
    /// routine good thought also wears off the longer it has been held (OST-210).
    pub fn sum(&self, now: u64) -> f32 {
        (0..self.list.len()).map(|i| self.counted(i, now)).sum()
    }
    /// `sum` with the routine good thoughts not worn off. Stress reads this (OST-210): a meal
    /// or a bed that mood has tired of still offsets a trouble (#237).
    pub fn sum_unworn(&self, now: u64) -> f32 {
        (0..self.list.len()).map(|i| self.unworn(i, now)).sum()
    }
    /// What the held thoughts of one kind add to `sum`.
    pub fn sum_of(&self, kind: ThoughtKind, now: u64) -> f32 {
        self.list
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == kind)
            .map(|(i, _)| self.counted(i, now))
            .sum()
    }
    /// What the held thoughts of one kind about one person add to `sum` (OST-213).
    pub fn sum_about(
        &self,
        kind: ThoughtKind,
        about: Option<crate::ids::AgentId>,
        now: u64,
    ) -> f32 {
        self.list
            .iter()
            .enumerate()
            .filter(|(_, t)| t.kind == kind && t.about == about)
            .map(|(i, t)| t.faded(now) * self.share(i, now))
            .sum()
    }
    /// The recorded event behind a thought they hold, if it has one.
    pub fn source_of(&self, kind: ThoughtKind) -> Option<EventId> {
        self.list
            .iter()
            .find(|t| t.kind == kind)
            .and_then(|t| t.source)
    }

    /// Let go of every thought of this kind.
    pub fn drop_kind(&mut self, kind: ThoughtKind) {
        self.list.retain(|t| t.kind != kind);
        self.lapsed.retain(|l| l.kind != kind);
    }

    /// Let go of the copies of this kind about `about`, leaving other people's copies.
    pub fn drop_about(&mut self, kind: ThoughtKind, about: Option<crate::ids::AgentId>) {
        self.list.retain(|t| !(t.kind == kind && t.about == about));
    }

    pub fn has(&self, kind: ThoughtKind) -> bool {
        self.list.iter().any(|t| t.kind == kind)
    }
}
