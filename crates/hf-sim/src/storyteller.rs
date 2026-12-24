//! The storyteller's daily read of the colony (OST-111, a slice of OST-110): how rich and how
//! many the valley's communities are, how long since the latest party came, and how hard the
//! last days were (OST-112). A threat budget (OST-110) sizes and gates the generators by these.
//! These slices only read and keep them; nothing acts on them yet (the threat points of OST-113
//! are given and capped, not spent), and the fields for later slices stay at their defaults.

use crate::events::EventKind;
use crate::ids::CommunityId;
use crate::items::ItemPlace;
use crate::structures::StructureKind;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use crate::World;
use serde::{Deserialize, Serialize};

/// How far from a community's home its wealth is counted.
pub const WEALTH_REACH: i32 = 40;
/// What one finished structure adds to the wealth.
pub const STRUCTURE_WORTH: f32 = 5.0;
/// When the day's read is taken: 04:30.
pub const READ_AT: u64 = 4 * TICKS_PER_HOUR + 30 * TICKS_PER_MINUTE;

/// How much of the last read's tension carries into the next (OST-112): nine tenths a day,
/// so three untimely deaths (0.69 with their hardships) fade below 0.1 after twenty quiet
/// days in a thriving valley (0.69 * 0.9^20 = 0.084).
pub const TENSION_DECAY: f32 = 0.9;
/// Tension per new hardship recorded since the last read: a raid or a rockfall weighs less
/// than a death each, and several deaths from one cause still tally apart below.
pub const TENSION_PER_HARDSHIP: f32 = 0.08;
/// Tension per member of a community who did not die of old age: three losses in a day add
/// 0.45 before their hardships and the community's fate are counted.
pub const TENSION_PER_DEATH: f32 = 0.15;
/// The least tension per stage of the worst living community's fate (0 thriving to 3
/// collapsed, `fate.rs`): a valley that is failing or collapsed never rests below it (D170).
/// A floor, not a daily addition, so a long-failing valley sits at 0.1 to 0.3 until something
/// happens to it rather than climbing to the top by itself.
pub const TENSION_PER_FATE: f32 = 0.1;

/// Threat points a day's read adds for each grown person, before the deity's lean (OST-113).
pub const POINTS_PER_GROWN: f32 = 0.25;
/// Days of a day's accrual a valley can hold unspent, before the deity's lean: the cap on
/// `Storyteller::points` is this many days of the base accrual (D205).
pub const POINTS_CAP_DAYS: f32 = 12.0;

/// Days the valley is left to bury its dead after a crisis ends (OST-124): ten under Aun, five
/// under Hask (none while a community is failing, which Hask does not press anyway), and under
/// Mirre a draw from none to fifteen, keyed by the crisis's own day.
pub fn recovery_days(engine: crate::engine::Engine, seed: u64, crisis_day: u64) -> u64 {
    use crate::engine::Engine;
    use rand::Rng;
    match engine {
        Engine::Steady => 10,
        Engine::Relentless => 5,
        Engine::Whimsical => crate::rng::stream(
            seed,
            &[crate::rng::purpose::STORYTELLER, 0x7EC0, crisis_day],
        )
        .gen_range(0..=15),
    }
}

/// Is the valley inside the recovery window of its latest crisis (OST-124)?
pub fn recovering(w: &World) -> bool {
    let end = w.storyteller.last_crisis_end;
    if end == 0 {
        return false;
    }
    let days = recovery_days(w.meta.engine, w.meta.seed, end / TICKS_PER_DAY);
    w.meta.tick < end + days * TICKS_PER_DAY
}

/// How a deity leans the threat points a valley is given (OST-113): the multiplier on the base
/// accrual for one day, and the multiplier on the cap. Aun gives the same every day; Hask gives
/// half as much again and lets half as much again be held; Mirre's day is drawn from its own
/// stream (`purpose::STORYTELLER`, keyed by the day) between a quarter and one and three
/// quarters of the base, which is the base on average, and holds a quarter more.
pub fn lean(engine: crate::engine::Engine, seed: u64, day: u64) -> (f32, f32) {
    use crate::engine::Engine;
    use rand::Rng;
    match engine {
        Engine::Steady => (1.0, 1.0),
        Engine::Relentless => (1.5, 1.5),
        Engine::Whimsical => {
            let mut r = crate::rng::stream(seed, &[crate::rng::purpose::STORYTELLER, day]);
            (r.gen_range(0.25..1.75f32), 1.25)
        }
    }
}

/// The threat points one day's read adds for `grown` people, and the most that may be held.
pub fn accrual(engine: crate::engine::Engine, seed: u64, day: u64, grown: u32) -> (f32, f32) {
    let (rate, cap) = lean(engine, seed, day);
    let base = POINTS_PER_GROWN * grown as f32;
    (base * rate, base * POINTS_CAP_DAYS * cap)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Storyteller {
    /// Food portions on the ground near a live community's home, the trade worth of the other
    /// things lying there, and `STRUCTURE_WORTH` per finished structure there.
    pub wealth: f32,
    /// Living members of age of the communities not dissolved.
    pub grown: u32,
    /// Whole days since the latest party arrived.
    pub days: u32,
    /// Memory of recent hardships and untimely deaths, 0 to 1 (OST-112). Not read yet.
    pub tension: f32,
    /// The threat points the valley holds (OST-113): given each daily read by `accrual`, by
    /// the deity's lean, up to its cap. Nothing spends them yet (OST-114 on).
    pub points: f32,
    /// The tick the latest band left having taken portions or lost members, or the latest siege
    /// ended (OST-123): the anchor for the recovery rules of OST-122. Not read yet.
    pub last_crisis_end: u64,
    pub quiet_until: u64,
    /// Untimely deaths of community members since the last daily read (OST-112). Defaulted
    /// and not written while zero, so saves from before OST-112 load with none pending.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub deaths_today: u32,
}

fn is_zero(v: &u32) -> bool {
    *v == 0
}

impl Storyteller {
    /// Nothing read yet: not written to a save, so a world before its first read saves as before.
    pub fn is_unread(&self) -> bool {
        *self == Storyteller::default()
    }
}

/// Once a day at 04:30: read the colony's wealth, its grown people, its days and its tension.
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != READ_AT {
        return;
    }
    let live: Vec<(CommunityId, crate::ids::TilePos)> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| (c.id, c.home))
        .collect();
    let near = |p: crate::ids::TilePos| live.iter().any(|(_, h)| h.dist(p) <= WEALTH_REACH);
    let mut wealth = 0.0;
    for it in &w.items {
        let ItemPlace::Ground(p) = it.place else {
            continue;
        };
        if !near(p) {
            continue;
        }
        wealth += if it.kind.is_food() {
            it.count as f32
        } else {
            crate::trade::worth(w, it.kind, it.material) * it.count as f32
        };
    }
    let built = w
        .structures
        .iter()
        .filter(|s| s.progress >= 1.0 && near(s.pos))
        .filter(|s| {
            // A stockpile is a zone, and graves and the portal stone were there before anyone.
            !matches!(
                s.kind,
                StructureKind::Stockpile | StructureKind::Grave | StructureKind::PortalStone
            )
        })
        .count();
    wealth += built as f32 * STRUCTURE_WORTH;
    let grown = w
        .agents
        .iter()
        .filter(|a| a.alive && a.of_age(tick))
        .filter(|a| {
            a.community
                .is_some_and(|c| live.iter().any(|(id, _)| *id == c))
        })
        .count() as u32;
    let days = (w.since_party() / TICKS_PER_DAY) as u32;
    // Hardships recorded since yesterday's read (moving::observe); deaths are
    // tallied as they happen in `observe`, since events are not kept by day.
    let since_read = tick.saturating_sub(TICKS_PER_DAY);
    let hardships = w
        .communities
        .iter()
        .flat_map(|c| &c.hardships)
        .filter(|(t, _, _)| *t > since_read)
        .count() as u32;
    // Only a community that is still someone's: a dissolved one, or one with nobody left in it
    // or on the road, keeps the fate it died with and weighs nothing.
    let max_fate = w
        .communities
        .iter()
        .filter(|c| crate::systems::culture::community_alive(w, c.id))
        .map(|c| c.fate)
        .max()
        .unwrap_or(0);
    let (engine, seed) = (w.meta.engine, w.meta.seed);
    let s = &mut w.storyteller;
    s.wealth = wealth;
    s.grown = grown;
    s.days = days;
    let rise = TENSION_PER_HARDSHIP * hardships as f32 + TENSION_PER_DEATH * s.deaths_today as f32;
    let floor = TENSION_PER_FATE * f32::from(max_fate);
    s.tension = (s.tension * TENSION_DECAY + rise)
        .clamp(0.0, 1.0)
        .max(floor);
    s.deaths_today = 0;
    // The day's threat points, by the deity's lean, up to its cap. With nobody grown there is
    // nothing to threaten and nothing is added or taken away.
    if grown > 0 {
        let (gain, cap) = accrual(engine, seed, tick / TICKS_PER_DAY, grown);
        s.points = (s.points + gain).min(cap);
    }
}

/// Each tick after `moving::observe`: count untimely deaths of community people toward the
/// next daily read (OST-112), and note the tick a crisis ended (OST-123): a band leaving the
/// valley having taken portions from its stores or lost members, or a siege ending (the host
/// sated or giving up). A band that came and went with nothing taken and nobody lost, or that
/// was let eat and lost nobody, left no crisis to end, so it moves nothing.
pub fn observe(w: &mut World) {
    let mut deaths = 0u32;
    let mut crisis_end = None;
    for e in &w.last_events {
        match &e.kind {
            EventKind::Died { agent, cause } => {
                if cause == "old age" {
                    continue;
                }
                let member = w.agents.iter().chain(w.overworld.away.iter()).any(|a| {
                    a.id == *agent
                        && a.species == crate::agents::Species::Person
                        && a.community.is_some()
                });
                if member {
                    deaths += 1;
                }
            }
            // A band that was let eat and lost nobody came as guests, not as a crisis.
            EventKind::BandLeft {
                took,
                lost,
                peaceful,
                ..
            } if !*peaceful && (*lost > 0 || crate::threat::raid_weighs(w, *took)) => {
                crisis_end = Some(e.tick);
            }
            // A siege over, whether the host went home with what it came for or gave it up.
            EventKind::SiegeLifted { .. } | EventKind::HostSated { .. } => {
                crisis_end = Some(e.tick);
            }
            _ => {}
        }
    }
    w.storyteller.deaths_today = w.storyteller.deaths_today.saturating_add(deaths);
    if let Some(tick) = crisis_end {
        w.storyteller.last_crisis_end = tick;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ost111_record_without_pending_deaths_decodes() {
        let old = serde_json::json!({
            "wealth": 40.0,
            "grown": 8,
            "days": 3,
            "tension": 0.0,
            "points": 0.0,
            "last_crisis_end": 0,
            "quiet_until": 0
        });
        let s: Storyteller = serde_json::from_value(old).unwrap();
        assert_eq!(s.grown, 8);
        assert_eq!(s.deaths_today, 0);
        assert!(!s.is_unread());
        assert_eq!(
            serde_json::to_value(s).unwrap().get("deaths_today"),
            None,
            "zero pending deaths are not written"
        );
    }
}
