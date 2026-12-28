//! Rot and the dead foul the water (part 2 of #453, epic #477). A water tile beside food well
//! on its way to rotten (`rot >= 0.6`, systems/spoil.rs) or beside a body whose rite has not
//! yet been done (systems/rites.rs `rites_due`: the dead lie where they fell until someone
//! comes to lay them to rest) is foul for a day at most, topped up each hour the source lies
//! there. Clearing is by flow and time: a running stream keeps little of its foulness from
//! hour to hour (about a two-hour half-life, clear in under a day from the worst), standing
//! water — a pond, a lake, a pond a flood left — loses about an hour of fouling an hour, so
//! it persists about a day, and flood water is cleaned by its own going down: the entry goes
//! with the tile. Salt and brackish water foul and clear the same as fresh — kept simple on
//! purpose (FIXLOG 2026-10-30 #453 part 2). Hours are game-hours (docs/TIME.md: 1 game-hour
//! is 1,200 ticks). Runs once a game hour, at the same tick of the hour as the waters' own
//! step (hazards.rs `flood_step`), after it in the pipeline.

use crate::floods::{body_at, WaterKind};
use crate::ids::TilePos;
use crate::items::ItemPlace;
use crate::time::TICKS_PER_HOUR;
use crate::world_state::World;

/// The hours a fouled tile stays foul while the water stands: set fresh with each fouling
/// hour, so a pond beside a corpse lies foul for about a day after the body is gone.
pub const FOUL_HOURS: u16 = 24;
/// The share of an hour's fouling running water keeps: 0.71 an hour is a half-life of about
/// two hours (0.71² ≈ 0.5), so a stream fouled to the worst is clean in under a day and a
/// light fouling in hours.
const STREAM_KEEP: u32 = 71;
/// The share standing water keeps: about an hour of fouling lost an hour, so a fouled pond or
/// lake takes about a day to clear.
const STANDING_KEEP: u32 = 97;

/// How foul the tile is, 0..1: the hours of fouling it holds over `FOUL_HOURS`. A drink's chance
/// of the flux is weighed by it: water a heap or a body fouled whole is as bad as ever, water a
/// few berries fouled for an hour or two hardly at all, and any of it grows clear as it fades.
pub fn strength(w: &World, p: TilePos) -> f32 {
    w.waters
        .foul
        .get(&p)
        .map_or(0.0, |h| (*h as f32 / FOUL_HOURS as f32).min(1.0))
}

/// W852-N: whether this person's nose, eye or tongue makes foul of the tile today. Water a heap
/// or a body fouled whole is always known for it; water a few berries fouled a little is
/// noticed in proportion to how foul it is (`strength`), by a draw kept for the person, the tile
/// and the day, so the same person tells the same all day. A real pond with a few rotten berries
/// on its bank smells and tastes of nothing to most; one with a carcass in it to everyone.
pub fn noticed(w: &World, who: crate::ids::AgentId, p: TilePos) -> bool {
    use rand::Rng;
    let s = strength(w, p);
    if s >= 1.0 {
        return true;
    }
    if s <= 0.0 {
        return false;
    }
    let mut r = crate::rng::stream(
        w.seed(),
        &[
            crate::rng::purpose::DRINK_FLUX,
            0x4e4f,
            who.0 as u64,
            p.x as u64 | (p.y as u64) << 16,
            w.meta.tick / crate::time::TICKS_PER_DAY,
        ],
    );
    r.gen::<f32>() < s
}

pub fn step(w: &mut World) {
    if w.meta.tick % TICKS_PER_HOUR != 300 {
        return; // the same tick of the hour as floods::hour (hazards.rs `flood_step`)
    }
    decay(w);
    foul(w);
}

/// Fouling sources this hour: food at `rot >= 0.6` lying on the ground (with how many units
/// lie there), and the dead whose rite has not yet been done, lying where they fell (`None`:
/// a body fouls whole).
fn sources(w: &World) -> Vec<(TilePos, Option<u32>)> {
    let mut out: Vec<(TilePos, Option<u32>)> = w
        .items
        .iter()
        .filter(|it| it.kind.is_food() && it.rot >= 0.6)
        .filter_map(|it| match it.place {
            ItemPlace::Ground(p) => Some((p, Some(it.count))),
            _ => None,
        })
        .collect();
    for r in w.rites_due.iter().filter(|r| !r.away) {
        if let Some(a) = w.agents.iter().find(|a| a.id == r.dead && !a.alive) {
            out.push((a.pos, None));
        }
    }
    out
}

/// W852-L: how long a tile stays foul from what lies beside it. A body fouls whole (`FOUL_HOURS`).
/// Rotten food fouls by how much of it lies there against how much water there is: its units
/// for each tile of the body of water, up to the whole `FOUL_HOURS` at one unit a tile. A few
/// rotten berries foul a lake not at all and a small pond for an hour or two (a real pond is not
/// made unsafe by a handful of fruit: dung, carcasses, washing and still warm water are what make
/// people ill); a great heap by a small pond fouls it whole.
fn hours_from(units: u32, body_tiles: usize) -> u16 {
    // scaffold: forces rotten food to foul in straight proportion, wholly at one unit a water tile, a guess.
    let share = (units as f32 / body_tiles.max(1) as f32).min(1.0);
    (FOUL_HOURS as f32 * share) as u16
}

/// How many tiles of open water the one at `p` is part of. Water at the top of its column is the
/// surveyed body's (`floods::survey`). A pool in a cave is in no survey, so its tiles are counted
/// from here, joined by a side as the survey joins them and at most a level apart; the count stops
/// at `most`, past which the answer makes no difference to the caller.
fn extent(w: &World, p: TilePos, most: usize) -> usize {
    let g = &w.grid;
    if crate::floods::top_water(g, p.x, p.y) == Some(p) {
        if let Some(b) = body_at(w, p) {
            return b.tiles.len();
        }
    }
    let mut seen = std::collections::BTreeSet::from([p]);
    let mut next = vec![p];
    while let Some(q) = next.pop() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let beside = [0, -1, 1]
                .into_iter()
                .map(|dz| q.offset(dx, dy, dz))
                .find(|t| {
                    g.in_bounds(*t) && g.get(*t).is_water() && !g.get(t.offset(0, 0, 1)).is_water()
                });
            if let Some(t) = beside.filter(|t| !seen.contains(t)) {
                if seen.len() >= most {
                    return most;
                }
                seen.insert(t);
                next.push(t);
            }
        }
    }
    seen.len()
}

/// The water a source at `s` fouls in the column `(x, y)` beside it (or its own), if there is
/// any it touches (#1724): water standing at the source's own level or one either side of it,
/// the surface of its stack, and reached through open space. Rock or a wall at the source's own
/// level between them is a barrier, so a source sealed in stone fouls nothing on the far side; a
/// pool in a cave (below dry ground, where a column's surface is not water) is found at the level
/// the source lies at. Nothing seeps through ground: that is not modelled, so there is none.
fn water_beside(g: &crate::world::WorldGrid, s: TilePos, x: i32, y: i32) -> Option<TilePos> {
    if !g.in_bounds(TilePos::new(x, y, s.z)) {
        return None;
    }
    if (x, y) != (s.x, s.y) && g.get(TilePos::new(x, y, s.z)).is_solid() {
        return None;
    }
    (s.z - 1..=s.z + 1)
        .rev()
        .map(|z| TilePos::new(x, y, z))
        .find(|p| g.in_bounds(*p) && g.get(*p).is_water() && !g.get(p.offset(0, 0, 1)).is_water())
}

/// Each source fouls the water of the columns around it, one tile out (Chebyshev), with water
/// at about its own level that it is open to.
fn foul(w: &mut World) {
    // What lies beside each water tile this hour: units of rotten food, summed over the stacks
    // that touch it, and whether a body does.
    let mut beside: std::collections::BTreeMap<TilePos, (u32, bool)> = Default::default();
    for (s, units) in sources(w) {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let Some(wp) = water_beside(&w.grid, s, s.x + dx, s.y + dy) else {
                    continue;
                };
                let e = beside.entry(wp).or_default();
                match units {
                    Some(n) => e.0 += n,
                    None => e.1 = true,
                }
            }
        }
    }
    for (wp, (units, body)) in beside {
        let hours = if body {
            FOUL_HOURS
        } else {
            // Past this many tiles so little of it fouls nothing (`hours_from` comes to 0).
            let most = units as usize * FOUL_HOURS as usize + 1;
            hours_from(units, extent(w, wp, most))
        };
        if hours == 0 {
            continue;
        }
        w.waters
            .foul
            .entry(wp)
            .and_modify(|h| *h = (*h).max(hours))
            .or_insert(hours);
    }
}

/// An hour takes its share of the fouling off every fouled tile, by how the water there
/// moves; a tile whose water is gone (the flood went down, the pool dried) loses its entry.
fn decay(w: &mut World) {
    let entries: Vec<(TilePos, u16)> = w.waters.foul.iter().map(|(p, h)| (*p, *h)).collect();
    for (p, hours) in entries {
        if !w.grid.get(p).is_water() {
            w.waters.foul.remove(&p);
            continue;
        }
        let running = w.flooded.contains(&p)
            || matches!(body_at(w, p).map(|b| b.kind), Some(WaterKind::Stream));
        let keep = if running { STREAM_KEEP } else { STANDING_KEEP };
        let left = (hours as u32 * keep / 100) as u16;
        if left == 0 {
            w.waters.foul.remove(&p);
        } else {
            w.waters.foul.insert(p, left);
        }
    }
}
