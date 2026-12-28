//! Build a concrete plan for one designation from one agent's point of view: what to pick
//! up, where to carry it, where to stand, what to work on. Targets come from the agent's
//! knowledge (items it has seen) and the world's designations (community knowledge, which
//! members share). Returns the plan and the keys it must lease.

use crate::ids::{AgentId, TilePos};
use crate::items::ItemPlace;
use crate::mind::knowledge::Known;
use crate::structures::StructureKind;
use crate::work::{Designation, DesignationKind, Plan, ResKey, Step};
use crate::world_state::World;

pub struct Planned {
    pub plan: Plan,
    pub keys: Vec<ResKey>,
    /// Estimated ticks (for the lease expiry).
    pub estimate: u32,
}

pub(crate) fn stand_tile(w: &World, from: TilePos, target: TilePos) -> Option<TilePos> {
    let g = &w.grid;
    let nav = w.nav.as_ref()?;
    // The target itself only if a way leads there (#553, FIXLOG 2026-11-01): a walkable site
    // with no way to it was taken as the place to stand, so a wall order on a ledge no one could
    // climb to was planned, and failed at the walk, again and again (seed 3: 709 "cannot reach"
    // in 50 days). Unreachable, a tile beside it is looked for as for any solid target.
    let viable = |p| {
        g.walkable(p)
            && nav.reach(from, p)
            && (w.policy.version < 3 || !w.policy.learning || !g.over_head(p) || g.over_head(from))
    };
    if viable(target) {
        return Some(target);
    }
    let mut best: Option<(i32, TilePos)> = None;
    for (dx, dy) in [
        (0, 1),
        (1, 0),
        (0, -1),
        (-1, 0),
        (1, 1),
        (-1, 1),
        (1, -1),
        (-1, -1),
    ] {
        let q = target.offset(dx, dy, 0);
        if viable(q) {
            let d = from.dist(q);
            if best.map(|b| d < b.0).unwrap_or(true) {
                best = Some((d, q));
            }
        }
    }
    best.map(|b| b.1)
}

/// Where a person at `from` stands to take up water for a fire at `fire` and where they stand to
/// throw it: beside the nearest water, then beside the flame. `None` when either place cannot be
/// reached. The planner's Douse plan and the offer to fight a fire both ask this one question
/// (#2062, D363), so a fire the plan could never reach is not offered, taken up and failed again.
pub(crate) fn douse_route(w: &World, from: TilePos, fire: TilePos) -> Option<(TilePos, TilePos)> {
    let nav = w.nav.as_ref()?;
    let src = crate::systems::settlement::water_source_near(w, fire, 25)?;
    let at_water = stand_tile(w, from, src)?;
    let stand = stand_tile(w, at_water, fire)?;
    (nav.reach(from, at_water) && nav.reach(at_water, stand)).then_some((at_water, stand))
}

/// Whether they carry one of `kind`, or know of one they could go and pick up.
pub(crate) fn has_or_knows_of(w: &World, who: AgentId, kind: crate::items::ItemKind) -> bool {
    w.items
        .iter()
        .any(|it| it.kind == kind && it.place == ItemPlace::Carried(who))
        || w.agents
            .iter()
            .find(|a| a.id == who)
            .is_some_and(|a| find_known_item(w, who, a.pos, kind, None, false).is_some())
}

/// Nearest known, unreserved ground stack of `kind` reachable from `from`.
fn find_known_item(
    w: &World,
    who: AgentId,
    from: TilePos,
    kind: crate::items::ItemKind,
    want: Option<crate::world::Material>,
    exclude_sites: bool,
) -> Option<(crate::ids::ItemId, TilePos, u32)> {
    let a = w.agents.iter().find(|a| a.id == who)?;
    let nav = w.nav.as_ref()?;
    let mut best: Option<(i32, crate::ids::ItemId, TilePos, u32)> = None;
    for it in &w.items {
        if it.kind != kind || want.is_some_and(|m| it.material != m) {
            continue;
        }
        let ItemPlace::Ground(p) = it.place else {
            continue;
        };
        let Some(memory) = a.knowledge.get(Known::Item(it.id)) else {
            continue;
        };
        // A known stack can have moved since the last sighting. Revisit
        // the remembered place. PickUp verifies the item on arrival and
        // records the contradiction if it is no longer there.
        let p = if w.policy.learning { memory.pos } else { p };
        if !w.reservations.is_free_for(ResKey::Item(it.id), who) || !pickup_possible(w, a, p) {
            continue;
        }
        // Not material lying on another build site; but a roof is built overhead, so what lies
        // on the floor under a roof order is free (felled logs inside a cleared house site were
        // locked by its roof orders, timber for the roof included). What a bench has made lies
        // on the bench's tile, under its next order, and is free too: an order's own inputs
        // are used up as they are brought (C67: the planks sawn for the walls sat at the bench).
        if exclude_sites && locked_by_work(w, p, true) {
            continue;
        }
        if !nav.reach(from, p) {
            continue;
        }
        let d = from.dist(p);
        if best.map(|b| d < b.0).unwrap_or(true) {
            best = Some((d, it.id, p, it.count));
        }
    }
    best.map(|b| (b.1, b.2, b.3))
}

pub(crate) fn on_work_site(w: &World, p: TilePos) -> bool {
    locked_by_work(w, p, false)
}

/// Whether an order other than the free kinds stands on `p`. With `as_input` (the goods are
/// wanted as the input of another order) a `TakeUp` order is one of the free kinds too
/// (OST-525): what lies where someone is going to pick up a set of clothes is not material
/// locked to that order. So are a `Sow` and an `Uproot` order, whoever asks (#1907, #1921): the
/// field job needs the plot, not the planks, cloth, fibre or surplus crop that lie on it, and
/// it takes its seed from a stack it finds itself.
fn locked_by_work(w: &World, p: TilePos, as_input: bool) -> bool {
    w.designations.iter().any(|d| {
        if d.pos != p || d.done {
            return false;
        }
        if as_input && matches!(d.kind, DesignationKind::TakeUp(_)) {
            return false;
        }
        !matches!(
            d.kind,
            DesignationKind::Haul
                | DesignationKind::BuildRoof(_)
                | DesignationKind::ClearRoof
                | DesignationKind::Craft(_)
                // A worn stockpile is mended where the planks lie (OST-308): what
                // is on it is the store, not material locked to the mending.
                | DesignationKind::Mend(_)
                // Nor is anything lying on a floor being swept (OST-820).
                | DesignationKind::Sweep(_)
                // Nor on a plot to be sown or uprooted (#1907, #1921).
                | DesignationKind::Sow
                | DesignationKind::Uproot
        )
    })
}

// Physical admission is the same as movement's. Never use it to
// discover a stack or redirect the traveller to its live position.
pub(crate) fn pickup_possible(w: &World, a: &crate::agents::Agent, pos: TilePos) -> bool {
    w.policy.version < 3
        || !w.policy.learning
        || (!crate::experience::avoiding(w, a, pos)
            && w.grid.in_bounds(pos)
            && (!w.grid.over_head(pos) || w.grid.over_head(a.pos)))
}

/// A moving animal can be followed while in sight. Once lost, a worker
/// has only their own last sighting, and can see when that place is empty.
pub(crate) fn sighting(w: &World, a: &crate::agents::Agent, who: AgentId) -> Option<TilePos> {
    // scaffold: forces animal/patient sighting expires at 15 * TICKS_PER_MINUTE.
    let sight = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
    let visible = |p: TilePos| {
        a.pos.z == p.z
            && a.pos.dist(p) <= sight
            && crate::mind::perception::line_of_sight(&w.grid, a.pos, p)
    };
    if let Some(beast) = w
        .agents
        .iter()
        .find(|o| o.id == who && o.alive && visible(o.pos))
    {
        return Some(beast.pos);
    }
    let last = a.knowledge.get(Known::Agent(who))?;
    (w.meta.tick.saturating_sub(last.seen_tick) < 15 * crate::time::TICKS_PER_MINUTE
        // A remembered location must never count as physical contact,
        // even when an actor is one floor directly above the animal.
        && a.pos.z==last.pos.z && a.pos.dist(last.pos)>1 && !visible(last.pos))
    .then_some(last.pos)
}

pub(crate) fn hearth_at(w: &World, pos: TilePos) -> Option<&crate::structures::Structure> {
    w.structures
        .iter()
        .find(|s| s.pos == pos && s.kind == StructureKind::Hearth)
}

/// A walkable stance does not establish that the fire can be used. Check the
/// station's own level and tile, including water stacked across two levels.
pub(crate) fn cooking_hearth(
    w: &World,
    pos: TilePos,
) -> Result<crate::ids::StructureId, &'static str> {
    let hearth = hearth_at(w, pos).ok_or("the hearth is gone")?;
    hearth.hearth_status(&w.grid)?;
    Ok(hearth.id)
}

/// Why a finished-or-not station cannot be worked at now (#1682): not built, ruined, or under
/// water. Whether it must be lit is the recipe's own matter and is not asked here.
fn station_fault(w: &World, s: &crate::structures::Structure) -> Option<&'static str> {
    if s.progress < 1. {
        Some("it is unfinished")
    } else if s.condition <= 0. {
        Some("it is ruined")
    } else if w.grid.over_head(s.pos) {
        Some("it is under water")
    } else {
        None
    }
}

/// The station a crafting order is worked at, if it can be worked at now.
fn workshop(w: &World, d: &Designation) -> Option<crate::ids::StructureId> {
    let DesignationKind::Craft(recipe) = d.kind else {
        return None;
    };
    if recipe == crate::work::recipes::SPLIT_FIREWOOD {
        return splitting_bench(w, d.pos);
    }
    let kind = crate::work::recipes::recipe(recipe).station;
    w.structures
        .iter()
        .find(|s| s.pos == d.pos && s.kind == kind && station_fault(w, s).is_none())
        .map(|s| s.id)
}

/// Why a crafting order's station, which is there but cannot be used, cannot be used. A
/// splitting bench is read by the rule splitting itself admits on (#1903).
pub(crate) fn workshop_fault(w: &World, d: &Designation) -> Option<String> {
    let DesignationKind::Craft(recipe) = d.kind else {
        return None;
    };
    let splitting = recipe == crate::work::recipes::SPLIT_FIREWOOD;
    let kind = if splitting {
        StructureKind::Workbench
    } else {
        crate::work::recipes::recipe(recipe).station
    };
    let mut at = w
        .structures
        .iter()
        .filter(|s| s.pos == d.pos && s.kind == kind);
    let first = at.next()?;
    if workshop(w, d).is_some() {
        return None;
    }
    let why = if splitting {
        splitting_fault(w, first)
    } else {
        station_fault(w, first)
    };
    why.map(|why| format!("the workstation here is not usable: {why}"))
}

/// Why a workbench cannot be split at: the same four things `splitting_bench` asks, in the words
/// `station_fault` uses, with standing water short of a flood told apart (#1903).
fn splitting_fault(w: &World, s: &crate::structures::Structure) -> Option<&'static str> {
    if s.progress < 1. {
        Some("it is unfinished")
    } else if s.condition <= 0. {
        Some("it is ruined")
    } else if w.grid.over_head(s.pos) {
        Some("it is under water")
    } else if w.grid.get(s.pos).is_water() {
        Some("it stands in water")
    } else {
        None
    }
}

/// A batch belongs to the workbench where it was started.
pub(crate) fn splitting_bench(w: &World, at: TilePos) -> Option<crate::ids::StructureId> {
    w.structures
        .iter()
        .find(|s| {
            s.pos == at
                && s.kind == StructureKind::Workbench
                && s.progress >= 1.
                && s.condition > 0.
                && !w.grid.get(at).is_water()
        })
        .map(|s| s.id)
}

pub(crate) fn repair_bench(
    w: &World,
    a: &crate::agents::Agent,
    at: TilePos,
) -> Option<crate::ids::StructureId> {
    let c = w
        .communities
        .iter()
        .find(|c| Some(c.id) == a.community && !c.dissolved)?;
    if !crate::systems::settlement::Here::of(w, c.id, c.home).holds(at) || w.grid.get(at).is_water()
    {
        return None;
    }
    w.structures
        .iter()
        .find(|s| {
            s.kind == StructureKind::Workbench
                && s.pos == at
                && s.progress >= 1.
                && s.condition > 0.
                && a.knowledge
                    .get(Known::Structure(s.id))
                    .is_some_and(|b| b.pos == at && b.confidence > 0.)
                && w.reservations.is_free_for(ResKey::Station(s.id), a.id)
        })
        .map(|s| s.id)
}

/// Seed is one harvested unit. Only flax also requires a particular material.
pub(crate) fn seed_for(
    w: &World,
    pos: TilePos,
) -> Option<(crate::items::ItemKind, Option<crate::world::Material>)> {
    let crate::plants::Gives::Crop(kind, mat) =
        crate::systems::plants::crop_for(w, pos).lore().gives
    else {
        return None;
    };
    Some((kind, (mat != crate::world::Material::AIR).then_some(mat)))
}

pub(crate) fn ready(w: &World, a: &crate::agents::Agent, d: &Designation) -> bool {
    if d.kind == DesignationKind::Sow {
        return plan_for(w, a.id, d)
            .is_some_and(|p| p.keys.iter().all(|&k| w.reservations.is_free_for(k, a.id)));
    }
    if !supported(w, d) {
        return false;
    }
    if w.policy.version >= 4 {
        match d.kind {
            DesignationKind::Tame(id) | DesignationKind::Hunt(id) => {
                return sighting(w, a, id)
                    .and_then(|p| stand_tile(w, a.pos, p))
                    .is_some()
            }
            DesignationKind::TakeLimb(id) | DesignationKind::Unbind(id) => {
                return w
                    .agents
                    .iter()
                    .find(|o| o.id == id && o.alive)
                    .and_then(|p| stand_tile(w, a.pos, p.pos))
                    .is_some();
            }
            DesignationKind::Cook
            | DesignationKind::Haul
            | DesignationKind::FuelHearth(_)
            | DesignationKind::FuelLamp(_) => {
                return plan_for(w, a.id, d)
                    .is_some_and(|p| p.keys.iter().all(|&k| w.reservations.is_free_for(k, a.id)))
            }
            DesignationKind::Craft(_) => {
                let Some(id) = workshop(w, d) else {
                    return false;
                };
                // Another worker may deliver ingredients while the bench is occupied.
                if d.missing_wants().next().is_none()
                    && !w.reservations.is_free_for(ResKey::Station(id), a.id)
                {
                    return false;
                }
            }
            _ => {}
        }
    }
    if let DesignationKind::MendTool(id) = d.kind {
        return d.owner == Some(a.id)
            && w.reservations.is_free_for(ResKey::Item(id), a.id)
            && crate::legend::can_mend(w, a, id)
            && repair_bench(w, a, d.pos).is_some()
            && stand_tile(w, a.pos, d.pos).is_some();
    }
    if d.kind == DesignationKind::Haul {
        return pickup_possible(w, a, d.pos)
            && w.nav.as_ref().is_some_and(|n| n.reach(a.pos, d.pos))
            && w.items
                .iter()
                .find(|it| {
                    it.place == ItemPlace::Ground(d.pos) && !crate::legend::kept_treasure(w, it)
                })
                .is_some_and(|it| w.reservations.is_free_for(ResKey::Item(it.id), a.id));
    }
    // Owners can discover a shortage by trying their own projects. Those
    // attempts feed the decision to ask the community for help.
    if d.owner == Some(a.id) && d.failures < 2 {
        return true;
    }
    d.missing_wants()
        .next()
        .is_none_or(|(kind, _, want)| find_known_item(w, a.id, a.pos, kind, want, true).is_some())
}

/// Why an order to harvest, dig earth, mend, quarry, cut stairs, clear a roof or sweep has nothing
/// left to act on (#1940): no plant there that gives anything when cut, or a field crop not yet
/// ripe; no clay, mud or sand below the tile; the thing to be mended gone; no rock left at the
/// tile to quarry or to cut stairs in; no snow on the roofs within reach; or a floor with no dirt
/// on it. `None` while the order's target stands. Planning asks it, the work asks it again before
/// it makes any progress, and the sweep lets go of an order nobody holds for which it says so.
pub(crate) fn target_gone(w: &World, d: &Designation) -> Option<&'static str> {
    match d.kind {
        DesignationKind::Fish if !crate::fish::has_water(w, d.pos) => Some("the water has gone"),
        DesignationKind::Harvest if harvest_target(w, d.pos).is_none() => {
            Some("nothing there is ready to cut")
        }
        DesignationKind::DigEarth if earth_at(w, d.pos).is_none() => {
            Some("there is no clay or sand to dig here")
        }
        DesignationKind::Mend(sid) if !w.structures.iter().any(|s| s.id == sid) => {
            Some("the thing to mend is gone")
        }
        DesignationKind::Mine | DesignationKind::DigStairs
            if w.grid.get(d.pos).shape != crate::world::Shape::Wall =>
        {
            Some("there is no rock left to cut here")
        }
        DesignationKind::ClearRoof if !snow_in_reach(w, d.pos) => {
            Some("there is no snow left to clear")
        }
        DesignationKind::Sweep(heart) if !crate::houses::dirty(w, heart) => {
            Some("there is nothing to sweep")
        }
        _ => None,
    }
}

/// Whether any roof within reach of the ladder at `pos` (the tiles the work of clearing a roof
/// takes the snow from, #1940) has snow lying on it.
pub(crate) fn snow_in_reach(w: &World, pos: TilePos) -> bool {
    w.roofs
        .iter()
        .any(|(p, r)| p.z == pos.z && p.dist(pos) <= 3 && r.snow > 0.0)
}

/// The plant a Harvest order at `pos` would cut: a living plant there that gives something when
/// cut, and, if it is a field crop, one that is ripe (#1940; settlement posts a crop's harvest
/// only then). A wild plant is cut at any growth here: what it yields is a separate matter.
pub(crate) fn harvest_target(w: &World, pos: TilePos) -> Option<usize> {
    use crate::plants::Gives;
    w.plants.iter().position(|p| {
        p.pos == pos
            && p.alive
            && if p.kind.is_crop() {
                p.mature()
            } else {
                // A seedling is not cut for fibre, dye or medicine (#1923).
                p.cuttable()
                    && matches!(
                        p.kind.lore().gives,
                        Gives::Fibre(_) | Gives::Dye(_) | Gives::Medicine
                    )
            }
    })
}

/// What a DigEarth order digs from the ground below `pos`, if that ground is still clay, wet
/// soil, mud or sand (#1940; C34).
pub(crate) fn earth_at(
    w: &World,
    pos: TilePos,
) -> Option<(crate::items::ItemKind, crate::world::Material)> {
    use crate::items::ItemKind;
    use crate::world::Material;
    match w.grid.get(pos.offset(0, 0, -1)).material {
        Material::WET_SOIL | Material::MUD | Material::CLAY => {
            Some((ItemKind::Clay, Material::CLAY))
        }
        Material::SAND => Some((ItemKind::Sand, Material::SAND)),
        _ => None,
    }
}

/// Why a wall, door, roof or structure cannot be finished at its tile as things stand (#1935):
/// a roof that no standing wall holds, a tile that is under water, and, for a structure, ground
/// that is shut in rock. Another structure already standing there bars a wall, a door or a
/// structure alike. `None` while the site takes the build. The planner turns such an order away,
/// the work asks again at the site and when it completes, and a structure order nobody holds is
/// let go by the sweep. A roof that waits for its wall and a wall or door whose site is wet or
/// taken stay on the board, as an order for a roof laid out from walls not yet built always has.
pub(crate) fn site_fault(w: &World, d: &Designation) -> Option<&'static str> {
    match d.kind {
        // A roof is laid out from the walls: a tile nothing would hold yet waits its turn.
        DesignationKind::BuildRoof(_) => {
            (!crate::building::supported(w, d.pos)).then_some("no wall holds the roof")
        }
        DesignationKind::BuildWall(_)
        | DesignationKind::BuildDoor
        | DesignationKind::BuildStructure(..) => {
            if w.grid.get(d.pos).is_water() || crate::systems::hazards::under_water(w, d.pos) {
                return Some("the site is under water");
            }
            if matches!(d.kind, DesignationKind::BuildStructure(..)) && !w.grid.walkable(d.pos) {
                return Some("the site is shut in");
            }
            w.structures
                .iter()
                .any(|s| s.pos == d.pos)
                .then_some("something already stands there")
        }
        _ => None,
    }
}

fn supported(w: &World, d: &Designation) -> bool {
    if target_gone(w, d).is_some() {
        return false;
    }
    if site_fault(w, d).is_some() {
        return false;
    }
    if matches!(d.kind, DesignationKind::BuildFloor(_)) {
        let current = w.grid.get(d.pos);
        let under = w.grid.get(d.pos.offset(0, 0, -1));
        let ground_floor = under.shape == crate::world::Shape::Wall
            && !under.flags.has(crate::world::TileFlags::DOOR);
        let stair = current.shape.connects_up() || current.shape.connects_down();
        if !ground_floor && (stair || !crate::building::floor_supported(w, d.pos)) {
            return false;
        }
    }
    if matches!(d.kind, DesignationKind::BuildStairs(_))
        && crate::building::built_stair_shapes(w, d.pos).is_none()
    {
        return false;
    }
    true
}

/// A remote order can still be worth checking. Only reject the site from
/// here if the worker can actually see that the wood source is missing.
pub(crate) fn visibly_empty_chop(w: &World, a: &crate::agents::Agent, d: &Designation) -> bool {
    if d.kind != DesignationKind::Chop || a.pos.z != d.pos.z || a.activity.is_asleep() {
        return false;
    }
    let range = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
    range > 0
        && a.pos.dist(d.pos) <= range
        && crate::mind::perception::line_of_sight(&w.grid, a.pos, d.pos)
        && crate::plants::wood_source(w, d.pos).is_none()
}

pub fn plan_for(w: &World, who: AgentId, d: &Designation) -> Option<Planned> {
    if !supported(w, d) {
        return None;
    }
    let a = w.agents.iter().find(|a| a.id == who)?;
    if visibly_empty_chop(w, a, d) {
        return None;
    }
    let from = a.pos;
    let nav = w.nav.as_ref()?;
    let mut keys = vec![ResKey::Designation(d.id)];
    let mut steps = Vec::new();
    let estimate: u32;
    match d.kind {
        DesignationKind::MendTool(id) => {
            if d.owner != Some(who)
                || !w.reservations.is_free_for(ResKey::Item(id), who)
                || !crate::legend::can_mend(w, a, id)
            {
                return None;
            }
            let bench = repair_bench(w, a, d.pos)?;
            let stand = stand_tile(w, from, d.pos)?;
            keys.extend([ResKey::Station(bench), ResKey::Item(id)]);
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: Some(bench),
            });
            estimate = from.dist(stand) as u32 * 6 + d.work_left * 2 + 200;
        }
        DesignationKind::FuelLamp(id) if w.lamp_ticks.contains_key(&id) => {
            if !crate::systems::fuel::lamp_needs_attention(w, id, d.pos) {
                return None;
            }
            let stand = stand_tile(w, from, d.pos)?;
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            estimate = from.dist(stand) as u32 * 6 + 200;
        }
        DesignationKind::FuelHearth(id) | DesignationKind::FuelLamp(id) => {
            use crate::items::ItemKind;
            let fuels: &[ItemKind] = match d.kind {
                DesignationKind::FuelLamp(_)
                    if crate::systems::fuel::lamp_needs_attention(w, id, d.pos) =>
                {
                    &[ItemKind::Firewood]
                }
                DesignationKind::FuelHearth(_) if crate::systems::fuel::needed(w, id, d.pos) => {
                    &[ItemKind::Firewood, ItemKind::Log]
                }
                _ => return None,
            };
            let (kind, (item, p, _)) = fuels
                .iter()
                .copied()
                .find_map(|k| find_known_item(w, who, from, k, None, true).map(|v| (k, v)))?;
            let stand = stand_tile(w, p, d.pos)?;
            keys.push(ResKey::Item(item));
            steps.push(Step::GoTo {
                to: p,
                adjacent: false,
            });
            steps.push(Step::PickUp { item, count: 1 });
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::DropAt {
                to: d.pos,
                kind,
                for_site: Some(d.id),
            });
            estimate = (from.dist(p) + p.dist(stand)) as u32 * 6 + 200;
        }
        DesignationKind::TakeUp(id) => {
            // The destination is the remembered tile. A moved set must not
            // silently redirect the wearer to its new position.
            if d.owner != Some(who)
                || a.clothes_wear > 0.25
                || !w.reservations.is_free_for(ResKey::Item(id), who)
                || !w.grid.walkable(d.pos)
                || !nav.reach(from, d.pos)
                || !pickup_possible(w, a, d.pos)
            {
                return None;
            }
            keys.push(ResKey::Item(id));
            steps.push(Step::GoTo {
                to: d.pos,
                adjacent: false,
            });
            estimate = from.dist(d.pos) as u32 * 6 + 200;
        }
        DesignationKind::Haul => {
            // The stack at d.pos goes to the nearest stockpile tile with room.
            // Not a living keeper's treasure lying among the stacks (OST-387), and not rubbish
            // someone carried to the midden (OST-541).
            let mut stacks = w.items.iter().filter(|it| {
                it.place == ItemPlace::Ground(d.pos)
                    && !crate::legend::kept_treasure(w, it)
                    && !crate::systems::midden::discarded(w, it, d.pos)
            });
            let (it, target) = if w.policy.version >= 4 {
                stacks.find_map(|it| {
                    if !w.reservations.is_free_for(ResKey::Item(it.id), who) {
                        return None;
                    }
                    Some((
                        it,
                        stockpile_slot(w, who, it.kind, it.story.is_some(), d.pos)?,
                    ))
                })?
            } else {
                let it = stacks.next()?;
                (
                    it,
                    stockpile_slot(w, who, it.kind, it.story.is_some(), d.pos)?,
                )
            };
            if !w.reservations.is_free_for(ResKey::Item(it.id), who)
                || !nav.reach(from, d.pos)
                || !pickup_possible(w, a, d.pos)
            {
                return None;
            }

            keys.push(ResKey::Item(it.id));
            keys.push(ResKey::Tile(target));
            steps.push(Step::GoTo {
                to: d.pos,
                adjacent: false,
            });
            // What they can carry of it (#422); the rest is hauled on another trip.
            steps.push(Step::PickUp {
                item: it.id,
                count: it.count.min(a.load(it.kind)),
            });
            steps.push(Step::GoTo {
                to: target,
                adjacent: false,
            });
            steps.push(Step::DropAt {
                to: target,
                kind: it.kind,
                for_site: None,
            });
            estimate = (from.dist(d.pos) + d.pos.dist(target)) as u32 * 6 + 200;
        }
        DesignationKind::Douse => {
            // To the water, then to the fire's edge, then throw.
            let (at_water, stand) = douse_route(w, from, d.pos)?;
            steps.push(Step::GoTo {
                to: at_water,
                adjacent: false,
            });
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate =
                (from.dist(at_water) + at_water.dist(stand)) as u32 * 6 + d.work_left * 2 + 100;
        }
        DesignationKind::FetchWater => {
            // To the nearest water (#433), fill the vessel, then to the store and pour. The
            // order is for a barrel that stands (#1937), and the water is not that barrel's own.
            let cid = d.community.or(a.community)?;
            let home = w
                .communities
                .iter()
                .find(|c| c.id == cid && !c.dissolved)?
                .home;
            if crate::water::barrel(w, home) != Some(d.pos) {
                return None;
            }
            let src = crate::water::nearest_for_store(w, d.pos, 40, cid)?;
            let at_water = src.stand;
            let stand = stand_tile(w, at_water, d.pos)?;
            if !nav.reach(from, at_water) || !nav.reach(at_water, stand) {
                return None;
            }
            steps.push(Step::GoTo {
                to: at_water,
                adjacent: false,
            });
            steps.push(Step::Fill {
                source: src.drink_from,
                drawn: 0,
            });
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate =
                (from.dist(at_water) + at_water.dist(stand)) as u32 * 6 + d.work_left * 2 + 100;
        }
        DesignationKind::Tend(patient) => {
            // A poultice in hand, then to the patient's side.
            let trace = std::env::var("HF_TRACE_TEND").is_ok();
            let Some(p) = w.agents.iter().find(|o| o.id == patient && o.alive) else {
                if trace {
                    eprintln!("tend: no patient");
                }
                return None;
            };
            let Some(stand) = stand_tile(w, from, p.pos) else {
                if trace {
                    eprintln!("tend: no stand tile by {:?}", p.pos);
                }
                return None;
            };
            // Poultices may sit on a tile with a haul order; that is still where they are.
            // With none to be had, they go and nurse the patient all the same (#418).
            let poultice =
                find_known_item(w, who, from, crate::items::ItemKind::Poultice, None, false)
                    .filter(|(_, ipos, _)| nav.reach(from, *ipos) && nav.reach(*ipos, stand));
            if poultice.is_none() && trace {
                eprintln!("tend: no known free poultice for {who:?}; nursing");
            }
            if !nav.reach(from, stand) {
                if trace {
                    eprintln!("tend: unreachable {from:?} -> {stand:?}");
                }
                return None;
            }
            let mut via = from;
            if let Some((iid, ipos, _)) = poultice {
                keys.push(ResKey::Item(iid));
                steps.push(Step::GoTo {
                    to: ipos,
                    adjacent: false,
                });
                steps.push(Step::PickUp {
                    item: iid,
                    count: 1,
                });
                via = ipos;
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = (from.dist(via) + via.dist(stand)) as u32 * 6 + d.work_left * 2 + 200;
        }
        DesignationKind::TakeLimb(patient) | DesignationKind::Unbind(patient) => {
            let p = w.agents.iter().find(|o| o.id == patient && o.alive)?;
            let stand = stand_tile(w, from, p.pos)?;
            if !nav.reach(from, stand) {
                return None;
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = from.dist(stand) as u32 * 6 + d.work_left * 2 + 200;
        }
        DesignationKind::Hunt(prey) => {
            let pos = if w.policy.version >= 4 {
                sighting(w, a, prey)?
            } else {
                w.agents.iter().find(|o| o.id == prey && o.alive)?.pos
            };
            let stand = stand_tile(w, from, pos)?;
            if !nav.reach(from, stand) {
                return None;
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = from.dist(stand) as u32 * 6 + 600;
        }
        DesignationKind::Tame(beast) => {
            let pos = if w.policy.version >= 4 {
                sighting(w, a, beast)?
            } else {
                w.agents.iter().find(|o| o.id == beast && o.alive)?.pos
            };
            let stand = stand_tile(w, from, pos)?;
            if !nav.reach(from, stand) {
                return None;
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = from.dist(stand) as u32 * 6 + 600;
        }
        DesignationKind::Snare => {
            let stand = stand_tile(w, from, d.pos)?;
            if !nav.reach(from, stand) {
                return None;
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = from.dist(stand) as u32 * 6 + d.work_left * 2;
        }
        DesignationKind::Fish => {
            // From the bank beside the water (#299).
            let stand = stand_tile(w, from, d.pos)?;
            if !nav.reach(from, stand) {
                return None;
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = from.dist(stand) as u32 * 6 + d.work_left * 2;
        }
        DesignationKind::DigStairs => {
            // Stand on the tile above the rock and dig down.
            let stand = d.pos.offset(0, 0, 1);
            if !w.grid.walkable(stand) || !nav.reach(from, stand) {
                return None;
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = from.dist(stand) as u32 * 6 + d.work_left * 2 + 200;
        }
        DesignationKind::Chop
        | DesignationKind::Mine
        | DesignationKind::Harvest
        | DesignationKind::DigEarth
        | DesignationKind::DigChannel
        | DesignationKind::Engrave
        | DesignationKind::ClearRoof
        | DesignationKind::Uproot
        | DesignationKind::Study(_)
        | DesignationKind::Sweep(_)
        | DesignationKind::BeatOut => {
            let stand = stand_tile(w, from, d.pos)?;
            if !nav.reach(from, stand) {
                return None;
            }
            if matches!(
                d.kind,
                DesignationKind::Chop | DesignationKind::Harvest | DesignationKind::Uproot
            ) {
                keys.push(ResKey::Plant(d.pos));
            }
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = from.dist(stand) as u32 * 6 + d.work_left * 2 + 200;
        }
        DesignationKind::Sow => {
            if w.plants.iter().any(|p| p.alive && p.pos == d.pos) {
                return None;
            }
            // Seed does not take in bare rock or ore (#1611), nor on a tile under water, shut in
            // rock or built on (#1939), and is not sown there.
            if !crate::plants::sowable(w, d.pos) {
                return None;
            }
            let (kind, want) = seed_for(w, d.pos)?;
            let (item, p, _) = find_known_item(w, who, from, kind, want, true)?;
            let stand = stand_tile(w, p, d.pos)?;
            keys.push(ResKey::Item(item));
            keys.push(ResKey::Plant(d.pos));
            steps.push(Step::GoTo {
                to: p,
                adjacent: false,
            });
            steps.push(Step::PickUp { item, count: 1 });
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: None,
            });
            estimate = (from.dist(p) + p.dist(stand)) as u32 * 6 + d.work_left * 2 + 200;
        }
        DesignationKind::Cook => {
            // Bring raw food to the hearth, then cook: one makes a meal (#172).
            let hearth = cooking_hearth(w, d.pos).ok()?;
            let stand = stand_tile(w, from, d.pos)?;
            let raw = crate::items::COOKABLE.iter().find_map(|k| {
                find_known_item(w, who, from, *k, None, true).filter(|(lot, p, _)| {
                    crate::systems::plants::spare_seed(
                        w,
                        *p,
                        *lot,
                        *k,
                        crate::world::Material::AIR,
                        Some(who),
                    ) > 0
                })
            })?;
            keys.push(ResKey::Item(raw.0));
            keys.push(ResKey::Station(hearth));
            steps.push(Step::GoTo {
                to: raw.1,
                adjacent: false,
            });
            steps.push(Step::PickUp {
                item: raw.0,
                count: 1,
            });
            steps.push(Step::GoTo {
                to: stand,
                adjacent: false,
            });
            steps.push(Step::Work {
                designation: d.id,
                station: Some(hearth),
            });
            estimate = (from.dist(raw.1) + raw.1.dist(stand)) as u32 * 6 + d.work_left * 2 + 200;
        }
        DesignationKind::BuildWall(_)
        | DesignationKind::BuildDoor
        | DesignationKind::BuildStairs(_)
        | DesignationKind::BuildFloor(_)
        | DesignationKind::BuildRoof(_)
        | DesignationKind::BuildStructure(..)
        | DesignationKind::Mend(_)
        | DesignationKind::Craft(_) => {
            if matches!(d.kind, DesignationKind::Craft(_)) {
                workshop(w, d)?;
            }
            if let Some((kind, need, want)) = d.missing_wants().next() {
                // Deliver materials first: one trip per stack.
                // Of the wood they build of, if it is to hand (their way of building, C58).
                let way = match (d.kind, d.community) {
                    (
                        DesignationKind::BuildWall(_)
                        | DesignationKind::BuildDoor
                        | DesignationKind::BuildStairs(_)
                        | DesignationKind::BuildFloor(_),
                        Some(cid),
                    ) if kind == crate::items::ItemKind::Log && want.is_none() => {
                        crate::systems::settlement::building_way(w, cid).and_then(|(m, _)| m)
                    }
                    _ => None,
                };
                let (iid, ipos, have) = way
                    .and_then(|m| find_known_item(w, who, from, kind, Some(m), true))
                    .map_or_else(|| find_known_item(w, who, from, kind, want, true), Some)?;
                if d.kind == DesignationKind::Craft(crate::work::recipes::ALE)
                    && crate::systems::plants::spare_seed(
                        w,
                        ipos,
                        iid,
                        kind,
                        crate::world::Material::AIR,
                        Some(who),
                    ) < need
                {
                    return None;
                }
                let take = have.min(need).min(a.load(kind));
                keys.push(ResKey::Item(iid));
                let stand = stand_tile(w, from, d.pos)?;
                steps.push(Step::GoTo {
                    to: ipos,
                    adjacent: false,
                });
                steps.push(Step::PickUp {
                    item: iid,
                    count: take,
                });
                steps.push(Step::GoTo {
                    to: stand,
                    adjacent: false,
                });
                steps.push(Step::DropAt {
                    to: d.pos,
                    kind,
                    for_site: Some(d.id),
                });
                estimate = (from.dist(ipos) + ipos.dist(stand)) as u32 * 6 + 200;
            } else {
                let stand = stand_tile(w, from, d.pos)?;
                if !nav.reach(from, stand) {
                    return None;
                }
                let station = if w.policy.version >= 4
                    || d.kind == DesignationKind::Craft(crate::work::recipes::SPLIT_FIREWOOD)
                {
                    workshop(w, d)
                } else if let DesignationKind::Craft(_) = d.kind {
                    w.structures.iter().find(|s| s.pos == d.pos).map(|s| s.id)
                } else {
                    None
                };
                if let Some(sid) = station {
                    keys.push(ResKey::Station(sid));
                }
                steps.push(Step::GoTo {
                    to: stand,
                    adjacent: false,
                });
                steps.push(Step::Work {
                    designation: d.id,
                    station,
                });
                estimate = from.dist(stand) as u32 * 6 + d.work_left * 2 + 200;
            }
        }
    }
    let label = match (
        &d.kind,
        steps.iter().any(|s| matches!(s, Step::PickUp { .. })),
        steps.iter().any(|s| matches!(s, Step::Work { .. })),
    ) {
        (DesignationKind::FuelHearth(_) | DesignationKind::FuelLamp(_), _, _) => d.label(),
        (DesignationKind::Haul, _, _) => "hauling to the stockpile".to_string(),
        (DesignationKind::Cook, _, _) => "cooking".to_string(),
        (_, true, false) => format!("fetching materials for the {}", d.label()),
        (k, _, _) => match k {
            DesignationKind::Chop => "felling a tree".into(),
            DesignationKind::ClearRoof => "clearing snow off the roof".into(),
            DesignationKind::Uproot => "clearing the field".into(),
            DesignationKind::Study(_) => "studying something from the old region".into(),
            DesignationKind::MendTool(_) => "mending a tool".into(),
            DesignationKind::Mend(_) => "mending".into(),
            DesignationKind::Sweep(_) => "sweeping the floor".into(),
            DesignationKind::TakeUp(_) => "going to change clothes".into(),
            DesignationKind::Mine => "quarrying stone".into(),
            DesignationKind::DigStairs => "digging the shaft".into(),
            DesignationKind::Hunt(_) => "hunting".into(),
            DesignationKind::Fish => "fishing".into(),
            DesignationKind::Snare => "setting a snare".into(),
            DesignationKind::Tame(_) => "taming".into(),
            DesignationKind::Sow => format!(
                "sowing {}",
                crate::systems::plants::crop_for(w, d.pos).label()
            ),
            DesignationKind::Harvest => "harvesting".into(),
            DesignationKind::DigEarth => "digging clay".into(),
            DesignationKind::DigChannel => "digging a channel".into(),
            DesignationKind::Engrave => "carving the wall".into(),
            DesignationKind::Craft(_) => format!("making {}", d.label()),
            DesignationKind::Tend(_) => "tending the sick".into(),
            DesignationKind::TakeLimb(_) => "taking a limb".into(),
            DesignationKind::Unbind(_) => "lifting a curse".into(),
            DesignationKind::BeatOut => d.label(),
            DesignationKind::BuildStructure(kind, _) => format!("building the {}", kind.noun()),
            DesignationKind::Douse => "fighting the fire".into(),
            DesignationKind::FetchWater => "fetching water".into(),
            _ => format!("building the {}", d.label()),
        },
    };
    Some(Planned {
        plan: Plan {
            designation: d.id,
            steps,
            cursor: 0,
            label,
        },
        keys,
        estimate,
    })
}

/// Whether a lot of `kind` fits on a stockpile tile holding `here`: nothing, or one stack of the
/// same kind with room. A thing with a story never stacks (legend.rs): it wants an empty tile.
fn fits_on(here: &[&crate::items::Item], kind: crate::items::ItemKind, storied: bool) -> bool {
    here.is_empty()
        || (!storied
            && here.len() == 1
            && here[0].story.is_none()
            && here[0].kind == kind
            && here[0].count < kind.max_stack())
}

/// Whether the stockpile tile `at` can still take a lot of `kind` as `stockpile_slot` plans it
/// (#1917): a finished stockpile there, on dry ground, empty or holding one stack of the same
/// kind with room. Asked again when the porter arrives, when the tile may have flooded, been
/// taken down or been filled since the lot was picked up.
pub fn stockpile_takes(
    w: &World,
    at: TilePos,
    kind: crate::items::ItemKind,
    storied: bool,
) -> bool {
    w.structures
        .iter()
        .any(|s| s.kind == StructureKind::Stockpile && s.progress >= 1.0 && s.pos == at)
        && !w.grid.get(at).is_water()
        && fits_on(
            &w.items
                .iter()
                .filter(|it| it.place == ItemPlace::Ground(at))
                .collect::<Vec<_>>(),
            kind,
            storied,
        )
}

/// A stockpile tile that is empty or already holds the same kind with room, nearest to `near`.
/// A thing with a story never stacks (legend.rs): it wants an empty tile, and a tile holding
/// one takes nothing else.
pub(crate) fn stockpile_slot(
    w: &World,
    who: AgentId,
    kind: crate::items::ItemKind,
    storied: bool,
    near: TilePos,
) -> Option<TilePos> {
    let nav = w.nav.as_ref()?;
    let mut best: Option<(i32, TilePos)> = None;
    for s in w
        .structures
        .iter()
        .filter(|s| s.kind == StructureKind::Stockpile && s.progress >= 1.0)
    {
        // Nothing is put down in standing water (#405).
        if !w.reservations.is_free_for(ResKey::Tile(s.pos), who)
            || !nav.reach(near, s.pos)
            || w.grid.get(s.pos).is_water()
        {
            continue;
        }
        let here: Vec<&crate::items::Item> = w
            .items
            .iter()
            .filter(|it| it.place == ItemPlace::Ground(s.pos))
            .collect();
        if !fits_on(&here, kind, storied) {
            continue;
        }
        // Food belongs in the cool store below ground when the community has one.
        let cellar_bonus = if kind.is_food() && s.pos.z < near.z {
            30
        } else {
            0
        };
        let d = near.dist(s.pos) + if here.is_empty() { 2 } else { 0 } - cellar_bonus;
        if best.map(|b| d < b.0).unwrap_or(true) {
            best = Some((d, s.pos));
        }
    }
    best.map(|b| b.1)
}
