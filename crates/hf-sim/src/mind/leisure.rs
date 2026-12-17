//! The definitions of things people can do for pleasure (OST-817).
//! The order in the file never decides a pastime's identity.

use crate::items::ItemKind;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::OnceLock};

/// Append new pastimes at the end and include them in ALL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Pastime {
    Stroll,
}

impl Pastime {
    pub const ALL: &'static [Self] = &[Self::Stroll];

    pub fn definition(self) -> &'static PastimeDef {
        &table()[self as usize]
    }
}

/// Pastimes of the same kind will share a tolerance.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PastimeKind {
    Solitary,
    Social,
    Making,
    Outdoors,
    Contemplative,
    Play,
}

impl PastimeKind {
    /// How many kinds there are, and the stable slot of each in the per-kind
    /// arrays (OST-1546). Append-only with the enum itself.
    pub const COUNT: usize = 6;

    pub fn index(self) -> usize {
        match self {
            Self::Solitary => 0,
            Self::Social => 1,
            Self::Making => 2,
            Self::Outdoors => 3,
            Self::Contemplative => 4,
            Self::Play => 5,
        }
    }
}

/// OST-1546: one person's settledness with each kind of pastime. `tolerance[kind]`
/// is 0..1 and rises with use; `last[kind]` is the tick that kind was
/// last taken up, 0 for never. The tolerance a kind has built up cuts its gain (OST-286) and
/// fades at dawn, so a person drifts between kinds instead of settling on one. An old record
/// starts with no tolerance and no prior use.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Leisure {
    #[serde(default)]
    pub tolerance: [f32; PastimeKind::COUNT],
    #[serde(default)]
    pub last: [u64; PastimeKind::COUNT],
}

impl Default for Leisure {
    fn default() -> Self {
        Self {
            tolerance: [0.0; PastimeKind::COUNT],
            last: [0; PastimeKind::COUNT],
        }
    }
}

impl Leisure {
    /// True when nothing has been tracked yet. Kept out of a save while so, so an old
    /// record and an idle person neither change nor carry a digest.
    pub fn is_default(&self) -> bool {
        self.tolerance.iter().all(|&t| t == 0.0) && self.last.iter().all(|&l| l == 0)
    }

    /// An hour of one kind of pastime lifts its tolerance by 0.15, capped at 1.
    /// Past the cap the gain is reduced to nothing, so tolerance never overshoots.
    pub fn gain(&mut self, kind: PastimeKind, hours: f32) {
        let slot = kind.index();
        self.tolerance[slot] = (self.tolerance[slot] + 0.15 * hours).min(1.0);
    }

    /// Dawn lets every kind's tolerance fall by 0.1, down to 0.
    pub fn dawn(&mut self) {
        for t in self.tolerance.iter_mut() {
            *t = (*t - 0.1).max(0.0);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Place {
    Path,
    Hearth,
    Water,
    Seat,
    Edge,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PastimeDef {
    pub kind: PastimeKind,
    /// Recreation per hour before tolerance.
    pub gain: f32,
    pub ticks: [u32; 2],
    pub hours: [u8; 2],
    pub place: Place,
    pub needs_item: Option<ItemKind>,
    /// Same order as the fields of Dispositions.
    pub fit: [f32; 8],
}

/// Read one named table per pastime and return the rows in enum order.
pub fn parse(text: &str) -> Result<Vec<PastimeDef>, String> {
    let mut rows: BTreeMap<Pastime, PastimeDef> =
        toml::from_str(text).map_err(|e| e.to_string())?;
    let mut defs = Vec::with_capacity(Pastime::ALL.len());
    for &p in Pastime::ALL {
        if p as usize != defs.len() {
            return Err(format!("{p:?} is out of order in Pastime::ALL"));
        }
        let row = rows.remove(&p).ok_or_else(|| format!("missing {p:?}"))?;
        if row.ticks[0] == 0 || row.ticks[0] > row.ticks[1] {
            return Err(format!("{p:?} needs a positive, ordered range of ticks"));
        }
        if row.hours.iter().any(|&h| h >= 24) {
            return Err(format!("{p:?} hours must be in 0..24"));
        }
        if !row.gain.is_finite() || row.gain < 0.0 {
            return Err(format!("{p:?} needs a finite, nonnegative gain"));
        }
        let total: f32 = row.fit.iter().sum();
        if !total.is_finite() || (total - 1.0).abs() > 0.01 {
            return Err(format!("{p:?} fit weights must sum to about one"));
        }
        defs.push(row);
    }
    if let Some(p) = rows.keys().next() {
        return Err(format!("{p:?} is missing from Pastime::ALL"));
    }
    Ok(defs)
}

pub fn table() -> &'static [PastimeDef] {
    static TABLE: OnceLock<Vec<PastimeDef>> = OnceLock::new();
    TABLE.get_or_init(|| {
        parse(include_str!("../../../../data/peoples/leisure.toml"))
            .unwrap_or_else(|e| panic!("leisure.toml: {e}"))
    })
}
