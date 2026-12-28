//! The alive report (WP-10, epic #1531): how a run feels, read from the world and nothing else.
//! `AliveTally` is fed once an hour of game time by the caller (the soak and the alive probe;
//! `observe_hour`, and `observe_events` with each tick's events for the grief keys) and `report`
//! turns what it has seen into named keys. Each later alive slice adds its own
//! samples to the tally and its own keys to `report`; the keys are `(name, value)` rows so a
//! caller prints or compares them without knowing which slice added them.
//!
//! Read-only (D7): no rng, no wall clock, no map with an unstable order, and nothing here
//! changes what anyone does, so no digest moves.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::agents::{Agent, Species};
use crate::aims::AimState;
use crate::events::{Event, EventKind, Severity};
use crate::ids::{AgentId, CommunityId, TilePos};
use crate::mind::learning::ObservationKind;
use crate::mind::Activity;
use crate::time::TICKS_PER_DAY;
use crate::work::ResKey;
use crate::world_state::World;

/// A mood at or above this counts as "high": 0.9 of the way to the +1.00 clamp.
const MOOD_HIGH: f32 = 0.9;
/// A mood at or above this is counted as sitting on the +1.00 clamp (`systems/needs.rs` clamps
/// to +-1). 0.995 is the lowest value that prints as +1.00 at two decimals, so it is what a
/// reader of the view sees as "at the clamp" even when the stored mood is a hair under 1.0.
const MOOD_CLAMPED: f32 = 0.995;
/// An hour's spread is recorded only when at least this many people were sampled: the s.d. of
/// fewer than five moods says little about whether people in one room differ.
const SPREAD_MIN_PEOPLE: usize = 5;
/// A person's activity mix is read (`day_distance`, `act_entropy_sd`) only once they have been
/// sampled this many hours: 2,000 hours is 83 game days (about four game years of 20 days,
/// docs/TIME.md), long enough for a mix to be a habit rather than one season's luck. The audit's
/// per-person table used the same cut, so the numbers stay comparable with it.
const ACT_MIN_HOURS: u32 = 2_000;
/// The day-spread keys (OST-334) read only people sampled at least this many hours: 2,400 hours
/// is 100 game days of 24 hours (docs/TIME.md), the issue's "alive at least 100 days".
pub const DAY_MIN_HOURS: u32 = 2_400;

/// A tie at or above this opinion is counted as sitting on the +1.00 clamp (`Agent::relate`
/// clamps to +-1): 0.995 is the lowest value that prints as +1.00, as for `MOOD_CLAMPED`.
const TIE_SATURATED: f32 = 0.995;
/// A tie at or above this opinion is a close one, the kind that should fade without contact
/// (#1491): 0.95 is 19/20 of the way to the clamp, the audit's cut for "close".
const TIE_CLOSE: f32 = 0.95;
/// The Major events that name a person, which "nothing important is missed for ever"
/// (docs/NORTH-STAR.md) is read against (OST-004). Any other Major event (a raid, a collapse, ...)
/// is left out here.
const GLANCE_MAJOR_KINDS: [&str; 7] = [
    "died", "captured", "broke", "exiled", "born", "paired", "returned",
];
/// How close the camera's suggestion must come to a watched event's place, in tiles, to count as
/// having shown it: Chebyshev distance in the plane, on the same level.
const GLANCE_MAJOR_REACH: i32 = 12;
/// How long the camera has to show a watched event, in ticks: one game hour, counted from the
/// event's own tick. A sample taken later than this can no longer show it.
const GLANCE_MAJOR_WINDOW: u64 = 1_200;
/// Which `ObservationKind`s a `cause` string's lesson would have to warn about to count as
/// heeded (#1823, FIXLOG 2026-11-15 #1823): "drowned" (as in "drowned through the ice") reads a
/// lesson about water depth, current or cold; "thirst" and "froze" read one about cold; any other
/// cause has no cue, so `lesson_ignored` cannot be read for it (not "no lesson existed" from "a
/// lesson existed and was not heeded": there is nothing to tell those apart for a cause not in
/// this table).
const CAUSE_CUES: &[(&str, &[ObservationKind])] = &[
    (
        "drowned",
        &[
            ObservationKind::WaterDepth,
            ObservationKind::WaterCurrent,
            ObservationKind::Cold,
        ],
    ),
    ("thirst", &[ObservationKind::Cold]),
    ("froze", &[ObservationKind::Cold]),
];

/// The confidence a lesson about `cause` must reach to count as held (#1823): 0.5, the point the
/// issue draws between a hunch (`learn`'s starting 0.2 or 0.35) and something acted on.
const LESSON_HELD: f32 = 0.5;

/// The cues a death whose cause contains `cause` (a substring match, as "drowned through the ice"
/// contains "drowned") would have been warned about, or `&[]` when the cause matches no row of
/// `CAUSE_CUES`.
fn cues_for(cause: &str) -> &'static [ObservationKind] {
    CAUSE_CUES
        .iter()
        .find(|(key, _)| cause.contains(key))
        .map_or(&[], |(_, cues)| cues)
}

/// A tie with no in-person meeting for this long is frozen: 100 game days = 2,880,000 ticks
/// (28,800 a day, docs/TIME.md), which is five game years of 20 days. The audit used the same cut.
const TIE_FROZEN_TICKS: u64 = 100 * TICKS_PER_DAY;
/// How many of a person's strongest ties `ties_saturated` and `ties_hostile` read: the audit's
/// "top-5 ties", the few people someone is closest to or most set against.
const TIES_TOP: usize = 5;

/// How long a bereavement is followed: 60 game days = 1,728,000 ticks (28,800 a day, docs/TIME.md;
/// three game years of 20 days). It is the rubric's upper end for the return ("back within 0.10 of
/// baseline between 10 and 60 days", #1488 M2), so a person still low when the bereavement is this
/// old is "never"; one still low and younger is not read yet (#1492, FIXLOG second round).
const GRIEF_WINDOW: u64 = 60 * TICKS_PER_DAY;
/// `grief_drop_2d` reads the first 2 game days after the death: 57,600 ticks, the rubric's window
/// for the largest drop (#1488 M2: ">= 0.40 within 2 days").
const GRIEF_EARLY: u64 = 2 * TICKS_PER_DAY;
/// `grief_drop_10d` reads the drop 10 game days after the death: 288,000 ticks (#1488 M2).
const GRIEF_MARK: u64 = 10 * TICKS_PER_DAY;
/// The day-10 sample is the first one taken from the mark on, and only if it comes within this
/// long: the hourly look can be missing (the person was away), and a sample a day late is not the
/// day-10 sample. One game day = 28,800 ticks.
const GRIEF_MARK_SLACK: u64 = TICKS_PER_DAY;
/// A bereaved person is back when they stand no more than this far below their baseline: the
/// rubric's "within 0.10 of baseline" (a tenth of the -1..+1 mood range's width of 2, 5%).
const GRIEF_BACK: f32 = 0.10;

/// A death whose cause contains this is a death through the ice (OST-348): `fish::caught`'s
/// "drowned through the ice".
const ICE_CAUSE: &str = "through the ice";
/// How long before and after a death through the ice a witness's mornings on the ice are counted
/// (OST-348): 20 game days, one game year (docs/TIME.md), the window OST-347's fear is judged on.
const ICE_WINDOW_DAYS: u64 = 20;

/// The mood terms are read once per 10 game days (OST-904): 288,000 ticks at 28,800 a day.
const TERMS_EVERY: u64 = 10 * TICKS_PER_DAY;
/// A mood below this counts toward `mood_below_m03`.
const MOOD_LOW: f32 = -0.3;

/// How many `Activity` names there are, and the order a person's hour counts are kept in. The
/// order is `Activity::name()`'s: idle, going, eating, foraging, sleeping, talking, loitering,
/// wandering, working, drinking, down. `slot` is an exhaustive match, so a new `Activity`
/// variant stops this file compiling until it is given a place here.
const ACTIVITIES: usize = 11;
const IDLE: usize = 0;
const GOING: usize = 1;
const EATING: usize = 2;
const SLEEPING: usize = 4;
const TALKING: usize = 5;
const LOITERING: usize = 6;
const WORKING: usize = 8;
const DOWN: usize = 10;

/// The eight dispositions in the order of `mind::Dispositions`' fields (OST-554).
const DISPOSITIONS: usize = 8;
pub const DISPOSITION_NAMES: [&str; DISPOSITIONS] = [
    "sociability",
    "industry",
    "curiosity",
    "caution",
    "warmth",
    "cheerfulness",
    "order",
    "independence",
];

/// A grown-up's hours by activity and core dispositions, as `grown_hours` keeps them.
type Grown = ([u32; ACTIVITIES], [f32; DISPOSITIONS]);

fn disposition_values(d: &crate::mind::Dispositions) -> [f32; DISPOSITIONS] {
    [
        d.sociability,
        d.industry,
        d.curiosity,
        d.caution,
        d.warmth,
        d.cheerfulness,
        d.order,
        d.independence,
    ]
}

/// One row of `AliveTally::activity_table` (OST-554): a group of sampled people, how many, their
/// pooled sampled hours (sleeping included), and the share of those hours in each activity, in
/// `READABLE` order (idle, going, eating, foraging, sleeping, talking, loitering, wandering,
/// working, drinking).
#[derive(Clone, Debug, PartialEq)]
pub struct ActivityRow {
    pub group: String,
    pub people: usize,
    pub hours: u64,
    pub shares: [f64; ACTIVITIES],
}

/// Why an awake person stood in the plain idle pose (OST-457), read from the world as it is, in
/// the order of the first reason that holds. This reads facts, not the chooser's own reasons:
/// the chooser (systems/decide.rs) records none for a loiter.
pub const IDLE_CAUSES: [&str; 7] = [
    "rest_hours",
    "bad_weather",
    "tired",
    "no_open_work",
    "work_out_of_reach",
    "work_waiting_on_materials",
    "work_open_unchosen",
];

/// The time-of-day buckets idle hours are counted in: night 22 to 6, morning 6 to 12, afternoon
/// 12 to 18, evening 18 to 22.
pub const IDLE_TIMES: [&str; 4] = ["night", "morning", "afternoon", "evening"];

/// Idle looks per hour: at 15, 30 and 45 minutes past it. `idle_hours` counts a look as a third.
pub const IDLE_SAMPLES_PER_HOUR: u64 = 3;

/// Whether `tick` is one of the idle looks of the hour (15, 30 and 45 minutes past it).
pub fn idle_sample_due(tick: u64) -> bool {
    let m = crate::time::TICKS_PER_MINUTE;
    matches!(tick % crate::time::TICKS_PER_HOUR, t if t == 15 * m || t == 30 * m || t == 45 * m)
}

fn idle_time(tick: u64) -> usize {
    match (tick % TICKS_PER_DAY) / crate::time::TICKS_PER_HOUR {
        6..=11 => 1,
        12..=17 => 2,
        18..=21 => 3,
        _ => 0,
    }
}

fn idle_cause(w: &World, a: &Agent) -> usize {
    if a.rest_time_at(w.meta.tick) {
        return 0;
    }
    if w.weather.rainfall() > 0.0 {
        return 1;
    }
    if a.needs.rest < 0.3 {
        return 2;
    }
    let free = |k: ResKey| w.reservations.is_free_for(k, a.id);
    // An order somebody else has taken up is theirs: the chooser never offers it.
    let open = |d: &&crate::work::designation::Designation| {
        !d.done
            && d.community == a.community
            && d.owner.is_none_or(|o| o == a.id)
            && free(ResKey::Designation(d.id))
    };
    let mut any = false;
    let mut reachable = false;
    let mut ready = false;
    for d in w.designations.iter().filter(open) {
        any = true;
        // The order's tile or one beside it, on the order's level, is in the person's region (the
        // work census's reach): a tree or a rock face is worked from the next tile, and stairs
        // join the levels in the region.
        let near = |n: &crate::nav::Nav| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| n.reach(a.pos, TilePos::new(d.pos.x + dx, d.pos.y + dy, d.pos.z)))
            })
        };
        if w.nav.as_ref().is_some_and(near) {
            reachable = true;
            // Whether the game's own planner would give this person the order now; one it cannot
            // plan (materials not in store, a station busy, a site fault), or whose tools, goods or
            // station somebody else is using, is waiting on something, however the order's own
            // requirement list reads.
            ready |= crate::work::planner::plan_for(w, a.id, d)
                .is_some_and(|p| p.keys.iter().all(|&k| free(k)));
        }
    }
    match (any, reachable, ready) {
        (false, ..) => 3,
        (true, false, _) => 4,
        (true, true, false) => 5,
        _ => 6,
    }
}

/// Which of a person's ten counters an activity is added to.
fn slot(a: &Activity) -> usize {
    match a {
        Activity::Idle => IDLE,
        Activity::Going { .. } => GOING,
        Activity::Eating { .. } => EATING,
        Activity::Foraging { .. } => 3,
        Activity::Sleeping { .. } => SLEEPING,
        Activity::Talking { .. } => TALKING,
        // Both use the standing pose. Keep the reason on the activity itself.
        Activity::Loitering { .. } | Activity::Staying { .. } => LOITERING,
        Activity::Wandering { .. } => 7,
        Activity::Working { .. } => WORKING,
        Activity::Drinking { .. } => 9,
        // Drawn as standing still (OST-217): no sprite of its own yet.
        Activity::Mourning { .. } => LOITERING,
        // One tick on arrival (OST-226), drawn as standing still too.
        Activity::Smashing { .. } => LOITERING,
        // The hand-over is one tick on arrival (OST-379); the walk there is Going.
        Activity::Giving { .. } => LOITERING,
        // Taken up in one tick on arrival (OST-387); the walk there is Going.
        Activity::Fetching { .. } => LOITERING,
        // Lying hurt where they fell (OST-478): counted apart from standing loitering so
        // `standing_share` is not inflated by the injured (#198); no lying pose yet (OST-842).
        Activity::Down { .. } => DOWN,
    }
}

/// What the client draws for each activity (OST-867). Index = the activity's counter slot, so
/// the rows are in `slot` order. `still` is the frame shown when the person is not moving and
/// `moving` the one shown while walking; `plain_standing` is true when `still` is the plain
/// standing loop, which a watcher cannot tell from doing nothing. Read from
/// `godot/scripts/render/entity_layer.gd` (the pose match in `"person"`) and
/// `crates/hf-godot/src/lib.rs::person_pose`. A fight, a fresh wound and the dead override all
/// of these; a person who carries something while moving is drawn with the carry cycle.
pub struct Drawn {
    pub activity: &'static str,
    pub still: &'static str,
    pub moving: &'static str,
    pub plain_standing: bool,
}

pub const READABLE: [Drawn; ACTIVITIES] = [
    Drawn {
        activity: "idle",
        still: "stand loop with a glance",
        moving: "walk",
        plain_standing: true,
    },
    Drawn {
        activity: "going",
        still: "stand loop with a glance",
        moving: "walk",
        plain_standing: true,
    },
    Drawn {
        activity: "eating",
        still: "eating cycle",
        moving: "walk",
        plain_standing: false,
    },
    Drawn {
        activity: "foraging",
        still: "stoop cycle",
        moving: "walk",
        plain_standing: false,
    },
    Drawn {
        activity: "sleeping",
        still: "sleep, breathing and stirring",
        moving: "walk",
        plain_standing: false,
    },
    Drawn {
        activity: "talking",
        still: "talking cycle",
        moving: "walk",
        plain_standing: false,
    },
    Drawn {
        activity: "loitering",
        still: "stand loop with a glance",
        moving: "walk",
        plain_standing: true,
    },
    Drawn {
        activity: "wandering",
        still: "stand loop with a glance",
        moving: "walk",
        plain_standing: true,
    },
    Drawn {
        activity: "working",
        still: "see `work_drawn`; stand loop when not at the work step",
        moving: "walk, or carry cycle",
        plain_standing: false,
    },
    Drawn {
        activity: "drinking",
        still: "drinking cycle",
        moving: "walk",
        plain_standing: false,
    },
    Drawn {
        activity: "down",
        still: "standing loop until OST-842 adds a lying pose (not standing at ease)",
        moving: "walk",
        plain_standing: false,
    },
];

/// What the client draws for this activity.
pub fn drawn(a: &Activity) -> &'static Drawn {
    &READABLE[slot(a)]
}

/// The frame and the emote the client shows at the work step of a designation of this kind
/// (the `"person"` pose-2 branch and the bridge's `agent_row` code). Every kind is listed so that
/// a new one must be given a place here.
pub fn work_drawn(kind: &crate::work::DesignationKind) -> (&'static str, &'static str) {
    use crate::work::DesignationKind as K;
    match kind {
        K::Chop => ("swing", "tool"),
        K::Mine | K::DigStairs | K::DigEarth | K::DigChannel => ("swing", "sledgehammer"),
        K::BuildWall(_)
        | K::BuildDoor
        | K::BuildStairs(_)
        | K::BuildFloor(_)
        | K::BuildRoof(_)
        | K::BuildStructure(..)
        | K::Mend(_)
        | K::MendTool(_) => ("tap", "hammer"),
        K::Craft(_) => ("tap", "saw"),
        K::Cook => ("tap", "vessel"),
        K::Sow | K::Harvest => ("stoop", "tool"),
        K::BeatOut => ("stoop", "bucket"),
        K::Douse => ("stoop", "bucket"),
        K::Tend(_) | K::TakeLimb(_) | K::Unbind(_) => ("tend cycle", "poultice"),
        K::Hunt(_) => ("stoop", "weapon"),
        K::Study(_) => ("stoop", "record"),
        K::ClearRoof
        | K::Haul
        | K::TakeUp(_)
        | K::Engrave
        | K::Fish
        | K::Snare
        | K::Tame(_)
        | K::FuelHearth(_)
        | K::FuelLamp(_)
        | K::FetchWater
        | K::Uproot
        | K::Sweep(_) => ("stoop", "none"),
    }
}

/// The kind of work a sampled `Working` hour is counted under (OST-553), in the order of the
/// per-person counters and of `WORK_HOUR_KEYS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkFamily {
    Build,
    Farm,
    Cook,
    Craft,
    Haul,
    HuntFish,
    Mine,
    Tend,
}

const WORK_FAMILIES: usize = 8;
/// The report's pooled hour counts, one per `WorkFamily`.
const WORK_HOUR_KEYS: [&str; WORK_FAMILIES] = [
    "work_hours_build",
    "work_hours_farm",
    "work_hours_cook",
    "work_hours_craft",
    "work_hours_haul",
    "work_hours_hunt_fish",
    "work_hours_mine",
    "work_hours_tend",
];

/// The day-spread keys (OST-334), one row per activity in `READABLE` order: the mean, least and
/// greatest share, and the p90-p10 spread.
const DAY_KEYS: [[&str; 4]; ACTIVITIES] = [
    [
        "day_idle_mean",
        "day_idle_min",
        "day_idle_max",
        "day_idle_spread",
    ],
    [
        "day_going_mean",
        "day_going_min",
        "day_going_max",
        "day_going_spread",
    ],
    [
        "day_eating_mean",
        "day_eating_min",
        "day_eating_max",
        "day_eating_spread",
    ],
    [
        "day_foraging_mean",
        "day_foraging_min",
        "day_foraging_max",
        "day_foraging_spread",
    ],
    [
        "day_sleeping_mean",
        "day_sleeping_min",
        "day_sleeping_max",
        "day_sleeping_spread",
    ],
    [
        "day_talking_mean",
        "day_talking_min",
        "day_talking_max",
        "day_talking_spread",
    ],
    [
        "day_loitering_mean",
        "day_loitering_min",
        "day_loitering_max",
        "day_loitering_spread",
    ],
    [
        "day_wandering_mean",
        "day_wandering_min",
        "day_wandering_max",
        "day_wandering_spread",
    ],
    [
        "day_working_mean",
        "day_working_min",
        "day_working_max",
        "day_working_spread",
    ],
    [
        "day_drinking_mean",
        "day_drinking_min",
        "day_drinking_max",
        "day_drinking_spread",
    ],
    [
        "day_down_mean",
        "day_down_min",
        "day_down_max",
        "day_down_spread",
    ],
];

/// The family of a designation of this kind. It follows `systems::work::skill_for` where that
/// names the work (felling is building, putting out a fire and fetching water are hauling),
/// except that tending is its own family, pulling weeds is farming, taming goes with hunting and
/// fishing (animal work), and carving and study go with craft. Every kind is listed so that a
/// new one must be given a place here.
pub fn work_family(kind: &crate::work::DesignationKind) -> WorkFamily {
    use crate::work::DesignationKind as K;
    use WorkFamily as F;
    match kind {
        K::BuildWall(_)
        | K::BuildDoor
        | K::BuildStairs(_)
        | K::BuildFloor(_)
        | K::BuildRoof(_)
        | K::BuildStructure(..)
        | K::ClearRoof
        | K::Chop
        | K::Mend(_)
        | K::MendTool(_) => F::Build,
        K::Sow | K::Harvest | K::Uproot => F::Farm,
        K::Cook => F::Cook,
        K::Craft(_) | K::Engrave | K::Study(_) => F::Craft,
        K::Haul
        | K::FuelHearth(_)
        | K::FuelLamp(_)
        | K::FetchWater
        | K::Douse
        | K::BeatOut
        | K::Sweep(_) => F::Haul,
        K::Hunt(_) | K::Fish | K::Snare | K::Tame(_) => F::HuntFish,
        K::Mine | K::DigStairs | K::DigEarth | K::DigChannel => F::Mine,
        K::Tend(_) | K::TakeLimb(_) | K::Unbind(_) => F::Tend,
        K::TakeUp(_) => F::Haul,
    }
}

/// What the run has shown so far. Plain vectors, kept in the order the hours were observed.
#[derive(Clone, Debug, PartialEq)]
pub struct AliveTally {
    /// Every sampled person's mood at every observed hour.
    mood: Vec<f32>,
    /// The population s.d. of moods at each observed hour that sampled enough people.
    spread: Vec<f32>,
    /// Per game day: (sum of moods, people sampled), for the mean mood by day.
    by_day_mean: BTreeMap<u64, (f32, u32)>,
    /// Per person: the hours they were sampled in each activity, indexed by `slot` (#1490).
    activity_hours: BTreeMap<AgentId, [u32; ACTIVITIES]>,
    /// The sampled hours a person needs before the per-person activity keys read them.
    min_hours: u32,
    /// What the latest `observe_ties` saw (#1491); all zero until it is called.
    ties: TieCounts,
    /// (hostile, top-five) tie counts added up over the `observe_ties` calls, the one tie key
    /// that is a run's sum rather than the latest look (#1491: `ties_hostile`). It holds at most
    /// one look per tick: see `last_look`.
    hostile_pool: (u32, u32),
    /// The tick of the latest `observe_ties` and the counts it added to `hostile_pool`, so that
    /// a second look at the same tick can take that look's counts out again before it adds its
    /// own (#1491, FIXLOG 2026-11-14 #1491 second fix). `None` until the first look.
    last_look: Option<(u64, (u32, u32))>,
    /// Every bereavement followed so far, open or closed, in the order they were opened (#1492).
    grief: Vec<GriefTrack>,
    /// Each sampled person's mood minus the mean mood of the rest of their community at the latest
    /// `observe_hour` (#1492); a person alone in their community has none. Replaced each hour.
    last_rel: BTreeMap<AgentId, f32>,
    /// The tick of the latest `observe_hour` (#1492): how old a bereavement is at the latest look,
    /// whether or not the person was sampled at it (away, dead and out of any community are not).
    last_hour: u64,
    /// (community, cause) of every death `observe_events` has seen, so a later death with a cause
    /// already seen in the same community counts toward `cause_repeat` (#1823). A death with no
    /// community does not add here and is never a repeat.
    causes_seen: BTreeSet<(CommunityId, String)>,
    /// Deaths counted so far whose cause had already killed someone in the same community
    /// (#1823: `cause_repeat`).
    cause_repeat: u32,
    /// Deaths counted so far where the victim held a lesson (confidence >= 0.5) about the cause
    /// but it was not heeded (#1823: `lesson_ignored`).
    lesson_ignored: u32,
    /// Per person: the game days they fished through the ice (a `Fished` with `ice`), oldest
    /// first, one entry a day, trimmed to the last `ICE_WINDOW_DAYS` each time one is added
    /// (OST-348): what a witness's `ice_witness_before` is read from at a death.
    ice_days: BTreeMap<AgentId, VecDeque<u64>>,
    /// Every death through the ice seen, in order (OST-348).
    ice_deaths: Vec<IceDeath>,
    /// Per person: the water tile of their latest fall through the ice not yet matched to their
    /// death (`WentThroughIce.at`, OST-606), so the death is read at the tile the ice gave way on.
    ice_fell: BTreeMap<AgentId, TilePos>,
    /// The fish caught through the ice by anyone (OST-348: `ice_fish`).
    ice_fish: u64,
    /// Per event kind (a `kind_name`): (far, all) of the events of that kind in which the doer
    /// stood more than one tile from the one it was done to when it happened (W1234, #407; the
    /// ring of #410 reads these). Only `limb_taken` is counted so far.
    far_hands: BTreeMap<&'static str, (u32, u32)>,
    /// The latest tick `observe_events` was called at (`w.meta.tick`), which a death's 20 days
    /// after are settled against (OST-348).
    ice_now: u64,
    /// Sums of the five mood terms (`systems::needs::mood_terms`) over every sampled person at
    /// each 10-day look, and how many person-looks that is (OST-904).
    term_sums: [f64; 5],
    term_n: u32,
    /// The 10-day window (tick over `TERMS_EVERY`) of the latest look, so each window is read once.
    terms_window: Option<u64>,
    /// Watched Major events (OST-004) still inside `GLANCE_MAJOR_WINDOW`, in the order seen.
    major_watch: Vec<MajorWatch>,
    /// Per kind in `GLANCE_MAJOR_KINDS`: (missed, all) of the watched events whose hour has run
    /// out. They are folded in here once settled, so a long run keeps no per-event record.
    major_counts: BTreeMap<&'static str, (u32, u32)>,
    /// OST-161: events of Notable or above with a place, kept for one game hour
    /// (`GLANCE_MAJOR_WINDOW`), so a camera sample near one can be counted eventful.
    eventful_watch: Vec<(u64, TilePos)>,
    /// OST-161: camera samples seen, and of those the ones that landed on a kept event.
    glance_eventful_n: u32,
    glance_samples_n: u32,
    /// The feed's rows of the day being read (OST-864): events at Notable or above that the
    /// viewer may be told of, with the day they belong to.
    feed_day: Option<u64>,
    feed_rows: Vec<(i64, u64, Event)>,
    /// Per settled day: (lines before folding, lines after `view::fold::fold`).
    feed_days: Vec<(u32, u32)>,
    /// Sampled hours in each activity, pooled: `[children, everyone else]` (OST-554). A person
    /// counts in the first while `Agent::is_child` at the sampled tick.
    stage_hours: [[u64; ACTIVITIES]; 2],
    /// Awake sampled hours, and those drawn in the plain idle pose (`view::pose::pose_of`), for
    /// `pose_zero_share` (OST-457).
    pose_hours: [u64; 2],
    /// Of the idle hours, by `IDLE_CAUSES` (why nothing was in hand) and by time of day
    /// (`IDLE_TIMES`) (OST-457).
    idle_cause_hours: [u64; IDLE_CAUSES.len()],
    idle_time_hours: [u64; IDLE_TIMES.len()],
    /// The people ever sampled as a child, and as not a child, for the table's head counts.
    stage_people: [BTreeSet<AgentId>; 2],
    /// Per person who has dispositions: their hours sampled while not a child, by activity, and
    /// their core dispositions (`DISPOSITIONS` order) at the latest such hour (OST-554).
    grown_hours: BTreeMap<AgentId, Grown>,
    /// Per person: the hours they were sampled `Working`, by the `work_family` of the order
    /// worked (OST-553). Nobody has a row before their first such hour.
    family_hours: BTreeMap<AgentId, [u32; WORK_FAMILIES]>,
    /// The sampled hours a person needs before the day-spread keys read them (OST-334).
    day_min_hours: u32,
    /// Per person: (hours on a goal a want of theirs lifts, hours) over the hours they were
    /// sampled holding an active want and neither asleep nor eating (OST-334). Nobody has a row
    /// before their first such hour.
    want_hours: BTreeMap<AgentId, (u32, u32)>,
}

/// One death through the ice (OST-348): when, who, the water tile, and who saw it with what
/// they did on the ice around it.
#[derive(Clone, Debug, PartialEq)]
pub struct IceDeath {
    pub tick: u64,
    pub dead: AgentId,
    /// The water tile the ice gave way on: the `at` of the `WentThroughIce` row pushed before
    /// the death (OST-606). Without one (a row not fed), the death's tile if it is water, else the
    /// first water tile beside it (`ice_water`), else the death's tile.
    pub water: TilePos,
    /// Each witness and their mornings on the ice in the `ICE_WINDOW_DAYS` days before
    /// (the death's own day included, up to the death).
    before: BTreeMap<AgentId, u32>,
    /// Each witness and the days they fished the ice after the death, up to `ICE_WINDOW_DAYS`
    /// days after the death's day.
    after: BTreeMap<AgentId, BTreeSet<u64>>,
}

impl IceDeath {
    /// The people who saw it, in id order.
    pub fn witnesses(&self) -> impl Iterator<Item = AgentId> + '_ {
        self.before.keys().copied()
    }

    fn day(&self) -> u64 {
        self.tick / TICKS_PER_DAY
    }

    /// Whether the window after has run out by `now`: the day after the last day counted.
    fn settled(&self, now: u64) -> bool {
        now / TICKS_PER_DAY > self.day() + ICE_WINDOW_DAYS
    }
}

/// A guess at the water tile a death through the ice at `at` went in at, for a death fed without
/// its `WentThroughIce` row: `at` if it is water, else the first
/// water tile among its eight neighbours on its level (the sides first, then the corners), else
/// `at`. `fish::caught` kills the fisher where they stand, on the bank beside the water they fish.
fn ice_water(w: &World, at: TilePos) -> TilePos {
    const AROUND: [(i32, i32); 9] = [
        (0, 0),
        (1, 0),
        (-1, 0),
        (0, 1),
        (0, -1),
        (1, 1),
        (1, -1),
        (-1, 1),
        (-1, -1),
    ];
    AROUND
        .iter()
        .map(|&(dx, dy)| at.offset(dx, dy, 0))
        .find(|&p| w.grid.in_bounds(p) && w.grid.get(p).is_water())
        .unwrap_or(at)
}

/// One Major event being watched for `glance_missed_major`.
#[derive(Clone, Debug, PartialEq)]
struct MajorWatch {
    kind: &'static str,
    at_tick: u64,
    /// The event's place; with `None` the event always settles as missed.
    at: Option<TilePos>,
    shown: bool,
}

impl AliveTally {
    /// `hours` as a share of the idle hours; 0 when there were none (OST-457).
    fn idle_share(&self, hours: u64) -> f64 {
        if self.pose_hours[1] == 0 {
            0.0
        } else {
            hours as f64 / self.pose_hours[1] as f64
        }
    }

    /// How many (person, hour) mood samples `observe_hour` has taken, for a test that checks a
    /// scene was sampled as often as it was stepped.
    pub fn mood_samples(&self) -> usize {
        self.mood.len()
    }

    /// Each sampled person's hours in each activity, in id order and `READABLE` order, for a test
    /// that compares named people's days or checks how often each of them was sampled.
    pub fn person_hours(&self) -> Vec<(AgentId, [u32; ACTIVITIES])> {
        self.activity_hours
            .iter()
            .map(|(&id, &h)| (id, h))
            .collect()
    }

    /// Each bereavement followed, as (who, whom they lost, ticks since the death of every point
    /// on its curve), for a test that checks the grief keys rest on looks that were really taken.
    pub fn grief_points(&self) -> Vec<(AgentId, AgentId, Vec<u64>)> {
        self.grief
            .iter()
            .map(|t| (t.who, t.dead, t.curve.iter().map(|p| p.0).collect()))
            .collect()
    }
}

impl Default for AliveTally {
    fn default() -> Self {
        AliveTally {
            day_min_hours: DAY_MIN_HOURS,
            ..Self::with_min_hours(ACT_MIN_HOURS)
        }
    }
}

/// The counts of the latest `observe_ties`: `top` ties in everyone's top five, `saturated` of
/// them; `all` ties to someone the world holds (alive or dead, in the valley or away); the
/// `frozen` ties and the longest gap of any close tie in whole days; `to_dead` of the `all`
/// ties that are to someone no longer alive; and the opinions held toward people who left or
/// were exiled and have not been met for 100 or more days (`departed_opinions`).
#[derive(Clone, Debug, Default, PartialEq)]
struct TieCounts {
    top: u32,
    saturated: u32,
    all: u32,
    frozen: u32,
    close_max_days: u64,
    to_dead: u32,
    departed_opinions: Vec<f32>,
}

impl TieCounts {
    fn share(&self, part: u32, whole: u32) -> f64 {
        if whole == 0 {
            return 0.0;
        }
        f64::from(part) / f64::from(whole)
    }
}

/// One bereavement being followed (#1492): who lost whom, when, how they stood against their
/// community the hour before, and how they have stood at each hour since.
#[derive(Clone, Debug, PartialEq)]
struct GriefTrack {
    who: AgentId,
    dead: AgentId,
    at_tick: u64,
    /// `last_rel` of `who` at the latest `observe_hour` before the death was seen.
    baseline: f32,
    /// (ticks since the death, `last_rel`) at each hour looked at, in time order, from the death
    /// to `GRIEF_WINDOW` after it.
    curve: Vec<(u64, f32)>,
}

impl GriefTrack {
    fn day_ten(&self) -> Option<f32> {
        self.curve
            .iter()
            .find(|(since, _)| *since >= GRIEF_MARK)
            .filter(|(since, _)| *since < GRIEF_MARK + GRIEF_MARK_SLACK)
            .map(|(_, rel)| *rel)
    }

    /// Days from the death until the person is back: the first look after the first one more than
    /// `GRIEF_BACK` below baseline at which they are no more than that far below it. Someone who
    /// was never that far below reads 0.0 days. Someone who left and is not back reads `None`
    /// (not read yet) until the bereavement is `GRIEF_WINDOW` old at `latest`, the tick of the
    /// latest look, and 60.0 from then on (the rubric's "60 if never"): the curve stops at 60
    /// days, so they cannot come back later in it. A younger one may still come back, so counting
    /// it as 60 would push the median to "never" for every recent death at the end of a run
    /// (FIXLOG 2026-11-15 #1492, second round).
    fn days_back(&self, latest: u64) -> Option<f32> {
        let mut left = false;
        for &(since, rel) in &self.curve {
            if self.baseline - rel > GRIEF_BACK {
                left = true;
            } else if left {
                return Some(since as f32 / TICKS_PER_DAY as f32);
            }
        }
        if !left {
            return Some(0.0);
        }
        let aged = latest.saturating_sub(self.at_tick) >= GRIEF_WINDOW;
        aged.then_some((GRIEF_WINDOW / TICKS_PER_DAY) as f32)
    }
}

/// Inclusive bounds approved in docs/NORTH-STAR.md for keys the report measures.
#[derive(Clone, Copy, Debug)]
pub enum Target {
    AtMost(f64),
    AtLeast(f64),
}

pub const ALIVE_TARGETS: &[(&str, Target)] = &[
    ("mood_hi", Target::AtMost(0.15)),
    ("mood_clamped", Target::AtMost(0.02)),
    ("grief_drop_10d", Target::AtLeast(0.4)),
    ("standing_share", Target::AtMost(0.20)),
    ("work_share", Target::AtLeast(0.15)),
    ("ties_saturated", Target::AtMost(0.25)),
    ("ties_frozen", Target::AtMost(0.0)),
];

/// Named keys and their values, in a fixed order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AliveReport {
    pub rows: Vec<(&'static str, f64)>,
}

impl AliveReport {
    /// The value of one key, if the report has it.
    pub fn get(&self, key: &str) -> Option<f64> {
        self.rows.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
    }
}

impl AliveTally {
    /// An empty tally whose per-person keys (`day_distance`, `act_entropy_sd`, and the
    /// day-spread keys) read only people sampled at least `min_hours` hours. `default()` uses
    /// 2,000, and 2,400 for the day-spread keys; a test with a short run lowers both.
    pub fn with_min_hours(min_hours: u32) -> Self {
        AliveTally {
            mood: Vec::new(),
            spread: Vec::new(),
            by_day_mean: BTreeMap::new(),
            activity_hours: BTreeMap::new(),
            min_hours,
            ties: TieCounts::default(),
            hostile_pool: (0, 0),
            last_look: None,
            grief: Vec::new(),
            last_rel: BTreeMap::new(),
            last_hour: 0,
            causes_seen: BTreeSet::new(),
            cause_repeat: 0,
            lesson_ignored: 0,
            ice_days: BTreeMap::new(),
            ice_deaths: Vec::new(),
            ice_fell: BTreeMap::new(),
            ice_fish: 0,
            far_hands: BTreeMap::new(),
            ice_now: 0,
            term_sums: [0.0; 5],
            term_n: 0,
            terms_window: None,
            major_watch: Vec::new(),
            major_counts: BTreeMap::new(),
            eventful_watch: Vec::new(),
            glance_eventful_n: 0,
            glance_samples_n: 0,
            feed_day: None,
            feed_rows: Vec::new(),
            feed_days: Vec::new(),
            stage_hours: [[0; ACTIVITIES]; 2],
            pose_hours: [0; 2],
            idle_cause_hours: [0; IDLE_CAUSES.len()],
            idle_time_hours: [0; IDLE_TIMES.len()],
            stage_people: [BTreeSet::new(), BTreeSet::new()],
            grown_hours: BTreeMap::new(),
            family_hours: BTreeMap::new(),
            day_min_hours: min_hours,
            want_hours: BTreeMap::new(),
        }
    }

    /// Feed one tick's events to the day's feed count (OST-864): the rows that would reach the
    /// feed (Notable or above, told by `view::known::told`) are kept for their game-day; when
    /// the day changes it settles into one pair of counts, the lines as there are and the lines
    /// after `view::fold::fold`. The last, unfinished day is not counted. Reads only.
    pub fn observe_feed(&mut self, w: &World, events: &[Event]) {
        for e in events {
            let day = e.tick / TICKS_PER_DAY;
            if self.feed_day.is_some_and(|d| d != day) {
                let lines = self.feed_rows.len() as u32;
                let folded = crate::view::fold::fold(&self.feed_rows, w).len() as u32;
                self.feed_days.push((lines, folded));
                self.feed_rows.clear();
            }
            self.feed_day = Some(day);
            if e.severity >= Severity::Notable && crate::view::known::told(w, e) {
                let id = self.feed_rows.len() as i64;
                self.feed_rows.push((id, e.tick, e.clone()));
            }
        }
    }

    /// The mean per settled day of (lines, folded lines); (0, 0) before a day has settled.
    fn feed_means(&self) -> (f64, f64) {
        if self.feed_days.is_empty() {
            return (0.0, 0.0);
        }
        let n = self.feed_days.len() as f64;
        let lines: u64 = self.feed_days.iter().map(|d| u64::from(d.0)).sum();
        let folded: u64 = self.feed_days.iter().map(|d| u64::from(d.1)).sum();
        (lines as f64 / n, folded as f64 / n)
    }

    /// Look at who is standing about (OST-457), at one of the three quarter-hour marks of the
    /// hour (`idle_sample_due`). The hour itself is not used: that is when the settlement posts
    /// its work, and on the hour about 60% of idle adults would take a job against 2 to 5% at
    /// 15, 30 and 45 minutes past (W557), which would read as work open but unchosen.
    pub fn observe_idle(&mut self, w: &World) {
        let people: Vec<_> = w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person && a.community.is_some())
            .collect();
        // Who holds something other than food, as the client's pose does: a person standing with
        // a load is drawn carrying it, not idle.
        let carriers: BTreeSet<AgentId> = w
            .items
            .iter()
            .filter_map(|it| match it.place {
                crate::items::ItemPlace::Carried(id) if !it.kind.is_food() => Some(id),
                _ => None,
            })
            .collect();
        for a in &people {
            if slot(&a.activity) == SLEEPING {
                continue;
            }
            self.pose_hours[0] += 1;
            // Idle is drawn standing in the plain pose: not walking between steps either.
            if !a.is_moving()
                && crate::view::pose::pose_of(&a.activity, carriers.contains(&a.id)) == 0
            {
                self.pose_hours[1] += 1;
                self.idle_cause_hours[idle_cause(w, a)] += 1;
                self.idle_time_hours[idle_time(w.meta.tick)] += 1;
            }
        }
    }

    /// Sample this hour: the mood of every living person who belongs to a community, and,
    /// when five or more were sampled, the s.d. of those moods; and which activity each of them
    /// is in, kept per person (#1490); and for those working, the family of the order (OST-553).
    pub fn observe_hour(&mut self, w: &World) {
        let people: Vec<_> = w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person && a.community.is_some())
            .collect();
        for a in &people {
            let k = slot(&a.activity);
            self.activity_hours.entry(a.id).or_default()[k] += 1;
            if let Activity::Working { plan } = &a.activity {
                if let Some(d) = w.designations.iter().find(|d| d.id == plan.designation) {
                    let f = work_family(&d.kind) as usize;
                    self.family_hours.entry(a.id).or_default()[f] += 1;
                }
            }
            if k != SLEEPING
                && k != EATING
                && k != DOWN
                && a.aims.wants.iter().any(|x| x.state == AimState::Active)
            {
                let e = self.want_hours.entry(a.id).or_default();
                e.0 += u32::from(
                    a.intent
                        .active
                        .is_some_and(|t| t.aim.is_some_and(|aim| a.aims.holds(aim))),
                );
                e.1 += 1;
            }
            let child = a.is_child(w.meta.tick);
            self.stage_hours[usize::from(!child)][k] += 1;
            self.stage_people[usize::from(!child)].insert(a.id);
            if child {
                continue;
            }
            if let Some(d) = a.dispositions {
                let e = self
                    .grown_hours
                    .entry(a.id)
                    .or_insert(([0; ACTIVITIES], [0.0; DISPOSITIONS]));
                e.0[k] += 1;
                e.1 = disposition_values(&d);
            }
        }
        self.observe_grief(w.meta.tick, &people);
        let window = w.meta.tick / TERMS_EVERY;
        if self.terms_window != Some(window) {
            self.terms_window = Some(window);
            for a in &people {
                let t = crate::systems::needs::mood_terms(a, w.meta.tick);
                for (sum, x) in self.term_sums.iter_mut().zip(t) {
                    *sum += f64::from(x);
                }
                self.term_n += 1;
            }
        }
        let moods: Vec<f32> = people.iter().map(|a| a.mood).collect();
        if moods.is_empty() {
            return;
        }
        let day = self
            .by_day_mean
            .entry(w.meta.tick / TICKS_PER_DAY)
            .or_default();
        day.0 += moods.iter().sum::<f32>();
        day.1 += moods.len() as u32;
        if moods.len() >= SPREAD_MIN_PEOPLE {
            self.spread.push(std_dev(&moods));
        }
        self.mood.extend(moods);
    }

    /// Look at the ties of every living person who belongs to a community (the people the other
    /// keys sample) and keep what is seen, replacing the last look: the tie keys describe the
    /// world at the latest call, except `ties_hostile`, which adds the calls up (#1491; FIXLOG
    /// 2026-11-14 #1491). The caller decides when to look (the end of a run and every 30 days),
    /// and on a run whose length is a multiple of 30 days the two are the same tick. A look at
    /// the same tick as the last one therefore replaces that look's counts in the pool, so the
    /// pool holds at most one look per tick, the latest; a look at an earlier tick than the last
    /// one (not expected) is added like any other.
    pub fn observe_ties(&mut self, w: &World) {
        // Who the world holds, and how: `Some(true)` living, `Some(false)` dead (`death` set),
        // `None` gone from the valley without dying (left or exiled, `systems/society.rs`
        // `leave_valley`). Everyone in the valley and everyone off the map (a journey, a captive,
        // a taken child; `w.overworld.away` keeps them whole and alive, and someone who dies away
        // is put back in `w.agents` first, systems/expedition.rs). A tie to an id found in
        // neither is to no one the world can say is dead, so it is read as neither dead nor
        // living (FIXLOG 2026-11-14 #1491 fix). No one is in both lists, so the order of the
        // chain below decides nothing; were someone in both, `w.agents` (inserted last) would win.
        let mut state_of: BTreeMap<AgentId, Option<bool>> = BTreeMap::new();
        for a in w.overworld.away.iter().chain(w.agents.iter()) {
            let state = if a.alive {
                Some(true)
            } else if a.death.is_some() {
                Some(false)
            } else {
                None
            };
            state_of.insert(a.id, state);
        }
        let now = w.meta.tick;
        let mut c = TieCounts::default();
        let mut hostile = 0;
        // Whose ties are read: the people `observe_hour` samples, so only those in `w.agents`.
        // A colonist away on a journey or held captive is in `w.overworld.away`, and their own
        // ties are not read while they are away (they are still the other end of someone's
        // tie, above); FIXLOG 2026-11-14 #1491 second fix.
        for a in w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person && a.community.is_some())
        {
            // The map is in id order, and the sort is stable, so equally strong ties rank the
            // lower id first.
            let mut opinions = Vec::new();
            for (other, r) in &a.relationships {
                opinions.push(r.opinion);
                if let Some(state) = state_of.get(other) {
                    c.all += 1;
                    c.to_dead += u32::from(*state != Some(true));
                    if state.is_none() && now.saturating_sub(r.met) >= TIE_FROZEN_TICKS {
                        c.departed_opinions.push(r.opinion);
                    }
                }
                // OST-829: only meeting someone tends a close tie. Hearsay moves `last_contact`
                // without stamping `met`; an unstamped tie (an older save) still reads
                // `last_contact`.
                let seen = if r.met > 0 { r.met } else { r.last_contact };
                let gap = now.saturating_sub(seen);
                if r.opinion >= TIE_CLOSE {
                    c.close_max_days = c.close_max_days.max(gap / TICKS_PER_DAY);
                    c.frozen += u32::from(gap >= TIE_FROZEN_TICKS);
                }
            }
            opinions.sort_by(|x, y| y.abs().total_cmp(&x.abs()));
            for o in opinions.into_iter().take(TIES_TOP) {
                c.top += 1;
                c.saturated += u32::from(o >= TIE_SATURATED);
                hostile += u32::from(o < 0.0);
            }
        }
        // A second look at the tick of the last one takes that look's counts out first, so a run
        // whose end falls on a 30-day look does not weigh its last sample twice (FIXLOG
        // 2026-11-14 #1491 second fix). `last_look` always holds what the latest call added, so
        // the subtraction cannot underflow.
        if let Some((tick, (h, t))) = self.last_look {
            if tick == now {
                self.hostile_pool.0 -= h;
                self.hostile_pool.1 -= t;
            }
        }
        self.hostile_pool.0 += hostile;
        self.hostile_pool.1 += c.top;
        self.last_look = Some((now, (hostile, c.top)));
        self.ties = c;
    }

    /// Read this tick's events and open a bereavement for each living, sampled person close to
    /// someone who died (#1492; FIXLOG 2026-11-15 #1492). `last_rel` at the latest `observe_hour`
    /// is their baseline, so call this after the hour before the death and before the hours
    /// after it. The bereaved are the dead person's partner, mother, father and children, a link
    /// read from either end: `die` clears the survivor's `partner` but not the dead person's, so
    /// a partner can only be found from the dead person's record, and a child's mother or father
    /// is found from the child's. Who is not bereaved: siblings, grandparents, friends, anyone
    /// with no baseline (no hour seen yet, no community or away at the last hour, alone in their
    /// community), anyone not alive and in `w.agents` now (a person away is not looked at), and
    /// anyone at all when the dead is an animal. The same death fed twice opens one bereavement
    /// per bereaved person; a person who lost two people has two.
    ///
    /// The ice keys (OST-348) are read here too: every `Fished` row on the ice, and every death
    /// whose cause contains "through the ice" (see `observe_ice_death`).
    pub fn observe_events(&mut self, w: &World, events: &[Event]) {
        self.ice_now = self.ice_now.max(w.meta.tick);
        // OST-161: keep events of Notable or above with a place for one game hour, so a camera
        // sample near one of them can be counted eventful in `observe_glance`.
        self.eventful_watch
            .retain(|&(t, _)| w.meta.tick.saturating_sub(t) <= GLANCE_MAJOR_WINDOW);
        for e in events {
            if e.severity >= Severity::Notable {
                if let Some(at) = e.at {
                    self.eventful_watch.push((e.tick, at));
                }
            }
        }
        // W1234 (#407): a limb is cut by a healer who stands beside the patient. Count each cut
        // and those where the two were more than one tile apart; read only, no effect on play.
        for e in events {
            if let EventKind::LimbTaken { agent, by, .. } = &e.kind {
                let pos = |id: &AgentId| w.agents.iter().find(|a| a.id == *id).map(|a| a.pos);
                if let (Some(p), Some(h)) = (pos(agent), pos(by)) {
                    let c = self.far_hands.entry("limb_taken").or_default();
                    c.1 += 1;
                    c.0 += u32::from(p.dist(h) > 1);
                }
            }
        }
        for e in events {
            if let EventKind::Fished {
                agent,
                count,
                ice: true,
            } = &e.kind
            {
                self.observe_ice_morning(*agent, e.tick, *count);
                continue;
            }
            // Where the ice gave way under someone (OST-606): pushed before their death, so the
            // death below is read at this tile, the one the fear of the ice (`fears.rs`) reads.
            if let EventKind::WentThroughIce {
                agent,
                at,
                survived: false,
            } = &e.kind
            {
                self.ice_fell.insert(*agent, *at);
                continue;
            }
            let EventKind::Died { agent, cause } = &e.kind else {
                continue;
            };
            let dead = *agent;
            let record = w.agents.iter().find(|a| a.id == dead);
            if record.is_some_and(|d| d.species != Species::Person) {
                continue;
            }
            self.observe_death_cause(record, cause);
            if cause.contains(ICE_CAUSE) {
                self.observe_ice_death(w, e, dead);
            }
            let mut kin: BTreeSet<AgentId> = BTreeSet::new();
            if let Some(d) = record {
                kin.extend(
                    d.partner
                        .into_iter()
                        .chain(d.mother)
                        .chain(d.father)
                        .chain(d.children.iter().copied()),
                );
            }
            kin.extend(
                w.agents
                    .iter()
                    .filter(|a| {
                        a.partner == Some(dead)
                            || a.mother == Some(dead)
                            || a.father == Some(dead)
                            || a.children.contains(&dead)
                    })
                    .map(|a| a.id),
            );
            for who in kin {
                let alive = w.agents.iter().any(|a| a.id == who && a.alive);
                let Some(&baseline) = self.last_rel.get(&who) else {
                    continue;
                };
                let known = self.grief.iter().any(|t| t.who == who && t.dead == dead);
                if who == dead || !alive || known {
                    continue;
                }
                self.grief.push(GriefTrack {
                    who,
                    dead,
                    at_tick: e.tick,
                    baseline,
                    curve: Vec::new(),
                });
            }
        }
    }

    /// `cause_repeat` and `lesson_ignored` (#1823, FIXLOG 2026-11-15 #1823), for one death whose
    /// victim is `record` (still in `w.agents`, `alive == false`; absent for a death the world
    /// does not hold). `cause_repeat` counts a death whose cause has already killed someone in
    /// the same community; a death with no community is never a repeat and is never recorded as
    /// a cause seen. `lesson_ignored` counts a death whose victim held a lesson (confidence
    /// `>=` 0.5) whose cue is one `cues_for(cause)` lists, read whether or not the cause repeats.
    fn observe_death_cause(&mut self, record: Option<&Agent>, cause: &str) {
        if let Some(community) = record.and_then(|d| d.community) {
            let seen = (community, cause.to_string());
            if !self.causes_seen.insert(seen) {
                self.cause_repeat += 1;
            }
        }
        let cues = cues_for(cause);
        if !cues.is_empty()
            && record.is_some_and(|d| {
                d.learning
                    .lessons
                    .iter()
                    .any(|l| l.confidence >= LESSON_HELD && cues.contains(&l.cue))
            })
        {
            self.lesson_ignored += 1;
        }
    }

    /// A morning on the ice (OST-348): `who` fished through the ice at `tick` and caught `count`.
    /// The fish go to `ice_fish`; the day goes to `who`'s own days on the ice (kept for the
    /// `ICE_WINDOW_DAYS` before a later death), and to every death through the ice `who`
    /// witnessed whose window after still holds this day. A second morning on one day counts once.
    fn observe_ice_morning(&mut self, who: AgentId, tick: u64, count: u32) {
        self.ice_fish += u64::from(count);
        let day = tick / TICKS_PER_DAY;
        let days = self.ice_days.entry(who).or_default();
        if days.back() != Some(&day) {
            days.push_back(day);
        }
        while days.front().is_some_and(|&d| d + ICE_WINDOW_DAYS < day) {
            days.pop_front();
        }
        for death in &mut self.ice_deaths {
            if day < death.day() || day > death.day() + ICE_WINDOW_DAYS {
                continue;
            }
            if let Some(after) = death.after.get_mut(&who) {
                after.insert(day);
            }
        }
    }

    /// A death through the ice (OST-348), the `Died` row `e` of `dead`. The water tile is the
    /// `at` of the `WentThroughIce` row fed before it (OST-606), else a guess from the death's
    /// place (`ice_water`); its witnesses are the people `perception::witnesses`
    /// gives for that tile at this tick (alive, awake, on its level, within 12 tiles and in line of
    /// sight; children too) other than the dead. Each witness's mornings on the ice in the
    /// `ICE_WINDOW_DAYS` days before are read from `ice_days` now. A death with neither a fall
    /// row nor a place has no water tile and no witnesses, and is not recorded. Each row is to be
    /// fed once: the same `Died` fed twice records the death twice, and the same `Fished` twice
    /// counts its fish twice (the soak feeds each tick's rows once).
    fn observe_ice_death(&mut self, w: &World, e: &Event, dead: AgentId) {
        let fell = self.ice_fell.remove(&dead);
        let Some(water) = fell.or_else(|| e.at.map(|at| ice_water(w, at))) else {
            return;
        };
        let day = e.tick / TICKS_PER_DAY;
        let first = day.saturating_sub(ICE_WINDOW_DAYS);
        let mut before = BTreeMap::new();
        for i in crate::mind::perception::witnesses(
            w,
            water,
            crate::mind::perception::SIGHT_RADIUS,
            false,
        ) {
            let who = w.agents[i].id;
            if who == dead {
                continue;
            }
            let n = self
                .ice_days
                .get(&who)
                .map_or(0, |days| days.iter().filter(|&&d| d >= first).count());
            before.insert(who, n as u32);
        }
        let after = before.keys().map(|&who| (who, BTreeSet::new())).collect();
        self.ice_deaths.push(IceDeath {
            tick: e.tick,
            dead,
            water,
            before,
            after,
        });
    }

    /// Every death through the ice seen so far, in order (OST-348).
    pub fn ice_deaths(&self) -> &[IceDeath] {
        &self.ice_deaths
    }

    /// (`ice_deaths`, `ice_witnesses`, `ice_witness_return`, `ice_witness_before`): see `report`.
    fn ice_keys(&self) -> (f64, f64, f64, f64) {
        let witnesses: usize = self.ice_deaths.iter().map(|d| d.before.len()).sum();
        let (mut n, mut after, mut before) = (0u32, 0u64, 0u64);
        for d in self.ice_deaths.iter().filter(|d| d.settled(self.ice_now)) {
            for (who, b) in &d.before {
                n += 1;
                before += u64::from(*b);
                after += d.after.get(who).map_or(0, |days| days.len() as u64);
            }
        }
        let per = |sum: u64| {
            if n == 0 {
                0.0
            } else {
                sum as f64 / f64::from(n)
            }
        };
        (
            self.ice_deaths.len() as f64,
            witnesses as f64,
            per(after),
            per(before),
        )
    }

    /// The hourly part of the grief keys (#1492): work out each sampled person's mood against the
    /// mean of the rest of their community, keep it as `last_rel`, and add it to the curve of every
    /// bereavement of theirs that is no more than `GRIEF_WINDOW` old. The rest of the community is
    /// the other sampled people with the same community id (the dead, people away, people with no
    /// community and animals are not sampled); someone alone in theirs has no mean to be measured
    /// against, so no sample. A look at the tick of the curve's last point replaces it; a look at
    /// an earlier tick, or before the death, is not added to any curve. `last_hour` keeps the
    /// latest tick looked at, for the age of a bereavement in `grief_keys`.
    fn observe_grief(&mut self, now: u64, people: &[&Agent]) {
        self.last_hour = self.last_hour.max(now);
        let mut sums: BTreeMap<CommunityId, (f64, u32)> = BTreeMap::new();
        for a in people {
            if let Some(c) = a.community {
                let s = sums.entry(c).or_default();
                s.0 += f64::from(a.mood);
                s.1 += 1;
            }
        }
        self.last_rel = people
            .iter()
            .filter_map(|a| {
                let (sum, n) = sums[&a.community?];
                if n < 2 {
                    return None;
                }
                let rest = (sum - f64::from(a.mood)) / f64::from(n - 1);
                Some((a.id, (f64::from(a.mood) - rest) as f32))
            })
            .collect();
        for t in &mut self.grief {
            let Some(since) = now.checked_sub(t.at_tick).filter(|s| *s <= GRIEF_WINDOW) else {
                continue;
            };
            let Some(&rel) = self.last_rel.get(&t.who) else {
                continue;
            };
            match t.curve.last_mut() {
                Some(last) if last.0 == since => last.1 = rel,
                Some(last) if last.0 > since => {}
                _ => t.curve.push((since, rel)),
            }
        }
    }

    /// Watch this tick's Major events of the kinds in `GLANCE_MAJOR_KINDS` (OST-004) for the
    /// `glance_missed_major` keys. Call it once a tick with the events the viewer may be shown;
    /// events of another kind or severity are ignored. The caller decides which events the camera
    /// could have shown: the tally counts what it is given.
    pub fn observe_major_events(&mut self, events: &[Event]) {
        for e in events {
            if e.severity != Severity::Major {
                continue;
            }
            let kind = e.kind_name();
            if !GLANCE_MAJOR_KINDS.contains(&kind) {
                continue;
            }
            self.major_watch.push(MajorWatch {
                kind,
                at_tick: e.tick,
                at: e.at,
                shown: false,
            });
        }
    }

    /// Feed one camera sample (OST-004): the tick it was taken and the place the director
    /// suggested at it. A watched event is marked shown when the sample is within
    /// `GLANCE_MAJOR_REACH` tiles of its place on the same level **and** no more than
    /// `GLANCE_MAJOR_WINDOW` ticks after the event; a later sample, or one taken before the event
    /// existed, shows nothing. Then every event older than the window settles into the counts,
    /// shown or missed. An event with no place is never marked, so it settles missed.
    ///
    /// The sample also counts toward `glance_eventful` (OST-161): it is eventful when an event kept
    /// by `observe_events` is still inside its game hour and within `GLANCE_MAJOR_REACH` tiles of
    /// the suggestion. The caller samples when the camera is on the scene; the tally itself cannot
    /// see the people.
    pub fn observe_glance(&mut self, tick: u64, suggestion_at: TilePos) {
        // OST-161: an event older than the window can no longer be landed on by this sample.
        self.eventful_watch
            .retain(|&(t, _)| tick.saturating_sub(t) <= GLANCE_MAJOR_WINDOW);
        let near = |at: TilePos| {
            at.z == suggestion_at.z
                && (at.x - suggestion_at.x)
                    .abs()
                    .max((at.y - suggestion_at.y).abs())
                    <= GLANCE_MAJOR_REACH
        };
        if self.eventful_watch.iter().any(|&(_, at)| near(at)) {
            self.glance_eventful_n += 1;
        }
        self.glance_samples_n += 1;
        for m in self.major_watch.iter_mut().filter(|m| !m.shown) {
            let Some(p) = m.at else { continue };
            let age = tick.checked_sub(m.at_tick);
            let in_time = age.is_some_and(|a| a <= GLANCE_MAJOR_WINDOW);
            let close = p.z == suggestion_at.z
                && (p.x - suggestion_at.x)
                    .abs()
                    .max((p.y - suggestion_at.y).abs())
                    <= GLANCE_MAJOR_REACH;
            if in_time && close {
                m.shown = true;
            }
        }
        let (settled, watching): (Vec<_>, Vec<_>) = std::mem::take(&mut self.major_watch)
            .into_iter()
            .partition(|m| tick.saturating_sub(m.at_tick) > GLANCE_MAJOR_WINDOW);
        self.major_watch = watching;
        for m in settled {
            let c = self.major_counts.entry(m.kind).or_default();
            c.1 += 1;
            c.0 += u32::from(!m.shown);
        }
    }

    /// Per kind in `GLANCE_MAJOR_KINDS`, `(kind, missed, all)` over the settled watched events:
    /// the raw counts behind the `glance_missed_major` shares.
    pub fn glance_major_counts(&self) -> Vec<(&'static str, u32, u32)> {
        GLANCE_MAJOR_KINDS
            .iter()
            .map(|&k| {
                let (missed, all) = self.major_counts.get(k).copied().unwrap_or((0, 0));
                (k, missed, all)
            })
            .collect()
    }

    /// Watched events still inside their hour: not in any count yet, so a run that ends now
    /// leaves them out.
    pub fn glance_major_pending(&self) -> usize {
        self.major_watch.len()
    }

    /// (`glance_missed_major`, `glance_major_n`, the share per kind): see `report`.
    fn glance_keys(&self) -> (f64, f64, Vec<f64>) {
        let share = |missed: u32, all: u32| {
            if all == 0 {
                0.0
            } else {
                f64::from(missed) / f64::from(all)
            }
        };
        let counts = self.glance_major_counts();
        let (missed, all) = counts
            .iter()
            .fold((0, 0), |a, &(_, m, n)| (a.0 + m, a.1 + n));
        let by_kind = counts.iter().map(|&(_, m, n)| share(m, n)).collect();
        (share(missed, all), f64::from(all), by_kind)
    }

    /// (`grief_drop_2d`, `grief_drop_10d`, `grief_days`, `grief_n`): see `report`.
    fn grief_keys(&self) -> (f64, f64, f64, f64) {
        let (mut early, mut mark, mut days) = (Vec::new(), Vec::new(), Vec::new());
        for t in self.grief.iter().filter(|t| !t.curve.is_empty()) {
            let drop = |rel: f32| t.baseline - rel;
            let worst = t
                .curve
                .iter()
                .filter(|(since, _)| *since <= GRIEF_EARLY)
                .map(|(_, rel)| drop(*rel))
                .max_by(f32::total_cmp);
            early.extend(worst);
            mark.extend(t.day_ten().map(drop));
            days.extend(t.days_back(self.last_hour));
        }
        for v in [&mut early, &mut mark, &mut days] {
            v.sort_by(f32::total_cmp);
        }
        (
            median(&early),
            median(&mark),
            median(&days),
            self.grief.len() as f64,
        )
    }

    /// Numeric rows keep their historical zero when no measurement exists.
    /// A target verdict also needs observations behind that value.
    pub fn has_target_sample(&self, key: &str) -> bool {
        match key {
            "mood_hi" | "mood_clamped" => !self.mood.is_empty(),
            "work_share" | "standing_share" => waking_hours(&self.pooled_hours()) > 0,
            "grief_drop_10d" => self.grief.iter().any(|t| t.day_ten().is_some()),
            "ties_saturated" => self.ties.top > 0,
            "ties_frozen" => self.ties.all > 0,
            _ => false,
        }
    }

    /// The keys. An empty tally gives every key as 0.0, so the rows keep their shape.
    ///
    /// - `mood_median`, `mood_p10`: the median and the 10th percentile (the sample at rank
    ///   floor(0.1 * (n - 1)) once sorted) of all sampled moods.
    /// - `mood_hi`, `mood_lo`, `mood_clamped`: the share of samples at >= 0.9, below 0, and
    ///   >= 0.995.
    /// - `mood_spread`: the median over the observed hours of that hour's s.d.
    /// - `mood_p25`, `mood_p75`: the 25th and 75th percentiles (rank floor(q * (n - 1))) of all
    ///   sampled moods; `mood_below_m03`: the share below -0.3 (OST-904).
    /// - `mood_term_needs`, `mood_term_recent`, `mood_term_long`, `mood_term_thoughts`,
    ///   `mood_term_temperament`: the mean of each term of `systems::needs::mood_terms` over
    ///   every sampled person at the first look of each 10-day window (OST-904, OST-206); 0.0
    ///   before any look.
    ///
    /// The activity keys (#1490; FIXLOG 2026-11-14 #1490) read the same sampled people. "Waking
    /// hours" are all sampled person-hours except `sleeping` and `down` (lying hurt, #198).
    /// - `standing_share`, `unreadable_share`, `work_share`, `talk_share`: the share of waking
    ///   hours in idle + loitering; idle + loitering + going; working; talking. 0.0 when nobody
    ///   was sampled awake.
    /// - `child_standing_share`, `child_unreadable_share`, `child_work_share`,
    ///   `child_talk_share`: the same four over the hours sampled while the person was a child
    ///   (`Agent::is_child` at the sampled tick); `adult_...`: over every other sampled hour
    ///   (OST-554). The per-activity table, children, adults and disposition quartiles, is
    ///   `activity_table`.
    /// - `work_hours_build`, `..._farm`, `..._cook`, `..._craft`, `..._haul`, `..._hunt_fish`,
    ///   `..._mine`, `..._tend`: the pooled sampled `Working` hours by the `work_family` of the
    ///   order worked, the walk and the fetching for it included (OST-553). An hour whose order
    ///   is no longer in `w.designations` is in none of them.
    /// - `work_top_family_share`: over people sampled at least `min_hours` hours (in any
    ///   activity) with at least one such working hour, the median share of a person's working
    ///   hours that fall in the one family they worked most; `work_top_family_n`: how many people
    ///   that is. Both 0.0 when none.
    /// - `day_distance`: over people sampled at least `min_hours` hours, each person's share
    ///   vector is their hours in each of the eleven activities (sleeping included) over their own
    ///   sampled hours; the colony's mean day is the mean of those vectors (each person counts
    ///   once); a person's distance is half the L1 distance from it, in points (0 to 100); the key
    ///   is the median of the distances (the mean of the two middle ones for an even count).
    /// - `act_entropy_sd`: over the same people, the population s.d. (divide by n) of each
    ///   person's Shannon entropy in bits (log base 2) of their share vector.
    ///
    /// The day-spread keys (OST-334) read the people sampled at least 2,400 hours (100 game days;
    /// `with_min_hours` lowers it with the others), each person's share of their own sampled
    /// hours in each activity (sleeping included, `READABLE` order, as `day_distance`), in points
    /// (0 to 100). All 0.0 when nobody qualifies.
    /// - `day_people`: how many people that is.
    /// - `day_<activity>_mean`, `..._min`, `..._max`: the mean, least and greatest of those
    ///   shares; `day_<activity>_spread`: the 90th percentile minus the 10th, each the share at
    ///   rank floor(q * (n - 1)) once sorted, as `mood_p25` (two people share one rank for both, so
    ///   their spread is 0.0).
    /// - `want_hours`: the same people's sampled hours holding an active want (`aims`) and
    ///   neither sleeping nor eating, pooled; `want_lift_share`: the share of them spent on a goal
    ///   one of those wants lifts. Nothing lifts a goal before OST-337, so it is 0.0 until then.
    ///
    /// The tie keys (#1491; FIXLOG 2026-11-14 #1491) are all 0.0 before `observe_ties` is called
    /// or when nobody has a tie. All but `ties_hostile` read the latest `observe_ties` only
    /// (the rubric reads saturation "at the last sample", frozen ties "at the end"); a person's
    /// top five are their five ties of greatest `opinion.abs()` (equal strength: lower id first;
    /// fewer than five: all).
    /// - `ties_saturated`: the share of everyone's top-five ties, pooled, at opinion >= 0.995.
    /// - `ties_hostile`: the share of top-five ties below 0, pooled over the `observe_ties`
    ///   calls, one look per tick (the rubric's key counts every sample it takes; a second look
    ///   at the same tick replaces the first in the pool).
    /// - `ties_frozen`: the count of all ties at opinion >= 0.95 whose last in-person meeting
    ///   (`Relation::met`; `last_contact` when `met` is 0 in an older save) is 100 or more days
    ///   (2,880,000 ticks) before the tick; `ties_frozen_max_days`: the longest gap since that
    ///   meeting of any tie at opinion >= 0.95, frozen or not, in whole days (floor). Hearsay
    ///   does not reset the gap.
    /// - `ties_to_dead_share`: of all ties to someone the world holds (in `w.agents`, or away in
    ///   `w.overworld.away`), the share to someone found with `alive == false` (dead, left or
    ///   exiled). A tie to an id found nowhere is neither dead nor counted.
    /// - `ties_departed_median` (OST-829): the median opinion of sampled living colonists' ties
    ///   to someone who left or was exiled (`alive == false`, `death` unset) and has not been met
    ///   for 100 or more days; 0.0 when there are none.
    ///
    /// The grief keys (#1492; FIXLOG 2026-11-15 #1492) come from the bereavements `observe_events`
    /// opened (who counts as bereaved: see there) and are all 0.0 before any is. A bereavement's
    /// baseline is the person's mood minus the mean mood of the rest of their community (the other
    /// sampled people with the same community id; the dead, people away, people with no community
    /// and animals are not sampled) at the latest `observe_hour` before the death was fed; its
    /// curve is the same figure at each later `observe_hour` for 60 days (1,728,000 ticks, the
    /// last look counted if it is at exactly that age). A person alone in their community has no
    /// figure, so no point on the curve. A bereaved person away, dead or out of any community at a
    /// look has no point for it: the curve keeps what it has. The drop at a point is baseline
    /// minus that figure, so a mood above baseline is a negative drop.
    /// The death-cause keys (#1823, FIXLOG 2026-11-15 #1823) come from every death `observe_events`
    /// has seen (whether or not it opens a bereavement) and are counts, not shares.
    /// - `cause_repeat`: deaths whose cause had already killed someone in the same community.
    /// - `lesson_ignored`: deaths where the victim held a lesson (`confidence >= 0.5`) whose cue
    ///   `cues_for` maps the cause to, so the two can tell "a lesson existed and was ignored" from
    ///   "there was nothing to learn".
    ///
    /// The ice keys (OST-348) come from the deaths whose cause contains "through the ice" and the
    /// `Fished` rows on the ice that `observe_events` has seen. A "morning on the ice" is a game
    /// day on which a person fished through the ice at least once.
    /// - `ice_deaths`: the deaths through the ice with a place, a count (`fish::caught` kills
    ///   where the fisher stands, so every one the game makes has one).
    /// - `ice_witnesses`: the witnesses of them, one per witness per death: the people alive,
    ///   awake and in line of sight of the water tile within 12 tiles on its level at the tick of
    ///   the death, other than the dead (`perception::witnesses`).
    /// - `ice_witness_return`: the witnesses' mornings on the ice in the 20 game days after the
    ///   death (its own day, after it, to the 20th day after), per witness. A witness who dies or
    ///   leaves in those days still counts, with the mornings they had.
    /// - `ice_witness_before`: their mornings on the ice in the 20 game days before (the 20th day
    ///   before to the death's own day, up to it), per witness.
    ///   Both read only the deaths whose 20 days after have run out by the latest
    ///   `observe_events`, so a death late in a run is not read as a short return; 0.0 when none
    ///   has.
    /// - `ice_fish`: the fish caught through the ice by anyone, a count.
    /// - `far_hands_limb_taken`, `far_hands_limb_taken_n` (W1234, #407): the limbs taken while
    ///   the healer stood more than one tile from the patient, and all limbs taken, both seen by
    ///   `observe_events` from the positions at the tick of the event; 0 and 0 when none.
    /// - `grief_n`: the bereavements opened (one per bereaved person per death), including any
    ///   with no point yet; each key below reads the bereavements that have what it needs, so it
    ///   can rest on fewer than `grief_n`.
    /// - `grief_drop_2d`: the median over bereavements with a point at or before 2 days (57,600
    ///   ticks) of their largest drop among those points.
    /// - `grief_drop_10d`: the median of the drop at the first point at or after 10 days (288,000
    ///   ticks) and before 11 days, over bereavements that have one.
    /// - `grief_days`: the median over bereavements with a point of the days (fractional: ticks
    ///   over 28,800) from the death to the first point no more than 0.10 below baseline after the
    ///   first point more than 0.10 below it; 0.0 if no point was ever more than 0.10 below
    ///   baseline. One who was and has not come back is left out of the median until the
    ///   bereavement is 60 days old at the latest `observe_hour` (whether or not the person was
    ///   sampled at it), and reads 60.0 from then on, as does one who died or is away: a recent
    ///   death is not "never" yet, as `grief_drop_10d` leaves out the ones with no day-10 point.
    ///   Medians of an even count are the mean of the two middle values.
    ///
    /// The glance keys (OST-004) read the Major events `observe_major_events` was fed against the
    /// samples `observe_glance` was fed, and are all 0.0 until an event has settled.
    /// - `glance_major_n`: the watched `died`, `captured`, `broke`, `exiled`, `born`, `paired` and
    ///   `returned` events whose hour has run out. Events still inside it are not counted
    ///   (`glance_major_pending`).
    /// - `glance_missed_major`: of those, the share never shown: no sample came within 12 tiles
    ///   of the event's place, on the same level, no later than 1,200 ticks (one game hour) after
    ///   the event. An event with no place is always missed.
    /// - `glance_missed_major_died`, `..._captured`, `..._broke`, `..._exiled`, `..._born`,
    ///   `..._paired`, `..._returned`: the same share for one kind.
    /// - `glance_eventful` (OST-161): the share of camera samples that landed on the story: a
    ///   Notable-or-above event with a place, kept by `observe_events` for one game hour, within
    ///   12 tiles of the suggestion on the same level at the sample's tick. The caller samples when
    ///   the camera is on the scene, so this reads as the share of glances that landed on something
    ///   worth looking at; 0.0 with no sample taken.
    pub fn report(&self) -> AliveReport {
        let mut sorted = self.mood.clone();
        sorted.sort_by(f32::total_cmp);
        let share = |hit: &dyn Fn(f32) -> bool| {
            if sorted.is_empty() {
                return 0.0;
            }
            sorted.iter().filter(|m| hit(**m)).count() as f64 / sorted.len() as f64
        };
        let mut spread = self.spread.clone();
        spread.sort_by(f32::total_cmp);
        let (standing, unreadable, work, talk) = waking_shares(&self.pooled_hours());
        let (c_standing, c_unreadable, c_work, c_talk) = waking_shares(&self.stage_hours[0]);
        let (a_standing, a_unreadable, a_work, a_talk) = waking_shares(&self.stage_hours[1]);
        let (day_distance, act_entropy_sd) = self.person_mix_keys();
        let (grief_2d, grief_10d, grief_days, grief_n) = self.grief_keys();
        let (glance_missed, glance_n, glance_by_kind) = self.glance_keys();
        // OST-161: the share of camera samples that landed on the story.
        let glance_eventful = if self.glance_samples_n == 0 {
            0.0
        } else {
            f64::from(self.glance_eventful_n) / f64::from(self.glance_samples_n)
        };
        let (ice_deaths, ice_witnesses, ice_return, ice_before) = self.ice_keys();
        let mut departed = self.ties.departed_opinions.clone();
        departed.sort_by(f32::total_cmp);
        let mut rows = vec![
            ("mood_median", median(&sorted)),
            ("mood_p10", percentile10(&sorted)),
            ("mood_hi", share(&|m| m >= MOOD_HIGH)),
            ("mood_lo", share(&|m| m < 0.0)),
            ("mood_clamped", share(&|m| m >= MOOD_CLAMPED)),
            ("mood_spread", median(&spread)),
            ("mood_p25", quantile(&sorted, 25)),
            ("mood_p75", quantile(&sorted, 75)),
            ("mood_below_m03", share(&|m| m < MOOD_LOW)),
            ("mood_term_needs", self.term_mean(0)),
            ("mood_term_recent", self.term_mean(1)),
            ("mood_term_long", self.term_mean(2)),
            ("mood_term_thoughts", self.term_mean(3)),
            ("mood_term_temperament", self.term_mean(4)),
            ("standing_share", standing),
            (
                "pose_zero_share",
                if self.pose_hours[0] == 0 {
                    0.0
                } else {
                    self.pose_hours[1] as f64 / self.pose_hours[0] as f64
                },
            ),
            (
                "idle_hours",
                self.pose_hours[1] as f64 / IDLE_SAMPLES_PER_HOUR as f64,
            ),
            (
                "idle_cause_rest_hours",
                self.idle_share(self.idle_cause_hours[0]),
            ),
            (
                "idle_cause_bad_weather",
                self.idle_share(self.idle_cause_hours[1]),
            ),
            (
                "idle_cause_tired",
                self.idle_share(self.idle_cause_hours[2]),
            ),
            (
                "idle_cause_no_open_work",
                self.idle_share(self.idle_cause_hours[3]),
            ),
            (
                "idle_cause_work_out_of_reach",
                self.idle_share(self.idle_cause_hours[4]),
            ),
            (
                "idle_cause_work_waiting_on_materials",
                self.idle_share(self.idle_cause_hours[5]),
            ),
            (
                "idle_cause_work_open_unchosen",
                self.idle_share(self.idle_cause_hours[6]),
            ),
            ("idle_time_night", self.idle_share(self.idle_time_hours[0])),
            (
                "idle_time_morning",
                self.idle_share(self.idle_time_hours[1]),
            ),
            (
                "idle_time_afternoon",
                self.idle_share(self.idle_time_hours[2]),
            ),
            (
                "idle_time_evening",
                self.idle_share(self.idle_time_hours[3]),
            ),
            ("unreadable_share", unreadable),
            ("work_share", work),
            ("talk_share", talk),
            ("child_standing_share", c_standing),
            ("child_unreadable_share", c_unreadable),
            ("child_work_share", c_work),
            ("child_talk_share", c_talk),
            ("adult_standing_share", a_standing),
            ("adult_unreadable_share", a_unreadable),
            ("adult_work_share", a_work),
            ("adult_talk_share", a_talk),
            ("day_distance", day_distance),
            ("act_entropy_sd", act_entropy_sd),
            (
                "ties_saturated",
                self.ties.share(self.ties.saturated, self.ties.top),
            ),
            (
                "ties_hostile",
                self.ties.share(self.hostile_pool.0, self.hostile_pool.1),
            ),
            ("ties_frozen", f64::from(self.ties.frozen)),
            ("ties_frozen_max_days", self.ties.close_max_days as f64),
            (
                "ties_to_dead_share",
                self.ties.share(self.ties.to_dead, self.ties.all),
            ),
            ("ties_departed_median", median(&departed)),
            ("grief_drop_2d", grief_2d),
            ("grief_drop_10d", grief_10d),
            ("grief_days", grief_days),
            ("grief_n", grief_n),
            ("cause_repeat", f64::from(self.cause_repeat)),
            ("lesson_ignored", f64::from(self.lesson_ignored)),
            ("ice_deaths", ice_deaths),
            ("ice_witnesses", ice_witnesses),
            ("ice_witness_return", ice_return),
            ("ice_witness_before", ice_before),
            ("ice_fish", self.ice_fish as f64),
            (
                "far_hands_limb_taken",
                f64::from(self.far_hands.get("limb_taken").map_or(0, |c| c.0)),
            ),
            (
                "far_hands_limb_taken_n",
                f64::from(self.far_hands.get("limb_taken").map_or(0, |c| c.1)),
            ),
            ("glance_major_n", glance_n),
            ("glance_missed_major", glance_missed),
            ("glance_eventful", glance_eventful),
            ("feed_lines_day", self.feed_means().0),
            ("feed_folded_day", self.feed_means().1),
        ];
        const GLANCE_KEYS: [&str; 7] = [
            "glance_missed_major_died",
            "glance_missed_major_captured",
            "glance_missed_major_broke",
            "glance_missed_major_exiled",
            "glance_missed_major_born",
            "glance_missed_major_paired",
            "glance_missed_major_returned",
        ];
        rows.extend(GLANCE_KEYS.into_iter().zip(glance_by_kind));
        let (top_share, top_n) = self.top_family_keys();
        rows.push(("work_top_family_share", top_share));
        rows.push(("work_top_family_n", top_n));
        rows.extend(WORK_HOUR_KEYS.into_iter().zip(self.pooled_family_hours()));
        let (people, spreads) = self.day_spread();
        rows.push(("day_people", people as f64));
        for (keys, d) in DAY_KEYS.iter().zip(spreads) {
            rows.extend(keys.iter().copied().zip([d.mean, d.min, d.max, d.spread]));
        }
        let (want_hours, want_share) = self.want_keys();
        rows.push(("want_hours", want_hours));
        rows.push(("want_lift_share", want_share));
        AliveReport { rows }
    }

    /// (`work_top_family_share`, `work_top_family_n`): see `report`.
    fn top_family_keys(&self) -> (f64, f64) {
        let mut shares: Vec<f32> = self
            .family_hours
            .iter()
            .filter(|(id, _)| {
                self.activity_hours
                    .get(id)
                    .is_some_and(|h| h.iter().sum::<u32>() >= self.min_hours)
            })
            .map(|(_, h)| {
                let top = h.iter().copied().max().unwrap_or(0);
                top as f32 / h.iter().sum::<u32>() as f32
            })
            .collect();
        shares.sort_by(f32::total_cmp);
        (median(&shares), shares.len() as f64)
    }

    /// Everyone's working hours in each family, added up, in `WorkFamily` order.
    fn pooled_family_hours(&self) -> [f64; WORK_FAMILIES] {
        let mut total = [0.0; WORK_FAMILIES];
        for hours in self.family_hours.values() {
            for (t, h) in total.iter_mut().zip(hours) {
                *t += f64::from(*h);
            }
        }
        total
    }

    /// The mean of mood term `i` over the 10-day looks; 0.0 when there is none.
    fn term_mean(&self, i: usize) -> f64 {
        if self.term_n == 0 {
            return 0.0;
        }
        self.term_sums[i] / f64::from(self.term_n)
    }

    /// Every sampled person's hours in each activity, added up.
    fn pooled_hours(&self) -> [u64; ACTIVITIES] {
        let mut total = [0u64; ACTIVITIES];
        for hours in self.activity_hours.values() {
            for (t, h) in total.iter_mut().zip(hours) {
                *t += u64::from(*h);
            }
        }
        total
    }

    /// The day-spread of each activity and how many people it reads (OST-334): see `report`.
    pub fn day_spread(&self) -> (usize, [DaySpread; ACTIVITIES]) {
        let hours: Vec<[u32; ACTIVITIES]> = self.activity_hours.values().copied().collect();
        day_spread(&hours, self.day_min_hours)
    }

    /// (`want_hours`, `want_lift_share`) over the people the day-spread keys read: see `report`.
    fn want_keys(&self) -> (f64, f64) {
        let (lifted, all) = self
            .want_hours
            .iter()
            .filter(|(id, _)| {
                self.activity_hours
                    .get(id)
                    .is_some_and(|h| h.iter().sum::<u32>() >= self.day_min_hours)
            })
            .fold((0u64, 0u64), |(l, n), (_, h)| {
                (l + u64::from(h.0), n + u64::from(h.1))
            });
        let share = if all == 0 {
            0.0
        } else {
            lifted as f64 / all as f64
        };
        (all as f64, share)
    }

    /// The table behind OST-554, one row per group; shares are of the group's pooled sampled
    /// hours, sleeping included, in `READABLE` order.
    /// - `children`: every hour sampled while the person was a child (`Agent::is_child`).
    /// - `adults`: every other sampled hour.
    /// - `<disposition>_bottom`, `<disposition>_top` for each of `DISPOSITION_NAMES`: of the people
    ///   with dispositions sampled at least `min_hours` hours while not a child, ordered by that
    ///   core disposition (equal values: lower id first), the first and the last quarter (n / 4
    ///   rounded down, so with fewer than four people there are no quartile rows). Only their
    ///   hours as grown-ups count.
    pub fn activity_table(&self) -> Vec<ActivityRow> {
        let row = |group: String, people: usize, hours: &[u64; ACTIVITIES]| {
            let n = hours.iter().sum::<u64>();
            ActivityRow {
                group,
                people,
                hours: n,
                shares: hours.map(|h| if n == 0 { 0.0 } else { h as f64 / n as f64 }),
            }
        };
        let grown: Vec<_> = self
            .grown_hours
            .iter()
            .filter(|(_, (h, _))| h.iter().sum::<u32>() >= self.min_hours)
            .collect();
        let mut rows = vec![
            row(
                "children".to_string(),
                self.stage_people[0].len(),
                &self.stage_hours[0],
            ),
            row(
                "adults".to_string(),
                self.stage_people[1].len(),
                &self.stage_hours[1],
            ),
        ];
        let q = grown.len() / 4;
        if q == 0 {
            return rows;
        }
        for (d, name) in DISPOSITION_NAMES.iter().enumerate() {
            let mut order = grown.clone();
            order.sort_by(|a, b| a.1 .1[d].total_cmp(&b.1 .1[d]).then(a.0.cmp(b.0)));
            let pool = |people: &[(&AgentId, &Grown)]| {
                let mut total = [0u64; ACTIVITIES];
                for (_, (h, _)) in people {
                    for (t, x) in total.iter_mut().zip(h) {
                        *t += u64::from(*x);
                    }
                }
                total
            };
            rows.push(row(format!("{name}_bottom"), q, &pool(&order[..q])));
            rows.push(row(
                format!("{name}_top"),
                q,
                &pool(&order[order.len() - q..]),
            ));
        }
        rows
    }

    /// (`day_distance`, `act_entropy_sd`) over the people sampled at least `min_hours` hours;
    /// both 0.0 when none were. The per-person arithmetic is f64; the median and s.d. helpers
    /// take f32, which is far finer than a key printed to a point or a hundredth of a bit.
    fn person_mix_keys(&self) -> (f64, f64) {
        let mixes: Vec<[f64; ACTIVITIES]> = self
            .activity_hours
            .values()
            .filter(|h| h.iter().sum::<u32>() >= self.min_hours)
            .map(|h| {
                let n = f64::from(h.iter().sum::<u32>());
                h.map(|c| f64::from(c) / n)
            })
            .collect();
        if mixes.is_empty() {
            return (0.0, 0.0);
        }
        let mut mean = [0.0f64; ACTIVITIES];
        for m in &mixes {
            for (a, b) in mean.iter_mut().zip(m) {
                *a += b / mixes.len() as f64;
            }
        }
        let mut distance: Vec<f32> = mixes
            .iter()
            .map(|m| {
                let l1: f64 = m.iter().zip(&mean).map(|(a, b)| (a - b).abs()).sum();
                (l1 / 2.0 * 100.0) as f32
            })
            .collect();
        distance.sort_by(f32::total_cmp);
        let entropy: Vec<f32> = mixes
            .iter()
            .map(|m| {
                -m.iter()
                    .filter(|p| **p > 0.0)
                    .map(|p| p * p.log2())
                    .sum::<f64>() as f32
            })
            .collect();
        (median(&distance), f64::from(std_dev(&entropy)))
    }
}

/// One activity's spread over people (OST-334), in points (0 to 100) of each person's own sampled
/// hours: the mean, least and greatest share, and the 90th percentile minus the 10th (ranks
/// floor(q * (n - 1)) once sorted).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DaySpread {
    pub mean: f64,
    pub min: f64,
    pub max: f64,
    pub spread: f64,
}

/// How many of `hours` (each person's sampled hours by activity, `READABLE` order) were sampled
/// at least `min_hours` hours, and the `DaySpread` of each activity over them; all zero when
/// none was. Pure, so a probe can pool the people of several runs and read them alike.
pub fn day_spread(hours: &[[u32; ACTIVITIES]], min_hours: u32) -> (usize, [DaySpread; ACTIVITIES]) {
    let mixes: Vec<[f64; ACTIVITIES]> = hours
        .iter()
        .filter(|h| h.iter().sum::<u32>() >= min_hours.max(1))
        .map(|h| {
            let n = f64::from(h.iter().sum::<u32>());
            h.map(|c| f64::from(c) / n * 100.0)
        })
        .collect();
    let mut out = [DaySpread::default(); ACTIVITIES];
    if mixes.is_empty() {
        return (0, out);
    }
    for (k, d) in out.iter_mut().enumerate() {
        let mut v: Vec<f64> = mixes.iter().map(|m| m[k]).collect();
        v.sort_by(f64::total_cmp);
        let at = |pct: usize| v[(v.len() - 1) * pct / 100];
        *d = DaySpread {
            mean: v.iter().sum::<f64>() / v.len() as f64,
            min: v[0],
            max: v[v.len() - 1],
            spread: at(90) - at(10),
        };
    }
    (mixes.len(), out)
}

fn waking_hours(total: &[u64; ACTIVITIES]) -> u64 {
    total.iter().sum::<u64>() - total[SLEEPING] - total[DOWN]
}

/// (standing, unreadable, work, talk) as shares of the waking hours (all but sleeping) in
/// `total`; all 0.0 when there are none.
fn waking_shares(total: &[u64; ACTIVITIES]) -> (f64, f64, f64, f64) {
    let waking = waking_hours(total);
    if waking == 0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let share = |hours: u64| hours as f64 / waking as f64;
    (
        share(total[IDLE] + total[LOITERING]),
        share(total[IDLE] + total[LOITERING] + total[GOING]),
        share(total[WORKING]),
        share(total[TALKING]),
    )
}

/// Population standard deviation (divide by n, not n - 1: these are everyone present).
fn std_dev(v: &[f32]) -> f32 {
    let n = v.len() as f32;
    let mean = v.iter().sum::<f32>() / n;
    (v.iter().map(|x| (x - mean) * (x - mean)).sum::<f32>() / n).sqrt()
}

/// Median of an already sorted slice; 0.0 when empty.
fn median(sorted: &[f32]) -> f64 {
    match sorted.len() {
        0 => 0.0,
        n if n % 2 == 1 => sorted[n / 2] as f64,
        n => (sorted[n / 2 - 1] as f64 + sorted[n / 2] as f64) / 2.0,
    }
}

/// The 10th percentile of an already sorted slice; 0.0 when empty.
fn percentile10(sorted: &[f32]) -> f64 {
    match sorted.len() {
        0 => 0.0,
        n => sorted[(n - 1) / 10] as f64,
    }
}

/// The `pct`th percentile of an already sorted slice: the sample at rank floor(pct * (n - 1) /
/// 100); 0.0 when empty.
fn quantile(sorted: &[f32], pct: usize) -> f64 {
    match sorted.len() {
        0 => 0.0,
        n => sorted[(n - 1) * pct / 100] as f64,
    }
}
