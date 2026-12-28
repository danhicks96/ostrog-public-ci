//! Actual walls, roof and heat sources on this level (OST-843). Rebuild the
//! occupied rooms each cold step so a breach or a relit hearth takes effect
//! immediately, including after a reload.
use std::collections::{BTreeMap, BTreeSet};

use crate::building::roofed;
use crate::ids::TilePos;
use crate::structures::StructureKind;
use crate::threat::BandState;
use crate::World;

/// Largest connected roofed space treated as a room. Houses cap at
/// `houses::MAX_FLOOR` (64) floor tiles and dug rooms at `houses::MAX_ROOM` (40);
/// 256 leaves headroom for large homes while bounding roofed yards, overhangs
/// and cliff ceilings so one query never flood-fills the map.
pub const ROOM_TILE_BUDGET: usize = 256;

#[derive(Clone, Copy)]
pub(super) enum Shelter {
    Open,
    Roof,
    Room { heated: bool },
}

impl Shelter {
    pub(super) fn temperature(self, outside: f32) -> f32 {
        match self {
            Self::Open => outside,
            Self::Roof => outside + 2.0,
            Self::Room { heated } => {
                // Simple insulation estimate. A closed room feels a third of
                // the swing from the four-season mean (10 C), with at most
                // 12 C of shelter. A lit hearth keeps it at least mild.
                let air = outside + ((10.0 - outside) * (2.0 / 3.0)).clamp(-12.0, 12.0);
                if heated {
                    air.max(18.0)
                } else {
                    air
                }
            }
        }
    }
}

pub(super) struct Rooms {
    sources: BTreeSet<TilePos>,
    fires: BTreeSet<TilePos>,
    seen: BTreeMap<TilePos, Shelter>,
}

impl Rooms {
    pub(super) fn new(w: &World) -> Self {
        let mut sources: BTreeSet<_> = w
            .structures
            .iter()
            // A hearth that is lit, finished and not under water (#1680): the check the cook
            // and the hearth fuel already ask, not the stored flag alone.
            .filter(|s| match s.kind {
                StructureKind::Hearth => s.hearth_status(&w.grid).is_ok(),
                // A campfire warms while it burns and not under water (FROZE-3c).
                StructureKind::Campfire => {
                    s.active && s.progress >= 1.0 && !w.grid.over_head(s.pos)
                }
                _ => false,
            })
            .map(|s| s.pos)
            .collect();
        // A camped band keeps a fire at its camp.
        sources.extend(
            w.bands
                .iter()
                .filter(|b| matches!(b.state, BandState::Camped(_)))
                .map(|b| b.camp),
        );
        Self {
            sources,
            fires: w.fires.iter().map(|f| f.pos).collect(),
            seen: BTreeMap::new(),
        }
    }

    pub(super) fn at(&mut self, w: &World, p: TilePos) -> Shelter {
        if !roofed(w, p) || w.grid.get(p).blocks_sight() {
            return Shelter::Open;
        }
        if let Some(&shelter) = self.seen.get(&p) {
            return shelter;
        }

        // Follow covered air across shared edges. Doors close like walls.
        // A gap in the wall or the roof opens the whole connected space, as does
        // growing past ROOM_TILE_BUDGET tiles.
        let mut pending = vec![p];
        let mut floor = BTreeSet::from([p]);
        let mut closed = true;
        'search: while let Some(tile) = pending.pop() {
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let q = tile.offset(dx, dy, 0);
                if !w.grid.in_bounds(q) {
                    closed = false;
                } else if !w.grid.get(q).blocks_sight() {
                    if !roofed(w, q) {
                        closed = false;
                    } else if floor.insert(q) {
                        if floor.len() > ROOM_TILE_BUDGET {
                            closed = false;
                            break 'search;
                        }
                        pending.push(q);
                    }
                }
            }
        }
        let shelter = if closed {
            Shelter::Room {
                // A room with an active fire is burning, not comfortably heated.
                heated: self.fires.is_disjoint(&floor) && !self.sources.is_disjoint(&floor),
            }
        } else {
            Shelter::Roof
        };
        self.seen.extend(floor.into_iter().map(|q| (q, shelter)));
        shelter
    }

    /// A diagonal neighbour can see the source between two solid edges.
    /// Only fires outside a closed room can warm a passer-by directly.
    pub(super) fn exposed_sources(&mut self, w: &World) -> Vec<TilePos> {
        let mut sources: Vec<_> = self.sources.iter().chain(&self.fires).copied().collect();
        sources.retain(|&p| !matches!(self.at(w, p), Shelter::Room { .. }));
        sources
    }
}
