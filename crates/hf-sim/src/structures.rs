//! Built things: walls, doors, floors are tiles (see world::tile); furniture, workstations
//! and lights are `Structure` entities occupying one tile at a z-level.

use serde::{Deserialize, Serialize};

use crate::ids::{StructureId, TilePos};
use crate::world::Material;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum StructureKind {
    Bed,
    Table,
    Chair,
    Stool,
    Chest,
    Shelf,
    Hearth,
    Workbench,
    Loom,
    Anvil,
    CookingPot,
    Barrel,
    Crate,
    Well,
    FencePost,
    Lamp,
    Stockpile, // zone marker, one per tile
    CarpenterBench,
    Smelter,
    Furnace,
    Kiln,
    /// A grave marker from the valley's past (deep.rs).
    Grave,
    /// A timber prop holding up the roof of a dug gallery (underground.rs).
    Support,
    /// The stone where the ten came through (thin.rs).
    PortalStone,
    /// A standing stone set to quiet the thin place.
    WardStone,
    // Appended (C57): homes of the kinds that do not build houses.
    /// A hide-and-pole shelter for one sleeper (the Gnarrow's way), quick to raise and strike.
    Tent,
    /// A raised woven platform for one sleeper (the Skarri's way).
    Nest,
    /// Appended (#297): a community's shrine, where its observances are kept (shrines.rs).
    Shrine,
    /// Appended (#1081): a one-tile hide-and-pole shelter a person raises alone, the same
    /// day, from what lies about (D35, D36). Its own tile counts as roofed.
    LeanTo,
    /// A lean-to roofed with overlapping sheets stripped from extra poles.
    BarkShelter,
    /// Appended (FROZE-3c): a small open fire laid on bare ground from fuel to hand, no stone.
    /// It burns only as long as the fuel put on it (`World::heat_until`) and warms those near.
    Campfire,
}

impl StructureKind {
    /// A noun for the feed and historical records, without an article.
    pub(crate) fn noun(self) -> &'static str {
        match self {
            Self::Bed => "bed",
            Self::Table => "table",
            Self::Chair => "chair",
            Self::Stool => "stool",
            Self::Chest => "chest",
            Self::Shelf => "shelf",
            Self::Hearth => "hearth",
            Self::Campfire => "campfire",
            Self::Workbench => "workbench",
            Self::Loom => "loom",
            Self::Anvil => "anvil",
            Self::CookingPot => "cooking pot",
            Self::Barrel => "barrel",
            Self::Crate => "crate",
            Self::Well => "well",
            Self::FencePost => "fence post",
            Self::Lamp => "lamp",
            Self::Stockpile => "stockpile",
            Self::CarpenterBench => "carpenter's bench",
            Self::Smelter => "smelter",
            Self::Furnace => "furnace",
            Self::Kiln => "kiln",
            Self::Grave => "grave",
            Self::Support => "support",
            Self::PortalStone => "portal stone",
            Self::WardStone => "ward stone",
            Self::Tent => "tent",
            Self::Nest => "nest",
            Self::Shrine => "shrine",
            Self::LeanTo => "lean-to",
            Self::BarkShelter => "bark shelter",
        }
    }

    /// Carries its own roof even when it stands in the open.
    pub fn shelters_sleeper(self) -> bool {
        matches!(self, Self::Tent | Self::LeanTo | Self::BarkShelter)
    }

    /// Where one person sleeps, including open beds and nests.
    pub fn is_sleeping_place(self) -> bool {
        self.shelters_sleeper() || matches!(self, Self::Bed | Self::Nest)
    }

    /// Furniture a person in a rage can smash. Not stone, not graves, not props holding a roof
    /// up, not the portal stone or the wards about it, not the hearth or the workshops.
    pub fn breakable_in_anger(self) -> bool {
        matches!(
            self,
            StructureKind::Bed
                | StructureKind::Table
                | StructureKind::Chair
                | StructureKind::Stool
                | StructureKind::Chest
                | StructureKind::Shelf
                | StructureKind::Barrel
                | StructureKind::Crate
                | StructureKind::CookingPot
                | StructureKind::Lamp
        )
    }

    pub fn blocks_movement(self) -> bool {
        matches!(
            self,
            StructureKind::Table
                | StructureKind::Chest
                | StructureKind::Shelf
                | StructureKind::Hearth
                | StructureKind::Workbench
                | StructureKind::Loom
                | StructureKind::Anvil
                | StructureKind::Barrel
                | StructureKind::Crate
                | StructureKind::Well
                | StructureKind::PortalStone
                | StructureKind::WardStone
                | StructureKind::FencePost
                | StructureKind::CarpenterBench
                | StructureKind::Smelter
                | StructureKind::Furnace
                | StructureKind::Kiln
                | StructureKind::Shrine
        )
    }
    pub fn emits_light(self) -> bool {
        matches!(
            self,
            StructureKind::Hearth | StructureKind::Lamp | StructureKind::Smelter
        )
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Structure {
    pub id: StructureId,
    pub kind: StructureKind,
    pub pos: TilePos,
    pub material: Material,
    /// 0..1 construction progress; 1 = complete.
    pub progress: f32,
    /// Hearth lit, lamp lit, pot cooking, etc.
    pub active: bool,
    /// 0..1 wear.
    pub condition: f32,
    /// Whose it is, if anyone's (#1089, #1791): set directly today (no claiming yet, #1090).
    #[serde(default)]
    pub owner: Option<crate::ids::AgentId>,
    /// How well it was made (#1020): a set fitting keeps its item's quality (D57). 0.5 for kinds
    /// built from raw planks or blocks, and for a structure from before this field.
    #[serde(default = "half")]
    pub quality: f32,
}

impl Structure {
    /// Water can suppress the fire without rewriting a save or lighting a cold hearth.
    pub fn active_on(&self, grid: &crate::world::WorldGrid) -> bool {
        if self.kind == StructureKind::Hearth {
            self.hearth_status(grid).is_ok()
        } else {
            self.active
        }
    }

    /// Whether it warms whoever is by it now: a hearth that is lit, finished and not under water,
    /// or a campfire that still burns.
    pub fn gives_heat(&self, grid: &crate::world::WorldGrid) -> bool {
        match self.kind {
            StructureKind::Hearth => self.hearth_status(grid).is_ok(),
            StructureKind::Campfire => {
                self.active && self.progress >= 1.0 && !grid.over_head(self.pos)
            }
            _ => false,
        }
    }

    /// Check a hearth already identified by the order or the settlement.
    pub(crate) fn hearth_status(&self, grid: &crate::world::WorldGrid) -> Result<(), &'static str> {
        if grid.over_head(self.pos) {
            Err("the hearth is under water")
        } else if self.progress < 1.0 {
            Err("the hearth is unfinished")
        } else if !self.active {
            Err("the hearth is unlit")
        } else {
            Ok(())
        }
    }
}

fn half() -> f32 {
    0.5
}

/// What a thing standing here is made of, for the hover line, when it is made of something in
/// particular (C32, C33): "A table of oak", "A smelter of granite". Things of plain timber or
/// block from before materials say nothing.
pub fn note(w: &crate::world_state::World, p: TilePos) -> Option<String> {
    use crate::world::material::MaterialKind as MK;
    let s = w
        .structures
        .iter()
        .find(|s| s.pos == p && s.progress >= 1.0)?;
    let def = w.grid.materials.get(s.material);
    if !matches!(def.kind, MK::Wood | MK::Stone | MK::Metal) {
        return None;
    }
    let what = format!("{:?}", s.kind);
    let mut words = String::new();
    for (i, c) in what.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            words.push(' ');
        }
        words.push(c.to_ascii_lowercase());
    }
    Some(format!("A {words} of {}", def.name))
}

/// Why a structure stopped standing, kept by the code that removed it (W1285).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum End {
    Burned,
    BrokenDown,
}

/// The most endings kept; the oldest go first.
pub const ENDS_KEPT: usize = 64;

impl crate::World {
    /// Record why the structure on `pos` ended, now.
    pub fn note_end(&mut self, pos: crate::ids::TilePos, how: End) {
        self.structure_ends.insert(pos, (self.meta.tick, how));
        while self.structure_ends.len() > ENDS_KEPT {
            let oldest = self
                .structure_ends
                .iter()
                .min_by_key(|(_, (t, _))| *t)
                .map(|(p, _)| *p);
            match oldest {
                Some(p) => self.structure_ends.remove(&p),
                None => break,
            };
        }
    }
}
