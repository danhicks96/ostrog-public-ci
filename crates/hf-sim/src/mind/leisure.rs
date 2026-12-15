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
