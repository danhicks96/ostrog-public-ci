//! D142. Nobody can light the hearth from across the yard.
use super::settlement::{make, Here};
use crate::{
    ids::{CommunityId, StructureId, TilePos},
    items::ItemKind,
    structures::{Structure, StructureKind},
    time::TICKS_PER_HOUR,
    work::DesignationKind,
    World,
};

pub fn step(w: &mut World) {
    let now = w.meta.tick;
    burn_lamps(w);
    // Older saves have no fuel receipt. Honour an already burning fire up
    // to the next hourly boundary, without issuing it any more fuel.
    if !now.is_multiple_of(TICKS_PER_HOUR) && !w.heat_until.values().any(|&end| end <= now) {
        return;
    }
    let mut changed_below = false;
    for s in &mut w.structures {
        if matches!(
            s.kind,
            StructureKind::Hearth | StructureKind::Smelter | StructureKind::Campfire
        ) && s.active
            && w.heat_until
                .get(&s.id)
                .map_or(now.is_multiple_of(TICKS_PER_HOUR), |&end| end <= now)
        {
            s.active = false;
            changed_below |= s.pos.z <= w.grid.ground_z(s.pos.x, s.pos.y);
        }
    }
    if changed_below {
        crate::underground::rebuild_lights(w);
    }
    w.heat_until.retain(|_, end| *end > now);
    // A campfire is only its fuel: out, or drowned, there is nothing left standing, and the
    // ground is free again.
    let grid = &w.grid;
    w.structures
        .retain(|s| s.kind != StructureKind::Campfire || s.gives_heat(grid));
}

fn usable(w: &World, s: &Structure) -> bool {
    matches!(s.kind, StructureKind::Hearth | StructureKind::Lamp)
        && s.progress >= 1.
        && s.condition > 0.
        && !w.grid.over_head(s.pos)
}

pub(crate) fn needed(w: &World, id: StructureId, at: TilePos) -> bool {
    w.structures.iter().any(|s| {
        s.kind == StructureKind::Hearth && s.id == id && s.pos == at && !s.active && usable(w, s)
    })
}

/// Firewood the settlement could send for: on its ground, and known to a living member who can
/// walk to it from where they stand. The worker who fuels a lamp is given only the stacks they
/// know of and can reach (planner.rs `find_known_item`), so the person who knows of a stick and the
/// person who can get to it must be the same: a stick shut in rock, one nobody has seen, one only a
/// walled-in member knows of, or one the home tile could reach with nobody there to walk, is no
/// reserve and does not stand in for a split (#1794, #1836).
fn firewood_to_hand(w: &World, cid: CommunityId, here: &Here) -> u32 {
    let fetchable = |id, p| {
        w.agents.iter().any(|a| {
            a.alive
                && a.community == Some(cid)
                && a.knowledge
                    .get(crate::mind::knowledge::Known::Item(id))
                    .is_some_and(|b| b.confidence > 0.)
                && w.nav.as_ref().is_none_or(|nav| nav.reach(a.pos, p))
        })
    };
    w.items
        .iter()
        .filter(|it| {
            it.kind == ItemKind::Firewood
                && here.holds_item(it)
                && matches!(it.place, crate::items::ItemPlace::Ground(p) if fetchable(it.id, p))
        })
        .map(|it| it.count)
        .sum()
}

pub(super) fn request(w: &mut World, cid: CommunityId, here: &Here) {
    // A fire in a small camp needs wood before the larger workshop economy opens.
    let batch = DesignationKind::Craft(crate::work::recipes::SPLIT_FIREWOOD);
    // Keep a reserve for a hearth. A lamp alone calls for wood only when
    // dark and empty, never for a charged lamp waiting for a visit.
    if w.structures.iter().any(|s| {
        usable(w, s)
            && here.holds_at_home(s.pos)
            && (s.kind == StructureKind::Hearth
                || (!s.active && !w.lamp_ticks.contains_key(&s.id) && dark(w, s.pos)))
    }) && !w
        .designations
        .iter()
        .any(|d| d.community == Some(cid) && d.kind == batch && !d.done)
        && super::settlement::count_kind(w, here, ItemKind::Log) > 0
        && firewood_to_hand(w, cid, here) == 0
    {
        if let Some(at) = w
            .structures
            .iter()
            .find(|s| {
                s.kind == StructureKind::Workbench
                    && here.holds_at_home(s.pos)
                    && crate::work::planner::splitting_bench(w, s.pos) == Some(s.id)
            })
            .map(|s| s.pos)
        {
            let mut d = make(w, batch, at, 6);
            d.community = Some(cid);
            w.designations.push(d);
        }
    }
    // A new lamp trip should let the porter light it on arrival. A delivery
    // already on the road at sunrise can still leave its fuel for later.
    let cold: Vec<_> = w
        .structures
        .iter()
        .filter(|s| {
            !s.active
                && usable(w, s)
                && here.holds_at_home(s.pos)
                && (s.kind == StructureKind::Hearth || dark(w, s.pos))
        })
        .map(|s| {
            (
                if s.kind == StructureKind::Hearth {
                    DesignationKind::FuelHearth(s.id)
                } else {
                    DesignationKind::FuelLamp(s.id)
                },
                s.pos,
            )
        })
        .collect();
    for (kind, at) in cold {
        if !w.designations.iter().any(|d| d.kind == kind && !d.done) {
            let mut d = make(w, kind, at, 6);
            d.community = Some(cid);
            w.designations.push(d);
        }
    }
}

pub(super) fn feed(w: &mut World, id: StructureId, at: TilePos, ix: usize) -> bool {
    let hours = match w.items[ix].kind {
        ItemKind::Firewood => 3,
        ItemKind::Log => 8,
        _ => return false,
    };
    if !needed(w, id, at)
        || w.items[ix].count != 1
        || !w.consume_item(w.items[ix].id, 1, "hearth fuel")
    {
        return false;
    }
    w.heat_until
        .insert(id, w.meta.tick + hours * TICKS_PER_HOUR);
    w.structures.iter_mut().find(|s| s.id == id).unwrap().active = true;
    if crate::underground::below(w, at) {
        crate::underground::rebuild_lights(w);
    }
    true
}

fn dark(w: &World, at: TilePos) -> bool {
    if crate::underground::below(w, at) {
        crate::underground::dark(w, at)
    } else {
        crate::time::Calendar::is_night(w.meta.tick)
    }
}

pub(crate) fn lamp_needs_attention(w: &World, id: StructureId, at: TilePos) -> bool {
    w.structures.iter().any(|s| {
        s.id == id && s.pos == at && s.kind == StructureKind::Lamp && !s.active && usable(w, s)
    }) && (!w.lamp_ticks.contains_key(&id) || dark(w, at))
}

pub(super) fn load_lamp(w: &mut World, id: StructureId, at: TilePos, ix: usize) -> bool {
    if w.lamp_ticks.contains_key(&id)
        || !lamp_needs_attention(w, id, at)
        || w.items[ix].kind != ItemKind::Firewood
        || w.items[ix].count != 1
        || !w.consume_item(w.items[ix].id, 1, "lamp fuel")
    {
        return false;
    }
    w.lamp_ticks.insert(id, 6 * TICKS_PER_HOUR);
    if dark(w, at) {
        light_loaded(w, id, at);
    }
    true
}

/// Only the person handing over a piece or arriving on a tending job lights it.
pub(super) fn light_loaded(w: &mut World, id: StructureId, at: TilePos) -> bool {
    if w.lamp_ticks.get(&id).is_none_or(|&n| n == 0) || !lamp_needs_attention(w, id, at) {
        return false;
    }
    w.structures.iter_mut().find(|s| s.id == id).unwrap().active = true;
    if crate::underground::below(w, at) {
        crate::underground::rebuild_lights(w);
    }
    true
}

fn burn_lamps(w: &mut World) {
    let hour = w.meta.tick.is_multiple_of(TICKS_PER_HOUR);
    if w.lamp_ticks.is_empty() && !hour {
        return;
    }
    let mut changed = false;
    for s in &mut w.structures {
        if s.kind != StructureKind::Lamp || !s.active {
            continue;
        }
        let below = s.pos.z <= w.grid.ground_z(s.pos.x, s.pos.y);
        let left = if let Some(n) = w.lamp_ticks.get_mut(&s.id) {
            *n = n.saturating_sub(1);
            *n > 0
        } else if hour {
            false
        } else {
            // Legacy light without a recorded charge expires at the next hour.
            continue;
        };
        if !left
            || (!below && !crate::time::Calendar::is_night(w.meta.tick))
            || s.condition <= 0.
            || s.progress < 1.
            || w.grid.over_head(s.pos)
        {
            s.active = false;
            changed |= below;
        }
    }
    w.lamp_ticks
        .retain(|id, n| *n > 0 && (!hour || w.structures.iter().any(|s| s.id == *id)));
    if changed {
        crate::underground::rebuild_lights(w);
    }
}

/// Extend the heat only on a tick of actual smelting at the leased station.
pub(super) fn smelt(w: &mut World, id: StructureId, at: TilePos) -> bool {
    let Some(s) = w.structures.iter_mut().find(|s| {
        s.id == id
            && s.pos == at
            && s.kind == StructureKind::Smelter
            && s.progress >= 1.
            && s.condition > 0.
            && !w.grid.over_head(at)
    }) else {
        return false;
    };
    let was_lit = s.active;
    s.active = true;
    w.heat_until.insert(id, w.meta.tick + 2 * TICKS_PER_HOUR);
    if !was_lit && crate::underground::below(w, at) {
        crate::underground::rebuild_lights(w);
    }
    true
}

/// How long one piece of firewood keeps a campfire going: an hour, where a hearth's stone ring
/// holds a piece three. Open fire burns its fuel fast (FROZE-3c).
// scaffold: forces a campfire to burn one hour per piece of firewood (a hearth burns three), however dry or windy.
pub const CAMPFIRE_HOURS_PER_FIREWOOD: u64 = 1;

/// A person lays a small fire at `at` from `firewood` pieces they hold: the pieces are used up and
/// the fire burns that many hours, and then it is gone (`step`). Nothing is made from nothing: no fuel, no fire. Returns the
/// fire's id.
pub fn light_campfire(w: &mut World, at: TilePos, firewood: u32) -> Option<StructureId> {
    if firewood == 0 || w.grid.over_head(at) {
        return None;
    }
    w.place_structure(
        StructureKind::Campfire,
        at,
        crate::world::Material::AIR,
        true,
    );
    let id = w.structures.last()?.id;
    w.structures.last_mut()?.progress = 1.0;
    w.heat_until.insert(
        id,
        w.meta.tick + firewood as u64 * CAMPFIRE_HOURS_PER_FIREWOOD * TICKS_PER_HOUR,
    );
    Some(id)
}
