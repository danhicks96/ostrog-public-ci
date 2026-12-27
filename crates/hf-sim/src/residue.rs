//! Sparse traces of material actually deposited on a walkable tile.
//! The tile and substance identify a patch. Time is simulation time.
use crate::ids::TilePos;
use crate::time::TICKS_PER_HOUR;
use crate::World;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const LIMIT: usize = 1536;
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Kind {
    Blood,
    Mud,
    Slime,
    Dung,
    Water,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Blood => "blood",
            Self::Mud => "muddy tracks",
            Self::Slime => "cave slime",
            Self::Dung => "animal droppings",
            Self::Water => "water splash",
        }
    }
    pub fn lifetime(self) -> u64 {
        (match self {
            Self::Blood => 24,
            Self::Mud => 6,
            Self::Slime => 4,
            Self::Dung => 36,
            Self::Water => 1,
        }) * TICKS_PER_HOUR
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Patch {
    pub since: u64,
    pub until: u64,
    pub amount: u8,
}
impl Patch {
    /// Thousandths of its full life that a patch has left at `now`. The span is the substance's
    /// own life, not the time since `since`: `since` is the first deposit (#2007), and a patch
    /// that is topped up keeps being renewed, so counting from it would fade a patch that is
    /// still being laid. A patch spilled once reads the same as it did when it was counted from
    /// `since`; rain, which brings `until` forward, makes it fade sooner.
    pub fn left_thousandths(&self, kind: Kind, now: u64) -> u32 {
        (self.until.saturating_sub(now).saturating_mul(1000) / kind.lifetime().max(1)).min(1000)
            as u32
    }
}
pub type Patches = BTreeMap<(TilePos, Kind), Patch>;

pub fn spill(map: &mut Patches, p: TilePos, kind: Kind, tick: u64, amount: u8) {
    if amount == 0 {
        return;
    }
    if map.len() >= LIMIT && !map.contains_key(&(p, kind)) {
        // Reclaim a batch at once. BTreeMap order resolves equal expiry times.
        let mut oldest: Vec<_> = map.iter().map(|(&k, v)| (v.until, k)).collect();
        oldest.select_nth_unstable(LIMIT / 8);
        for (_, key) in oldest.iter().take(LIMIT / 8) {
            map.remove(key);
        }
    }
    let spot = map.entry((p, kind)).or_insert(Patch {
        since: tick,
        until: tick,
        amount: 0,
    });
    // A patch keeps the time of its first deposit (#2007): a spill that lands while it is still
    // alive tops it up and renews its life, but only a patch that is new, or that had already
    // expired, is dated from this one.
    if tick >= spot.until {
        spot.amount = 0;
        spot.since = tick;
    }
    spot.until = tick.saturating_add(kind.lifetime());
    spot.amount = spot.amount.saturating_add(amount);
}

pub fn weather(w: &mut World) {
    let now = w.tick();
    if !now.is_multiple_of(TICKS_PER_HOUR / 4) || w.residue.is_empty() {
        return;
    }
    w.residue.retain(|(p, _), spot| {
        if w.grid.get(*p).is_water() || !w.grid.walkable(*p) {
            return false;
        }
        if w.weather.sky.wet()
            && p.z > w.grid.ground_z(p.x, p.y)
            && !w.roofs.contains_key(p)
            && !w.grid.get(p.offset(0, 0, 1)).shape.is_solid()
        {
            spot.until = spot.until.saturating_sub(TICKS_PER_HOUR);
        }
        spot.until > now
    });
}

pub fn visible(w: &World) -> impl Iterator<Item = (TilePos, Kind, Patch)> + '_ {
    w.residue
        .iter()
        .filter(|(_, v)| v.until > w.tick())
        .map(|(&(p, k), &v)| (p, k, v))
}
