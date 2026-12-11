//! The storyteller's daily read of the colony (OST-111, a slice of OST-110): how rich and how
//! many the valley's communities are, and how long since the latest party came. A threat budget
//! (OST-110) sizes and gates the generators by these. This slice only reads and keeps them;
//! nothing acts on them yet, and the fields for later slices stay at their defaults.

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

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Storyteller {
    /// Food portions on the ground near a live community's home, the trade worth of the other
    /// things lying there, and `STRUCTURE_WORTH` per finished structure there.
    pub wealth: f32,
    /// Living members of age of the communities not dissolved.
    pub grown: u32,
    /// Whole days since the latest party arrived.
    pub days: u32,
    /// For later slices (OST-112 on): not set here.
    pub tension: f32,
    pub points: f32,
    pub last_crisis_end: u64,
    pub quiet_until: u64,
}

impl Storyteller {
    /// Nothing read yet: not written to a save, so a world before its first read saves as before.
    pub fn is_unread(&self) -> bool {
        *self == Storyteller::default()
    }
}

/// Once a day at 04:30: read the colony's wealth, its grown people and its days.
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
    let s = &mut w.storyteller;
    s.wealth = wealth;
    s.grown = grown;
    s.days = days;
}
