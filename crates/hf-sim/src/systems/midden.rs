//! OST-541. Moving spoiled food is an optional household chore. The midden
//! holds ordinary physical items, so spoilage and later flooding still apply.
use crate::{
    agents::Agent,
    ids::{ItemId, TilePos},
    items::{Item, ItemPlace},
    mind::{Activity, Known},
    structures::StructureKind,
    work::{reservation::ResKey, DesignationKind, Plan, Step},
    World,
};

pub(crate) fn discarded(w: &World, it: &Item, p: TilePos) -> bool {
    it.kind.is_food()
        && it.rot >= 0.6
        && w.communities
            .iter()
            .any(|c| c.midden == Some(p) || c.old_middens.contains(&p))
}

fn near_water(w: &World, p: TilePos, r: i32) -> bool {
    w.grid.water_near(p, r) || w.grid.water_near(p.offset(0, 0, 1), r)
}

fn safe(w: &World, home: TilePos, p: TilePos) -> bool {
    p.dist(home) >= 6
        && w.grid.in_bounds(p)
        && w.grid.walkable(p)
        && w.grid.surface(p.x, p.y) == p
        && !crate::building::roofed(w, p)
        && !w
            .structures
            .iter()
            .any(|s| s.pos == p || (s.kind == StructureKind::Hearth && s.pos.dist(p) < 6))
        && !near_water(w, p, 7)
}

fn destination(w: &World, a: &Agent, from: TilePos) -> Option<TilePos> {
    let c = w.communities.iter().find(|c| Some(c.id) == a.community)?;
    let nav = w.nav.as_ref()?;
    let usable = |p| nav.reach(from, p) && safe(w, c.home, p);
    if let Some(p) = c.midden.filter(|&p| usable(p)) {
        return Some(p);
    }
    // Search only a walk near home. If there is no dry reachable ground, pass.
    for r in 6i32..=24 {
        for y in -r..=r {
            for x in -r..=r {
                if x.abs().max(y.abs()) != r {
                    continue;
                }
                let p = c.home.offset(x, y, 0);
                if usable(p) {
                    return Some(p);
                }
            }
        }
    }
    None
}

pub(crate) fn offer(w: &World, a: &Agent) -> Option<(ItemId, TilePos, TilePos)> {
    if a.current_dispositions()?.order < 0.5 {
        return None;
    }
    let nav = w.nav.as_ref()?;
    let sight = super::perceive::sight_radius(w, a, w.meta.tick);
    let (at, id) = w
        .items
        .iter()
        .filter(|it| {
            it.rot >= 0.6 && it.kind.is_food() && it.story.is_none() && it.kept_by.is_none()
        })
        .filter_map(|it| {
            let ItemPlace::Ground(p) = it.place else {
                return None;
            };
            if p.z != a.pos.z
                || a.pos.dist(p) > sight
                || !a
                    .knowledge
                    .map
                    .get(&Known::Item(it.id))
                    .is_some_and(|b| b.pos == p && b.confidence > 0.)
                || !crate::mind::perception::line_of_sight(&w.grid, a.pos, p)
                || !nav.reach(a.pos, p)
                || !w.reservations.is_free_for(ResKey::Item(it.id), a.id)
                || !crate::work::planner::pickup_possible(w, a, p)
            {
                return None;
            }
            let store = w.structures.iter().any(|s| {
                s.kind == StructureKind::Stockpile
                    && s.progress >= 1.
                    && s.pos == p
                    && a.knowledge.map.contains_key(&Known::Structure(s.id))
            });
            (store || near_water(w, p, 2)).then_some((p, it.id))
        })
        .min_by_key(|(p, id)| (a.pos.dist(*p), *id))?;
    let to = destination(w, a, at)?;
    w.reservations
        .is_free_for(ResKey::Tile(to), a.id)
        .then_some((id, at, to))
}

pub(crate) fn begin(w: &mut World, i: usize, id: ItemId, at: TilePos, to: TilePos) -> Activity {
    let a = &w.agents[i];
    let who = a.id;
    let Some(it) = w
        .items
        .iter()
        .find(|it| it.id == id && it.place == ItemPlace::Ground(at))
    else {
        return Activity::Idle;
    };
    let count = it.count.min(a.load(it.kind));
    let mut d = super::settlement::make(w, DesignationKind::Haul, at, 5);
    let keys = [
        ResKey::Item(id),
        ResKey::Tile(to),
        ResKey::Designation(d.id),
    ];
    if count == 0
        || !w
            .reservations
            .acquire_all(who, &keys, w.meta.tick + 2 * crate::time::TICKS_PER_HOUR)
    {
        return Activity::Idle;
    }
    d.owner = Some(who);
    d.community = w.agents[i].community;
    let plan = Plan {
        designation: d.id,
        steps: vec![
            Step::GoTo {
                to: at,
                adjacent: false,
            },
            Step::PickUp { item: id, count },
            Step::GoTo {
                to,
                adjacent: false,
            },
            Step::Discard { to },
        ],
        cursor: 0,
        label: "carry spoiled food to the midden".into(),
    };
    w.designations.push(d);
    Activity::Working { plan }
}

pub(crate) fn carrying(w: &World, d: &crate::work::Designation) -> bool {
    let Some(id) = d.owner else { return false };
    w.agents.iter().any(|a| {
        a.id == id
            && a.alive
            && matches!(&a.activity, Activity::Working{plan}
            if plan.designation==d.id && matches!(plan.steps.last(),Some(Step::Discard{..})))
    })
}

fn load(w: &World, i: usize) -> Option<usize> {
    let a = &w.agents[i];
    let Activity::Working { plan } = &a.activity else {
        return None;
    };
    if !matches!(plan.steps.last(), Some(Step::Discard { .. })) {
        return None;
    }
    let item = plan.steps[..plan.cursor.min(plan.steps.len())]
        .iter()
        .rev()
        .find_map(|s| match s {
            Step::PickUp { item, .. } => Some(item),
            _ => None,
        })?;
    w.items
        .iter()
        .position(|it| it.id == *item && it.place == ItemPlace::Carried(a.id))
}

pub(crate) fn deliver(w: &mut World, i: usize, to: TilePos) -> bool {
    let Some(ix) = load(w, i) else { return false };
    let a = &w.agents[i];
    let Some(ci) = w.communities.iter().position(|c| Some(c.id) == a.community) else {
        return false;
    };
    if a.pos != to
        || !safe(w, w.communities[ci].home, to)
        || w.items[ix].rot < 0.6
        || w.reservations.holder(ResKey::Tile(to)) != Some(a.id)
    {
        return false;
    }
    // A midden that moves leaves what was discarded at the old site discarded (#1706).
    if let Some(old) = w.communities[ci].midden.filter(|&old| old != to) {
        if !w.communities[ci].old_middens.contains(&old) {
            w.communities[ci].old_middens.push(old);
        }
    }
    w.communities[ci].midden = Some(to);
    w.items[ix].place = ItemPlace::Ground(to);
    let it = &w.items[ix];
    w.agents[i]
        .knowledge
        .note(Known::Item(it.id), to, w.meta.tick, it.kind as u16);
    true
}
pub(crate) fn interrupt(w: &mut World, i: usize) {
    let Activity::Working { plan } = &w.agents[i].activity else {
        return;
    };
    if !matches!(plan.steps.last(), Some(Step::Discard { .. })) {
        return;
    }
    if let Some(d) = w.designations.iter_mut().find(|d| d.id == plan.designation) {
        d.done = true;
    }
    if let Some(ix) = load(w, i) {
        w.items[ix].place = ItemPlace::Ground(w.agents[i].pos);
    }
}
