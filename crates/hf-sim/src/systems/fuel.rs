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
    // Older saves have no fuel receipt. Honour an already burning fire up
    // to the next hourly boundary, without issuing it any more fuel.
    if !now.is_multiple_of(TICKS_PER_HOUR) && !w.hearth_until.values().any(|&end| end <= now) {
        return;
    }
    let mut changed_below = false;
    for s in &mut w.structures {
        if s.kind == StructureKind::Hearth
            && s.active
            && w.hearth_until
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
    w.hearth_until.retain(|_, end| *end > now);
}

fn usable(w: &World, s: &Structure) -> bool {
    s.kind == StructureKind::Hearth
        && s.progress >= 1.
        && s.condition > 0.
        && !w.grid.over_head(s.pos)
}

pub(crate) fn needed(w: &World, id: StructureId, at: TilePos) -> bool {
    w.structures
        .iter()
        .any(|s| s.id == id && s.pos == at && !s.active && usable(w, s))
}

pub(super) fn request(w: &mut World, cid: CommunityId, here: &Here) {
    // A fire in a small camp needs wood before the larger workshop economy opens.
    let batch = DesignationKind::Craft(crate::work::recipes::SPLIT_FIREWOOD);
    if w.structures
        .iter()
        .any(|s| usable(w, s) && here.holds(s.pos))
        && !w
            .designations
            .iter()
            .any(|d| d.community == Some(cid) && d.kind == batch && !d.done)
        && super::settlement::count_kind(w, here, ItemKind::Log) > 0
        && super::settlement::count_kind(w, here, ItemKind::Firewood) == 0
    {
        if let Some(at) = w
            .structures
            .iter()
            .find(|s| {
                s.kind == StructureKind::Workbench
                    && here.holds(s.pos)
                    && crate::work::planner::splitting_bench(w, s.pos) == Some(s.id)
            })
            .map(|s| s.pos)
        {
            let mut d = make(w, batch, at, 6);
            d.community = Some(cid);
            w.designations.push(d);
        }
    }
    let cold: Vec<_> = w
        .structures
        .iter()
        .filter(|s| !s.active && usable(w, s) && here.holds(s.pos))
        .map(|s| (s.id, s.pos))
        .collect();
    for (id, at) in cold {
        let kind = DesignationKind::FuelHearth(id);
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
    w.hearth_until
        .insert(id, w.meta.tick + hours * TICKS_PER_HOUR);
    w.structures.iter_mut().find(|s| s.id == id).unwrap().active = true;
    if crate::underground::below(w, at) {
        crate::underground::rebuild_lights(w);
    }
    true
}
