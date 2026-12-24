//! A plan is a short list of steps toward one designation. Steps are concrete and checked
//! as they run; failure of any step aborts the plan (see `systems::act::work`).

use serde::{Deserialize, Serialize};

use crate::ids::{ItemId, StructureId, TilePos};
use crate::items::ItemKind;

use super::designation::DesignationId;

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Step {
    /// Walk to the tile (or adjacent to it when `adjacent`).
    GoTo { to: TilePos, adjacent: bool },
    /// Pick up `count` from an item stack on the ground (splits the stack).
    PickUp { item: ItemId, count: u32 },
    /// Drop the carried stack of `kind` at the tile (into a stockpile or at a site).
    DropAt {
        to: TilePos,
        kind: ItemKind,
        for_site: Option<DesignationId>,
    },
    /// Spend work ticks on the designation; `station` is the structure used, if any.
    Work {
        designation: DesignationId,
        station: Option<StructureId>,
    },
    /// Deposit the exact portion from the preceding pickup away from water.
    Discard { to: TilePos },
    /// Fill the household's vessel at `source` (#1937): checked when the worker stands there,
    /// and `drawn` (0 until then) is the water that was really taken, which the pour at the
    /// barrel carries in.
    Fill {
        source: crate::water::DrinkSource,
        drawn: u32,
    },
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Plan {
    pub designation: DesignationId,
    pub steps: Vec<Step>,
    pub cursor: usize,
    /// Human-readable goal for feed/inspect.
    pub label: String,
}

impl Plan {
    pub fn current(&self) -> Option<&Step> {
        self.steps.get(self.cursor)
    }
    pub fn advance(&mut self) {
        self.cursor += 1;
    }
    pub fn finished(&self) -> bool {
        self.cursor >= self.steps.len()
    }
}
