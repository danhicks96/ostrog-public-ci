//! Execute work plans step by step, and apply the effects of finished designations.

use crate::events::{EventKind, Severity};
use crate::ids::AgentId;
use rand::Rng;

use crate::items::{ItemKind, ItemPlace};
use crate::mind::{Activity, MemKind, Skill, Subject};
use crate::plants::{Plant, PlantKind};
use crate::structures::{Structure, StructureKind};
use crate::work::{DesignationId, DesignationKind, ResKey, Step};
use crate::world::{Material, Shape, Tile, TileFlags};
use crate::world_state::World;

pub const LEASE_SWEEP: u64 = 60;

/// A stack kept by a household (OST-378) that is no longer on the ground in that house, by
/// any way other than a haul's pick-up (eaten from, given, taken up, pushed aside), is
/// nobody's again.
fn forget_moved_keepers(w: &mut World) {
    let moved: Vec<usize> = (0..w.items.len())
        .filter(|&k| match (w.items[k].kept_by, w.items[k].place) {
            (Some(crate::items::Keeper::House(c, h)), ItemPlace::Ground(p)) => {
                crate::houses::chest_house_at(w, p) != Some((c, h))
            }
            (Some(crate::items::Keeper::House(..)), _) => true,
            _ => false,
        })
        .collect();
    for k in moved {
        w.items[k].kept_by = None;
    }
}

/// Within one tile horizontally and one level vertically.
fn near3(a: crate::ids::TilePos, b: crate::ids::TilePos) -> bool {
    (a.x - b.x).abs() <= 1 && (a.y - b.y).abs() <= 1 && (a.z - b.z).abs() <= 1
}

/// Sweep expired leases (every 60 ticks), and the leases of anyone no longer at work.
pub fn sweep(w: &mut World) {
    if w.meta.tick.is_multiple_of(LEASE_SWEEP) {
        forget_moved_keepers(w);
        let now = w.meta.tick;
        w.reservations.sweep(now);
        // Leases are taken only to start a work plan (decide.rs) and belong to whoever is at
        // that work. Many things take someone off it without the work's own finish or abort:
        // a rite, an observance, a threat, a fey mood. Their leases were kept until they ran
        // out, two game hours for a cook, so in a hungry valley the hearth was always held by
        // someone not cooking and nobody cooked a meal all day (#743, FIXLOG 2026-11-12).
        let working: std::collections::BTreeSet<crate::ids::AgentId> = w
            .agents
            .iter()
            .filter(|a| a.alive && matches!(a.activity, Activity::Working { .. }))
            .map(|a| a.id)
            .collect();
        // One at a meal keeps the seat they took for it (OST-312), and only that.
        let eating: std::collections::BTreeSet<crate::ids::AgentId> = w
            .agents
            .iter()
            .filter(|a| a.alive && crate::systems::act::at_a_meal(&a.activity))
            .map(|a| a.id)
            .collect();
        for who in w.reservations.holders() {
            if working.contains(&who) {
                continue;
            }
            if eating.contains(&who) {
                let drop: Vec<_> = w
                    .reservations
                    .held_by(who)
                    .into_iter()
                    .filter(|k| !crate::systems::act::is_seat_key(w, *k))
                    .collect();
                for k in drop {
                    w.reservations.release(who, k);
                    w.reservations.expired_total += 1;
                }
            } else {
                w.reservations.revoke_all(who);
            }
        }
    }
}

/// A moving patient may be followed to a current sighting, or to a
/// remembered location. Neither observation substitutes for physical contact.
fn beside_patient(w: &World, i: usize, patient: AgentId) -> Option<crate::ids::TilePos> {
    let here = w.agents[i].pos;
    let other = w.agents.iter().find(|p| p.id == patient && p.alive)?;
    (here.dist(other.pos) <= 1 && crate::mind::perception::line_of_sight(&w.grid, here, other.pos))
        .then_some(other.pos)
}

/// Whether the one an order was posted for no longer wants it: a limb no longer rotten (#407),
/// or a curse no longer on them (#413).
fn no_longer_needed(kind: &DesignationKind, p: &crate::agents::Agent) -> bool {
    match kind {
        DesignationKind::Unbind(_) => !crate::conditions::cursed(p),
        _ => crate::systems::health::rotten_limb(p).is_none(),
    }
}

/// Still enough for a limb to be taken at their side (#407): asleep, lying hurt (#198), or
/// standing or sitting still rather than walking.
fn patient_still(p: &crate::agents::Agent) -> bool {
    p.activity.is_asleep()
        || matches!(p.activity, Activity::Down { .. })
        || (!p.is_moving() && p.path.is_empty())
}

/// Where a walking patient lies down: their own bed, if it still stands finished.
fn bedside(w: &World, patient: usize) -> Option<crate::ids::TilePos> {
    let bed = w.agents[patient].last_bed?;
    w.structures
        .iter()
        .find(|s| s.id == bed && s.kind.is_sleeping_place() && s.progress >= 1.0)
        .map(|s| s.pos)
}

fn holds_fetch(w: &World, who: AgentId, did: DesignationId) -> bool {
    w.reservations
        .leases
        .get(&ResKey::Designation(did))
        .is_some_and(|lease| lease.holder == who && lease.expires > w.meta.tick)
}

/// Reweighing the very order already being carried out is a continuation.
/// In particular, the source need no longer have water after the draw.
pub(super) fn continues_fetch(w: &World, i: usize, did: DesignationId) -> bool {
    let a = &w.agents[i];
    matches!(&a.activity,Activity::Working{plan} if plan.designation==did
        && plan.steps.iter().any(|s|matches!(s,Step::Fill{..})))
        && holds_fetch(w, a.id, did)
        && w.designations
            .iter()
            .any(|d| d.id == did && !d.done && d.kind == DesignationKind::FetchWater)
}

/// Run one tick of the plan for agent `i`. Returns true if the activity ended.
pub fn run(w: &mut World, i: usize) -> bool {
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let Activity::Working { plan } = &w.agents[i].activity else {
        return false;
    };
    let did = plan.designation;
    // Designation vanished or finished by someone else?
    let Some(dix) = w.designations.iter().position(|d| d.id == did && !d.done) else {
        return abort(w, i, "work order gone");
    };
    // Do not renew a stale claim, debit a source or pour for an order
    // someone else now holds. Losing a lease is not an order failure.
    if w.designations[dix].kind == DesignationKind::FetchWater && !holds_fetch(w, who, did) {
        interrupt_cargo(w, i);
        crate::intent::failed(w, i, crate::intent::Outcome::Superseded);
        crate::debuglog::work(w, i, did, "failed", "lost the water order");
        return finish(w, i);
    }
    // Whoever is at a work holds its leases while they are at it, not only from one step to
    // the next (#389, QA 2026-10-26: a carving is three hours of work and the lease renewed
    // at its start lasts two, so a second carver took the order and lost it to the first).
    if tick.is_multiple_of(LEASE_SWEEP) {
        w.reservations.renew(who, tick + 20 * 60 * 2);
    }
    let Some(step) = plan.current().cloned() else {
        if let DesignationKind::FuelLamp(id) = w.designations[dix].kind {
            let at = w.designations[dix].pos;
            let here = w.agents[i].pos;
            if !near3(here, at)
                || here.z != at.z
                || w.reservations.holder(crate::work::ResKey::Designation(did)) != Some(who)
                || !super::fuel::light_loaded(w, id, at)
            {
                return finish_failure(w, i, "the lamp cannot be lit");
            }
            w.designations[dix].done = true;
            crate::intent::complete(w, i);
            return finish(w, i);
        }
        // A delivery to a construction site only advances the order. A
        // stockpile haul, by contrast, has no further work step.
        if w.designations[dix].kind == DesignationKind::Haul {
            crate::intent::complete(w, i);
        }
        return finish(w, i);
    };
    // A minute at a work order counts toward its kind of work (duties.rs, #454).
    if tick.is_multiple_of(crate::time::TICKS_PER_MINUTE) {
        let kind = w.designations[dix].kind;
        if !matches!(kind, DesignationKind::TakeUp(_)) {
            crate::duties::worked(w, i, kind);
        }
    }
    match step {
        Step::GoTo { to, adjacent: _ } => {
            // Hunting: the prey moves, so keep walking toward where it is now. Taming too: the
            // order stands where the beast was when it was given, and a tamer who walked there
            // found it gone and failed as "not at the site" (#553, FIXLOG 2026-11-01: 1,162 times
            // in 200 days on seed 1, one goat's order).
            if let DesignationKind::Hunt(prey) | DesignationKind::Tame(prey) =
                w.designations[dix].kind
            {
                let tame = matches!(w.designations[dix].kind, DesignationKind::Tame(_));
                let seen = if w.policy.version >= 4 {
                    crate::work::planner::sighting(w, &w.agents[i], prey)
                } else {
                    w.agents
                        .iter()
                        .find(|o| o.id == prey && o.alive)
                        .map(|o| o.pos)
                };
                let Some(p) = seen else {
                    return abort(w, i, "the prey is gone");
                };
                let me = w.agents[i].pos;
                if near3(me, p) {
                    advance(w, i);
                    return false;
                }
                if w.agents[i].activity_ticks > 20 * 40 {
                    let why = if tame {
                        "the beast wandered off"
                    } else {
                        "the prey got away"
                    };
                    return abort(w, i, why);
                }
                if (p.dist(to) > 2
                    || (w.policy.version >= 4 && w.agents[i].path.is_empty() && p != to))
                    && w.agents[i].path.len().is_multiple_of(8)
                {
                    w.designations[dix].pos = p;
                    if let Activity::Working { plan } = &mut w.agents[i].activity {
                        if let Some(Step::GoTo { to, .. }) = plan.steps.get_mut(plan.cursor) {
                            *to = p;
                        }
                    }
                    if !w.path_agent_to(i, p) {
                        return abort(w, i, "cannot reach the prey");
                    }
                    return false;
                }
            }
            if let DesignationKind::TakeLimb(patient) | DesignationKind::Unbind(patient) =
                w.designations[dix].kind
            {
                let Some(p) = w.agents.iter().find(|o| o.id == patient && o.alive) else {
                    w.designations[dix].done = true;
                    return abort(w, i, "the site or need has changed");
                };
                if no_longer_needed(&w.designations[dix].kind, p) {
                    w.designations[dix].done = true;
                    return finish(w, i);
                }
                let ppos = p.pos;
                if near3(w.agents[i].pos, ppos) {
                    w.agents[i].path.clear();
                    w.designations[dix].pos = ppos;
                    advance(w, i);
                    return false;
                }
            }
            let a = &w.agents[i];
            if a.pos == to {
                if let DesignationKind::TakeUp(id) = w.designations[dix].kind {
                    // Arrival, not the morning request, is the point of exchange.
                    // Changing clothes gives no job training or production credit.
                    w.designations[dix].done = true;
                    if w.designations[dix].owner != Some(who)
                        || w.designations[dix].pos != to
                        || w.reservations.holder(crate::work::ResKey::Item(id)) != Some(who)
                        || !super::life::change_clothes(w, i, id)
                    {
                        return abort(w, i, "the site or need has changed");
                    }
                    crate::intent::complete(w, i);
                    return finish(w, i);
                }
                advance(w, i);
            } else if a.path_blocked {
                return abort(w, i, "path blocked");
            } else if a.path.is_empty() && !a.is_moving() {
                // Not yet routed, or arrived somewhere else.
                if near3(a.pos, to) && !w.grid.walkable(to) {
                    if matches!(w.designations[dix].kind, DesignationKind::TakeUp(_)) {
                        return abort(w, i, "path blocked");
                    }
                    advance(w, i);
                } else if !w.path_agent_to(i, to) {
                    if std::env::var("HF_TRACE_REACH").is_ok() {
                        let from = w.agents[i].pos;
                        let big = {
                            let mut scratch = crate::nav::AStarScratch::new(&w.grid);
                            match crate::nav::find_path(&w.grid, &mut scratch, from, to, 400_000) {
                                crate::nav::PathResult::Found(p) => {
                                    format!("found len {}", p.len())
                                }
                                crate::nav::PathResult::Unreachable => "unreachable".into(),
                                crate::nav::PathResult::Budget => "budget".into(),
                            }
                        };
                        let back = {
                            let mut scratch = crate::nav::AStarScratch::new(&w.grid);
                            match crate::nav::find_path(&w.grid, &mut scratch, to, from, 400_000) {
                                crate::nav::PathResult::Found(p) => {
                                    let steps: Vec<String> = p
                                        .iter()
                                        .filter(|q| {
                                            q.z != to.z
                                                || p.iter().any(|r| {
                                                    r.z != q.z
                                                        && (r.x - q.x).abs() <= 1
                                                        && (r.y - q.y).abs() <= 1
                                                })
                                        })
                                        .map(|q| {
                                            format!(
                                                "({},{},{}:{:?})",
                                                q.x,
                                                q.y,
                                                q.z,
                                                w.grid.get(*q).shape
                                            )
                                        })
                                        .collect();
                                    format!("found len {} via {}", p.len(), steps.join(" "))
                                }
                                crate::nav::PathResult::Unreachable => "unreachable".into(),
                                crate::nav::PathResult::Budget => "budget".into(),
                            }
                        };
                        let col: Vec<String> = (1..=3)
                            .map(|z| {
                                let t = w.grid.get(crate::ids::TilePos::new(to.x, to.y, z));
                                format!("z{z}:{:?}", t.shape)
                            })
                            .collect();
                        eprintln!(
                            "  big-budget A*: {big}; reverse: {back}; column at goal {col:?}"
                        );
                        let a = &w.agents[i];
                        let reach = w.nav.as_ref().map(|n| n.reach(a.pos, to));
                        eprintln!(
                            "REACH-FAIL {} at {:?} -> {:?} walkable_from {} walkable_to {} reach {:?} plan {}",
                            a.name,
                            a.pos,
                            to,
                            w.grid.walkable(a.pos),
                            w.grid.walkable(to),
                            reach,
                            match &a.activity {
                                Activity::Working { plan } => plan.label.clone(),
                                _ => String::new(),
                            }
                        );
                    }
                    return abort(w, i, "cannot reach");
                }
            }
        }
        Step::PickUp { item, count } => {
            let here = w.agents[i].pos;
            let Some(ix) = w.items.iter().position(|it| it.id == item) else {
                w.agents[i]
                    .knowledge
                    .forget(crate::mind::knowledge::Known::Item(item));
                return abort(w, i, "item gone");
            };
            match w.items[ix].place {
                ItemPlace::Ground(p) if near3(p, here) => {}
                _ => {
                    w.agents[i]
                        .knowledge
                        .doubt(crate::mind::knowledge::Known::Item(item));
                    return abort(w, i, "item moved");
                }
            }
            let take = count.min(w.items[ix].count);
            if matches!(
                w.designations[dix].kind,
                DesignationKind::Cook | DesignationKind::Craft(crate::work::recipes::ALE)
            ) {
                let it = &w.items[ix];
                if let ItemPlace::Ground(at) = it.place {
                    if super::plants::spare_seed(w, at, it.id, it.kind, it.material, Some(who))
                        < take
                    {
                        return finish_failure(w, i, "the field needs the remaining seed");
                    }
                }
            }
            if take == w.items[ix].count {
                w.items[ix].place = ItemPlace::Carried(who);
                // Taken out of the house it was stowed in, it is no longer kept (OST-378).
                w.items[ix].kept_by = None;
            } else {
                w.items[ix].count -= take;
                let kind = w.items[ix].kind;
                let q = w.items[ix].quality;
                let material = w.items[ix].material;
                let rot = w.items[ix].rot;
                let nid = w.alloc_item_id();
                w.items.push(crate::items::Item {
                    id: nid,
                    kind,
                    count: take,
                    place: ItemPlace::Carried(who),
                    quality: q,
                    material,
                    story: None,
                    rot,
                    flood_ticks: w.items[ix].flood_ticks,
                    kept_by: None,
                });
                // The lease covered the source stack; the carried split is ours by possession.
                // OST-1547: the plan's PickUp step now names the carried split (same fields,
                // no save-schema change), so a later DropAt — even after a reload — drops
                // this lot and not another stack of the kind.
                if let Activity::Working { plan } = &mut w.agents[i].activity {
                    let cur = plan.cursor;
                    if let Some(Step::PickUp { item, .. }) = plan.steps.get_mut(cur) {
                        *item = nid;
                    }
                }
            }
            w.agents[i].practise(Skill::Hauling, 0.02, &mut w.skill_gains);
            advance(w, i);
        }
        Step::Fill { source, .. } => {
            // The vessel is filled where the water is (#1937): if it is no longer there, or the
            // household has nothing left to carry it in, nothing is taken and nothing is poured.
            let Some(cid) = w.designations[dix].community.or(w.agents[i].community) else {
                return abort(w, i, "no household to fetch for");
            };
            let got = crate::water::fill(w, i, source, cid);
            if got == 0 {
                return abort(w, i, "no water to fetch");
            }
            if let Activity::Working { plan } = &mut w.agents[i].activity {
                let cur = plan.cursor;
                if let Some(Step::Fill { drawn, .. }) = plan.steps.get_mut(cur) {
                    *drawn = got;
                }
            }
            advance(w, i);
        }
        Step::Discard { to } => {
            if !super::midden::deliver(w, i, to) {
                return abort(w, i, "cannot use the midden");
            }
            w.designations[dix].done = true;
            crate::intent::complete(w, i);
            return finish(w, i);
        }
        Step::DropAt { to, kind, for_site } => {
            let here = w.agents[i].pos;
            if !near3(here, to) {
                return abort(w, i, "not at the drop point");
            }
            // OST-1547: drop the lot this plan picked up, not whichever stack of the kind
            // happens to sit first in the inventory. A plan with no pickup step recorded (an
            // old save or a hand-built plan) may use its carried load only when that load is
            // unambiguous: one stack of the kind, and for a site one the order will take.
            let picked = match &w.agents[i].activity {
                Activity::Working { plan } => plan.steps[..plan.cursor.min(plan.steps.len())]
                    .iter()
                    .rev()
                    .find_map(|s| match s {
                        Step::PickUp { item, .. } => Some(*item),
                        _ => None,
                    }),
                _ => None,
            };
            let carried: Vec<usize> = (0..w.items.len())
                .filter(|&ix| {
                    w.items[ix].place == ItemPlace::Carried(who) && w.items[ix].kind == kind
                })
                .collect();
            let ix = if let Some(id) = picked {
                // The plan names its lot (a whole stack or a split); if it is gone or has
                // left the hand, never substitute unrelated cargo of the same kind.
                match carried.iter().copied().find(|&ix| w.items[ix].id == id) {
                    Some(ix) => ix,
                    None => return abort(w, i, "the picked-up load is gone"),
                }
            } else {
                let mut choices = carried.clone();
                if let Some(site) = for_site {
                    if let Some(d) = w.designations.iter().find(|d| d.id == site && !d.done) {
                        choices.retain(|&ix| {
                            let m = w.items[ix].material;
                            d.requirements
                                .iter()
                                .any(|r| r.kind == kind && r.accepts(m) && r.delivered < r.needed)
                        });
                    }
                }
                match choices.as_slice() {
                    [one] => *one,
                    [] if carried.is_empty() => return abort(w, i, "nothing carried"),
                    [] => return abort(w, i, "no carried load will do"),
                    _ => return abort(w, i, "cannot tell which carried load to drop"),
                }
            };
            match for_site {
                Some(site) => {
                    let n = w.items[ix].count;
                    let Some(dx) = w.designations.iter().position(|d| d.id == site && !d.done)
                    else {
                        // Site gone: put it down here.
                        w.items[ix].place = ItemPlace::Ground(here);
                        return abort(w, i, "site gone");
                    };
                    if let DesignationKind::FuelHearth(id) | DesignationKind::FuelLamp(id) =
                        w.designations[dx].kind
                    {
                        if dx != dix
                            || here.z != to.z
                            || w.designations[dx].pos != to
                            || picked != Some(w.items[ix].id)
                            || w.reservations
                                .holder(crate::work::ResKey::Designation(site))
                                != Some(who)
                            || !match w.designations[dx].kind {
                                DesignationKind::FuelLamp(_) => {
                                    super::fuel::load_lamp(w, id, to, ix)
                                }
                                _ => super::fuel::feed(w, id, to, ix),
                            }
                        {
                            w.items[ix].place = ItemPlace::Ground(here);
                            return finish_failure(w, i, "the fire cannot take this fuel");
                        }
                        w.designations[dx].done = true;
                        crate::intent::complete(w, i);
                        return finish(w, i);
                    }
                    if w.designations[dx].kind
                        == DesignationKind::Craft(crate::work::recipes::SPLIT_FIREWOOD)
                        && (here.z != to.z
                            || w.designations[dx].pos != to
                            || crate::work::planner::splitting_bench(w, to).is_none())
                    {
                        w.items[ix].place = ItemPlace::Ground(here);
                        return finish_failure(w, i, "no workbench for splitting wood");
                    }
                    let mut delivered = 0;
                    let material = w.items[ix].material;
                    let quality = w.items[ix].quality;
                    // #274: the first stone brought to an order sets how long working it takes.
                    let first_stone = w.designations[dx]
                        .requirements
                        .first()
                        .is_some_and(|r| r.kind == kind && r.delivered == 0);
                    if let Some(r) = w.designations[dx]
                        .requirements
                        .iter_mut()
                        .find(|r| r.kind == kind && r.accepts(material) && r.delivered < r.needed)
                    {
                        delivered = n.min(r.needed - r.delivered);
                        r.deliver(material, delivered, quality);
                    }
                    if delivered == 0 {
                        // OST-1547: the site took none of this lot: no delivery progress, no
                        // haul-success record, no porter credit. Set the rejected lot down so it
                        // can be reused or put away later; unrelated cargo stays in hand. The
                        // failure itself completes as usual (intent, work log, designation
                        // setback, reservation release) via `finish_failure`.
                        w.items[ix].place = ItemPlace::Ground(here);
                        return finish_failure(w, i, "the site takes none of this load");
                    }
                    crate::vocation::credit(w, i, crate::vocation::Trade::Porter);
                    if w.policy.intentions {
                        if let Some(t) = &mut w.agents[i].intent.active {
                            t.last_progress = tick;
                            t.failures = 0;
                            t.obstacle = None;
                        }
                    }
                    if first_stone {
                        crate::tiers::worked(w, dx, material);
                    }
                    // Delivered units are consumed into the site (the build will create the structure).
                    let id = w.items[ix].id;
                    w.consume_item(id, delivered, "delivered");
                    if let Some(ix2) = w.items.iter().position(|it| it.id == id) {
                        w.items[ix2].place = ItemPlace::Ground(here);
                    }
                    let site_pos = w.designations[dx].pos;
                    w.events.push(
                        tick,
                        Some(site_pos),
                        Severity::Trace,
                        EventKind::Hauled {
                            agent: who,
                            item: id,
                            to: site_pos,
                        },
                    );
                }
                None => {
                    // A personal trip needs the original order, marker and lot.
                    // A different station lease for the same person is not enough.
                    // Older trips stop with the food in hand and can try again.
                    let personal = w.designations[dix].kind == DesignationKind::Haul
                        && w.designations[dix].owner == Some(who);
                    let sent = w.reservations.holder(ResKey::Tile(to)) == Some(who);
                    if personal {
                        if here != to || !w.grid.walkable(to) {
                            return finish_failure(w, i, "path blocked");
                        }
                        let held = |key| {
                            w.reservations
                                .leases
                                .get(&key)
                                .is_some_and(|lease| lease.holder == who && lease.expires > tick)
                        };
                        let lot = w.items[ix].id;
                        if !held(ResKey::Tile(to))
                            || !held(ResKey::Designation(did))
                            || !w.structures.iter().any(|s| {
                                s.kind == StructureKind::Stockpile
                                    && s.pos == to
                                    && s.progress >= 1.0
                                    && held(ResKey::Delivery(did, s.id, lot))
                                    && held(ResKey::Station(s.id))
                            })
                        {
                            return finish_failure(w, i, "lost the reserved store");
                        }
                    }
                    // Recheck the physical destination on arrival (#1917).
                    // General leased hauls still set a rejected lot down on
                    // dry ground. Unreserved general plans keep their old rule.
                    let storied = w.items[ix].story.is_some();
                    if sent && !crate::work::planner::stockpile_takes(w, to, kind, storied) {
                        if !personal {
                            let spot = if w.grid.get(to).is_water() {
                                dry_spot(w, w.agents[i].pos)
                            } else {
                                to
                            };
                            put_down(w, ix, spot);
                        }
                        return finish_failure(w, i, "the stockpile can no longer take this load");
                    }
                    // Set down in a house where the household's chest stands, it is stowed
                    // there and is the household's (OST-378); anywhere else, nobody's.
                    w.items[ix].kept_by = crate::houses::chest_house_at(w, to)
                        .map(|(c, k)| crate::items::Keeper::House(c, k));
                    // Into a same-kind stack on the tile, else beside it (`put_down`).
                    let id = w.items[ix].id;
                    put_down(w, ix, to);
                    crate::vocation::credit(w, i, crate::vocation::Trade::Porter);
                    w.events.push(
                        tick,
                        Some(to),
                        Severity::Minor,
                        EventKind::Hauled {
                            agent: who,
                            item: id,
                            to,
                        },
                    );
                    w.agents[i].knowledge.note(
                        crate::mind::knowledge::Known::Item(id),
                        to,
                        tick,
                        kind as u16,
                    );
                    if personal {
                        // The food and its private trip end together. A general
                        // haul may still have work waiting at its source.
                        w.designations[dix].done = true;
                        crate::intent::complete(w, i);
                        return finish(w, i);
                    }
                }
            }
            advance(w, i);
        }
        Step::Work {
            designation,
            station,
        } => {
            let here = w.agents[i].pos;
            if let DesignationKind::Tend(patient) = w.designations[dix].kind {
                if let Some(at) = beside_patient(w, i, patient) {
                    w.agents[i].path.clear();
                    w.designations[dix].pos = at;
                } else {
                    // Keep the Work cursor and partial progress. Going back to
                    // the start of the plan would collect the medicine twice.
                    let target = crate::work::planner::sighting(w, &w.agents[i], patient);
                    if let Some(at) = target {
                        let healer = &w.agents[i];
                        if healer.activity_ticks < crate::time::TICKS_PER_HOUR as u32
                            && !healer.path_blocked
                            && w.agents.iter().any(|a| a.id == patient && a.alive)
                        {
                            if healer.is_moving()
                                || (!healer.path.is_empty() && w.designations[dix].pos == at)
                            {
                                return false;
                            }
                            w.designations[dix].pos = at;
                            if w.path_agent_to(i, at) {
                                return false;
                            }
                        }
                    }
                    // This personal order must not prevent somebody else
                    // from responding to the next sighting.
                    w.designations[dix].done = true;
                    return abort(w, i, "the site or need has changed");
                }
            }
            if let DesignationKind::TakeLimb(patient) | DesignationKind::Unbind(patient) =
                w.designations[dix].kind
            {
                // Never cut a corpse or someone carried off (#407): close the order and let
                // `abort` hand back every lease.
                let Some(pidx) = w.agents.iter().position(|o| o.id == patient && o.alive) else {
                    w.designations[dix].done = true;
                    return abort(w, i, "the site or need has changed");
                };
                if no_longer_needed(&w.designations[dix].kind, &w.agents[pidx]) {
                    w.designations[dix].done = true;
                    return finish(w, i);
                }
                if beside_patient(w, i, patient).is_some() && patient_still(&w.agents[pidx]) {
                    let at = w.agents[pidx].pos;
                    w.agents[i].path.clear();
                    w.designations[dix].pos = at;
                } else {
                    // Keep the Work cursor and partial progress. Wait at the bedside for a
                    // walking patient rather than chasing them, and never drop the cut after
                    // an hour: a long walk or a patient who wakes to eat still gets the cut.
                    let target = if patient_still(&w.agents[pidx]) {
                        Some(w.agents[pidx].pos)
                    } else {
                        bedside(w, pidx).or(Some(w.designations[dix].pos))
                    };
                    if let Some(at) = target {
                        if here.dist(at) > 1
                            && w.agents[i].path.is_empty()
                            && !w.agents[i].path_blocked
                        {
                            if let Some(stand) = crate::work::planner::stand_tile(w, here, at) {
                                w.designations[dix].pos = w.agents[pidx].pos;
                                if w.path_agent_to(i, stand) {
                                    return false;
                                }
                            }
                            w.designations[dix].done = true;
                            return abort(w, i, "cannot reach");
                        }
                    }
                    w.agents[i].path.clear();
                    return false;
                }
            }
            if let DesignationKind::Hunt(prey) | DesignationKind::Tame(prey) =
                w.designations[dix].kind
            {
                let seen = if w.policy.version >= 4 {
                    crate::work::planner::sighting(w, &w.agents[i], prey)
                } else {
                    w.agents
                        .iter()
                        .find(|o| o.id == prey && o.alive)
                        .map(|o| o.pos)
                };
                let Some(p) = seen else {
                    return abort(w, i, "the prey is gone");
                };
                if !near3(here, p) {
                    // It moved off: back to the chase.
                    if let Activity::Working { plan } = &mut w.agents[i].activity {
                        plan.cursor = 0;
                    }
                    return false;
                }
            }
            let dpos = w.designations[dix].pos;
            if !matches!(
                w.designations[dix].kind,
                DesignationKind::Hunt(_) | DesignationKind::Tame(_)
            ) && !near3(here, dpos)
            {
                return abort(w, i, "not at the site");
            }
            if let DesignationKind::MendTool(id) = w.designations[dix].kind {
                let a = &w.agents[i];
                if here.z != dpos.z
                    || w.designations[dix].owner != Some(who)
                    || !crate::legend::can_mend(w, a, id)
                    || crate::work::planner::repair_bench(w, a, dpos) != station
                    || station
                        .is_none_or(|sid| w.reservations.holder(ResKey::Station(sid)) != Some(who))
                    || w.reservations.holder(ResKey::Item(id)) != Some(who)
                {
                    w.designations[dix].done = true;
                    return finish_failure(w, i, "the tool or workbench is unavailable");
                }
            }
            if w.designations[dix].kind
                == DesignationKind::Craft(crate::work::recipes::SPLIT_FIREWOOD)
                && (here.z != dpos.z
                    || station != crate::work::planner::splitting_bench(w, dpos)
                    || station.is_none_or(|id| {
                        w.reservations.holder(crate::work::ResKey::Station(id)) != Some(who)
                    }))
            {
                return finish_failure(w, i, "no workbench for splitting wood");
            }

            if w.designations[dix].kind == DesignationKind::Uproot {
                if uproot_target(w, &w.designations[dix]).is_none() {
                    w.designations[dix].done = true;
                    return abort(w, i, "the patch no longer needs clearing");
                }
                if here.z != dpos.z || w.reservations.holder(ResKey::Plant(dpos)) != Some(who) {
                    return abort(w, i, "the patch is no longer available");
                }
            }
            if w.designations[dix].kind == DesignationKind::Sow
                && (here.z != dpos.z
                    || w.plants.iter().any(|p| p.alive && p.pos == dpos)
                    || !crate::plants::sowable(w, dpos)
                    || w.reservations.holder(crate::work::ResKey::Plant(dpos)) != Some(who)
                    || carried_seed(w, i, dpos).is_none())
            {
                return abort(w, i, "the field or seed has changed");
            }
            // A harvest with nothing ripe to cut, earth to dig where the ground is no longer
            // clay or sand, or a mend of a thing that is gone is not done (#1940): the work
            // makes no progress and earns nothing, and the order is spent, so what was
            // delivered to it is given back when it is swept.
            if let Some(why) = crate::work::planner::target_gone(w, &w.designations[dix]) {
                w.designations[dix].done = true;
                return abort(w, i, why);
            }
            // A site that no longer takes the build (a roof its wall no longer holds, water over
            // the tile, something standing there) makes no progress, and nothing is built
            // (#1935). A structure order is spent, so what was delivered is given back when it is
            // swept; a wall, door or roof order waits on the board.
            if let Some(why) = crate::work::planner::site_fault(w, &w.designations[dix]) {
                if matches!(
                    w.designations[dix].kind,
                    DesignationKind::BuildStructure(..)
                ) {
                    w.designations[dix].done = true;
                }
                return abort(w, i, why);
            }
            // At the site, before any progress, practice or completion on this tick.
            // A new fire in the same place does not inherit the old station lease.
            if w.designations[dix].kind == DesignationKind::Cook {
                match crate::work::planner::cooking_hearth(w, dpos) {
                    Err(reason) => return abort(w, i, reason),
                    Ok(id) if station != Some(id) => return abort(w, i, "the hearth has changed"),
                    _ => {}
                }
                if carried_ingredient(w, i).is_none() {
                    return abort(w, i, "the ingredient is gone");
                }
            }
            // A station ruined or flooded since the order was planned does not finish it (#1682).
            // Splitting has its own check above, and a station that is gone altogether is checked below.
            if let Some(why) = crate::work::planner::workshop_fault(w, &w.designations[dix]) {
                return abort(w, i, &why);
            }
            // The station the plan was made for has burned or been pulled down since (#1645): the
            // work makes no progress and no output, and the order waits for a station to stand
            // there again. A smelter has its own check below.
            if let (DesignationKind::Craft(r), Some(id)) = (w.designations[dix].kind, station) {
                if crate::work::recipes::recipe(r).station != StructureKind::Smelter
                    && !w.structures.iter().any(|s| s.id == id)
                {
                    return abort(w, i, "the workstation is gone");
                }
            }
            if here.z != dpos.z
                && matches!(
                    w.designations[dix].kind,
                    DesignationKind::BeatOut | DesignationKind::Douse
                )
            {
                return abort(w, i, "not at the site");
            }
            // A second responder may have finished since the last sweep.
            // Discover it here, without spending effort or learning a false lesson.
            if super::hazards::fire_order_is_moot(&w.fires, &w.designations[dix]) {
                w.designations[dix].done = true;
                crate::debuglog::work(w, i, designation, "failed", "the fire is out");
                crate::intent::failed(w, i, crate::intent::Outcome::Superseded);
                return finish(w, i);
            }
            if !w.designations[dix].materials_complete() {
                return abort(w, i, "materials missing");
            }
            // A worker checking an old report may find only a stump. A
            // different plant on this tile is not a substitute for timber.
            if w.designations[dix].kind == DesignationKind::Chop {
                if here.z != dpos.z {
                    return abort(w, i, "not at the site");
                }
                if crate::plants::wood_source(w, dpos).is_none() {
                    w.designations[dix].done = true;
                    crate::debuglog::work(w, i, designation, "failed", "no wood source remains");
                    crate::intent::failed(w, i, crate::intent::Outcome::Superseded);
                    return finish(w, i);
                }
            }
            let skill = if w.meta.lives.is_some() {
                crate::vocation::trade(w.designations[dix].kind).skill()
            } else {
                skill_for(w.designations[dix].kind)
            };
            let kind_now = w.designations[dix].kind;
            // Tools: hard work goes faster with a good tool in hand, and wears it down.
            let tool_factor = if uses_tool(kind_now) {
                if w.agents[i].tool_quality <= 0.0 {
                    take_tool(w, i);
                }
                if w.agents[i].tool_quality > 0.0 && w.agents[i].tool.is_some() {
                    // A tool with a story wears on the item itself (legend.rs).
                    if crate::systems::work::wear_held(w, i) {
                        0.7 + 0.6 * w.agents[i].tool_quality
                    } else {
                        0.6
                    }
                } else if w.agents[i].tool_quality > 0.0 {
                    // A tool from before stories (an old save): worn on the person, as it was.
                    let a = &mut w.agents[i];
                    a.tool_wear -= 1.0 / 14_000.0;
                    if a.tool_wear <= 0.0 {
                        let q = a.tool_quality;
                        a.tool_quality = 0.0;
                        a.tool_wear = 0.0;
                        w.events.push(
                            tick,
                            Some(here),
                            Severity::Minor,
                            EventKind::ToolBroke {
                                agent: who,
                                tier: ItemKind::tier(q),
                                what: String::new(),
                                history: String::new(),
                            },
                        );
                        0.6
                    } else {
                        0.7 + 0.6 * a.tool_quality
                    }
                } else {
                    0.6
                }
            } else {
                1.0
            };
            // Accidents: a slip of the axe, a stone on the foot; rarer with a good tool.
            if uses_tool(kind_now) && tick.is_multiple_of(20) {
                let mut r = crate::rng::stream(
                    w.meta.seed,
                    &[crate::rng::purpose::AGENT_BIRTH, 0x4EA5, who.0 as u64, tick],
                );
                let chance = 0.00006 * (1.4 - w.agents[i].tool_quality).max(0.4);
                if crate::check::check(
                    w,
                    "work.run",
                    None,
                    &mut r,
                    crate::check::Mode::Float32(chance),
                )
                .passed
                {
                    let (part, wk, cause) = match kind_now {
                        DesignationKind::Chop => (
                            crate::body::Part::LEG_L,
                            crate::body::WoundKind::Cut,
                            "from a slipped axe",
                        ),
                        DesignationKind::Mine | DesignationKind::DigStairs => (
                            crate::body::Part::ARM_R,
                            crate::body::WoundKind::Bruise,
                            "from falling stone",
                        ),
                        _ => (
                            crate::body::Part::ARM_L,
                            crate::body::WoundKind::Cut,
                            "at the building site",
                        ),
                    };
                    crate::systems::health::wound(
                        w,
                        i,
                        part,
                        wk,
                        0.2 + r.gen::<f32>() * 0.3,
                        if wk == crate::body::WoundKind::Cut {
                            0.3
                        } else {
                            0.0
                        },
                        cause,
                        None,
                    );
                }
            }
            if let DesignationKind::Craft(r) = w.designations[dix].kind {
                if crate::work::recipes::recipe(r).station == StructureKind::Smelter
                    && (here.z != dpos.z
                        || !w.designations[dix].materials_complete()
                        || station.is_none_or(|id| {
                            w.reservations.holder(crate::work::ResKey::Station(id)) != Some(who)
                                || !super::fuel::smelt(w, id, dpos)
                        }))
                {
                    return finish_failure(w, i, "no smelter for this batch");
                }
            }
            // Heat slows everyone, in the heat where they work (#268: the heights run hotter).
            let heat = if w.temp_at(w.agents[i].pos) > 30.0 {
                0.8
            } else {
                1.0
            };
            // Below ground with no light to see by, the work goes slowly; and whoever is
            // working there means to set a lamp, their own undertaking (underground.rs).
            let dark = crate::underground::dark(w, here);
            if dark {
                want_light(w, i, here);
            }
            // #946: a miserable or stressed person's hands are not as sure as a contented
            // one's; a grieving or breaking-down person built exactly as fast as anyone.
            let body_factor = w.agents[i].body.work_factor()
                * heat
                * if dark { 0.6 } else { 1.0 }
                * crate::conditions::work_factor(w, i)
                * spirit(w.agents[i].mood, w.agents[i].stress);
            let speed = w.agents[i].skills.speed(skill)
                * tool_factor
                * body_factor
                * crate::systems::moods::inspired_factor(&w.agents[i], skill);
            let base = speed.max(0.2).ceil() as u32;
            let extra = crate::vocation::extra(w, i, kind_now, base);
            let done_now = {
                let d = &mut w.designations[dix];
                d.work_left = d.work_left.saturating_sub(base + extra);
                d.work_left == 0
            };
            w.agents[i].facing = crate::agents::Agent::facing_toward(here, dpos);
            if w.meta.tick.is_multiple_of(20) {
                if let Some(t) = &mut w.agents[i].intent.active {
                    t.last_progress = tick;
                }
                w.agents[i].practise(skill, 1.0 / 60.0, &mut w.skill_gains);
                w.agents[i].needs.hunger = (w.agents[i].needs.hunger - 0.004).max(0.0);
            }
            if done_now {
                if w.policy.projects
                    && crate::initiative::is_project(&w.designations[dix])
                    && !crate::initiative::still_useful(w, i, &w.designations[dix])
                {
                    let cancelled = w.designations.remove(dix);
                    w.give_back(vec![cancelled]);
                    return abort(w, i, "the site or need has changed");
                }
                if apply_effect(w, i, designation, station) {
                    crate::debuglog::work(w, i, designation, "completed", "effect applied");
                    if kind_now != DesignationKind::Haul {
                        crate::vocation::credit(w, i, crate::vocation::trade(kind_now));
                    }
                    crate::experience::worked(w, i, dpos);
                    crate::experience::practiced(w, i, dpos, skill);
                    crate::intent::complete(w, i);
                } else {
                    crate::debuglog::work(w, i, designation, "failed", "effect rejected");
                    // No product, or the site became unsafe. Finishing the
                    // attempt is not evidence of a successful approach.
                    crate::intent::failed(w, i, crate::intent::Outcome::Different);
                    if matches!(
                        kind_now,
                        DesignationKind::BeatOut
                            | DesignationKind::Douse
                            | DesignationKind::FetchWater
                    ) {
                        // An unsuccessful attempt earns no memory of
                        // successful work at this place.
                        return finish(w, i);
                    }
                }
                let label = match &w.agents[i].activity {
                    Activity::Working { plan } => plan.label.clone(),
                    _ => String::new(),
                };
                let big = label.starts_with("building") || label.starts_with("digging");
                w.agents[i].remember(
                    tick,
                    MemKind::Work,
                    Subject::Place(dpos),
                    if big { 0.5 } else { 0.25 },
                    if big { 0.5 } else { 0.2 },
                    None,
                );
                // Working alongside someone builds familiarity.
                let near: Vec<AgentId> = w
                    .agents
                    .iter()
                    .filter(|o| {
                        o.id != who
                            && o.alive
                            && o.pos.dist(here) <= 3
                            && matches!(o.activity, Activity::Working { .. })
                    })
                    .map(|o| o.id)
                    .collect();
                for o in near {
                    w.agents[i].relate(o, 0.02, 0.03, tick);
                    w.agents[i].met(o, tick);
                }
                return finish(w, i);
            }
        }
    }
    false
}

/// Work speed factor from mood and stress (#946): a miserable or breaking-down person's
/// hands are not as sure as a contented one's. Mood is -1..1, stress 0..1.
pub fn spirit(mood: f32, stress: f32) -> f32 {
    (0.9 + 0.15 * mood - 0.1 * stress.clamp(0.0, 1.0)).clamp(0.7, 1.05)
}

/// Work that wants a tool: felling, digging, quarrying, building.
fn uses_tool(kind: DesignationKind) -> bool {
    matches!(
        kind,
        DesignationKind::Chop
            | DesignationKind::Mine
            | DesignationKind::DigStairs
            | DesignationKind::DigEarth
            | DesignationKind::DigChannel
            | DesignationKind::Engrave
            | DesignationKind::BuildWall(_)
            | DesignationKind::BuildDoor
            | DesignationKind::BuildStairs(_)
            | DesignationKind::BuildFloor(_)
            | DesignationKind::BuildRoof(_)
            | DesignationKind::BuildStructure(..)
    )
}

/// Agent `i` has spent hours over a record or tool from the old valley (C13). Whether it gives
/// up its craft depends on what it is (a record says more than a tool), on their curiosity and
/// their hands; it can be studied again by someone else, or by them after a while.
pub(crate) fn study(w: &mut World, i: usize, item: crate::ids::ItemId) {
    use crate::mind::techniques::{Learned, Technique};
    if crate::archives::read(w, i, item).is_some() {
        return;
    }
    let tick = w.meta.tick;
    let Some(it) = w.items.iter().find(|it| it.id == item).cloned() else {
        return;
    };
    if w.policy.learning {
        let a = &w.agents[i];
        let present = match it.place {
            ItemPlace::Ground(p) => p.dist(a.pos) <= 1,
            ItemPlace::Held(id) | ItemPlace::Carried(id) => id == a.id,
        };
        if !present
            || !w
                .reservations
                .is_free_for(crate::work::ResKey::Item(item), a.id)
        {
            crate::intent::failed(w, i, crate::intent::Outcome::Missing);
            return;
        }
    }
    let Some(s) = it.story.as_ref() else { return };
    let Some(t): Option<Technique> = s.teaches else {
        return;
    };
    let site = w
        .history
        .sites
        .iter()
        .find(|x| s.origin.contains(&x.name))
        .map(|x| x.name.clone())
        .unwrap_or_else(|| "the old region".to_string());
    let what = crate::legend::noun(it.kind, it.material);
    if w.agents[i].techniques.knows(t) {
        return;
    }
    let mut r = crate::rng::stream(
        w.meta.seed,
        &[
            crate::rng::purpose::LEGEND,
            0x57D7,
            w.agents[i].id.0 as u64,
            item.0 as u64,
            tick,
        ],
    );
    let curious = w.agents[i].traits.has(crate::mind::Trait::Curious);
    let chance =
        0.3 + if it.kind == ItemKind::Record {
            0.35
        } else {
            0.1
        } + if curious { 0.15 } else { 0.0 }
            + w.agents[i].skills.level(Skill::Crafting) / 60.0;
    let success = crate::check::check(
        w,
        "work.study",
        None,
        &mut r,
        crate::check::Mode::Float32(chance),
    )
    .passed;
    let who = w.agents[i].id;
    if success {
        let from = format!("studying the {what} left at {site}");
        w.agents[i]
            .techniques
            .learn_from(t, Learned::Studied, 0.4, tick, &from);
    } else {
        // Not now: they will not sit over the same thing again for a few days.
        w.agents[i].work_cooldowns.insert(
            0x5700_0000 | (item.0 & 0x00FF_FFFF),
            tick + 3 * crate::time::TICKS_PER_DAY,
        );
    }
    let at = w.agents[i].pos;
    w.events.push(
        tick,
        Some(at),
        if success {
            Severity::Notable
        } else {
            Severity::Minor
        },
        EventKind::Studied {
            agent: who,
            what,
            site,
            learned: t.name().to_string(),
            success,
        },
    );
}

/// Wear the held tool by one tick of hard work; false if it broke.
pub fn wear_held(w: &mut World, i: usize) -> bool {
    // A good tool lasts: a fine iron one many times longer than a crude stone edge.
    let q = w.agents[i].tool_quality.clamp(0.05, 1.0);
    crate::legend::wear(w, i, 1.0 / (14_000.0 * (1.0 + 6.0 * q)))
}

/// A tool carried, in a chest, or kept on a finished shelf, within `radius` tiles of `pos`:
/// what a quick idle craft (whittling, #980) or a mend (#999) can reach for without a haul.
/// A tool on a shelf's tile is kept there (#1773, 2026-11-15), so it counts as in reach the
/// same as one in a chest.
pub fn tool_in_reach(
    w: &World,
    pos: crate::ids::TilePos,
    radius: i32,
) -> Option<crate::ids::ItemId> {
    w.items
        .iter()
        .find(|it| {
            it.kind == ItemKind::Tool
                && it.count > 0
                && match it.place {
                    ItemPlace::Ground(p) if p.dist(pos) <= radius => w.structures.iter().any(|s| {
                        s.pos == p
                            && s.progress >= 1.0
                            && matches!(s.kind, StructureKind::Chest | StructureKind::Shelf)
                    }),
                    ItemPlace::Carried(a) | ItemPlace::Held(a) => w
                        .agents
                        .iter()
                        .any(|x| x.id == a && x.pos.dist(pos) <= radius),
                    _ => false,
                }
        })
        .map(|it| it.id)
}

/// Take the best tool from the community's store (abstracted: the store is a walk away and
/// tools are shared). Returns true when one was taken.
pub fn take_tool(w: &mut World, i: usize) -> bool {
    let home = w.agents[i]
        .community
        .and_then(|c| w.communities.iter().find(|x| x.id == c).map(|x| x.home))
        .unwrap_or(w.meta.founding_site);
    let best = w
        .items
        .iter()
        .filter(|it| {
            it.kind == ItemKind::Tool
                && it.count > 0
                && matches!(it.place, ItemPlace::Ground(p) if p.dist(home) <= 45)
                // Not one someone holds a lease on, about to haul it (#177).
                && w.reservations.is_free_for(crate::work::ResKey::Item(it.id), w.agents[i].id)
                // Nor a relic, kept and not used (relics.rs, FIXLOG 2026-10-28).
                && !crate::relics::is_relic(w, it.id)
                // Nor another living keeper's treasure they are going back for (OST-387); their
                // own is theirs to take up.
                && (!crate::legend::kept_treasure(w, it)
                    || crate::legend::treasure_of(it) == Some(w.agents[i].id))
        })
        .max_by(|a, b| {
            a.quality
                .partial_cmp(&b.quality)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|it| (it.id, it.quality));
    if let Some((id, q)) = best {
        // The tool is taken into the hand, not used up: it is the same tool until it breaks.
        let id = match w.items.iter().position(|it| it.id == id) {
            Some(ix) if w.items[ix].count > 1 => {
                w.items[ix].count -= 1;
                let one = crate::items::Item {
                    id: w.alloc_item_id(),
                    count: 1,
                    story: None,
                    kept_by: None,
                    ..w.items[ix].clone()
                };
                let nid = one.id;
                w.items.push(one);
                nid
            }
            _ => id,
        };
        crate::legend::take_up(w, i, id);
        w.agents[i].tool_quality = q.max(0.05);
        w.agents[i].tool_wear = w
            .items
            .iter()
            .find(|it| it.id == id)
            .and_then(|it| it.story.as_ref())
            .map(|s| s.wear)
            .unwrap_or(1.0);
        true
    } else {
        false
    }
}

pub fn skill_for(kind: DesignationKind) -> Skill {
    match kind {
        DesignationKind::Chop => Skill::Construction,
        DesignationKind::Mine
        | DesignationKind::DigStairs
        | DesignationKind::DigEarth
        | DesignationKind::DigChannel => Skill::Mining,
        DesignationKind::Hunt(_) | DesignationKind::Fish | DesignationKind::Snare => Skill::Animals,
        DesignationKind::Sow | DesignationKind::Harvest => Skill::Farming,
        DesignationKind::Cook => Skill::Cooking,
        DesignationKind::Craft(id) => crate::work::recipes::recipe(id).skill,
        DesignationKind::Tend(_) | DesignationKind::TakeLimb(_) | DesignationKind::Unbind(_) => {
            Skill::Cooking
        }
        DesignationKind::TakeUp(_) => Skill::Hauling,
        DesignationKind::Douse | DesignationKind::BeatOut | DesignationKind::FetchWater => {
            Skill::Hauling
        }
        DesignationKind::Haul
        | DesignationKind::FuelHearth(_)
        | DesignationKind::FuelLamp(_)
        | DesignationKind::Sweep(_) => Skill::Hauling,
        _ => Skill::Construction,
    }
}

// Older split plans may identify only the original stack. If the cook cannot
// prove custody of the planned item, leave their other food alone and replan.
fn carried_ingredient(w: &World, i: usize) -> Option<usize> {
    carried_pickup(w, i).filter(|&ix| w.items[ix].kind.is_cookable())
}

/// The roof over a cut at `pos` (a rock about to be dug out, for a hole or for stairs): whether
/// the cut may go ahead. It may if the excavation about it stays held. If not, one whose
/// rock-sense has woken will not make it (#308); one who knows shoring props first and comes back
/// to it, or leaves it where there is nowhere to set a prop; and anyone else brings the roof down
/// over what it held, in about a third of tries, or goes on. False when the cut was not made.
fn roof_allows_cut(w: &mut World, i: usize, dix: usize, pos: crate::ids::TilePos) -> bool {
    let tick = w.meta.tick;
    let unheld = crate::underground::unheld_if_opened(w, pos);
    // #308: one whose rock-sense has woken will not cut a face that would bring the roof down,
    // and cannot say why (resonance.rs).
    if crate::resonance::balks(w, i, pos, &unheld) {
        let d = &mut w.designations[dix];
        d.work_left = d.work_total;
        d.failures += 3;
        return false;
    }
    if unheld.is_empty() {
        return true;
    }
    if w.agents[i]
        .techniques
        .knows(crate::mind::Technique::Shoring)
    {
        // Prop first and come back to this cut when the roof is held; with nowhere to set a
        // prop, leave the cut alone.
        let can = crate::underground::prop_first(w, i, &unheld);
        let d = &mut w.designations[dix];
        d.work_left = d.work_total;
        d.failures += if can { 1 } else { 3 };
        return false;
    }
    let who = w.agents[i].id;
    let mut r = crate::rng::stream(
        w.meta.seed,
        &[crate::rng::purpose::AGENT_WORK, who.0 as u64, tick, 0xCA7E],
    );
    if crate::check::check(
        w,
        "work.roof_allows_cut",
        None,
        &mut r,
        crate::check::Mode::Float32(0.35),
    )
    .passed
    {
        let fall: Vec<_> = unheld.into_iter().filter(|q| *q != pos).collect();
        if !fall.is_empty() {
            crate::underground::collapse(w, i, pos, &fall);
            return false;
        }
    }
    true
}

fn carried_seed(w: &World, i: usize, pos: crate::ids::TilePos) -> Option<usize> {
    let (kind, want) = crate::work::planner::seed_for(w, pos)?;
    carried_pickup(w, i).filter(|&ix| {
        let it = &w.items[ix];
        it.kind == kind && it.count == 1 && want.is_none_or(|m| m == it.material)
    })
}

/// Take the recorded draw once. It was already debited at the source.
fn take_draw(
    w: &mut World,
    i: usize,
    did: DesignationId,
) -> Option<(crate::water::DrinkSource, u32)> {
    let Activity::Working { plan } = &mut w.agents[i].activity else {
        return None;
    };
    if plan.designation != did {
        return None;
    }
    plan.steps.iter_mut().find_map(|step| match step {
        Step::Fill { source, drawn } if *drawn > 0 => Some((*source, std::mem::take(drawn))),
        _ => None,
    })
}

fn spill_draw(
    w: &mut World,
    i: usize,
    order: DesignationId,
    draw: (crate::water::DrinkSource, u32),
    stored: u32,
    cause: crate::events::FetchLoss,
) {
    let (source, drawn) = draw;
    let amount = drawn - stored;
    if amount != 0 {
        let a = &w.agents[i];
        w.events.push(
            w.meta.tick,
            Some(a.pos),
            Severity::Minor,
            EventKind::FetchSpilled {
                agent: a.id,
                order,
                source,
                stored,
                amount,
                cause,
            },
        );
    }
}

fn carried_pickup(w: &World, i: usize) -> Option<usize> {
    let worker = &w.agents[i];
    let Activity::Working { plan } = &worker.activity else {
        return None;
    };
    let selected = plan.steps.iter().find_map(|step| match step {
        Step::PickUp { item, .. } => Some(*item),
        _ => None,
    })?;
    w.items
        .iter()
        .position(|it| it.id == selected && it.place == ItemPlace::Carried(worker.id))
}

fn advance(w: &mut World, i: usize) {
    if let Activity::Working { plan } = &mut w.agents[i].activity {
        plan.advance();
        if plan.finished() {
            // Leave the leases to `finish` on the next tick.
        }
    }
    let now = w.meta.tick;
    let who = w.agents[i].id;
    w.reservations.renew(who, now + 20 * 60 * 2);
}

/// Settle cargo owned by the outgoing plan before replacing the activity.
/// A personal haul has no source on the ground for a second worker. A draw
/// already debited at its source lives in the plan until poured or lost.
/// Do this only after deciding to leave. It must be safe to follow leave_work
/// with a commit that has already acquired leases for another job.
pub(crate) fn interrupt_cargo(w: &mut World, i: usize) {
    change_cargo(w, i, None);
}

/// The next plan, if already admitted, may have just renewed the very
/// designation being left. Spend the outgoing load exactly once without
/// releasing the incoming plan's claim. No lease can be made here.
pub(super) fn change_cargo(w: &mut World, i: usize, next: Option<&Activity>) {
    let who = w.agents[i].id;
    let Activity::Working { plan } = &w.agents[i].activity else {
        return;
    };
    let did = plan.designation;
    if let [Step::PickUp { item, .. }, .., Step::DropAt {
        to, for_site: None, ..
    }] = plan.steps.as_slice()
    {
        let mut personal = false;
        if let Some(d) = w.designations.iter_mut().find(|d| {
            d.id == did && !d.done && d.owner == Some(who) && d.kind == DesignationKind::Haul
        }) {
            d.done = true;
            personal = true;
        }
        // A sweep can retire an order before the plan goes away. The bound
        // trip still identifies its station. A legacy order has no binding.
        for key in w.reservations.held_by(who) {
            if let ResKey::Delivery(order, marker, lot) = key {
                if order == did && lot == *item {
                    personal = true;
                    w.reservations.release(who, key);
                    w.reservations.release(who, ResKey::Station(marker));
                }
            }
        }
        if personal {
            w.reservations.release(who, ResKey::Tile(*to));
            w.reservations.release(who, ResKey::Designation(did));
        }
    } else if plan.steps.iter().any(|s| matches!(s, Step::Fill { .. })) {
        let renewed = matches!(next,Some(Activity::Working{plan}) if plan.designation==did
            && plan.steps.iter().any(|s|matches!(s, Step::Fill{drawn:0,..})))
            && continues_fetch(w, i, did);
        if let Some(draw) = take_draw(w, i, did) {
            spill_draw(w, i, did, draw, 0, crate::events::FetchLoss::Interrupted);
        }
        if !renewed {
            w.reservations.release(who, ResKey::Designation(did));
        }
    }
}

fn finish(w: &mut World, i: usize) -> bool {
    let who = w.agents[i].id;
    w.reservations.release_all(who);
    w.agents[i].activity = Activity::Idle;
    w.agents[i].activity_ticks = 0;
    w.agents[i].idle_ticks = 10;
    w.agents[i].path.clear();
    true
}

fn abort(w: &mut World, i: usize, reason: &str) -> bool {
    super::midden::interrupt(w, i);
    // Put down anything carried so nothing vanishes.
    let here = w.agents[i].pos;
    let who = w.agents[i].id;
    for it in w.items.iter_mut() {
        if it.place == ItemPlace::Carried(who) && !it.kind.is_food() {
            it.place = ItemPlace::Ground(here);
        }
    }
    finish_failure(w, i, reason)
}

/// Everything `abort` does once carried cargo is handled. OST-1547: a bench
/// that takes none of the load has set the rejected lot down itself before
/// calling this, so unrelated cargo stays in hand instead of going down too.
fn finish_failure(w: &mut World, i: usize, reason: &str) -> bool {
    use crate::intent::Outcome;
    let outcome = match reason {
        "cannot reach" | "cannot reach the prey" | "path blocked" => {
            if let Activity::Working { plan } = &w.agents[i].activity {
                if let Some(Step::GoTo { to, .. }) = plan.current() {
                    crate::experience::blocked(w, i, *to);
                }
            }
            Outcome::Blocked
        }
        "the site or need has changed" | "lost the reserved store" => Outcome::Superseded,
        _ => Outcome::Missing,
    };
    crate::intent::failed(w, i, outcome);
    let who = w.agents[i].id;
    let here = w.agents[i].pos;
    let (label, did) = match &w.agents[i].activity {
        Activity::Working { plan } => (plan.label.clone(), Some(plan.designation)),
        _ => (String::new(), None),
    };
    if let Some(did) = did {
        interrupt_cargo(w, i);
        crate::debuglog::work(w, i, did, "failed", reason);
        if let Some(d) = w.designations.iter_mut().find(|d| d.id == did) {
            if matches!(d.kind, DesignationKind::TakeUp(_)) {
                d.done = true;
            }
            // One person's bad route or stale memory need not discourage
            // everybody. The person still remembers the setback.
            if !w.policy.learning || d.owner == Some(who) {
                d.failures += 1;
            } else {
                w.agents[i]
                    .work_cooldowns
                    .insert(did.0, w.meta.tick + crate::time::TICKS_PER_HOUR / 4);
                // scaffold: forces TICKS_PER_HOUR/4 (15m) per-agent designation cooldown on failure; idle_ticks = 40.
            }
        }
    }
    w.reservations.release_all(who);
    let tick = w.meta.tick;
    let a = &mut w.agents[i];
    a.activity = Activity::Idle;
    a.activity_ticks = 0;
    a.idle_ticks = 40;
    a.path.clear();
    a.path_blocked = false;
    a.remember(tick, MemKind::Work, Subject::Place(here), -0.2, 0.15, None);
    w.events.push(
        w.meta.tick,
        Some(here),
        Severity::Trace,
        EventKind::PlanFailed {
            agent: who,
            goal: label,
            reason: reason.into(),
        },
    );
    true
}

// Keep the cause in the same row as the species that can inflict it.
fn encounter_risk(species: crate::agents::Species) -> Option<(f32, &'static str)> {
    use crate::agents::Species::*;
    match species {
        Boar => Some((0.25, "from a boar's tusk")),
        Wolf => Some((0.35, "from a wolf's bite")),
        Bear => Some((0.5, "from a bear")),
        Person | Deer | Hare | Fox | Crow | Duck | Goat | Hart | Bat | Crawler | Burrower
        | Slime | Rats | Centipede | BlindCaveBear | CaveCroc => None,
    }
}

#[test]
fn an_injury_names_the_animal_that_caused_it() {
    use crate::agents::Species::*;
    for (species, name) in [(Boar, "boar"), (Wolf, "wolf"), (Bear, "bear")] {
        assert!(encounter_risk(species).unwrap().1.contains(name));
    }
    assert!(encounter_risk(Deer).is_none());
}

#[test]
fn take_limb_uses_healing_skill_and_label() {
    use crate::time::TICKS_PER_MINUTE;
    let kind = DesignationKind::TakeLimb(AgentId(7));
    assert_eq!(skill_for(kind), Skill::Cooking);
    assert_eq!(crate::vocation::trade(kind), crate::vocation::Trade::Medic);
    assert_eq!(
        crate::duties::fit(&[crate::society::Role::Healer], kind),
        1.5
    );
    assert_eq!(
        crate::view::alive::work_family(&kind),
        crate::view::alive::WorkFamily::Tend
    );
    assert_eq!(
        crate::view::alive::work_drawn(&kind),
        ("tend cycle", "poultice")
    );
    let mut w = crate::World::generate(407, crate::world::gen::GenParams::small());
    let d = crate::systems::settlement::make(&mut w, kind, crate::ids::TilePos::new(30, 30, 2), 9);
    assert_eq!(d.label(), "taking a limb");
    assert_eq!(d.work_total, 120 * TICKS_PER_MINUTE as u32);
}

/// A field can be cleared of wild growth. Elsewhere only weeds may be pulled.
/// Recheck before work so a replacement crop or tree earns no clearing credit.
fn uproot_target(w: &World, d: &crate::work::Designation) -> Option<usize> {
    let field = w
        .communities
        .iter()
        .any(|c| Some(c.id) == d.community && !c.dissolved && c.field_tiles.contains(&d.pos));
    w.plants.iter().position(|p| {
        p.pos == d.pos
            && p.alive
            && (p.kind.is_weed() || (field && !p.kind.is_crop() && !p.kind.is_tree()))
    })
}

/// How many tiles are walked from each side of a new wall before that side counts as open
/// country. A pocket smaller than this, shut in by one wall with a living person inside, holds
/// the wall off. The cost is this many steps once per wall, whatever the colony's size (#1946).
const POCKET_BUDGET: usize = 600;

/// Whether the wall at `pos` would close off a small region with a living person inside from
/// the rest of the valley (#1946): the pocket a house's walls can make of a plateau whose only
/// way down they cover, and the cell a single wall can make of a cave mouth. A side that
/// reaches a door still to be built is not closed.
fn wall_closes_pocket(w: &World, pos: crate::ids::TilePos) -> bool {
    use std::collections::{BTreeSet, VecDeque};
    let seeds: Vec<crate::ids::TilePos> = [(0, 1), (1, 0), (0, -1), (-1, 0)]
        .iter()
        .map(|(dx, dy)| pos.offset(*dx, *dy, 0))
        .filter(|q| w.grid.walkable(*q))
        .collect();
    if seeds.len() < 2 {
        return false;
    }
    let doors: BTreeSet<crate::ids::TilePos> = w
        .designations
        .iter()
        .filter(|d| !d.done && d.kind == DesignationKind::BuildDoor)
        .map(|d| d.pos)
        .collect();
    let people: BTreeSet<crate::ids::TilePos> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == crate::agents::Species::Person)
        .map(|a| a.pos)
        .collect();
    let mut steps = Vec::new();
    let mut claimed: BTreeSet<crate::ids::TilePos> = BTreeSet::new();
    for &seed in &seeds {
        if claimed.contains(&seed) {
            continue;
        }
        let mut seen: BTreeSet<crate::ids::TilePos> = BTreeSet::from([seed]);
        let mut queue = VecDeque::from([seed]);
        let mut open = false;
        while let Some(p) = queue.pop_front() {
            if doors.contains(&p) {
                open = true;
                break;
            }
            if seen.len() > POCKET_BUDGET {
                open = true;
                break;
            }
            crate::nav::step::neighbours(&w.grid, p, &mut steps);
            for st in steps.iter() {
                if st.to != pos && seen.insert(st.to) {
                    queue.push_back(st.to);
                }
            }
        }
        // Reaching another side of the wall from here means this side is not shut off.
        if !open && seeds.iter().any(|s| *s != seed && seen.contains(s)) {
            open = true;
        }
        if !open && seen.iter().any(|t| people.contains(t)) {
            return true;
        }
        claimed.extend(seen);
    }
    false
}

/// Whether `pos` is a ramp, stair or ladder, which a wall is never raised over (#1946).
fn wall_over_a_way(w: &World, pos: crate::ids::TilePos) -> bool {
    use crate::world::Shape;
    !matches!(
        w.grid.get(pos).shape,
        Shape::Open | Shape::Floor | Shape::Wall
    )
}

/// Whether a wall at `pos` would overwrite a ramp, stair or ladder, or would be the only way
/// out of its tile for a living person standing beside it (#1946, #1929).
fn wall_would_trap(w: &World, pos: crate::ids::TilePos) -> bool {
    use crate::world::Shape;
    let vertical = |p: crate::ids::TilePos| {
        !matches!(
            w.grid.get(p).shape,
            Shape::Open | Shape::Floor | Shape::Wall
        )
    };
    if vertical(pos) {
        return true;
    }
    // A living person only: a goat in the yard is no reason to hold a wall off (#1946).
    w.agents
        .iter()
        .filter(|a| a.alive && a.species == crate::agents::Species::Person)
        .any(|a| {
            let at = a.pos;
            let beside = at.z == pos.z
                && at.dist(pos) == 1
                && at.x.abs_diff(pos.x) + at.y.abs_diff(pos.y) == 1;
            beside
                && w.grid.walkable(at)
                && !vertical(at)
                && ![(0, 1), (1, 0), (0, -1), (-1, 0)].iter().any(|(dx, dy)| {
                    let q = at.offset(*dx, *dy, 0);
                    q != pos && w.grid.walkable(q)
                })
        })
}

/// An order whose effect is refused at completion (#1935, #1936, #1937, #1946): a refusal that
/// cannot come right (`permanent`: the site is gone, flooded or built over) retires the order; a
/// refusal that may (a neighbour's last way out, a missing vessel) puts the work back and counts
/// three failures, so the order is retried and abandoned past twelve, as `roof_allows_cut` does.
/// Without either the order stayed live with nothing left to do and drew every worker back.
fn refuse(w: &mut World, dix: usize, permanent: bool) -> bool {
    let d = &mut w.designations[dix];
    if permanent {
        d.done = true;
    } else {
        d.work_left = d.work_total;
        d.failures += 3;
    }
    false
}

fn apply_effect(
    w: &mut World,
    i: usize,
    did: DesignationId,
    station: Option<crate::ids::StructureId>,
) -> bool {
    let mut achieved = true;
    let tick = w.meta.tick;
    let who: AgentId = w.agents[i].id;
    let Some(dix) = w.designations.iter().position(|d| d.id == did) else {
        return false;
    };
    let d = w.designations[dix].clone();
    let pos = d.pos;
    // A wall is not raised over a way up or down, nor while it is the last way out for someone
    // beside it (#1946, #1929): the order is dropped here and the house is re-posted later,
    // when they have moved.
    if matches!(d.kind, DesignationKind::BuildWall(_)) {
        if wall_over_a_way(w, pos) {
            return refuse(w, dix, true);
        }
        if wall_would_trap(w, pos) || wall_closes_pocket(w, pos) {
            return refuse(w, dix, false);
        }
    }
    // The site is asked again as the build completes, before anyone is moved off it or the
    // plants on it are cleared (#1935): the work rejects what the site no longer takes, with no
    // building made and nobody credited. A structure order is spent and its delivered materials
    // are given back by the sweep; a wall, door or roof order waits for the site to take it.
    if crate::work::planner::site_fault(w, &d).is_some() {
        if matches!(d.kind, DesignationKind::BuildStructure(..)) {
            w.designations[dix].done = true;
        }
        return false;
    }
    // Anyone standing on a tile about to become solid steps aside first.
    if matches!(
        d.kind,
        DesignationKind::BuildWall(_) | DesignationKind::BuildDoor
    ) {
        displace_from(w, pos);
    }
    // Anything built on a tile clears the plants there.
    if matches!(
        d.kind,
        DesignationKind::BuildWall(_)
            | DesignationKind::BuildDoor
            | DesignationKind::BuildStairs(_)
            | DesignationKind::BuildFloor(_)
            | DesignationKind::BuildRoof(_)
            | DesignationKind::BuildStructure(..)
    ) {
        w.plants.retain(|p| p.pos != pos);
    }
    match d.kind {
        DesignationKind::BuildWall(m) => {
            // The tile stays timber or stone to everything that asks (fire, mining, houses);
            // what it was built of, an oak wall or a granite one, is kept beside it (C56).
            w.grid.set(pos, Tile::solid(m));
            w.built_of.insert(pos, built_of(&d, m));
            let sid = w.alloc_structure_id();
            w.events.push(
                tick,
                Some(pos),
                // One wall tile is not news: the house's stages are (settlement.rs).
                Severity::Trace,
                EventKind::Built {
                    made: None,
                    shelter_nights: None,
                    agent: who,
                    structure: sid,
                    at: pos,
                },
            );
        }
        DesignationKind::BuildDoor => {
            let mut t = Tile::solid(Material::WOOD);
            w.built_of.insert(pos, built_of(&d, Material::WOOD));
            t.flags = TileFlags(TileFlags::DOOR);
            w.grid.set(pos, t);
            let sid = w.alloc_structure_id();
            w.events.push(
                tick,
                Some(pos),
                // One wall tile is not news: the house's stages are (settlement.rs).
                Severity::Trace,
                EventKind::Built {
                    made: None,
                    shelter_nights: None,
                    agent: who,
                    structure: sid,
                    at: pos,
                },
            );
        }
        DesignationKind::BuildStairs(m) => {
            let above = pos.offset(0, 0, 1);
            let Some((lower_shape, upper_shape)) = crate::building::built_stair_shapes(w, pos)
            else {
                // Stairs that cannot be built here will not be built later: retire the order.
                return refuse(w, dix, true);
            };
            let material = built_of(&d, m);
            w.grid.set(
                pos,
                Tile {
                    material: m,
                    shape: lower_shape,
                    flags: TileFlags::NONE,
                },
            );
            w.grid.set(
                above,
                Tile {
                    material: m,
                    shape: upper_shape,
                    flags: TileFlags::NONE,
                },
            );
            w.built_of.insert(pos, material);
            w.built_of.insert(above, material);
            // The stair is a real opening through the ceiling below (E10.2, #483).
            w.roofs.remove(&pos);
            let sid = w.alloc_structure_id();
            w.events.push(
                tick,
                Some(pos),
                Severity::Trace,
                EventKind::Built {
                    made: None,
                    shelter_nights: None,
                    agent: who,
                    structure: sid,
                    at: pos,
                },
            );
        }
        DesignationKind::BuildFloor(m) => {
            // Ground floors keep their original representation: the built tile is immediately
            // below the order. An upper floor instead occupies the order's own tile and must be
            // carried by walls below (FIXLOG 2026-10-31, #483, pending checkpoint). Neither case
            // fills an open room below with rock (#174).
            let current = w.grid.get(pos);
            let below = pos.offset(0, 0, -1);
            let under = w.grid.get(below);
            let stair = current.shape.connects_up() || current.shape.connects_down();
            let at = if under.shape == Shape::Wall && !under.flags.has(TileFlags::DOOR) {
                w.grid.set(below, Tile::solid(m));
                below
            } else if stair {
                return false;
            } else if crate::building::floor_supported(w, pos) {
                w.grid.set(pos, Tile::floor(m));
                pos
            } else {
                return false;
            };
            w.built_of.insert(at, built_of(&d, m));
            w.surface_builds.push(crate::building::SurfaceBuild {
                order: did,
                tick,
                at,
                agent: who,
                layer: crate::building::SurfaceLayer::Floor,
                before_event: w.events.next_id,
            });
        }
        DesignationKind::BuildRoof(m) => {
            // How well it is made decides how much snow it will bear (building.rs).
            let skill = w
                .agents
                .iter()
                .find(|a| a.id == who)
                .map(|a| a.skills.level(crate::mind::Skill::Construction))
                .unwrap_or(0.0);
            let mut r = crate::rng::stream(
                w.meta.seed,
                &[
                    crate::rng::purpose::BUILDING,
                    0x2F,
                    pos.x as u64,
                    pos.y as u64,
                    tick,
                ],
            );
            // Someone who knows the old way of laying a roof lays one that bears more (C13).
            let roofing = w
                .agents
                .iter()
                .find(|a| a.id == who)
                .map(|a| a.techniques.bonus(crate::mind::Technique::Roofing))
                .unwrap_or(0.0);
            let quality = (0.25 + skill / 25.0 + 0.25 * roofing + r.gen_range(-0.15..0.15f32))
                .clamp(0.1, 1.0);
            if roofing > 0.0 {
                crate::systems::learn::witnessed(w, i, crate::mind::Technique::Roofing);
            }
            w.roofs.insert(
                pos,
                crate::building::Roof {
                    // Thatch is cut, not brought; a timber roof is of the poles' wood (C56).
                    material: if m == Material::THATCH {
                        m
                    } else {
                        built_of(&d, m)
                    },
                    quality,
                    built: tick,
                    snow: 0.0,
                },
            );
            w.surface_builds.push(crate::building::SurfaceBuild {
                order: did,
                tick,
                at: pos,
                agent: who,
                layer: crate::building::SurfaceLayer::Roof,
                before_event: w.events.next_id,
            });
        }
        DesignationKind::BuildStructure(kind, material) => {
            // Made of what was brought for it (C32): an oak table, a granite well.
            let material = built_of(&d, material);
            // Setting a prop where others can see it shows them how (underground.rs).
            if kind == StructureKind::Support
                && w.agents[i]
                    .techniques
                    .knows(crate::mind::Technique::Shoring)
            {
                crate::systems::learn::witnessed(w, i, crate::mind::Technique::Shoring);
            }
            let sid = w.alloc_structure_id();
            // Only a personal sleeping place names its intended occupant.
            let owner = if w.policy.projects && kind.is_sleeping_place() {
                d.owner
            } else {
                None
            };
            let shelter_nights = (owner == Some(who)).then_some(w.agents[i].rough_nights);
            w.structures.push(Structure {
                id: sid,
                kind,
                pos,
                material,
                progress: 1.0,
                // A light source needs fuel or a worked batch first.
                active: false,
                condition: 1.0,
                owner,
                quality: d
                    .requirements
                    .first()
                    .filter(|r| {
                        r.quality > 0.0 && crate::items::FITTINGS.iter().any(|(_, k)| *k == r.kind)
                    })
                    .map_or(0.5, |r| r.quality),
            });
            // Furniture is not news on its own; a hearth or a workshop is.
            use StructureKind as K;
            let sev = match kind {
                K::Bed if shelter_nights.is_some() => Severity::Notable,
                K::Stockpile
                | K::Bed
                | K::Table
                | K::Chair
                | K::Stool
                | K::Chest
                | K::Shelf
                | K::Lamp
                | K::Barrel
                | K::Crate
                | K::FencePost => Severity::Trace,
                _ => Severity::Notable,
            };
            w.events.push(
                tick,
                Some(pos),
                sev,
                EventKind::Built {
                    made: Some(kind),
                    shelter_nights,
                    agent: who,
                    structure: sid,
                    at: pos,
                },
            );
            // News of a finished building is for people (#2033): no beast reads a record of one.
            for a in w.agents.iter_mut() {
                if a.species == crate::agents::Species::Person && a.pos.dist(pos) <= 14 {
                    a.knowledge.note(
                        crate::mind::knowledge::Known::Structure(sid),
                        pos,
                        tick,
                        kind as u16,
                    );
                }
            }
        }
        DesignationKind::Study(item) => {
            let technique = w
                .items
                .iter()
                .find(|it| it.id == item)
                .and_then(|it| it.story.as_ref()?.teaches);
            let novel = technique.filter(|t| !w.agents[i].techniques.knows(*t));
            study(w, i, item);
            if w.meta.lives.is_some() {
                achieved = novel.is_some_and(|t| w.agents[i].techniques.knows(t));
            }
        }
        DesignationKind::MendTool(id) => crate::legend::mend(w, i, id),
        DesignationKind::Mend(sid) => {
            // The plank is worked in and the thing is sound again (OST-308).
            if let Some(s) = w.structures.iter_mut().find(|s| s.id == sid) {
                s.condition = 1.0;
            } else {
                // Gone since the plank was brought: nothing mended, and the plank is not used.
                w.designations[dix].done = true;
                return false;
            }
        }
        DesignationKind::Sweep(heart) => {
            // The floor is swept and the dirt goes out of the door (OST-820). A floor with no
            // dirt on it is not swept, and the sweeper is not credited for it (#1940).
            if !crate::houses::dirty(w, heart) {
                w.designations[dix].done = true;
                return false;
            }
            crate::houses::sweep(w, heart, crate::systems::decide::SWEPT);
        }
        DesignationKind::ClearRoof => {
            // Up on the roof with a board: the snow comes off this stretch of roof (the tiles
            // within reach of the ladder). With none lying there is nothing to clear (#1940).
            if !crate::work::planner::snow_in_reach(w, pos) {
                w.designations[dix].done = true;
                return false;
            }
            for (p, r) in w.roofs.iter_mut() {
                if p.z == pos.z && p.dist(pos) <= 3 {
                    r.snow = 0.0;
                }
            }
        }
        DesignationKind::Uproot => {
            let Some(ix) = uproot_target(w, &d) else {
                return false;
            };
            w.plants.remove(ix);
        }
        DesignationKind::Chop => {
            if let Some(px) = crate::plants::wood_source(w, pos) {
                let growth = w.plants[px].growth;
                let variant = w.plants[px].variant;
                let wood = crate::world::material::wood_of(w.plants[px].kind, variant);
                // A felled tree leaves its stump, and one in three leaves its crown lying as a
                // fallen log beside it (art bible: stumps and logs where trees were felled).
                w.plants[px] = Plant::new(pos, PlantKind::Stump, 1.0, variant);
                crate::systems::rites::tree_felled(w, who, pos);
                if (variant / 3).is_multiple_of(3) {
                    let spot = [(1, 0), (0, 1), (-1, 0), (0, -1)]
                        .iter()
                        .map(|(dx, dy)| pos.offset(*dx, *dy, 0))
                        .find(|q| {
                            w.grid.walkable(*q)
                                && !w.plants.iter().any(|p| p.pos == *q && p.alive)
                                && !w.structures.iter().any(|s| s.pos == *q)
                                && !w.designations.iter().any(|d| d.pos == *q)
                        });
                    if let Some(q) = spot {
                        w.plants
                            .push(Plant::new(q, PlantKind::FallenLog, 1.0, variant / 9));
                    }
                }
                let logs = 2 + (growth * 3.0) as u32;
                let drop = w.agents[i].pos;
                let id = w.create_item_of(
                    ItemKind::Log,
                    wood,
                    logs,
                    ItemPlace::Ground(drop),
                    0.6,
                    "chop",
                );
                w.agents[i].knowledge.note(
                    crate::mind::knowledge::Known::Item(id),
                    drop,
                    tick,
                    ItemKind::Log as u16,
                );
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Minor,
                    EventKind::Harvested {
                        agent: who,
                        at: pos,
                    },
                );
            } else {
                achieved = false;
            }
        }
        DesignationKind::Mine => {
            let t = w.grid.get(pos);
            // Rock already cut away leaves nothing to quarry (#1940): no stone, no record, no
            // credit, and the order is spent.
            if t.shape != Shape::Wall {
                w.designations[dix].done = true;
                return false;
            }
            // Damp stone, water close behind it: a cautious digger leaves it (#390).
            if t.shape == Shape::Wall && crate::aquifer::left_damp(w, i, dix, pos) {
                return false;
            }
            // The roof: would this cut leave part of the excavation unheld?
            if t.shape == Shape::Wall && !roof_allows_cut(w, i, dix, pos) {
                return false;
            }
            if t.shape == Shape::Wall {
                let yields = w.grid.materials.get(t.material).yields;
                let rock = t.material;
                let open = Tile {
                    material: Material::AIR,
                    shape: Shape::Open,
                    flags: TileFlags::NONE,
                };
                w.grid.set(pos, open);
                w.dug.insert(pos);
                let drop = w.agents[i].pos;
                let found = match yields {
                    Some(Material::IRON_ORE) => {
                        w.create_item_of(
                            ItemKind::IronOre,
                            Material::IRON_ORE,
                            2,
                            ItemPlace::Ground(drop),
                            0.6,
                            "mine",
                        );
                        Some("iron ore".to_string())
                    }
                    Some(Material::COPPER_ORE) => {
                        w.create_item_of(
                            ItemKind::CopperOre,
                            Material::COPPER_ORE,
                            2,
                            ItemPlace::Ground(drop),
                            0.6,
                            "mine",
                        );
                        Some("copper ore".to_string())
                    }
                    Some(m @ (Material::TIN_ORE | Material::SILVER_ORE | Material::GOLD_ORE)) => {
                        w.create_item_of(ItemKind::Ore, m, 2, ItemPlace::Ground(drop), 0.6, "mine");
                        Some(w.grid.materials.get(m).name.clone())
                    }
                    Some(Material::COAL) => {
                        w.create_item_of(
                            ItemKind::Coal,
                            Material::COAL,
                            2,
                            ItemPlace::Ground(drop),
                            0.6,
                            "mine",
                        );
                        Some("coal".to_string())
                    }
                    Some(Material::GEM_ROCK) => {
                        // The gem and the stone round it follow the rock the pocket lies in
                        // (#267): the deep is basalt, gabbro or gneiss by region.
                        let host = w.grid.rock_at(w.grid.col(pos.x, pos.y), pos.z);
                        let host = if w.grid.materials.get(host).kind
                            == crate::world::material::MaterialKind::Stone
                        {
                            host
                        } else {
                            Material::BASALT
                        };
                        let gem = crate::world::material::gem_in(w.meta.seed, pos, host);
                        w.create_item_of(
                            ItemKind::Gem,
                            gem,
                            1,
                            ItemPlace::Ground(drop),
                            0.7,
                            "mine",
                        );
                        w.create_item_of(
                            ItemKind::RoughStone,
                            host,
                            1,
                            ItemPlace::Ground(drop),
                            0.6,
                            "mine",
                        );
                        Some("rough gems".to_string())
                    }
                    Some(Material::STONE_BLOCK) => {
                        // Stone of the rock it was cut from (C32), rough until it is dressed
                        // at a bench (C67).
                        let id = w.create_item_of(
                            ItemKind::RoughStone,
                            rock,
                            2,
                            ItemPlace::Ground(drop),
                            0.6,
                            "mine",
                        );
                        w.agents[i].knowledge.note(
                            crate::mind::knowledge::Known::Item(id),
                            drop,
                            tick,
                            ItemKind::RoughStone as u16,
                        );
                        None
                    }
                    _ => None,
                };
                let sev = if found.is_some() {
                    Severity::Notable
                } else {
                    Severity::Minor
                };
                let eid = w.events.push(
                    tick,
                    Some(pos),
                    sev,
                    EventKind::Mined {
                        agent: who,
                        at: pos,
                        found: found.clone(),
                        rock: Some(rock),
                    },
                );
                if let Some(f) = found {
                    discover(w, who, pos, format!("{f} here"), eid);
                }
                // Did this open into a natural (undug) cave?
                let into_cave = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                    let q = pos.offset(*dx, *dy, 0);
                    q.z <= w.grid.ground_z(q.x, q.y)
                        && w.grid.get(q).shape == Shape::Open
                        && !w.dug.contains(&q)
                });
                if into_cave {
                    // One of the great chambers, by its name, or a cave.
                    let what = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                        .iter()
                        .find_map(|(dx, dy)| {
                            let q = pos.offset(*dx, *dy, 0);
                            w.grid.caverns.iter().find(|c| c.contains(q))
                        })
                        .map(|c| {
                            format!(
                                "{}, a cavern grown with pale fungus{}",
                                c.name,
                                if c.pool { " around a still pool" } else { "" }
                            )
                        })
                        .unwrap_or_else(|| "a cave".to_string());
                    // Already known to their people: not a discovery again.
                    let known = w.agents[i]
                        .community
                        .and_then(|c| w.communities.iter().find(|x| x.id == c))
                        .is_some_and(|c| {
                            c.discoveries
                                .iter()
                                .any(|(k, p, _)| *k == what && p.dist(pos) < 30)
                        });
                    if !known {
                        let eid = w.events.push(
                            tick,
                            Some(pos),
                            Severity::Major,
                            EventKind::Discovered {
                                agent: who,
                                at: pos,
                                what: what.clone(),
                            },
                        );
                        discover(w, who, pos, what, eid);
                        w.agents[i].remember(
                            tick,
                            MemKind::Discovery,
                            Subject::Place(pos),
                            0.6,
                            0.8,
                            Some(eid),
                        );
                    }
                }
            }
        }
        DesignationKind::DigStairs => {
            let t = w.grid.get(pos);
            // So is a stair cut where the rock is gone (#1940).
            if t.shape != Shape::Wall {
                w.designations[dix].done = true;
                return false;
            }
            if t.shape == Shape::Wall && crate::aquifer::left_damp(w, i, dix, pos) {
                return false;
            }
            // Cutting stairs through a rock that holds up a gallery's roof is a cut like any
            // other (#1758).
            if t.shape == Shape::Wall && !roof_allows_cut(w, i, dix, pos) {
                return false;
            }
            if t.shape == Shape::Wall {
                let yields = w.grid.materials.get(t.material).yields;
                w.grid.set(
                    pos,
                    Tile {
                        material: t.material,
                        shape: Shape::StairsUp,
                        flags: TileFlags::NONE,
                    },
                );
                let above = pos.offset(0, 0, 1);
                let ta = w.grid.get(above);
                let new_above = match ta.shape {
                    Shape::StairsUp => Shape::StairsBoth,
                    _ => Shape::StairsDown,
                };
                w.grid.set(
                    above,
                    Tile {
                        material: if ta.shape == Shape::Open {
                            Material::STONE_BLOCK
                        } else {
                            ta.material
                        },
                        shape: new_above,
                        flags: TileFlags::NONE,
                    },
                );
                let drop = w.agents[i].pos;
                if let Some(Material::STONE_BLOCK) = yields {
                    let id = w.create_item_of(
                        ItemKind::RoughStone,
                        t.material,
                        2,
                        ItemPlace::Ground(drop),
                        0.6,
                        "dig",
                    );
                    w.agents[i].knowledge.note(
                        crate::mind::knowledge::Known::Item(id),
                        drop,
                        tick,
                        ItemKind::RoughStone as u16,
                    );
                }
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Notable,
                    EventKind::Mined {
                        agent: who,
                        at: pos,
                        found: Some("a way down".into()),
                        rock: None,
                    },
                );
            }
        }
        DesignationKind::Sow => {
            let Some(seed) = carried_seed(w, i, pos) else {
                return false;
            };
            if w.plants.iter().any(|p| p.pos == pos && p.alive)
                || !crate::plants::sowable(w, pos)
                || !w.consume_item(w.items[seed].id, 1, "sown")
            {
                return false;
            }
            // The ground is left as it lies, so what the crop makes of it is the ground's own
            // (plants.rs `crop_ground_factor`, #1611); bare rock and ore are turned away above.
            let variant = (pos.x * 31 + pos.y * 17) as u32;
            // The crop that suits this ground (#286).
            let crop = crate::systems::plants::crop_for(w, pos);
            w.plants.push(Plant::new(pos, crop, 0.02, variant));
        }
        DesignationKind::Engrave => {
            // A wall that is gone, or already carved, is not carved again (#1936): the order is
            // spent and earns the carver nothing.
            if !crate::engrave::carvable(w, pos) {
                w.designations[dix].done = true;
                return false;
            }
            crate::engrave::carve(w, i, pos);
            w.agents[i].practise(Skill::Construction, 0.5, &mut w.skill_gains);
        }
        DesignationKind::DigEarth => {
            // Clay from a wet bank, sand from sand (C34); the ground is left as it was.
            let got = crate::work::planner::earth_at(w, pos);
            if let Some((kind, m)) = got {
                let drop = w.agents[i].pos;
                let id = w.create_item_of(kind, m, 3, ItemPlace::Ground(drop), 0.6, "dig");
                w.agents[i].knowledge.note(
                    crate::mind::knowledge::Known::Item(id),
                    drop,
                    tick,
                    kind as u16,
                );
                w.agents[i].practise(Skill::Mining, 0.2, &mut w.skill_gains);
            } else {
                // Nothing to dig: not a success with no clay in it.
                w.designations[dix].done = true;
                return false;
            }
        }
        DesignationKind::DigChannel => {
            // One tile of a ditch (channels.rs): the ground is left as it was, the cut recorded.
            // A tile built over, or of a cut that has ended, is not dug (#1936): the cut is not
            // marked, and the planner ends it as it finds the way blocked.
            if !crate::channels::still_open(w, pos) {
                w.designations[dix].done = true;
                return false;
            }
            crate::channels::dug(w, pos);
            w.agents[i].practise(Skill::Mining, 0.2, &mut w.skill_gains);
        }
        DesignationKind::Harvest => {
            // What a plant gives when cut, from its row of data (plants.rs `lore`, #286): reeds,
            // nettles and flax fibre for the loom, dye plants dyestuff, healing herbs a
            // poultice in the hands of one who knows herb lore (roots-and-herbs otherwise),
            // and a field crop its harvest.
            if let Some(px) = crate::work::planner::harvest_target(w, pos) {
                let kind = w.plants[px].kind;
                let lore = kind.lore();
                // A crop is harvested grown (settlement.rs posts it then); a wild plant is cut.
                w.plants.remove(px);
                let skill = w.agents[i].skills.level(Skill::Farming);
                let knows_herbs = {
                    let t = &w.agents[i].techniques;
                    t.knows(crate::mind::Technique::HerbLore)
                        || t.knows(crate::mind::Technique::Poultice)
                };
                let (item, material, n, quality) = match lore.gives {
                    crate::plants::Gives::Crop(k, m) => {
                        (k, m, lore.yields + (skill / 2.0) as u32, 0.5 + skill / 40.0)
                    }
                    crate::plants::Gives::Fibre(m) => (ItemKind::Fibre, m, lore.yields, 0.5),
                    crate::plants::Gives::Dye(m) => (ItemKind::Dye, m, lore.yields, 0.5),
                    _ if knows_herbs => (ItemKind::Poultice, Material::AIR, 1, 0.5),
                    _ => (ItemKind::Root, Material::AIR, lore.yields, 0.4),
                };
                let drop = w.agents[i].pos;
                let id = w.create_item_of(
                    item,
                    material,
                    n,
                    ItemPlace::Ground(drop),
                    quality,
                    "harvest",
                );
                w.agents[i].knowledge.note(
                    crate::mind::knowledge::Known::Item(id),
                    drop,
                    tick,
                    item as u16,
                );
                if !kind.is_crop() {
                    w.agents[i].practise(Skill::Farming, 0.2, &mut w.skill_gains);
                }
                // Every cut is recorded, as a felling is (the plant census reads it, #286).
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Minor,
                    EventKind::Harvested {
                        agent: who,
                        at: pos,
                    },
                );
            } else {
                // Nothing ripe stands there: no cut is made, recorded or credited.
                w.designations[dix].done = true;
                return false;
            }
        }
        DesignationKind::Douse => {
            // A bucket of water on the fire here and its neighbours.
            let mut put_out = 0;
            for (dx, dy) in super::hazards::DOUSE_AREA {
                if w.extinguish(pos.offset(dx, dy, 0)) {
                    put_out += 1;
                }
            }
            w.agents[i]
                .techniques
                .outcome(crate::mind::Technique::CarryWater, put_out > 0, tick);
            achieved = put_out > 0;
            if achieved {
                w.agents[i].practise(Skill::Hauling, 0.2, &mut w.skill_gains);
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Notable,
                    EventKind::Doused {
                        agent: who,
                        at: pos,
                    },
                );
            }
            let _ = station;
        }
        DesignationKind::FetchWater => {
            use crate::events::FetchLoss;
            let draw = take_draw(w, i, did);
            let store = d.community.or(w.agents[i].community).and_then(|cid| {
                let k = w
                    .communities
                    .iter()
                    .position(|c| c.id == cid && !c.dissolved)?;
                crate::water::barrels(w, w.communities[k].home)
                    .any(|at| at == d.pos)
                    .then_some(k)
            });
            let Some(k) = store else {
                if let Some(draw) = draw {
                    spill_draw(w, i, did, draw, 0, FetchLoss::NoStore);
                }
                return refuse(w, dix, true);
            };
            let Some(draw) = draw else {
                return refuse(w, dix, false);
            };
            if !near3(w.agents[i].pos, d.pos) {
                spill_draw(w, i, did, draw, 0, FetchLoss::OutOfReach);
                return refuse(w, dix, false);
            }
            // Another worker could have filled the barrel during the return.
            let free = crate::water::STORE_MAX.saturating_sub(w.communities[k].water);
            let stored = draw.1.min(free);
            w.communities[k].water += stored;
            spill_draw(w, i, did, draw, stored, FetchLoss::Capacity);
            achieved = stored > 0;
            if achieved {
                w.agents[i].practise(Skill::Hauling, 0.1, &mut w.skill_gains);
            }
        }
        DesignationKind::BeatOut => {
            // Beating at flames: it works more often for someone who knows how. It can scorch.
            let skill = w.agents[i]
                .techniques
                .skill(crate::mind::Technique::BeatFlames);
            let mut r = crate::rng::stream(
                w.meta.seed,
                &[crate::rng::purpose::AGENT_WORK, 0xBEA7, who.0 as u64, tick],
            );
            let won = rand::Rng::gen::<f32>(&mut r) < 0.3 + 0.55 * skill && w.extinguish(pos);
            w.agents[i]
                .techniques
                .outcome(crate::mind::Technique::BeatFlames, won, tick);
            achieved = won;
            if won {
                // One Notable line a fire (#221: "beat out the flames" three times in twelve
                // minutes): the first tile this hour is Notable, the rest of the fire Minor.
                let key = 0x7200_0000;
                let again = w.agents[i]
                    .work_cooldowns
                    .get(&key)
                    .is_some_and(|t| *t > tick);
                w.agents[i]
                    .work_cooldowns
                    .insert(key, tick + crate::time::TICKS_PER_HOUR);
                w.events.push(
                    tick,
                    Some(pos),
                    if again {
                        Severity::Minor
                    } else {
                        Severity::Notable
                    },
                    EventKind::BeatOut {
                        agent: who,
                        at: pos,
                    },
                );
            } else if rand::Rng::gen::<f32>(&mut r) < 0.2 {
                crate::systems::health::wound(
                    w,
                    i,
                    crate::body::Part::ARM_L,
                    crate::body::WoundKind::Burn,
                    0.1 + rand::Rng::gen::<f32>(&mut r) * 0.15,
                    0.0,
                    "beating at a fire",
                    None,
                );
                crate::systems::hazards::burn_harm(w, i);
            }
        }
        DesignationKind::Tend(patient) => {
            if beside_patient(w, i, patient).is_none() {
                return false;
            }
            let poultice = w.items.iter().position(|it| {
                it.place == ItemPlace::Carried(who) && it.kind == ItemKind::Poultice
            });
            // Someone lying hurt who was already nursed within the day gets water and company
            // (#198): no second poultice spent and no extension of `tended_until`. Medicine for
            // what nobody has treated yet still goes on.
            let company_only = w
                .agents
                .iter()
                .find(|o| o.id == patient && o.alive)
                .is_some_and(|p| {
                    matches!(p.activity, Activity::Down { .. })
                        && p.tended_until > tick
                        && !(poultice.is_some() && p.body.wants_medicine())
                });
            if company_only {
                if let Some(j) = w.agents.iter().position(|o| o.id == patient && o.alive) {
                    let ppos = w.agents[j].pos;
                    // Water within reach of where they lie (a stream, well or the barrel) can
                    // be given at once; carrying water to the open field is #350's handoff.
                    if crate::water::has_drink_at(w, ppos) {
                        crate::water::drink(w, j);
                    }
                    let p = &mut w.agents[j];
                    p.needs.comfort = (p.needs.comfort + 0.1).min(1.0);
                    p.work_cooldowns.insert(
                        super::decide::down_comfort_key(patient),
                        tick + super::decide::DOWN_COMFORT_TICKS,
                    );
                    w.events.push(
                        tick,
                        Some(ppos),
                        Severity::Notable,
                        EventKind::Tended {
                            healer: who,
                            patient,
                        },
                    );
                    crate::duties::credit(
                        w,
                        i,
                        crate::society::Role::Healer,
                        crate::duties::TEND_CREDIT,
                    );
                }
                w.designations[dix].done = true;
                return achieved;
            }
            // The poultice in hand goes on the patient's wounds; a healer's care lingers a day.
            if let Some(ix) = poultice {
                let id = w.items[ix].id;
                w.consume_item(id, 1, "poultice");
            }
            // Without a poultice (#418), whoever came nurses them: fed, watered and kept warm,
            // tended for a day, and nothing more.
            let nursing = poultice.is_none();
            if nursing {
                if let Some(j) = w.agents.iter().position(|o| o.id == patient && o.alive) {
                    w.agents[j].tended_until = tick + crate::time::TICKS_PER_DAY;
                    let ppos = w.agents[j].pos;
                    w.events.push(
                        tick,
                        Some(ppos),
                        Severity::Notable,
                        EventKind::Tended {
                            healer: who,
                            patient,
                        },
                    );
                    // A tend done counts toward tending as a duty (#602, duties.rs).
                    crate::duties::credit(
                        w,
                        i,
                        crate::society::Role::Healer,
                        crate::duties::TEND_CREDIT,
                    );
                }
            } else if let Some(j) = w.agents.iter().position(|o| o.id == patient && o.alive) {
                let skill = w.agents[i].skills.level(Skill::Cooking);
                // The old herb lore (C13): the fever breaks sooner, wounds close faster.
                let lore = w.agents[i]
                    .techniques
                    .bonus(crate::mind::Technique::HerbLore);
                let seed = w.meta.seed;
                let p = &mut w.agents[j];
                // Each wound its own treatment (C74): stitched, splinted, salved or dressed.
                for wd in p.body.wounds.iter_mut() {
                    wd.infected = false;
                    wd.severity = (wd.severity - 0.15 - skill / 100.0 - 0.15 * lore).max(0.02);
                    wd.bleeding = 0.0;
                    wd.treated = Some(crate::body::Treatment::for_wound(wd.kind, wd.tissue));
                }
                if let Some(ill) = p.body.illness.as_mut() {
                    ill.severity = (ill.severity - 0.2 - 0.25 * lore).max(0.02);
                    // The right answer to it, or not (#328): herb lore and practice know it.
                    let mut r = crate::rng::stream(
                        seed,
                        &[
                            crate::rng::purpose::AGENT_WORK,
                            patient.0 as u64,
                            tick,
                            0x7E4D,
                        ],
                    );
                    use rand::Rng;
                    let right = r.gen::<f32>() < (0.45 + skill / 40.0 + 0.4 * lore).min(0.95);
                    ill.treated = Some(right);
                }

                p.tended_until = tick + crate::time::TICKS_PER_DAY;
                let ppos = p.pos;
                p.remember(
                    tick,
                    crate::mind::MemKind::Company,
                    crate::mind::Subject::Person(who),
                    0.6,
                    0.7,
                    None,
                );
                w.agents[i].practise(Skill::Cooking, 0.3, &mut w.skill_gains);
                if lore > 0.0 {
                    crate::systems::learn::witnessed(w, i, crate::mind::Technique::HerbLore);
                }
                w.events.push(
                    tick,
                    Some(ppos),
                    Severity::Notable,
                    EventKind::Tended {
                        healer: who,
                        patient,
                    },
                );
                // A tend done counts toward tending as a duty (#602, duties.rs).
                crate::duties::credit(
                    w,
                    i,
                    crate::society::Role::Healer,
                    crate::duties::TEND_CREDIT,
                );
            }
            if let Some(j) = w.agents.iter().position(|o| {
                o.id == patient && o.alive && matches!(o.activity, Activity::Down { .. })
            }) {
                w.agents[j].work_cooldowns.insert(
                    super::decide::down_comfort_key(patient),
                    tick + super::decide::DOWN_COMFORT_TICKS,
                );
            }
            let _ = station;
        }
        DesignationKind::TakeLimb(patient) => {
            let Some(j) = w.agents.iter().position(|o| o.id == patient && o.alive) else {
                w.designations[dix].done = true;
                return false;
            };
            if beside_patient(w, i, patient).is_none() || !patient_still(&w.agents[j]) {
                return false;
            }
            let Some((part, struck_by)) = crate::systems::health::rotten_limb(&w.agents[j]) else {
                w.designations[dix].done = true;
                return false;
            };
            crate::systems::health::take_limb(w, j, i, part, struck_by);
        }
        DesignationKind::Unbind(patient) => {
            let Some(j) = w.agents.iter().position(|o| o.id == patient && o.alive) else {
                w.designations[dix].done = true;
                return false;
            };
            if beside_patient(w, i, patient).is_none() || !patient_still(&w.agents[j]) {
                return false;
            }
            if !crate::conditions::lift_curse(w, i, j) {
                w.designations[dix].done = true;
            }
        }
        DesignationKind::Craft(r) => {
            // Inputs were consumed as they were delivered; make the output by the station.
            let rc = crate::work::recipes::recipe(r);
            let skill = w.agents[i].skills.level(rc.skill);
            // One who does not know the craft is trying it (C70, design rule 3): the work
            // comes out only if the try works; else the materials are spoiled.
            let trying =
                crate::work::recipes::craft_of(r).filter(|t| !w.agents[i].techniques.knows(*t));
            let good = match trying {
                Some(t) => {
                    let spoiled = rc
                        .inputs
                        .iter()
                        .map(|(k, n)| format!("{n} {}", k.label()))
                        .collect::<Vec<_>>()
                        .join(" and ");
                    crate::systems::crafts::try_with_skill(w, i, t, rc.skill, &spoiled)
                }
                None => true,
            };
            achieved = good;
            if good {
                let base = 0.25 + skill / 24.0;
                // Soft copper takes no fine edge, bronze a better one, stone a crude one.
                use crate::work::recipes as rcs;
                let cap = match r {
                    rcs::COPPER_TOOL | rcs::COPPER_WEAPON => 0.6,
                    rcs::BRONZE_TOOL | rcs::BRONZE_WEAPON | rcs::BRONZE_ARMOUR => 0.85,
                    // #274: by the stone it is knapped from; the deep's takes the best edge.
                    rcs::STONE_TOOL => crate::tiers::stone_edge(
                        w,
                        d.requirements
                            .first()
                            .map(|q| q.material)
                            .unwrap_or(Material::AIR),
                    ),
                    _ => 1.0,
                };
                // The old crafts (C13): an edge set truly, cloth woven close, a stronger poultice.
                let craft_t = match rc.output.0 {
                    ItemKind::Tool
                    | ItemKind::Saw
                    | ItemKind::Hammer
                    | ItemKind::SledgeHammer
                    | ItemKind::Chisel
                    | ItemKind::Needle
                    | ItemKind::Weapon
                    | ItemKind::Armour => Some(crate::mind::Technique::Smithing),
                    ItemKind::Cloth | ItemKind::Clothes => Some(crate::mind::Technique::Weaving),
                    ItemKind::Poultice => Some(crate::mind::Technique::HerbLore),
                    _ => None,
                };
                let craft_bonus = craft_t
                    .map(|t| w.agents[i].techniques.bonus(t))
                    .unwrap_or(0.0);
                let quality = (base + w.agents[i].tool_quality * 0.1 + 0.2 * craft_bonus)
                    .clamp(0.05, (cap + 0.15 * craft_bonus).min(1.0));
                // Work done in a fey mood (systems/moods.rs) is the finest of a life.
                let fey = w.agents[i].fey.as_ref().is_some_and(|f| f.work == did);
                let quality = if fey { 1.0 } else { quality };
                // Some recipes, including carpentry, require a craft but have
                // no output quality bonus. Their work can still be observed.
                let shown = if w.policy.version >= 3 && w.policy.learning {
                    rcs::craft_of(r).or(craft_t)
                } else {
                    craft_t
                };
                if let Some(t) = shown {
                    if w.agents[i].techniques.bonus(t) > 0.0 {
                        crate::systems::learn::witnessed(w, i, t);
                    }
                }
                // What it is made of follows what went in (C32): the first input's material,
                // worked (an ore becomes its metal); the recipe's own material if nothing carried one.
                let fed = d
                    .requirements
                    .first()
                    .map(|q| q.material)
                    .unwrap_or(Material::AIR);
                let fed = w.grid.materials.get(fed).becomes.unwrap_or(fed);
                let material = match rc.makes {
                    crate::work::recipes::Makes::Fixed(m) => m,
                    crate::work::recipes::Makes::FromInput(_) if fed != Material::AIR => fed,
                    crate::work::recipes::Makes::FromInput(m) => m,
                };
                let drop = w.agents[i].pos;
                // A storied piece is its own thing from the start, not one of a stack (legend.rs).
                let id = if crate::legend::storied(rc.output.0) {
                    w.create_lone_item(
                        rc.output.0,
                        rc.output.1,
                        ItemPlace::Ground(drop),
                        quality,
                        "craft",
                    )
                } else {
                    w.create_item_of(
                        rc.output.0,
                        material,
                        rc.output.1,
                        ItemPlace::Ground(drop),
                        quality,
                        "craft",
                    )
                };
                if let Some(it) = w.items.iter_mut().find(|it| it.id == id) {
                    it.material = material;
                }
                if crate::legend::storied(rc.output.0) {
                    crate::legend::made(w, id, i);
                }
                if fey {
                    crate::systems::moods::fulfilled(w, i, id);
                }
                // A ring keeps the gem it was set with (C34).
                if rc.output.0 == ItemKind::Jewel {
                    let gem = d
                        .requirements
                        .get(1)
                        .map(|q| q.material)
                        .unwrap_or(Material::AIR);
                    let gem_name = w.grid.materials.get(gem).name.clone();
                    if let Some(s) = w
                        .items
                        .iter_mut()
                        .find(|it| it.id == id)
                        .and_then(|it| it.story.as_mut())
                    {
                        if gem != Material::AIR {
                            s.origin = format!("set with a {gem_name}");
                        }
                    }
                }
                w.agents[i].knowledge.note(
                    crate::mind::knowledge::Known::Item(id),
                    drop,
                    tick,
                    rc.output.0 as u16,
                );
                w.agents[i].practise(rc.skill, 0.5, &mut w.skill_gains);
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Minor,
                    EventKind::Crafted {
                        agent: who,
                        kind: rc.output.0,
                        tier: ItemKind::tier(quality),
                    },
                );
            }
            let _ = station;
        }
        DesignationKind::Cook => {
            // One carried raw food → one meal (quality from skill), dropped by the hearth: a
            // rabbit on a stick is a meal (FIXLOG 2026-10-20 #172, C62, the maintainer's call; it took
            // "2", which was 1 when one was carried). The food is what the plan picked up, not
            // the first cookable thing in hand.
            if let Some(ix) = carried_ingredient(w, i) {
                let id = w.items[ix].id;
                // The meal remembers what went into it (C34).
                let of = crate::world::material::food_of(w.items[ix].kind);
                w.consume_item(id, 1, "cook");
                let skill = w.agents[i].skills.level(Skill::Cooking);
                let drop = w.agents[i].pos;
                // Old hearth cooking (C13): better meals.
                let hearth = w.agents[i]
                    .techniques
                    .bonus(crate::mind::Technique::Hearthcraft);
                let mid = w.create_item_of(
                    ItemKind::Meal,
                    of,
                    1,
                    ItemPlace::Ground(drop),
                    (0.5 + skill / 30.0 + 0.2 * hearth).min(1.0),
                    "cook",
                );
                if hearth > 0.0 {
                    crate::systems::learn::witnessed(w, i, crate::mind::Technique::Hearthcraft);
                }
                w.agents[i].knowledge.note(
                    crate::mind::knowledge::Known::Item(mid),
                    drop,
                    tick,
                    ItemKind::Meal as u16,
                );
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Minor,
                    EventKind::Cooked {
                        agent: who,
                        item: mid,
                    },
                );
            } else {
                return false;
            }
        }
        DesignationKind::Fish => {
            if !crate::fish::has_water(w, d.pos) {
                return false;
            }
            crate::fish::caught(w, i, d.pos)
        }
        DesignationKind::Snare => {
            // A tile built over, flooded or already holding a snare takes none (#1936).
            if !crate::traps::site_ok(w, d.pos) {
                w.designations[dix].done = true;
                return false;
            }
            crate::traps::set(w, i, d.pos)
        }
        DesignationKind::Tame(beast) => {
            // A goat that has since been kept, or has died, is not tamed (#1938): the order is
            // spent and earns the tamer nothing.
            if !crate::livestock::tamed(w, i, beast) {
                w.designations[dix].done = true;
                return false;
            }
        }
        DesignationKind::Hunt(prey) => {
            // A body that is not a skeleton is not taken at a stroke (#423): only when the
            // hunter's blows leave too little of it to live; else it gets away.
            let caught = w
                .agents
                .iter()
                .position(|o| o.id == prey && o.alive)
                .filter(|&j| crate::systems::combat::hunted_down(w, i, j));
            if let Some(j) = caught {
                let species = w.agents[j].species;
                let ppos = w.agents[j].pos;
                if let Some((fight, cause)) = encounter_risk(species) {
                    let mut r = crate::rng::stream(
                        w.meta.seed,
                        &[crate::rng::purpose::AGENT_BIRTH, 0x4EA4, who.0 as u64, tick],
                    );
                    // A spear keeps a cornered beast at its length (C33).
                    let reach = crate::systems::arms::edge(w, i).map(|e| e.1).unwrap_or(0.0);
                    if crate::check::check(
                        w,
                        "work.apply_effect.2",
                        None,
                        &mut r,
                        crate::check::Mode::Float32(
                            fight
                                * (1.2 - w.agents[i].skills.level(Skill::Animals) / 25.0)
                                * (1.0 - 0.4 * reach.min(1.0)),
                        ),
                    )
                    .passed
                    {
                        let part = [
                            crate::body::Part::LEG_L,
                            crate::body::Part::LEG_R,
                            crate::body::Part::ARM_L,
                            crate::body::Part::ARM_R,
                        ][r.gen_range(0..4)];
                        let beast = w.agents[j].id;
                        crate::systems::health::wound(
                            w,
                            i,
                            part,
                            crate::body::WoundKind::Cut,
                            0.3 + r.gen::<f32>() * 0.3,
                            0.4,
                            cause,
                            Some(beast),
                        );
                    }
                }
                w.agents[j].alive = false;
                w.agents[j].death = Some("hunted".into());
                w.agents[i].fought_at = w.meta.tick;
                crate::systems::arms::struck_with(w, i, true);
                crate::creatures::slain(w, i, j);
                // A deer is a few days of food for a family, not a single sitting
                // (creatures::meat_units, shared with the carrion accounting #1691).
                let meat = crate::creatures::meat_units(w, j);
                let skill = w.agents[i].skills.level(Skill::Animals);
                let drop = w.agents[i].pos;
                // And its hide, for the tanner (C34).
                if let Some(h) = crate::world::material::hide_of(species) {
                    w.create_item_of(ItemKind::Hide, h, 1, ItemPlace::Ground(drop), 0.6, "hunt");
                }
                if meat > 0 {
                    let id = w.create_item(
                        ItemKind::RawMeat,
                        meat + (skill / 8.0) as u32,
                        ItemPlace::Ground(drop),
                        0.5 + skill / 40.0,
                        "hunt",
                    );
                    w.agents[i].knowledge.note(
                        crate::mind::knowledge::Known::Item(id),
                        drop,
                        tick,
                        ItemKind::RawMeat as u16,
                    );
                }
                w.agents[i].practise(Skill::Animals, 0.5, &mut w.skill_gains);
                w.events.push(
                    tick,
                    Some(ppos),
                    Severity::Notable,
                    EventKind::Hunted {
                        agent: who,
                        prey: format!("{species:?}").to_lowercase(),
                    },
                );
                // A beast's blood on the hands: now and then, beast fever (#328).
                let mut r = crate::rng::stream(
                    w.meta.seed,
                    &[crate::rng::purpose::AGENT_WORK, who.0 as u64, tick, 0xBEF3],
                );
                if rand::Rng::gen_bool(&mut r, 0.04) {
                    crate::systems::health::catch(w, i, crate::body::IllnessKind::BeastFever);
                }
            }
        }
        // TakeUp finishes at the destination without a productive work step.
        DesignationKind::TakeUp(_) => return false,
        DesignationKind::Haul | DesignationKind::FuelHearth(_) | DesignationKind::FuelLamp(_) => {}
    }
    if uses_tool(d.kind) && w.agents[i].tool.is_some() {
        crate::legend::used(w, i, d.kind);
    }
    // Its materials went into the work: nothing to give back when it is swept (#162).
    for r in w.designations[dix].requirements.iter_mut() {
        r.delivered = 0;
        r.lots.clear();
    }
    w.designations[dix].done = true;
    achieved
}

/// `at` if it is dry, else the first dry walkable tile beside it, else `at`: where a lot that
/// cannot be delivered is set down, never into standing water.
fn dry_spot(w: &World, at: crate::ids::TilePos) -> crate::ids::TilePos {
    if !w.grid.get(at).is_water() {
        return at;
    }
    (-1..=1)
        .flat_map(|dy| (-1..=1).map(move |dx| at.offset(dx, dy, 0)))
        .find(|&p| w.grid.walkable(p) && !w.grid.get(p).is_water())
        .unwrap_or(at)
}

/// Set the stack at `ix` down at `to`: into a stack there of the same kind and material while
/// both fit the kind's stack, averaging its quality and rot, else beside it. A thing with a
/// story is put down beside a stack, never into one, nor a stack into it: either way one story
/// would be lost or stand for many things (legend.rs).
pub fn put_down(w: &mut World, ix: usize, to: crate::ids::TilePos) {
    let id = w.items[ix].id;
    let n = w.items[ix].count;
    let kind = w.items[ix].kind;
    let storied = w.items[ix].story.is_some();
    let material = w.items[ix].material;
    let kept_by = w.items[ix].kept_by;
    if let Some(tx) = w.items.iter().position(|it| {
        !storied
            && it.story.is_none()
            && it.id != id
            // A household's stowed stack and the store's never merge (OST-378).
            && it.kept_by == kept_by
            // A rescued portion keeps its own exposure on return.
            && it.flood_ticks == w.items[ix].flood_ticks
            && it.place == ItemPlace::Ground(to)
            && it.kind == kind
            && it.material == material
            // Up to the kind's stack, as `create_item_of` merges (FIXLOG
            // 2026-10-20 #171, C62: hauls made stacks of twenty meals).
            && it.count + n <= kind.max_stack()
    }) {
        let (a, b) = (w.items[tx].count as f32, n as f32);
        w.items[tx].rot = (w.items[tx].rot * a + w.items[ix].rot * b) / (a + b);
        // As good as what went into it, on average (#171: it kept the
        // target's quality, so ten fine meals on ten crude made twenty crude).
        w.items[tx].quality = (w.items[tx].quality * a + w.items[ix].quality * b) / (a + b);
        w.items[tx].count += n;
        w.items.remove(ix);
    } else {
        w.items[ix].place = ItemPlace::Ground(to);
    }
}

/// work_cooldowns key: this person last meant to set a lamp below ground.
pub(crate) const LIGHT_KEY: u32 = 0x5000_0001;

/// Working in the dark below ground, someone sets about putting a lamp there: their own order,
/// unless a lamp stands or is wanted within five tiles, at most once in four hours.
fn want_light(w: &mut World, i: usize, here: crate::ids::TilePos) {
    // scaffold: forces LIGHT_KEY 4 * TICKS_PER_HOUR cooldown on proposing underground lamp.
    let tick = w.meta.tick;
    if w.agents[i]
        .work_cooldowns
        .get(&LIGHT_KEY)
        .is_some_and(|t| *t > tick)
    {
        return;
    }
    w.agents[i]
        .work_cooldowns
        .insert(LIGHT_KEY, tick + 4 * crate::time::TICKS_PER_HOUR);
    if w.policy.projects
        && w.designations
            .iter()
            .any(|d| !d.done && d.owner == Some(w.agents[i].id) && crate::initiative::is_project(d))
    {
        return;
    }
    let lamp_near = w
        .structures
        .iter()
        .any(|s| s.kind == StructureKind::Lamp && s.pos.z == here.z && s.pos.dist(here) <= 5)
        || w.designations.iter().any(|d| {
            !d.done
                && d.pos.z == here.z
                && d.pos.dist(here) <= 5
                && matches!(
                    d.kind,
                    DesignationKind::BuildStructure(StructureKind::Lamp, _)
                )
        });
    if lamp_near {
        return;
    }
    let spot = [(0, 1), (1, 0), (-1, 0), (0, -1), (1, 1), (-1, 1)]
        .iter()
        .map(|(dx, dy)| here.offset(*dx, *dy, 0))
        .find(|p| {
            w.grid.walkable(*p)
                && !w.grid.get(*p).is_water()
                && !w.waters.dry_channel(*p)
                && !w.structures.iter().any(|s| s.pos == *p)
                && !w.designations.iter().any(|d| !d.done && d.pos == *p)
        });
    let Some(at) = spot else { return };
    let mut d = crate::systems::settlement::make(
        w,
        DesignationKind::BuildStructure(StructureKind::Lamp, Material::WOOD),
        at,
        7,
    );
    d.owner = Some(w.agents[i].id);
    d.community = w.agents[i].community;
    w.designations.push(d);
    let who = w.agents[i].id;
    w.events.push(
        tick,
        Some(at),
        Severity::Minor,
        EventKind::Chose {
            agent: who,
            what: "set about putting a lamp where they work below".into(),
            because: "because it is too dark down there to see the rock".into(),
        },
    );
}

/// Record a find in the finder's community.
fn discover(
    w: &mut World,
    who: AgentId,
    at: crate::ids::TilePos,
    what: String,
    eid: crate::ids::EventId,
) {
    let Some(cid) = w
        .agents
        .iter()
        .find(|a| a.id == who)
        .and_then(|a| a.community)
    else {
        return;
    };
    if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
        // One record per thing found at a place: a tile can hold a cave and later a vein
        // (issue 28), but the same find is not recorded twice.
        if !c.discoveries.iter().any(|(k, p, _)| *p == at && *k == what) {
            c.discoveries.push((what, at, eid));
            if c.discoveries.len() > 64 {
                c.discoveries.remove(0);
            }
        }
    }
}

/// Move any agent standing on `pos` to the nearest walkable neighbour (not into walls): one
/// from which they can still walk home with `pos` closed, where there is one (#447, FIXLOG
/// 2026-10-28: a builder finishing a wall from its own tile was put off on the far side, on a
/// ledge the wall had been the only way off, and starved there). A builder steps off on the
/// home side.
pub fn displace_from(w: &mut World, pos: crate::ids::TilePos) {
    displace(w, pos, true);
}

/// A fire starting on `pos`, or still burning there, moves whoever and whatever stands on it to a
/// tile beside it, but never by the pocket rescue above: with every neighbour shut, nobody is
/// carried to open ground across rock or a floor, and what lay there stays where it is (#1606).
/// A diagonal step is never taken past a solid tile (#1930).
pub fn step_off_fire(w: &mut World, pos: crate::ids::TilePos) {
    displace(w, pos, false);
}

fn displace(w: &mut World, pos: crate::ids::TilePos, rescue: bool) {
    let open: Vec<crate::ids::TilePos> = [
        (0, 1),
        (1, 0),
        (0, -1),
        (-1, 0),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ]
    .iter()
    .map(|(dx, dy)| pos.offset(*dx, *dy, 0))
    .filter(|q| {
        // A fire's step aside is not taken diagonally past a solid tile (#1930): rock or a wall
        // on either side of the corner shuts it, as it does ordinary movement. A side that is
        // burning, deep water or a drop does not, so someone ringed by fire still gets out
        // across a corner. A builder's rescue is not bound by it, as before.
        let solid = |p: crate::ids::TilePos| !w.grid.in_bounds(p) || w.grid.get(p).is_solid();
        let corner = rescue
            || q.x == pos.x
            || q.y == pos.y
            || !(solid(crate::ids::TilePos::new(q.x, pos.y, pos.z))
                || solid(crate::ids::TilePos::new(pos.x, q.y, pos.z)));
        corner
            && w.grid.walkable(*q)
            && !w
                .designations
                .iter()
                .any(|d| d.pos == *q && !d.done && matches!(d.kind, DesignationKind::BuildWall(_)))
    })
    .collect();
    // No open tile touches it (a pocket walled in on every side, #197 case 8): the nearest open
    // tile within three, so nobody and nothing is left inside the wall.
    let open = if open.is_empty() && rescue {
        nearest_open(w, pos).into_iter().collect()
    } else {
        open
    };
    let Some(&first) = open.first() else {
        return;
    };
    let here: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].pos == pos)
        .collect();
    for i in here {
        let home = w.agents[i]
            .community
            .and_then(|c| w.communities.iter().find(|x| x.id == c))
            .map(|c| c.home)
            .unwrap_or(w.meta.founding_site);
        let q = open
            .iter()
            .copied()
            .find(|q| joined_home(w, *q, pos, home))
            .unwrap_or(first);
        let a = &mut w.agents[i];
        a.pos = q;
        a.from = q;
        a.move_total = 0;
        a.path.clear();
    }
    // Whatever lay there (logs from the trees felled to clear the site) is moved aside, so
    // nothing ends up inside a wall where nobody can reach it.
    for it in w.items.iter_mut() {
        if it.place == ItemPlace::Ground(pos) {
            it.place = ItemPlace::Ground(first);
        }
    }
}

/// The nearest walkable tile within three of `pos` (same level, then one level either way), not
/// one a wall is about to be built on: ties go to the lowest (z, y, x). None if all is rock.
fn nearest_open(w: &World, pos: crate::ids::TilePos) -> Option<crate::ids::TilePos> {
    let mut best: Option<(i32, crate::ids::TilePos)> = None;
    for dz in [0, 1, -1] {
        for dy in -3..=3 {
            for dx in -3..=3 {
                let q = pos.offset(dx, dy, dz);
                if q == pos || !w.grid.in_bounds(q) || !w.grid.walkable(q) {
                    continue;
                }
                if w.designations.iter().any(|d| {
                    d.pos == q && !d.done && matches!(d.kind, DesignationKind::BuildWall(_))
                }) {
                    continue;
                }
                let d = dx.abs().max(dy.abs()) + 2 * dz.abs();
                let key = (d, q.z, q.y, q.x);
                if best.is_none_or(|(bd, bq)| key < (bd, bq.z, bq.y, bq.x)) {
                    best = Some((d, q));
                }
            }
        }
    }
    best.map(|(_, q)| q)
}

/// Tiles walked out from a displaced person's landing before it is taken to be open country.
const JOINED_SEARCH: usize = 3000;

/// Whether someone at `from` can walk to `home` with `closed` shut (#447): a search over the
/// ground as it will be, which finds home, or walks out over more than `JOINED_SEARCH` tiles
/// (open country, not a ledge or a pocket).
fn joined_home(
    w: &World,
    from: crate::ids::TilePos,
    closed: crate::ids::TilePos,
    home: crate::ids::TilePos,
) -> bool {
    let mut seen = std::collections::BTreeSet::new();
    let mut queue = std::collections::VecDeque::new();
    seen.insert(from);
    queue.push_back(from);
    let mut nb = Vec::new();
    while let Some(p) = queue.pop_front() {
        if p == home || seen.len() > JOINED_SEARCH {
            return true;
        }
        crate::nav::step::neighbours(&w.grid, p, &mut nb);
        for s in &nb {
            if s.to != closed && seen.insert(s.to) {
                queue.push_back(s.to);
            }
        }
    }
    false
}

/// Items an agent carries that are not food (used by the renderer).
pub fn carried_kind(w: &World, who: AgentId) -> Option<ItemKind> {
    w.items
        .iter()
        .find(|it| it.place == ItemPlace::Carried(who))
        .map(|it| it.kind)
}

/// What a thing was built of: the material of the first stack delivered for it (C32, C56), or
/// what the order named when nothing was recorded (an old save, a built-in-place test).
fn built_of(d: &crate::work::Designation, named: Material) -> Material {
    d.requirements
        .first()
        .map(|q| q.material)
        .filter(|m| *m != Material::AIR)
        .unwrap_or(named)
}

#[cfg(test)]
mod construction_history_tests {
    use super::*;
    use crate::agents::Species;
    use crate::chronicle::Chronicle;
    use crate::ids::TilePos;
    use crate::work::Designation;
    use crate::world::gen::GenParams;
    use crate::Session;

    fn world() -> Session {
        let mut w = World::generate(952, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.meta.tick = 123;
        w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
        let mut s = Session::new(w, Chronicle::in_memory().unwrap());
        s.write_pending().unwrap();
        s
    }

    fn finish(w: &mut World, kind: DesignationKind, pos: TilePos) {
        let id = w.alloc_designation_id();
        w.designations.push(Designation {
            id,
            kind,
            pos,
            requirements: Vec::new(),
            work_left: 0,
            work_total: 1,
            max_workers: 1,
            priority: 1,
            created: w.tick(),
            failures: 0,
            done: false,
            community: None,
            owner: None,
        });
        apply_effect(w, w.agents.len() - 1, id, None);
    }

    #[test]
    fn completed_floors_are_recorded_at_the_cell_that_changed() {
        let mut s = world();
        let builder = s.world.agents.last().unwrap().id;
        let ground_order = TilePos::new(31, 31, 2);
        let ground = ground_order.offset(0, 0, -1);
        let upper = TilePos::new(36, 36, 3);
        let rejected = TilePos::new(40, 40, 3);
        s.world
            .grid
            .set(upper.offset(1, 0, -1), Tile::solid(Material::WOOD));
        assert!(crate::building::floor_supported(&s.world, upper));
        assert!(!crate::building::floor_supported(&s.world, rejected));
        let before = s.chronicle.count().unwrap();
        let tick = s.world.tick();
        let event_cursor = s.world.events.next_id;
        let event_count = s.world.events.pending.len();
        finish(
            &mut s.world,
            DesignationKind::BuildFloor(Material::STONE_BLOCK),
            ground_order,
        );
        finish(
            &mut s.world,
            DesignationKind::BuildFloor(Material::WOOD),
            upper,
        );
        finish(
            &mut s.world,
            DesignationKind::BuildFloor(Material::WOOD),
            rejected,
        );
        assert_eq!(s.world.grid.get(ground).material, Material::STONE_BLOCK);
        assert_eq!(s.world.grid.get(upper).shape, Shape::Floor);
        assert!(!s.world.built_of.contains_key(&rejected));
        assert_eq!(s.world.events.next_id, event_cursor);
        assert_eq!(s.world.events.pending.len(), event_count);
        assert_eq!(s.world.surface_builds.len(), 2);

        // A save and an ordinary writer call may see the same finished order. Both must
        // preserve attribution, and the same order must not create another row.
        let folder = tempfile::tempdir().unwrap();
        let slot = folder.path().join("before-flush.hfsave");
        crate::save::write(&s.world, &mut s.chronicle, &slot).unwrap();
        let (_, saved) = crate::save::read(&slot).unwrap();
        assert_eq!(saved.built_at(ground).unwrap(), Some((tick, builder)));
        s.write_pending().unwrap();
        s.write_pending().unwrap();
        let rows: i64 = s
            .chronicle
            .conn
            .query_row(
                "SELECT COUNT(*) FROM built_record WHERE surface_order IS NOT NULL",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(rows, 2);
        assert_eq!(s.chronicle.built_at(ground).unwrap(), Some((tick, builder)));
        assert_eq!(s.chronicle.built_at(upper).unwrap(), Some((tick, builder)));
        assert_eq!(s.chronicle.built_at(ground_order).unwrap(), None);
        assert!(
            crate::view::built::floor_below_line(&s.world, &s.chronicle, ground_order)
                .unwrap()
                .starts_with("Floor laid by ")
        );
        assert_eq!(s.chronicle.built_at(rejected).unwrap(), None);
        assert_eq!(s.chronicle.count().unwrap(), before);
    }

    #[test]
    fn roofs_keep_their_builder_separate_from_the_floor_and_stop_showing_after_removal() {
        let mut s = world();
        let floor_builder = s.world.agents.last().unwrap().id;
        let upper = TilePos::new(36, 36, 3);
        s.world
            .grid
            .set(upper.offset(1, 0, -1), Tile::solid(Material::WOOD));
        s.world
            .grid
            .set(upper.offset(1, 0, 0), Tile::solid(Material::WOOD));
        assert!(crate::building::floor_supported(&s.world, upper));
        assert!(crate::building::supported(&s.world, upper));
        let floor_tick = s.world.tick();
        finish(
            &mut s.world,
            DesignationKind::BuildFloor(Material::WOOD),
            upper,
        );
        s.world.meta.tick += 20;
        let roof_tick = s.world.tick();
        let roof_builder = s
            .world
            .spawn_agent(Species::Person, TilePos::new(30, 30, 2));
        let roof_name = s.world.agents.last().unwrap().name.clone();
        let before = s.chronicle.count().unwrap();
        finish(
            &mut s.world,
            DesignationKind::BuildRoof(Material::THATCH),
            upper,
        );
        s.write_pending().unwrap();

        assert_eq!(
            s.chronicle.built_at(upper).unwrap(),
            Some((floor_tick, floor_builder))
        );
        assert_eq!(
            s.chronicle.roof_builder_at(upper, roof_tick).unwrap(),
            Some(roof_builder)
        );
        assert_eq!(
            s.chronicle.roof_builder_at(upper, floor_tick).unwrap(),
            None
        );
        let roof_line = crate::view::built::roof_line(&s.world, &s.chronicle, upper).unwrap();
        assert!(
            roof_line.starts_with(&format!("Roof built by {roof_name},")),
            "{roof_line}"
        );
        assert_eq!(s.chronicle.count().unwrap(), before);
        s.world.roofs.remove(&upper);
        assert!(crate::view::built::roof_line(&s.world, &s.chronicle, upper).is_none());
        assert!(crate::view::built::line(&s.world, &s.chronicle, upper).is_some());
    }

    /// Guard tests for jobs finished on a tile gone invalid since planning (#1935-#1940).
    fn order(w: &mut World, kind: DesignationKind, pos: TilePos) -> bool {
        let id = w.alloc_designation_id();
        w.designations.push(Designation {
            id,
            kind,
            pos,
            requirements: Vec::new(),
            work_left: 0,
            work_total: 1,
            max_workers: 1,
            priority: 1,
            created: w.tick(),
            failures: 0,
            done: false,
            community: None,
            owner: None,
        });
        apply_effect(w, w.agents.len() - 1, id, None)
    }

    fn put(w: &mut World, kind: StructureKind, pos: TilePos) {
        let id = w.alloc_structure_id();
        w.structures.push(Structure {
            id,
            kind,
            pos,
            material: Material::WOOD,
            progress: 1.0,
            active: false,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        });
    }

    #[test]
    fn an_unsupported_roof_is_not_laid() {
        let mut s = world();
        let at = TilePos::new(45, 45, 3);
        assert!(!order(
            &mut s.world,
            DesignationKind::BuildRoof(Material::THATCH),
            at
        ));
        assert!(!s.world.roofs.contains_key(&at));
    }

    #[test]
    fn a_wall_or_bed_is_not_built_on_a_flooded_or_taken_tile() {
        let mut s = world();
        let wet = TilePos::new(40, 40, 2);
        let mut t = s.world.grid.get(wet);
        t.flags = TileFlags(t.flags.0 | TileFlags::WATER);
        s.world.grid.set(wet, t);
        if s.world.grid.get(wet).is_water() {
            assert!(!order(
                &mut s.world,
                DesignationKind::BuildWall(Material::WOOD),
                wet
            ));
            assert!(!order(
                &mut s.world,
                DesignationKind::BuildStructure(StructureKind::Bed, Material::WOOD),
                wet
            ));
        }
        let hearth = TilePos::new(42, 42, 2);
        put(&mut s.world, StructureKind::Hearth, hearth);
        assert!(!order(
            &mut s.world,
            DesignationKind::BuildWall(Material::WOOD),
            hearth
        ));
        assert!(!s.world.grid.get(hearth).is_solid());
        let wall = TilePos::new(43, 43, 2);
        s.world.grid.set(wall, Tile::solid(Material::WOOD));
        assert!(!order(
            &mut s.world,
            DesignationKind::BuildStructure(StructureKind::Table, Material::WOOD),
            wall
        ));
        let open = TilePos::new(44, 44, 2);
        assert!(order(
            &mut s.world,
            DesignationKind::BuildStructure(StructureKind::Table, Material::WOOD),
            open
        ));
    }

    #[test]
    fn engraving_needs_a_standing_wall() {
        let mut s = world();
        let open = TilePos::new(46, 46, 2);
        assert!(!order(&mut s.world, DesignationKind::Engrave, open));
        assert!(s.world.engravings.is_empty());
    }

    #[test]
    fn a_snare_is_not_set_in_a_wall_or_twice() {
        let mut s = world();
        let wall = TilePos::new(47, 47, 2);
        s.world.grid.set(wall, Tile::solid(Material::LIMESTONE));
        assert!(!order(&mut s.world, DesignationKind::Snare, wall));
        assert!(s.world.traps.is_empty());
        let open = TilePos::new(48, 48, 2);
        assert!(order(&mut s.world, DesignationKind::Snare, open));
        assert!(!order(&mut s.world, DesignationKind::Snare, open));
        assert_eq!(s.world.traps.len(), 1);
    }

    #[test]
    fn a_channel_is_not_cut_through_a_wall_or_a_hearth() {
        let mut s = world();
        let wall = TilePos::new(49, 49, 2);
        s.world.grid.set(wall, Tile::solid(Material::LIMESTONE));
        assert!(!order(&mut s.world, DesignationKind::DigChannel, wall));
        let hearth = TilePos::new(50, 50, 2);
        put(&mut s.world, StructureKind::Hearth, hearth);
        assert!(!order(&mut s.world, DesignationKind::DigChannel, hearth));
    }

    #[test]
    fn sowing_is_refused_in_a_wall_or_on_a_hearth() {
        let mut s = world();
        let wall = TilePos::new(51, 51, 2);
        s.world.grid.set(wall, Tile::solid(Material::LIMESTONE));
        assert!(!order(&mut s.world, DesignationKind::Sow, wall));
        let hearth = TilePos::new(52, 52, 2);
        put(&mut s.world, StructureKind::Hearth, hearth);
        assert!(!order(&mut s.world, DesignationKind::Sow, hearth));
        assert!(!s
            .world
            .plants
            .iter()
            .any(|p| p.pos == wall || p.pos == hearth));
    }

    #[test]
    fn harvest_mend_and_dig_earth_need_something_to_act_on() {
        let mut s = world();
        let at = TilePos::new(53, 53, 2);
        assert!(!order(&mut s.world, DesignationKind::Harvest, at));
        let gone = s.world.alloc_structure_id();
        assert!(!order(&mut s.world, DesignationKind::Mend(gone), at));
        s.world
            .grid
            .set(at.offset(0, 0, -1), Tile::solid(Material::WOOD));
        assert!(!order(&mut s.world, DesignationKind::DigEarth, at));
        // A seedling is not a harvest.
        let mut p = Plant::new(at, crate::plants::PlantKind::Grain, 0.02, 0);
        p.alive = true;
        s.world.plants.push(p);
        assert!(!order(&mut s.world, DesignationKind::Harvest, at));
        assert!(s.world.plants.iter().any(|p| p.pos == at && p.alive));
    }
}

#[cfg(test)]
mod wall_keeps_the_way_out_tests {
    use super::*;
    use crate::agents::Species;
    use crate::ids::TilePos;
    use crate::work::Designation;
    use crate::world::gen::GenParams;

    fn order(w: &mut World, kind: DesignationKind, pos: TilePos) -> DesignationId {
        let id = w.alloc_designation_id();
        w.designations.push(Designation {
            id,
            kind,
            pos,
            requirements: Vec::new(),
            work_left: 0,
            work_total: 1,
            max_workers: 1,
            priority: 1,
            created: w.tick(),
            failures: 0,
            done: false,
            community: None,
            owner: None,
        });
        id
    }

    /// Two people: a builder, and a neighbour standing at (31,30) with granite on their other
    /// three sides, so the wall going up at (30,30) is their last way out.
    fn pocket(neighbour_exit: bool) -> (World, TilePos) {
        let mut w = World::generate(1929, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        w.spawn_agent(Species::Person, TilePos::new(28, 30, 2));
        let n = w.spawn_agent(Species::Person, TilePos::new(31, 30, 2));
        let _ = n;
        for (x, y) in [(32, 30), (31, 29), (31, 31)] {
            if !(neighbour_exit && (x, y) == (32, 30)) {
                w.grid
                    .set(TilePos::new(x, y, 2), Tile::solid(Material::GRANITE));
            }
        }
        w.rebuild_caches();
        (w, TilePos::new(30, 30, 2))
    }

    #[test]
    fn a_wall_is_held_off_while_it_is_a_neighbours_last_way_out() {
        let (mut w, at) = pocket(false);
        let id = order(&mut w, DesignationKind::BuildWall(Material::WOOD), at);
        let builder = w.agents.len() - 2;
        let dix = w.designations.iter().position(|d| d.id == id).unwrap();
        w.designations[dix].work_left = 0;
        assert!(!apply_effect(&mut w, builder, id, None));
        assert!(!w.grid.get(at).is_solid());
        // The refusal may come right when the neighbour moves: the work is put back and
        // counted, and the order is not retired (it is not left live with nothing to do).
        let d = &w.designations[dix];
        assert_eq!(d.work_left, d.work_total);
        assert!(d.work_total > 0 && d.failures >= 3 && !d.done);
    }

    #[test]
    fn control_a_wall_goes_up_when_the_neighbour_has_another_way_out() {
        let (mut w, at) = pocket(true);
        let id = order(&mut w, DesignationKind::BuildWall(Material::WOOD), at);
        let builder = w.agents.len() - 2;
        assert!(apply_effect(&mut w, builder, id, None));
        assert!(w.grid.get(at).is_solid());
    }

    #[test]
    fn a_wall_is_not_held_off_for_an_animal_whose_last_way_out_it_is() {
        let (mut w, at) = pocket(false);
        let n = w.agents.len() - 1;
        w.agents[n].species = Species::Deer;
        let id = order(&mut w, DesignationKind::BuildWall(Material::WOOD), at);
        let builder = w.agents.len() - 2;
        assert!(apply_effect(&mut w, builder, id, None));
        assert!(w.grid.get(at).is_solid());
    }

    #[test]
    fn a_wall_is_not_raised_over_a_ramp() {
        let (mut w, _) = pocket(true);
        let ramp = TilePos::new(40, 40, 2);
        let mut t = Tile::solid(Material::GRANITE);
        t.shape = crate::world::Shape::RampUp;
        w.grid.set(ramp, t);
        let id = order(&mut w, DesignationKind::BuildWall(Material::WOOD), ramp);
        let builder = w.agents.len() - 2;
        let dix = w.designations.iter().position(|d| d.id == id).unwrap();
        w.designations[dix].work_left = 0;
        assert!(!apply_effect(&mut w, builder, id, None));
        assert_eq!(w.grid.get(ramp).shape, crate::world::Shape::RampUp);
        // A wall will never be raised over a ramp: the order is retired, not left to pull
        // workers back.
        assert!(w.designations[dix].done);
    }
}

#[cfg(test)]
mod wall_closes_pocket_tests {
    use super::*;
    use crate::agents::Species;
    use crate::ids::TilePos;
    use crate::work::Designation;
    use crate::world::gen::GenParams;

    const GAP: TilePos = TilePos::new(30, 30, 2);

    fn order(w: &mut World, kind: DesignationKind, pos: TilePos) -> DesignationId {
        let id = w.alloc_designation_id();
        w.designations.push(Designation {
            id,
            kind,
            pos,
            requirements: Vec::new(),
            work_left: 0,
            work_total: 1,
            max_workers: 1,
            priority: 1,
            created: w.tick(),
            failures: 0,
            done: false,
            community: None,
            owner: None,
        });
        id
    }

    /// A 3x3 yard west of `GAP` shut by granite on all sides except the gap tile, which also
    /// opens east to open ground. A builder stands east; `inside` puts a person in the yard.
    fn yard(inside: bool, second_exit: bool) -> (World, usize) {
        let mut w = World::generate(1946, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        let builder = w.spawn_agent(Species::Person, GAP.offset(3, 0, 0));
        if inside {
            w.spawn_agent(Species::Person, GAP.offset(-3, 0, 0));
        }
        for x in 25..=29 {
            for y in 27..=33 {
                let edge = x == 25 || x == 29 || y == 27 || y == 33;
                if edge && (x, y) != (29, 30) && !(second_exit && (x, y) == (25, 30)) {
                    w.grid
                        .set(TilePos::new(x, y, 2), Tile::solid(Material::GRANITE));
                }
            }
        }
        w.grid
            .set(GAP.offset(0, -1, 0), Tile::solid(Material::GRANITE));
        w.grid
            .set(GAP.offset(0, 1, 0), Tile::solid(Material::GRANITE));
        w.rebuild_caches();
        let i = w.agents.iter().position(|a| a.id == builder).unwrap();
        (w, i)
    }

    fn wall(w: &mut World, i: usize) -> bool {
        let id = order(w, DesignationKind::BuildWall(Material::WOOD), GAP);
        apply_effect(w, i, id, None)
    }

    #[test]
    fn a_wall_that_would_shut_a_person_into_a_pocket_is_held_off() {
        let (mut w, i) = yard(true, false);
        assert!(!wall(&mut w, i));
        assert!(!w.grid.get(GAP).is_solid());
    }

    #[test]
    fn control_an_empty_pocket_is_closed() {
        let (mut w, i) = yard(false, false);
        assert!(wall(&mut w, i));
    }

    #[test]
    fn control_a_pocket_with_another_way_out_is_closed() {
        let (mut w, i) = yard(true, true);
        assert!(wall(&mut w, i));
    }

    #[test]
    fn control_a_door_still_to_be_built_leaves_the_pocket_open() {
        let (mut w, i) = yard(true, false);
        order(&mut w, DesignationKind::BuildDoor, TilePos::new(27, 28, 2));
        assert!(wall(&mut w, i));
    }
}

#[cfg(test)]
mod fetch_water_tests {
    use super::*;
    use crate::ids::TilePos;
    use crate::work::Designation;
    use crate::world::gen::GenParams;

    /// A community with a barrel, a bucket and water near; an order to fetch water at the barrel.
    fn staged() -> (World, usize, DesignationId, crate::ids::CommunityId) {
        let mut w = World::generate(1937, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        let home = TilePos::new(30, 30, 2);
        let cid = w.found_community(home);
        let who = w.spawn_agent(crate::agents::Species::Person, home);
        let i = w.agents.iter().position(|a| a.id == who).unwrap();
        w.agents[i].community = Some(cid);
        w.place_structure(
            StructureKind::Barrel,
            home.offset(1, 0, 0),
            Material::WOOD,
            true,
        );
        w.create_item_of(
            crate::items::ItemKind::Bucket,
            Material::WOOD,
            1,
            crate::items::ItemPlace::Ground(home),
            0.6,
            "test",
        );
        w.place_structure(
            StructureKind::Well,
            home.offset(6, 6, 0),
            Material::STONE_BLOCK,
            true,
        );
        w.rebuild_caches();
        let id = w.alloc_designation_id();
        w.designations.push(Designation {
            id,
            kind: DesignationKind::FetchWater,
            pos: home.offset(1, 0, 0),
            requirements: Vec::new(),
            work_left: 0,
            work_total: 1,
            max_workers: 1,
            priority: 1,
            created: w.tick(),
            failures: 0,
            done: false,
            community: Some(cid),
            owner: None,
        });
        (w, i, id, cid)
    }

    fn water(w: &World, cid: crate::ids::CommunityId) -> u32 {
        w.communities.iter().find(|c| c.id == cid).unwrap().water
    }

    /// The worker fills the vessel at the well, if it can be filled, and is back at the barrel.
    fn fill_and_return(w: &mut World, i: usize, id: DesignationId, cid: crate::ids::CommunityId) {
        let home = w.communities[0].home;
        let well = home.offset(6, 6, 0);
        w.agents[i].pos = well.offset(1, 0, 0);
        let source = crate::water::DrinkSource::Well(well);
        let drawn = crate::water::fill(w, i, source, cid);
        w.agents[i].pos = home;
        w.agents[i].activity = Activity::Working {
            plan: crate::work::plan::Plan {
                designation: id,
                steps: vec![Step::Fill { source, drawn }],
                cursor: 0,
                label: String::new(),
            },
        };
    }

    #[test]
    fn control_a_fetch_with_barrel_source_and_vessel_pours_a_vessel() {
        let (mut w, i, id, cid) = staged();
        fill_and_return(&mut w, i, id, cid);
        assert!(apply_effect(&mut w, i, id, None));
        assert_eq!(water(&w, cid), crate::water::VESSEL);
    }

    #[test]
    fn a_fetch_after_the_barrel_and_vessel_are_gone_makes_no_water() {
        let (mut w, i, id, cid) = staged();
        fill_and_return(&mut w, i, id, cid);
        w.structures.retain(|s| s.kind != StructureKind::Barrel);
        w.items
            .retain(|it| it.kind != crate::items::ItemKind::Bucket);
        assert!(!apply_effect(&mut w, i, id, None));
        assert_eq!(water(&w, cid), 0);
        // With the barrel gone for good the order is retired, not left live to pull workers.
        assert!(w.designations.iter().find(|d| d.id == id).unwrap().done);
    }

    #[test]
    fn a_fetch_with_only_the_vessel_gone_is_put_back_and_counted() {
        let (mut w, i, id, cid) = staged();
        w.items
            .retain(|it| it.kind != crate::items::ItemKind::Bucket);
        fill_and_return(&mut w, i, id, cid);
        assert!(!apply_effect(&mut w, i, id, None));
        assert_eq!(water(&w, cid), 0);
        let d = w.designations.iter().find(|d| d.id == id).unwrap();
        assert!(!d.done && d.failures >= 3 && d.work_left == d.work_total);
    }
}
