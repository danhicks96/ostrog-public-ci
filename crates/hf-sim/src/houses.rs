//! Houses grown from what a household needs (C67). A house is the floor its builders claimed,
//! a tile at a time over the ground they found, until there was room for those it was for; its
//! walls are whatever closes that floor in, and its door faces home. A household that outgrows
//! its house claims more floor beside it, and the old wall between gets a door. Nothing here
//! is a template: the shape is the ground's and the household's (the maintainer, 2026-10-21: everything
//! built after the colonists arrive is grown, not set down whole).
//!
//! Houses from saves before C67 have no recorded floor: they are the 7×6 they were built as.

use std::collections::{BTreeMap, BTreeSet};

use crate::ids::{CommunityId, TilePos};
use crate::society::HousePlan;
use crate::world::Shape;
use crate::world_state::World;

/// The largest floor a house grows to, annexes and all.
pub const MAX_FLOOR: usize = 64;

const N4: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];

/// The plan of the house at `origin`: its recorded floor, or for an old house the 7×6 it was.
pub fn plan(w: &World, origin: TilePos) -> HousePlan {
    w.communities
        .iter()
        .find_map(|c| {
            let k = c.house_sites.iter().position(|o| *o == origin)?;
            c.house_plans
                .get(k)
                .filter(|p| !p.floor.is_empty())
                .cloned()
        })
        .unwrap_or_else(|| old_plan(origin))
}

/// The house whose floor `p` is on, when a finished chest stands in it (OST-378): what is set
/// down there is stowed with the household's things, and is theirs. The community, and the
/// house's index in its `house_sites`.
pub fn chest_house_at(w: &World, p: TilePos) -> Option<(CommunityId, u16)> {
    for c in &w.communities {
        for (k, origin) in c.house_sites.iter().enumerate() {
            let old;
            let plan = match c.house_plans.get(k).filter(|h| !h.floor.is_empty()) {
                Some(h) => h,
                None => {
                    old = old_plan(*origin);
                    &old
                }
            };
            let inside = |q: TilePos| plan.floor.contains(&q) || plan.upper_floor.contains(&q);
            if !inside(p) {
                continue;
            }
            let chest = w.structures.iter().any(|s| {
                s.kind == crate::structures::StructureKind::Chest
                    && s.progress >= 1.0
                    && inside(s.pos)
            });
            if chest {
                return Some((c.id, k as u16));
            }
        }
    }
    None
}

/// The 7×6 every house was before C67, `origin` its north-west corner.
pub fn old_plan(origin: TilePos) -> HousePlan {
    let mut floor = Vec::new();
    for y in 1..5 {
        for x in 1..6 {
            floor.push(origin.offset(x, y, 0));
        }
    }
    HousePlan {
        floor,
        doors: vec![origin.offset(3, 5, 0)],
        ..HousePlan::default()
    }
}

/// The wall line round a floor: every tile touching it, corners too, that is not floor. Each
/// with whether it is a corner (it touches the floor only at a diagonal), which goes up first.
pub fn walls(floor: &[TilePos]) -> Vec<(TilePos, bool)> {
    let set: BTreeSet<TilePos> = floor.iter().copied().collect();
    let mut ring: BTreeMap<TilePos, bool> = BTreeMap::new();
    for f in floor {
        for dy in -1..=1 {
            for dx in -1..=1 {
                let q = f.offset(dx, dy, 0);
                if set.contains(&q) {
                    continue;
                }
                let side = dx == 0 || dy == 0;
                let e = ring.entry(q).or_insert(true);
                if side {
                    *e = false;
                }
            }
        }
    }
    ring.into_iter().collect()
}

/// The tile of the floor nearest its middle: where the house is said to be.
pub fn heart(floor: &[TilePos]) -> Option<TilePos> {
    let n = floor.len() as i32;
    if n == 0 {
        return None;
    }
    let (sx, sy) = floor.iter().fold((0, 0), |a, p| (a.0 + p.x, a.1 + p.y));
    floor
        .iter()
        .copied()
        .min_by_key(|p| ((p.x * n - sx).pow(2) + (p.y * n - sy).pow(2), *p))
}

/// Whether every tile of the house's wall line stands (a door counts).
pub fn complete(w: &World, plan: &HousePlan) -> bool {
    walls(&plan.floor)
        .iter()
        .all(|(q, _)| w.grid.get(*q).shape == Shape::Wall)
}

/// How far apart beds stand for a community's bodies: the next bed no nearer than this many
/// tiles. Two for most; three for a big folk (half again the reference body's mass or more).
pub fn bed_gap(w: &World, cid: CommunityId) -> i32 {
    let Some(c) = w.communities.iter().find(|c| c.id == cid) else {
        return 2;
    };
    let (n, sum) = w
        .agents
        .iter()
        .filter(|a| a.alive && c.members.contains(&a.id))
        .fold((0u32, 0.0f32), |a, ag| (a.0 + 1, a.1 + ag.mass_kg()));
    if n > 0 && sum / n as f32 >= 1.5 * crate::genetics::REFERENCE_KG {
        3
    } else {
        2
    }
}

/// Where things go inside a house, worked out from its floor and doors: the beds, farthest
/// from a door first and `gap` apart; the stair down to a cellar, on the farthest floor left;
/// and the rest, the `ground`, for the table, its seats and the chest. The tiles just inside a
/// door stay clear, and nothing but a bed takes a bed spot, so a house keeps every bed it
/// has room for (OST-315).
pub struct Layout {
    pub beds: Vec<TilePos>,
    pub stair: Option<TilePos>,
    /// Where tables would go in the empty house: the first on the ground tile with the most
    /// room for seats round it (the nearest the door of those), and a second, with seats of
    /// its own, for a household the first cannot seat (OST-315). Used to size a house before
    /// it is built; a lived-in house is furnished by `fittings_to_post`.
    pub table: Vec<TilePos>,
    /// The seats of each table in `table`: ground orthogonally beside it, in the same order.
    pub seats: Vec<Vec<TilePos>>,
    /// The floor a table, a seat or the chest may stand on, nearest the door first: not a bed
    /// spot, the stair or a tile just inside a door.
    pub ground: Vec<TilePos>,
}

impl Layout {
    /// Up to `n` seats, the first table's before the second's, each with the index of the
    /// table it is beside (OST-315).
    pub fn seats_for(&self, n: usize) -> Vec<(usize, TilePos)> {
        self.seats
            .iter()
            .enumerate()
            .flat_map(|(t, ss)| ss.iter().map(move |s| (t, *s)))
            .take(n)
            .collect()
    }
}

/// The seats a household of `sleepers` wants: one each, up to six, and one at an empty house's
/// table (OST-315).
pub fn seats_wanted(sleepers: usize) -> usize {
    sleepers.clamp(1, 6)
}

/// Who sleeps in a house: its beds, standing or ordered, on the ground floor and the upper
/// room both (OST-315).
pub fn sleepers_in(w: &World, plan: &HousePlan) -> usize {
    use crate::structures::StructureKind as K;
    use crate::work::DesignationKind as D;
    let inside = |p: &TilePos| plan.floor.contains(p) || plan.upper_floor.contains(p);
    w.structures
        .iter()
        .filter(|s| s.kind == K::Bed && inside(&s.pos))
        .count()
        + w.designations
            .iter()
            .filter(|d| matches!(d.kind, D::BuildStructure(K::Bed, _)) && inside(&d.pos))
            .count()
}

/// The ground tile, nearest the door, with the most `open` tiles orthogonally beside it, and
/// at least `least` of them; `None` if no open tile has that many.
fn best_table(ground: &[TilePos], open: impl Fn(TilePos) -> bool, least: usize) -> Option<TilePos> {
    let room = |t: TilePos| N4.iter().filter(|(x, y)| open(t.offset(*x, *y, 0))).count();
    // `ground` is in door order, so the first of the most-seated wins a tie.
    ground
        .iter()
        .copied()
        .filter(|t| open(*t) && room(*t) >= least)
        .rev()
        .max_by_key(|t| room(*t))
}

fn beside(a: TilePos, b: TilePos) -> bool {
    a.z == b.z && (a.x - b.x).abs() + (a.y - b.y).abs() == 1
}

pub fn layout(plan: &HousePlan, gap: i32) -> Layout {
    let inside: BTreeSet<TilePos> = plan
        .doors
        .iter()
        .flat_map(|d| N4.iter().map(move |(x, y)| d.offset(*x, *y, 0)))
        .collect();
    let to_door = |p: TilePos| plan.doors.iter().map(|d| p.dist(*d)).min().unwrap_or(0);
    let mut far: Vec<TilePos> = plan
        .floor
        .iter()
        .copied()
        .filter(|p| !inside.contains(p))
        .collect();
    far.sort_by_key(|p| (std::cmp::Reverse(to_door(*p)), *p));
    let mut beds: Vec<TilePos> = Vec::new();
    for p in &far {
        if beds
            .iter()
            .all(|b| (b.x - p.x).abs().max((b.y - p.y).abs()) >= gap)
        {
            beds.push(*p);
        }
    }
    let rest: Vec<TilePos> = far.iter().copied().filter(|p| !beds.contains(p)).collect();
    let stair = rest.first().copied();
    let mut ground: Vec<TilePos> = rest.iter().copied().filter(|p| Some(*p) != stair).collect();
    ground.sort_by_key(|p| (to_door(*p), *p));
    // OST-315: the tables of the empty house and the seats round them.
    let set: BTreeSet<TilePos> = ground.iter().copied().collect();
    let mut used: BTreeSet<TilePos> = BTreeSet::new();
    let mut table: Vec<TilePos> = Vec::new();
    let mut seats: Vec<Vec<TilePos>> = Vec::new();
    for least in [0, 1] {
        let open = |q: TilePos| set.contains(&q) && !used.contains(&q);
        let Some(t) = best_table(&ground, open, least) else {
            break;
        };
        used.insert(t);
        let ss: Vec<TilePos> = N4
            .iter()
            .map(|(x, y)| t.offset(*x, *y, 0))
            .filter(|q| set.contains(q) && !used.contains(q))
            .collect();
        used.extend(ss.iter().copied());
        table.push(t);
        seats.push(ss);
    }
    Layout {
        beds,
        stair,
        table,
        seats,
        ground,
    }
}

/// Where the planner would set a house's first table now: the open ground tile with the most
/// room for seats round it, counting seats already there (OST-315). `None` once a table stands
/// or is ordered on the floor, or if no ground is open. Step 6b and the table census both
/// read this.
pub fn table_spot(w: &World, plan: &HousePlan, gap: i32) -> Option<TilePos> {
    let f = Fittings::of(w, plan, gap);
    if !f.tables.is_empty() {
        return None;
    }
    f.first_table()
}

/// What stands or is ordered on a house's floor, as step 6b sees it (OST-315).
struct Fittings {
    lay: Layout,
    /// Tiles a fitting cannot be planned on: a structure, or an order to build one. Any other
    /// order (a floor, a roof, clearing snow, a haul) is soon done; step 6b waits for it to
    /// clear before posting on that tile, but it does not move the plan.
    taken: BTreeSet<TilePos>,
    tables: Vec<TilePos>,
    seats: Vec<TilePos>,
    chests: usize,
}

impl Fittings {
    fn of(w: &World, plan: &HousePlan, gap: i32) -> Fittings {
        use crate::structures::StructureKind as K;
        use crate::work::DesignationKind as D;
        let floor: BTreeSet<TilePos> = plan.floor.iter().copied().collect();
        let mut taken = BTreeSet::new();
        let mut tables = Vec::new();
        let mut seats = Vec::new();
        let mut chests = 0;
        let mut note = |k: K, p: TilePos| {
            taken.insert(p);
            match k {
                K::Table => tables.push(p),
                K::Stool | K::Chair => seats.push(p),
                K::Chest => chests += 1,
                _ => {}
            }
        };
        for s in w.structures.iter().filter(|s| floor.contains(&s.pos)) {
            note(s.kind, s.pos);
        }
        for d in w.designations.iter().filter(|d| floor.contains(&d.pos)) {
            if let D::BuildStructure(k, _) = d.kind {
                note(k, d.pos);
            }
        }
        tables.sort();
        tables.dedup();
        seats.sort();
        seats.dedup();
        Fittings {
            lay: layout(plan, gap),
            taken,
            tables,
            seats,
            chests,
        }
    }

    fn open(&self, q: TilePos) -> bool {
        self.lay.ground.contains(&q) && !self.taken.contains(&q)
    }

    /// The first table's tile: the most room round it, a seat already there counting as room.
    fn first_table(&self) -> Option<TilePos> {
        let room = |q: TilePos| self.open(q) || self.seats.contains(&q);
        let open = |q: TilePos| self.open(q);
        let ground = &self.lay.ground;
        let score = |t: TilePos| N4.iter().filter(|(x, y)| room(t.offset(*x, *y, 0))).count();
        ground
            .iter()
            .copied()
            .filter(|t| open(*t))
            .rev()
            .max_by_key(|t| score(*t))
    }
}

/// What step 6b of the settlement should order next to furnish a house: a table, a stool
/// beside a table for each who sleeps there (up to six), and a chest (OST-315). Only what is
/// missing is ordered, counting what stands or is ordered on the floor:
/// - no table yet: the table alone, on `table_spot`; its stools follow on the next pass;
/// - seats short: stools on open ground beside the tables, counting only seats that are
///   already beside one; a second table when they cannot seat everyone, never a third;
/// - no chest, and the household seated or no more seats fitting: the chest, on open ground
///   beside no table.
///
/// Nothing goes on a bed spot, the stair or a tile just inside a door (`Layout::ground`).
pub fn fittings_to_post(
    w: &World,
    plan: &HousePlan,
    gap: i32,
) -> Vec<(crate::structures::StructureKind, TilePos)> {
    use crate::structures::StructureKind as K;
    let f = Fittings::of(w, plan, gap);
    let want = seats_wanted(sleepers_in(w, plan));
    let mut out: Vec<(K, TilePos)> = Vec::new();
    if f.tables.is_empty() {
        out.extend(f.first_table().map(|t| (K::Table, t)));
    } else {
        let seated = f
            .seats
            .iter()
            .filter(|s| f.tables.iter().any(|t| beside(**s, *t)))
            .count();
        let need = want.saturating_sub(seated);
        let mut spots: Vec<TilePos> = Vec::new();
        for t in &f.tables {
            for (x, y) in N4 {
                let q = t.offset(x, y, 0);
                if f.open(q) && !spots.contains(&q) {
                    spots.push(q);
                }
            }
        }
        spots.truncate(need);
        if spots.len() < need && f.tables.len() < 2 {
            let open = |q: TilePos| f.open(q) && !spots.contains(&q);
            out.extend(best_table(&f.lay.ground, open, 1).map(|t| (K::Table, t)));
        }
        out.extend(spots.into_iter().map(|p| (K::Stool, p)));
    }
    // The chest last, once the household is seated or no more seats fit, so it never takes
    // the room a seat or a second table needed.
    if f.chests == 0 && !f.tables.is_empty() && out.is_empty() {
        let chest = f
            .lay
            .ground
            .iter()
            .copied()
            .find(|p| f.open(*p) && !f.tables.iter().any(|t| beside(*p, *t)));
        out.extend(chest.map(|p| (K::Chest, p)));
    }
    out
}

/// Floor a house can take at `p`: open, flat, dry ground on the level `z` that no flood has
/// covered (#393), nobody's work or
/// structure on it, no wall of anything within two tiles (so there is a way round between
/// houses), and not within `keep_clear` of a home. A tree may stand on it: it is felled.
fn can_floor(w: &World, p: TilePos, z: i32, ground: &Ground, own: &BTreeSet<TilePos>) -> bool {
    let taken = &ground.taken;
    let g = &w.grid;
    if p.z != z || p.x < 3 || p.y < 3 || p.x >= g.width - 3 || p.y >= g.height - 3 {
        return false;
    }
    let t = g.get(p);
    if t.shape != Shape::Open || t.is_water() || g.ground_z(p.x, p.y) + 1 != z || !g.walkable(p) {
        return false;
    }
    if taken.contains(&p) || w.waters.flooded_once(p.x, p.y) || w.waters.dry_channel(p) {
        return false;
    }
    // Not over a living plant (#253: a berry bush inside the walls fed a shut-in for a year).
    if ground.living.contains(&p) {
        return false;
    }
    for dy in -2..=2 {
        for dx in -2..=2 {
            let q = p.offset(dx, dy, 0);
            if own.contains(&q) {
                continue;
            }
            if g.get(q).shape == Shape::Wall {
                return false;
            }
            // The ring round the floor must be ground the walls can stand on.
            if dx.abs() <= 1 && dy.abs() <= 1 {
                let tq = g.get(q);
                if tq.is_water()
                    || w.waters.dry_channel(q)
                    || g.ground_z(q.x, q.y) + 1 != z
                    || taken.contains(&q)
                {
                    return false;
                }
            }
        }
    }
    true
}

/// What a house search reads of the ground, gathered once per search (#428: `can_floor` walked
/// every plant in the valley for each tile it looked at, and `grow` gathered the trees again
/// for each of up to 24 floors; a new house took 19 ms at 500 people).
struct Ground {
    /// Index of the person marking out this room, if the community has one.
    marker: Option<usize>,
    /// `taken_ground`.
    taken: BTreeSet<TilePos>,
    /// Where a living plant stands.
    living: BTreeSet<TilePos>,
    /// Where a living tree stands.
    trees: BTreeSet<TilePos>,
}

impl Ground {
    fn of(w: &World, home: TilePos) -> Ground {
        let alive = || w.plants.iter().filter(|pl| pl.alive);
        let marker = if individual_plans(w) {
            w.communities
                .iter()
                .find(|c| {
                    !c.dissolved
                        && c.home == home
                        && w.meta.planning_for.is_none_or(|id| id == c.id)
                })
                .and_then(|c| crate::systems::settlement::best_builder(w, c.id))
                .and_then(|id| w.agents.iter().position(|a| a.id == id))
        } else {
            None
        };
        Ground {
            marker,
            taken: taken_ground(w),
            living: alive().map(|pl| pl.pos).collect(),
            trees: alive()
                .filter(|pl| pl.kind.is_tree())
                .map(|pl| pl.pos)
                .collect(),
        }
    }
}

/// What no house may be grown over: structures, open work that is not felling, and the ground
/// round every home and the founding site.
fn taken_ground(w: &World) -> BTreeSet<TilePos> {
    let mut set: BTreeSet<TilePos> = w.structures.iter().map(|s| s.pos).collect();
    // The ground round anything that sparks (#241: a house grown round the community's
    // hearth burned its roof and beds every few weeks and was never roofed).
    let sparks = |k: crate::structures::StructureKind| {
        matches!(
            k,
            crate::structures::StructureKind::Hearth
                | crate::structures::StructureKind::Kiln
                | crate::structures::StructureKind::Furnace
        )
    };
    let hot: Vec<TilePos> = w
        .structures
        .iter()
        .filter(|s| sparks(s.kind))
        .map(|s| s.pos)
        .chain(w.designations.iter().filter_map(|d| match d.kind {
            crate::work::DesignationKind::BuildStructure(k, _) if sparks(k) => Some(d.pos),
            _ => None,
        }))
        .collect();
    // Two tiles (#257): a spark lands on the ring and spreads to its neighbours, so a wall or
    // roof beside the ring burned from it.
    for h in hot {
        for dy in -2..=2 {
            for dx in -2..=2 {
                set.insert(h.offset(dx, dy, 0));
            }
        }
    }
    set.extend(
        w.designations
            .iter()
            .filter(|d| d.kind != crate::work::DesignationKind::Chop)
            .map(|d| d.pos),
    );
    let mut homes: Vec<TilePos> = w.communities.iter().map(|c| c.home).collect();
    homes.push(w.meta.founding_site);
    for h in homes {
        for dy in -2..=2 {
            for dx in -2..=2 {
                set.insert(h.offset(dx, dy, 0));
            }
        }
    }
    for c in &w.communities {
        for o in &c.house_sites {
            let p = plan(w, *o);
            set.extend(p.floor.iter().copied());
            set.extend(walls(&p.floor).into_iter().map(|(q, _)| q));
        }
        // The wall's ring and the ground just inside it (C73): a house is not grown into it.
        if let Some(pal) = &c.palisade {
            for q in &pal.ring {
                for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                    set.insert(q.offset(dx, dy, 0));
                }
            }
        }
    }
    set
}

/// Whether a floor beds `sleepers` at `gap` with room about them: two tiles a sleeper and four
/// for the table and the way in, or twice that for a big folk. A new house (`seat`) must also
/// seat them at table, one stool each up to six, each beside a table (OST-315); an annex adds
/// beds to a house whose table is in the old room, and is sized by its beds alone.
fn enough(plan: &HousePlan, sleepers: u32, gap: i32, seat: bool) -> bool {
    let n = sleepers as usize;
    if !floor_enough(plan.floor.len(), sleepers, gap) {
        return false;
    }
    let lay = layout(plan, gap);
    lay.beds.len() >= n && (!seat || lay.seats_for(seats_wanted(n)).len() >= seats_wanted(n))
}

/// The floor-size half of `enough`, which needs no door or layout.
fn floor_enough(tiles: usize, sleepers: u32, gap: i32) -> bool {
    let per = if gap >= 3 { 4 } else { 2 };
    tiles >= 4 + per * sleepers as usize
}

pub(crate) fn individual_plans(w: &World) -> bool {
    w.policy.version >= 5 && w.policy.projects && w.policy.learning
}

/// A shared gathering place means short walks for someone who wants company,
/// but noise to someone who wants privacy. A builder also remembers specific
/// ground. Bound these preferences so they can never buy an unsafe tile.
fn preference(w: &World, i: usize, p: TilePos, home: TilePos, start: TilePos) -> i32 {
    let a = &w.agents[i];
    let d = a.dispositions.unwrap_or_default();
    let walk = (p.dist(home) - start.dist(home)).clamp(-4, 4);
    let social = ((d.sociability - 0.5) * 8.0).round() as i32;
    let memory = a.place_multiplier(p, w.meta.tick) - 1.0 + crate::experience::adjustment(w, i, p);
    let practiced = crate::experience::familiarity(w, i, p, crate::mind::Skill::Construction);
    walk * social - (12.0 * memory + 6.0 * practiced).round().clamp(-12.0, 8.0) as i32
}

/// Workers who value order or know the craft tend to continue a visible run.
/// This is a bid on one real order. No neighbour means no preference.
pub(crate) fn wall_fit(w: &World, i: usize, p: TilePos) -> f32 {
    let a = &w.agents[i];
    if !individual_plans(w) || a.pos.z != p.z || a.pos.dist(p) > 8 {
        return 1.0;
    }
    let range = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
    if range <= 0 {
        return 1.0;
    }
    let seen = N4.iter().map(|(x, y)| p.offset(*x, *y, 0)).any(|q| {
        w.grid.in_bounds(q)
            && a.pos.dist(q) <= range
            && crate::building::is_built_wall(w, q)
            && crate::mind::perception::can_see(&w.grid, a.pos, q)
    });
    if !seen {
        return 1.0;
    }
    let order = a.dispositions.unwrap_or_default().order;
    let skill = a.skills.level(crate::mind::Skill::Construction);
    1.0 + 0.10 * order + 0.005 * skill
}

/// Claim floor outward from `from`, nearest the middle first (felling trees last), until the
/// household has room or the ground runs out. `own` is the house's own wall line, which an
/// annex may stand against. `seat`: the room must also seat them at table (a new house; see
/// `enough`).
#[allow(clippy::too_many_arguments)]
fn grow(
    w: &World,
    from: TilePos,
    sleepers: u32,
    gap: i32,
    ground: &Ground,
    own: &BTreeSet<TilePos>,
    home: TilePos,
    seat: bool,
) -> HousePlan {
    let (z, mid) = (from.z, from);
    let trees = &ground.trees;
    let cost = |p: TilePos| {
        let d = (p.x - mid.x).pow(2) + (p.y - mid.y).pow(2);
        let local = ground.marker.map_or(0, |i| preference(w, i, p, home, mid));
        d * 4 + local + if trees.contains(&p) { 9 } else { 0 }
    };
    let mut floor: Vec<TilePos> = Vec::new();
    let mut set: BTreeSet<TilePos> = BTreeSet::new();
    let mut frontier: BTreeSet<(i32, TilePos)> = BTreeSet::new();
    let mut seen: BTreeSet<TilePos> = BTreeSet::new();
    if can_floor(w, from, z, ground, own) {
        frontier.insert((cost(from), from));
        seen.insert(from);
    }
    let mut plan = HousePlan {
        floor: Vec::new(),
        doors: Vec::new(),
        ..HousePlan::default()
    };
    while let Some((c, p)) = frontier.iter().next().copied() {
        frontier.remove(&(c, p));
        floor.push(p);
        set.insert(p);
        for (dx, dy) in N4 {
            let q = p.offset(dx, dy, 0);
            if !set.contains(&q) && seen.insert(q) && can_floor(w, q, z, ground, own) {
                frontier.insert((cost(q), q));
            }
        }
        if floor.len() >= MAX_FLOOR {
            break;
        }
        // The door is only looked for once the floor is big enough to be enough (#428: a door
        // looked for at every tile grown made a new house for a party of 500, whose floor
        // never reached the size, take 17 ms on one thread; 3 ms without). What the loop
        // leaves in `plan` is replaced below.
        if floor.len() >= 4 && floor_enough(floor.len(), sleepers, gap) {
            plan.floor = floor.clone();
            plan.doors = door(w, &plan.floor, home).into_iter().collect();
            if !plan.doors.is_empty() && enough(&plan, sleepers, gap, seat) {
                return plan;
            }
        }
    }
    plan.floor = floor;
    plan.doors = door(w, &plan.floor, home).into_iter().collect();
    plan
}

/// The door of a floor: a wall tile on a straight side, with open ground outside it, nearest
/// home.
fn door(w: &World, floor: &[TilePos], home: TilePos) -> Option<TilePos> {
    let set: BTreeSet<TilePos> = floor.iter().copied().collect();
    let ring: BTreeSet<TilePos> = walls(floor).into_iter().map(|(q, _)| q).collect();
    ring.iter()
        .copied()
        .filter(|q| {
            N4.iter().any(|(dx, dy)| {
                let inn = q.offset(*dx, *dy, 0);
                let out = q.offset(-*dx, -*dy, 0);
                set.contains(&inn)
                    && !set.contains(&out)
                    && !ring.contains(&out)
                    && w.grid.walkable(out)
            })
        })
        .min_by_key(|q| (q.dist(home), *q))
}

/// A new house for `sleepers` near `near` (C67): the first place, nearest `near`, where floor
/// grown from a tile gives them room; else the roomiest found that beds at least two.
pub fn new_house(
    w: &World,
    near: TilePos,
    home: TilePos,
    sleepers: u32,
    gap: i32,
) -> Option<HousePlan> {
    let ground = Ground::of(w, home);
    let none = BTreeSet::new();
    // Reachable by the settlement the house is for, from its home or any of its people where they
    // stand (#1857); with no such settlement, by what the founding tile reaches.
    let walk = match w
        .communities
        .iter()
        .find(|c| !c.dissolved && c.home == home)
    {
        Some(c) => crate::systems::settlement::Reach::of(w, c.id, home),
        None => crate::systems::settlement::Reach::from_tile(w, w.meta.founding_site),
    };
    let reach = |p: TilePos| walk.has(w, p);
    // The seeds in ring order; the first 24 that can be floored and reached are tried.
    let seeds = (0..30i32)
        .flat_map(|r| {
            (-r..=r).flat_map(move |dy| {
                (-r..=r)
                    .filter(move |dx| dx.abs() == r || dy.abs() == r)
                    .map(move |dx| (dx, dy))
            })
        })
        .filter_map(|(dx, dy)| {
            let x = near.x + dx;
            let y = near.y + dy;
            let z = w.grid.ground_z(x, y) + 1;
            let seed = TilePos::new(x, y, z);
            (can_floor(w, seed, z, &ground, &none) && reach(seed)).then_some(seed)
        })
        .take(24);
    // Grown a batch at a time across threads (#428: one house took 39 ms at 500 people) and
    // judged in ring order, so the house chosen is the one the walk one by one chose.
    let batch = crate::par::threads().max(1);
    let mut best: Option<HousePlan> = None;
    let seeds: Vec<TilePos> = seeds.collect();
    for chunk in seeds.chunks(batch) {
        let grown = crate::par::map(chunk, |seed| {
            grow(w, *seed, sleepers, gap, &ground, &none, home, true)
        });
        for p in grown {
            if p.doors.is_empty() {
                continue;
            }
            if enough(&p, sleepers, gap, true) {
                return Some(p);
            }
            let beds = layout(&p, gap).beds.len();
            if beds >= 2
                && best
                    .as_ref()
                    .is_none_or(|b| beds > layout(b, gap).beds.len())
            {
                best = Some(p);
            }
        }
    }
    best
}

/// More floor for a house whose household has outgrown it (C67): grown from the ground just
/// outside its walls, against them, for `sleepers` more; and the wall tile where the old house
/// and the new floor meet, to be a door between them.
pub fn annex(
    w: &World,
    origin: TilePos,
    home: TilePos,
    sleepers: u32,
    gap: i32,
) -> Option<(Vec<TilePos>, TilePos)> {
    let old = plan(w, origin);
    let ring = walls(&old.floor);
    let own: BTreeSet<TilePos> = ring.iter().map(|(q, _)| *q).collect();
    let mut ground = Ground::of(w, home);
    let taken = &mut ground.taken;
    for q in &own {
        taken.remove(q);
    }
    // The ground beside a straight stretch of wall, two tiles out from the floor.
    let old_set: BTreeSet<TilePos> = old.floor.iter().copied().collect();
    let mut starts: Vec<(TilePos, TilePos)> = Vec::new();
    for (q, corner) in &ring {
        if *corner || old.doors.contains(q) {
            continue;
        }
        for (dx, dy) in N4 {
            let inn = q.offset(dx, dy, 0);
            let out = q.offset(-dx, -dy, 0);
            if old_set.contains(&inn) && !own.contains(&out) && !old_set.contains(&out) {
                starts.push((out, *q));
            }
        }
    }
    starts.sort_by_key(|(o, _)| (o.dist(home), *o));
    let room = MAX_FLOOR.saturating_sub(old.floor.len());
    // The ground outside the old house's doors stays open (#253: a room grown over the door's
    // step turned the door into one between two closed rooms, and whoever was inside when the
    // last wall went up stayed inside for a year).
    let door_steps: Vec<TilePos> = old
        .doors
        .iter()
        .flat_map(|d| {
            N4.iter()
                .map(|(dx, dy)| d.offset(*dx, *dy, 0))
                .filter(|q| !old_set.contains(q) && !own.contains(q))
                .collect::<Vec<_>>()
        })
        .collect();
    // Of the rooms that would do, the one that keeps the house most compact (#240: rooms
    // grown always toward home made a chain of two-tile cells, a door between each).
    let mut best: Option<(i32, Vec<TilePos>, TilePos)> = None;
    for (start, between) in starts.into_iter().take(8) {
        if room < 8 || !can_floor(w, start, start.z, &ground, &own) {
            continue;
        }
        let mut p = grow(w, start, sleepers, gap, &ground, &own, home, false);
        // The annex's own wall line must not cut through the old floor, nor the room or its
        // walls take the step outside a door.
        let ring = walls(&p.floor);
        if p.floor.len() < 4
            || ring.iter().any(|(q, _)| old_set.contains(q))
            || door_steps
                .iter()
                .any(|s| p.floor.contains(s) || ring.iter().any(|(q, _)| q == s))
        {
            continue;
        }
        p.doors.push(between);
        if p.floor.len() <= room && layout(&p, gap).beds.len() as u32 >= sleepers.min(2) {
            let all = old.floor.iter().chain(p.floor.iter());
            let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
            for q in all {
                x0 = x0.min(q.x);
                y0 = y0.min(q.y);
                x1 = x1.max(q.x);
                y1 = y1.max(q.y);
            }
            let perimeter = (x1 - x0 + 1) + (y1 - y0 + 1);
            // A practised builder prices new wall runs as well as compactness.
            // Sharing the old wall reduces the work needed to shelter this room.
            let cost = ground.marker.map_or(perimeter, |i| {
                let skill = w.agents[i].skills.level(crate::mind::Skill::Construction);
                let new_wall = ring.iter().filter(|(q, _)| !own.contains(q)).count() as i32;
                4 * perimeter
                    + (skill / 5.0).round() as i32 * new_wall
                    + preference(w, i, start, home, origin)
            });
            if best.as_ref().is_none_or(|b| cost < b.0) {
                best = Some((cost, p.floor, between));
            }
        }
    }
    best.map(|(_, f, b)| (f, b))
}

/// Whether a dug room of `room`, entered by `way_in`, sleeps `sleepers` at `gap` (C67): beds
/// set as in a house, and two tiles a sleeper, four for a big folk.
pub fn room_sleeps(room: &[TilePos], way_in: TilePos, sleepers: u32, gap: i32) -> bool {
    let per = if gap >= 3 { 4 } else { 2 };
    room.len() >= per * sleepers as usize && room_beds(room, way_in, gap).len() >= sleepers as usize
}

/// Where the beds go in a dug room: as in a house, farthest from the way in first.
pub fn room_beds(room: &[TilePos], way_in: TilePos, gap: i32) -> Vec<TilePos> {
    layout(
        &HousePlan {
            floor: room.to_vec(),
            doors: vec![way_in],
            ..HousePlan::default()
        },
        gap,
    )
    .beds
}

/// A single upper sleeping footprint that can be grown over an existing house (#483). The
/// footprint is the lower room lifted one tile: this is deliberately a plan, not a prefab, and
/// keeps every lower wall as a real support. The chosen stair is recorded separately because its
/// upper tile is a stair opening, not a floor tile. Returns none when the standing house cannot
/// carry the footprint or the chosen opening is occupied.
pub fn upper_sleeping_candidate(
    w: &World,
    plan: &HousePlan,
    gap: i32,
) -> Option<(Vec<TilePos>, TilePos)> {
    if plan.floor.len() < 4 || !plan.upper_floor.is_empty() {
        return None;
    }
    let lower_stair = layout(plan, gap).stair?;
    let upper_stair = lower_stair.offset(0, 0, 1);
    if !w.grid.walkable(lower_stair)
        || w.grid.get(upper_stair).shape != Shape::Open
        || w.structures
            .iter()
            .any(|s| s.pos == lower_stair || s.pos == upper_stair)
        || w.designations
            .iter()
            .any(|d| !d.done && (d.pos == lower_stair || d.pos == upper_stair))
    {
        return None;
    }
    let upper_floor: Vec<TilePos> = plan.floor.iter().map(|p| p.offset(0, 0, 1)).collect();
    // At proposal time the upper room is still empty, so only its first supported edge can be
    // checked against the standing lower walls. The remaining contiguous tiles become
    // supportable as that edge is laid, and the worker's `floor_supported` guard is repeated for
    // every tile at execution time.
    if !upper_floor
        .iter()
        .filter(|p| **p != upper_stair)
        .any(|p| crate::building::floor_supported(w, *p))
    {
        return None;
    }
    Some((upper_floor, lower_stair))
}

/// The largest room a hollow or dugout is dug to.
pub const MAX_ROOM: usize = 40;

/// Whether a room of at most `MAX_ROOM` tiles could ever sleep `sleepers` (`room_sleeps`
/// wants two tiles a sleeper, four for a big folk). When it could not, a search for one finds
/// nothing, and need not look (#428: a party of 486 looked at 1,600 places, digging each to
/// `MAX_ROOM`, 17 ms).
pub fn a_room_could_sleep(sleepers: u32, gap: i32) -> bool {
    let per = if gap >= 3 { 4 } else { 2 };
    per * sleepers as usize <= MAX_ROOM
}

/// Dig a room outward from the tiles next to `from` (the room so far, or the first tile in),
/// a tile at a time, nearest `toward` first, through what `ok` allows, until `enough` says it
/// will do (C67). None if the rock runs out first.
pub fn dig_room(
    from: &[TilePos],
    first: Option<TilePos>,
    toward: TilePos,
    ok: &dyn Fn(TilePos) -> bool,
    enough: &dyn Fn(&[TilePos]) -> bool,
) -> Option<Vec<TilePos>> {
    let mut room: Vec<TilePos> = from.to_vec();
    let mut seen: BTreeSet<TilePos> = room.iter().copied().collect();
    let mut frontier: BTreeSet<(i32, TilePos)> = BTreeSet::new();
    let cost = |p: TilePos| (p.x - toward.x).pow(2) + (p.y - toward.y).pow(2);
    let add = |p: TilePos, seen: &mut BTreeSet<TilePos>, f: &mut BTreeSet<(i32, TilePos)>| {
        for (dx, dy) in N4 {
            let q = p.offset(dx, dy, 0);
            if seen.insert(q) && ok(q) {
                f.insert((cost(q), q));
            }
        }
    };
    match first {
        Some(f) if ok(f) && seen.insert(f) => {
            frontier.insert((cost(f), f));
        }
        Some(_) => return None,
        None => {
            for p in room.clone() {
                add(p, &mut seen, &mut frontier);
            }
        }
    }
    while !enough(&room) {
        if room.len() >= MAX_ROOM {
            return None;
        }
        let (c, p) = *frontier.iter().next()?;
        frontier.remove(&(c, p));
        room.push(p);
        add(p, &mut seen, &mut frontier);
    }
    Some(room)
}

/// #274: the stone most of the walls of the house at `p` (on its floor) are built of, when it
/// is a fine stone (tiers.rs `fine`): a marble house.
pub fn fine_stone(w: &World, p: TilePos) -> Option<crate::world::Material> {
    for c in &w.communities {
        for o in &c.house_sites {
            let plan = plan(w, *o);
            if !plan.floor.contains(&p) {
                continue;
            }
            return fine_stone_of(w, &plan);
        }
    }
    None
}

/// `fine_stone` for a known plan.
fn fine_stone_of(w: &World, plan: &HousePlan) -> Option<crate::world::Material> {
    let mut of: BTreeMap<crate::world::Material, u32> = BTreeMap::new();
    let ring = walls(&plan.floor);
    for (q, _) in &ring {
        if let Some(m) = w.made_of(*q) {
            *of.entry(m).or_default() += 1;
        }
    }
    let (m, n) = of
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        .map(|(m, n)| (*m, *n))?;
    (n * 2 > ring.len() as u32 && crate::tiers::fine(w, m)).then_some(m)
}

/// How good a room is, a few honest numbers each from something physical, each 0..1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoomStats {
    pub space: f32,
    pub furnish: f32,
    pub light: f32,
    pub beauty: f32,
    pub clutter: f32,
    /// Dirt tracked onto the floor (OST-318): the sum over its tiles of `World::floor_dirt`.
    pub dirt: f32,
}

impl RoomStats {
    /// One number, -1..1: what the room is worth to be in.
    pub fn impressiveness(&self) -> f32 {
        (0.3 * self.space + 0.3 * self.furnish + 0.15 * self.light + 0.25 * self.beauty
            - 0.3 * self.clutter
            - 0.3 * self.dirt)
            .clamp(-1.0, 1.0)
    }
}

/// Whether `p` has constructed flooring: a laid floor tile on its own level (upper floors), or a
/// built solid tile directly below an open room tile (ground floors, as `BuildFloor` makes them).
fn laid_floor(w: &World, p: TilePos) -> bool {
    use crate::world::{Shape, TileFlags};
    if w.grid.get(p).shape == Shape::Floor {
        return true;
    }
    let below = p.offset(0, 0, -1);
    let t = w.grid.get(below);
    t.shape == Shape::Wall && !t.flags.has(TileFlags::DOOR) && w.built_of.contains_key(&below)
}

/// The room stats of the house `plan`, for `sleepers` people. Pure: reads the world only.
pub fn room_stats(w: &World, plan: &HousePlan, sleepers: u32) -> RoomStats {
    use crate::items::{ItemKind, ItemPlace};
    use crate::structures::StructureKind as K;
    let floor: BTreeSet<TilePos> = plan.floor.iter().copied().collect();
    let ring: BTreeSet<TilePos> = walls(&plan.floor).into_iter().map(|(p, _)| p).collect();
    let n = sleepers.max(1) as f32;
    let space = ((floor.len() as f32 / n - 3.0) / 5.0).clamp(0.0, 1.0);
    let mut quality = 0.0;
    let mut light = false;
    for s in w.structures.iter().filter(|s| s.progress >= 1.0) {
        let on_floor = floor.contains(&s.pos);
        if on_floor && matches!(s.kind, K::Stool | K::Chair | K::Table | K::Chest | K::Shelf) {
            quality += s.quality;
        }
        if s.active && (on_floor || ring.contains(&s.pos)) && matches!(s.kind, K::Lamp | K::Hearth)
        {
            light = true;
        }
    }
    let furnish = (quality / (n * 1.5)).clamp(0.0, 1.0);
    let laid = if floor.is_empty() {
        0.0
    } else {
        floor.iter().filter(|p| laid_floor(w, **p)).count() as f32 / floor.len() as f32
    };
    let mut loose = 0;
    let mut figurine = false;
    for it in &w.items {
        let ItemPlace::Ground(p) = it.place else {
            continue;
        };
        if !floor.contains(&p) {
            continue;
        }
        if it.kind == ItemKind::Figurine {
            figurine = true;
        } else if !it.kind.is_food() || it.rot >= 0.5 {
            loose += 1;
        }
    }
    let bodies = w
        .rites_due
        .iter()
        .filter(|r| !r.away)
        .filter_map(|r| w.agents.iter().find(|a| a.id == r.dead))
        .filter(|a| floor.contains(&a.pos))
        .count();
    let carved = ring.iter().any(|p| w.engravings.contains_key(p));
    let beauty = 0.4 * f32::from(fine_stone_of(w, plan).is_some())
        + 0.3 * laid
        + 0.3 * f32::from(carved || figurine);
    RoomStats {
        space,
        furnish,
        light: f32::from(light),
        beauty,
        clutter: ((loose + bodies) as f32 / 4.0).clamp(0.0, 1.0),
        dirt: floor
            .iter()
            .filter_map(|p| w.floor_dirt.get(p))
            .sum::<f32>()
            .clamp(0.0, 1.0),
    }
}

/// Whether the floor of the house with `heart` holds any dirt to sweep (#1940): the sweeping of a
/// floor that is clean has nothing to do.
pub fn dirty(w: &World, heart: TilePos) -> bool {
    w.communities
        .iter()
        .find_map(|c| c.house_plans.iter().find(|h| h.floor.contains(&heart)))
        .is_some_and(|h| {
            h.floor
                .iter()
                .any(|p| w.floor_dirt.get(p).is_some_and(|e| *e > 0.0))
        })
}

/// OST-820: take `by` of the dirt off the floor of the house whose floor holds `heart`, tile by
/// tile in the plan's order, so the house's dirt (`RoomStats::dirt`) falls by `by` or to nothing.
/// A tile swept clean leaves `World::floor_dirt`.
pub fn sweep(w: &mut World, heart: TilePos, by: f32) {
    let Some(floor) = w.communities.iter().find_map(|c| {
        c.house_plans
            .iter()
            .find(|h| h.floor.contains(&heart))
            .map(|h| h.floor.clone())
    }) else {
        return;
    };
    let mut left = by;
    for p in floor {
        if left <= 0.0 {
            break;
        }
        let Some(e) = w.floor_dirt.get_mut(&p) else {
            continue;
        };
        let take = e.min(left);
        *e -= take;
        left -= take;
        if *e <= 0.0 {
            w.floor_dirt.remove(&p);
        }
    }
}

/// OST-317: the room stats of the house whose floor holds `p`, for as many sleepers as it has
/// finished beds on its floor (at least one), or None when `p` is in no house. Nobody keeps a
/// bed, so the beds stand for the household the room is shared with.
pub fn room_at(w: &World, p: TilePos) -> Option<RoomStats> {
    use crate::structures::StructureKind as K;
    for c in &w.communities {
        for o in &c.house_sites {
            let plan = plan(w, *o);
            if let Some(stats) = room_in_plan(w, &plan, p, |k| k == K::Bed) {
                return Some(stats);
            }
        }
    }
    None
}

/// Whether a floor is under cover (#1649): at least half its tiles have a roof, a wall or a
/// laid upper floor over them. A footprint whose roof and walls are gone is open ground, whatever
/// furniture still stands on it.
fn covered_floor(w: &World, floor: &[TilePos]) -> bool {
    use crate::world::Shape;
    let covered = floor
        .iter()
        .filter(|p| {
            crate::building::roofed(w, **p)
                || crate::building::walled_over(w, **p)
                || w.grid.get(p.offset(0, 0, 1)).shape == Shape::Floor
        })
        .count();
    !floor.is_empty() && covered * 2 >= floor.len()
}

/// The room stats of the level of `plan` whose floor holds `p`, the ground floor or the upper
/// one (#1649), for as many sleepers as it has finished places `sleeps` accepts on it (at least
/// one). None when `p` is on neither floor, or when that floor is no longer under cover.
pub fn room_in_plan(
    w: &World,
    plan: &HousePlan,
    p: TilePos,
    sleeps: impl Fn(crate::structures::StructureKind) -> bool,
) -> Option<RoomStats> {
    let floor: &Vec<TilePos> = if plan.floor.contains(&p) {
        &plan.floor
    } else if plan.upper_floor.contains(&p) {
        &plan.upper_floor
    } else {
        return None;
    };
    if !covered_floor(w, floor) {
        return None;
    }
    let beds = w
        .structures
        .iter()
        .filter(|s| s.progress >= 1.0 && sleeps(s.kind) && floor.contains(&s.pos))
        .count() as u32;
    let mut level = plan.clone();
    level.floor = floor.clone();
    level.upper_floor = Vec::new();
    Some(room_stats(w, &level, beds.max(1)))
}

/// Where one person could put up a lean-to: the nearest tile to `home` within 12 tiles
/// that is flat, walkable, dry (not water, mud or a flood's way), unbuilt, not ordered, not in a
/// house plan or on or inside a palisade, and a place `who` does not fear (`place_multiplier`
/// of 0.8 or more). Pure: scans in (y, x) order and keeps the first of the nearest, so the same
/// world always gives the same tile. Nothing calls it yet.
pub fn lean_to_site(w: &World, who: &crate::agents::Agent, home: TilePos) -> Option<TilePos> {
    use crate::systems::settlement::{occupied, palisade_holds};
    const REACH: i32 = 12;
    let g = &w.grid;
    let taken = occupied(w, true);
    let now = w.meta.tick;
    let in_plan = |p: TilePos| {
        w.communities.iter().any(|c| {
            c.house_plans
                .iter()
                .any(|h| h.floor.contains(&p) || h.doors.contains(&p) || h.upper_floor.contains(&p))
        })
    };
    let on_wall = |p: TilePos| {
        w.communities.iter().any(|c| {
            c.palisade
                .as_ref()
                .is_some_and(|pal| pal.ring.contains(&p) || palisade_holds(pal, p))
        })
    };
    let mut best: Option<(i32, TilePos)> = None;
    for y in (home.y - REACH)..=(home.y + REACH) {
        for x in (home.x - REACH)..=(home.x + REACH) {
            if x < 1 || y < 1 || x >= g.width - 1 || y >= g.height - 1 {
                continue;
            }
            let gz = g.ground_z(x, y);
            let p = TilePos::new(x, y, gz + 1);
            let d = home.dist(p);
            if d > REACH || best.is_some_and(|b| b.0 <= d) {
                continue;
            }
            let t = g.get(p);
            if t.shape != Shape::Open || t.is_water() || w.waters.dry_channel(p) || !g.walkable(p) {
                continue;
            }
            if g.get(TilePos::new(x, y, gz)).material == crate::world::Material::MUD
                || crate::systems::decide::unsafe_ground(w, p)
                || taken.contains(&p)
                || in_plan(p)
                || on_wall(p)
                || who.place_multiplier(p, now) < 0.8
            {
                continue;
            }
            best = Some((d, p));
        }
    }
    best.map(|b| b.1)
}

/// A free seat (OST-1307): the nearest finished stool or chair within `within`
/// tiles of `near` on the same level that someone can walk to, that no other person holds or
/// stands on, and, when `at_table`, that has a finished table orthogonally beside it. Ties go
/// to the lower id. Pure: nothing is reserved here.
pub fn free_seat(
    w: &World,
    near: TilePos,
    within: i32,
    at_table: bool,
    who: crate::ids::AgentId,
) -> Option<(crate::ids::StructureId, TilePos)> {
    free_seats(w, near, within, at_table, who).next()
}

/// How many tiles farther a wrecked seat counts than it stands, to choose by (#1726): a sound seat
/// counts as it stands, a worn one a little farther, so a worn chair at hand still beats a sound
/// one across the room, but not one a step or two beyond.
pub const WORN_SEAT_TILES: f32 = 4.0;

/// Every seat `free_seat` would take, nearest first (a worn one counting farther than it stands)
/// and the lower id first among equals (#1785): when the nearest cannot be got to within the
/// walk someone will make, the next is tried.
pub fn free_seats(
    w: &World,
    near: TilePos,
    within: i32,
    at_table: bool,
    who: crate::ids::AgentId,
) -> impl Iterator<Item = (crate::ids::StructureId, TilePos)> {
    use crate::structures::StructureKind as K;
    use crate::work::ResKey;
    let done = |k: &crate::structures::Structure| k.progress >= 1.0;
    let mut seats: Vec<_> = w
        .structures
        .iter()
        .filter(|s| done(s) && matches!(s.kind, K::Stool | K::Chair))
        .filter(|s| s.pos.z == near.z)
        .filter(|s| (s.pos.x - near.x).abs().max((s.pos.y - near.y).abs()) <= within)
        .filter(|s| w.reservations.is_free_for(ResKey::Station(s.id), who))
        .filter(|s| !w.agents.iter().any(|a| a.id != who && a.pos == s.pos))
        .filter(|s| {
            !at_table
                || w.structures.iter().any(|t| {
                    done(t)
                        && t.kind == K::Table
                        && t.pos.z == s.pos.z
                        && (t.pos.x - s.pos.x).abs() + (t.pos.y - s.pos.y).abs() == 1
                })
        })
        .filter(|s| w.nav.as_ref().is_some_and(|n| n.reach(near, s.pos)))
        .map(|s| {
            let stands = (s.pos.x - near.x).abs().max((s.pos.y - near.y).abs());
            let worn = ((1.0 - s.condition.clamp(0.0, 1.0)) * WORN_SEAT_TILES).round() as i32;
            (stands + worn, s.id, s.pos)
        })
        .collect();
    seats.sort_unstable_by_key(|&(d, id, _)| (d, id));
    seats.into_iter().map(|(_, id, at)| (id, at))
}

#[cfg(test)]
mod tests {
    use super::{a_room_could_sleep, enough, floor_enough, HousePlan, MAX_ROOM};
    use crate::ids::TilePos;

    #[test]
    fn room_search_is_skipped_only_when_no_maximum_room_can_fit() {
        assert!(a_room_could_sleep(10, 3));
        assert!(!a_room_could_sleep(11, 3));
        assert!(a_room_could_sleep(20, 2));
        assert!(!a_room_could_sleep(21, 2));
        assert_eq!(MAX_ROOM, 40);
    }

    #[test]
    fn house_door_search_waits_until_the_floor_could_be_enough() {
        assert!(!floor_enough(4, 1, 2));
        assert!(floor_enough(6, 1, 2));
        assert!(!floor_enough(7, 1, 3));
        assert!(floor_enough(8, 1, 3));
    }

    /// OST-315: a new house must seat its household at table; an annex, whose household eats
    /// at the table in the old room, is sized by its beds alone. Some small rooms bed two
    /// without room for a table and two seats besides.
    #[test]
    fn an_annex_is_not_grown_for_seats() {
        let mut found = false;
        for w in 2..7 {
            for h in 2..7 {
                let o = TilePos::new(10, 10, 2);
                let floor: Vec<TilePos> = (0..h)
                    .flat_map(|y| (0..w).map(move |x| o.offset(x, y, 0)))
                    .collect();
                let plan = HousePlan {
                    floor,
                    doors: vec![o.offset(w / 2, h, 0)],
                    ..HousePlan::default()
                };
                for n in 1..4 {
                    if enough(&plan, n, 2, true) {
                        assert!(enough(&plan, n, 2, false), "{w}x{h} for {n}");
                    }
                    found |= enough(&plan, n, 2, false) && !enough(&plan, n, 2, true);
                }
            }
        }
        assert!(found, "a room that beds them but cannot seat them");
    }
}
