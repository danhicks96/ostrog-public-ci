//! OST-1304: why most houses never get a table. A read-only census of every house site, applying
//! the same tests as step 6b of `systems::settlement` (complete walls, no table standing or
//! ordered on the floor yet, an open `houses::table_spot`, fewer than 4 open build orders, fewer
//! than 2 floor orders posted in the pass, no other order on the spot) and naming the first one
//! that stops the table. It changes nothing and draws no randomness.

use crate::houses;
use crate::ids::TilePos;
use crate::items::ItemKind;
use crate::structures::StructureKind;
use crate::work::DesignationKind;
use crate::world::{Material, Shape};
use crate::world_state::World;

/// The first reason a house gets no new table from step 6b. Tested in the order walls, a
/// table already there, a spot for one, the gates, an order on the spot, then planks; new
/// causes are added at the end.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Cause {
    /// Walls not closed yet, so 6b skips the house.
    WallsOpen,
    /// `houses::table_spot` finds no open ground for a table.
    NoTableSpot,
    /// A table already stands or is ordered.
    HasTable,
    /// Global open floor/structure orders are 4 or more, so 6b skips every house.
    OpenBuildGate,
    /// Two or more floor tiles still wanting an order: `posted < 2` blocks the table.
    FloorBlocks,
    /// Nothing stops the order, and no planks exist in the world.
    NoPlanks,
    /// Nothing stops the order and planks exist: it should be posted next pass.
    ReadyToPost,
    /// Another order (a roof, a floor, clearing snow) is on the table spot; 6b posts the
    /// table once it is done (OST-315).
    SpotBusy,
}

#[derive(Debug)]
pub struct HouseRow {
    pub community: u32,
    pub origin: TilePos,
    /// Where 6b would set the first table, if there is room for one (OST-315).
    pub table_spot: Option<TilePos>,
    pub floor_wanting: usize,
    pub cause: Cause,
}

pub struct Census {
    pub rows: Vec<HouseRow>,
    pub hollows: usize,
    pub planks: u32,
    pub open_build: usize,
}

impl Census {
    pub fn count(&self, c: Cause) -> usize {
        self.rows.iter().filter(|r| r.cause == c).count()
    }
}

pub fn census(w: &World) -> Census {
    let planks: u32 = w
        .items
        .iter()
        .filter(|i| i.kind == ItemKind::Plank)
        .map(|i| i.count)
        .sum();
    let open_build = w
        .designations
        .iter()
        .filter(|d| {
            matches!(
                d.kind,
                DesignationKind::BuildFloor(_) | DesignationKind::BuildStructure(..)
            )
        })
        .count();
    let mut rows = Vec::new();
    let mut hollows = 0;
    for c in &w.communities {
        hollows += c.hollows.len();
        let gap = houses::bed_gap(w, c.id);
        for origin in c.house_sites.iter().copied() {
            let plan = houses::plan(w, origin);
            let spot = houses::table_spot(w, &plan, gap);
            let floor_wanting = plan
                .floor
                .iter()
                .filter(|p| {
                    let below = p.offset(0, 0, -1);
                    w.grid.get(below).material != Material::WOOD
                        && w.grid.get(below).shape == Shape::Wall
                        && !w.designations.iter().any(|d| d.pos == **p)
                        && !w.structures.iter().any(|s| s.pos == **p)
                })
                .count();
            // 6b orders a first table only while none stands or is ordered on the floor.
            let has_table = w
                .structures
                .iter()
                .any(|s| s.kind == StructureKind::Table && plan.floor.contains(&s.pos))
                || w.designations.iter().any(|d| {
                    matches!(
                        d.kind,
                        DesignationKind::BuildStructure(StructureKind::Table, _)
                    ) && plan.floor.contains(&d.pos)
                });
            let cause = if !houses::complete(w, &plan) {
                Cause::WallsOpen
            } else if has_table {
                Cause::HasTable
            } else if spot.is_none() {
                Cause::NoTableSpot
            } else if open_build >= 4 {
                Cause::OpenBuildGate
            } else if floor_wanting >= 2 {
                Cause::FloorBlocks
            } else if spot.is_some_and(|p| w.designations.iter().any(|d| d.pos == p)) {
                Cause::SpotBusy
            } else if planks == 0 {
                Cause::NoPlanks
            } else {
                Cause::ReadyToPost
            };
            rows.push(HouseRow {
                community: c.id.0,
                origin,
                table_spot: spot,
                floor_wanting,
                cause,
            });
        }
    }
    Census {
        rows,
        hollows,
        planks,
        open_build,
    }
}
