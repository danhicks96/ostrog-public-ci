//! Who built what stands here (#292 item 2, WP-08 slice 8.6): "Built by Aelsin, Y1 day 3
//! 14:05", for the block panel, from the chronicle's `built_record`. Said only while something
//! built stands on the tile (a wall, door or floor of `built_of`, or a structure), so a wall
//! since mined out or burned does not keep its builder's name. Read-only.

use crate::chronicle::Chronicle;
use crate::ids::{AgentId, TilePos};
use crate::world::Shape;
use crate::world_state::World;

pub fn line(w: &World, c: &Chronicle, p: TilePos) -> Option<String> {
    let stands = w.built_of.contains_key(&p) || w.structures.iter().any(|s| s.pos == p);
    if !stands {
        return None;
    }
    let (tick, who) = c.built_at(p).ok()??;
    Some(describe(w, "Built", tick, who))
}

/// Ground-floor paving occupies the supporting solid tile, but the viewer looks from above.
pub fn floor_below_line(w: &World, c: &Chronicle, p: TilePos) -> Option<String> {
    let floor = p.offset(0, 0, -1);
    if w.grid.get(p).shape != Shape::Open
        || !w.grid.get(floor).shape.is_solid()
        || !w.built_of.contains_key(&floor)
    {
        return None;
    }
    let (tick, who) = c.floor_built_at(floor).ok()??;
    Some(describe(w, "Floor laid", tick, who))
}

/// A roof above this tile is not the wall, floor or object in it.
pub fn roof_line(w: &World, c: &Chronicle, p: TilePos) -> Option<String> {
    let roof = w.roofs.get(&p)?;
    let who = c.roof_builder_at(p, roof.built).ok()??;
    Some(describe(w, "Roof built", roof.built, who))
}

fn describe(w: &World, action: &str, tick: u64, who: AgentId) -> String {
    let name = w
        .agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == who)
        .map(|a| a.name.clone())
        .unwrap_or_else(|| "someone no longer remembered".into());
    format!(
        "{action} by {name}, {}",
        crate::view::history::when(w, tick)
    )
}
