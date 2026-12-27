//! Roofs, support and collapse (issue #48).
//!
//! A roof is a layer over walkable tiles, kept apart from the grid so that it never changes the
//! ground height of a column. A roof tile stands only if a built wall holds it: one within
//! SPAN tiles along its row or column, reached through roofed tiles. A roof that loses its
//! wall (burned, dug out) falls the next hour. A roof also carries the snow on it, and gives
//! way when the load passes what it was built to bear: a well-made roof bears a long snow, a
//! poor one does not. What falls hurts whoever is under it, and leaves the house open until
//! someone mends it (settlement.rs posts the missing roof tiles again).

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, TilePos};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::world::{Material, Shape};
use crate::World;
use serde::{Deserialize, Serialize};

/// Construction layers that do not replace one another in the Chronicle.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SurfaceLayer {
    Floor,
    Roof,
}

/// A finished order for the attached Chronicle, not a simulation event or save field.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SurfaceBuild {
    pub order: crate::work::DesignationId,
    pub tick: u64,
    pub at: TilePos,
    pub agent: AgentId,
    pub layer: SurfaceLayer,
    /// Position among existing ordinary events without taking an event ID.
    pub before_event: u32,
}

/// How far a roof reaches from the wall that holds it.
pub const SPAN: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Roof {
    /// THATCH or WOOD (shingles).
    pub material: Material,
    /// 0..1, from the builder's hand.
    pub quality: f32,
    pub built: u64,
    /// Hours of snow lying on it.
    pub snow: f32,
}

impl Roof {
    /// Hours of lying snow it can bear.
    /// Over 80 winters (seeds 1..40, two years each) the most snow that lay at once had median
    /// 15 hours, 90th percentile 30, worst 40 (with the settling below): a roof of quality 0.3
    /// gives way about one winter in ten, one of 0.6 never did.
    pub fn bears(&self) -> f32 {
        18.0 + 40.0 * self.quality
    }
}

pub fn is_built_wall(w: &World, p: TilePos) -> bool {
    let t = w.grid.get(p);
    t.shape == Shape::Wall
        && matches!(
            t.material,
            Material::WOOD | Material::STONE_BLOCK | Material::THATCH
        )
}

/// Would a roof at `p` be held, counting `extra` as roofed too (for planning)?
pub fn held(w: &World, p: TilePos, extra: &dyn Fn(TilePos) -> bool) -> bool {
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        for k in 1..=SPAN {
            let q = p.offset(dx * k, dy * k, 0);
            if q.x < 0 || q.y < 0 || q.x >= w.grid.width || q.y >= w.grid.height {
                break;
            }
            if is_built_wall(w, q) {
                return true;
            }
            if !(w.roofs.contains_key(&q) || extra(q)) {
                break;
            }
        }
    }
    false
}

pub fn supported(w: &World, p: TilePos) -> bool {
    held(w, p, &|_| false)
}

/// Whether an upper floor at `p` is carried by a built wall one level below. Existing upper
/// floor tiles carry the span onward, up to the same limit as a roof. Ground-floor orders use
/// the solid tile immediately below instead. FIXLOG 2026-10-31, #483 (pending checkpoint):
/// this guard prevents work on a floor that would float over an unsupported room.
pub fn floor_supported(w: &World, p: TilePos) -> bool {
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        for k in 1..=SPAN {
            let q = p.offset(dx * k, dy * k, 0);
            if q.x < 0 || q.y < 0 || q.x >= w.grid.width || q.y >= w.grid.height {
                break;
            }
            if is_built_wall(w, q.offset(0, 0, -1)) {
                return true;
            }
            if w.grid.get(q).shape != Shape::Floor {
                break;
            }
        }
    }
    false
}

/// The two shapes after building a flight from `p` to the tile above. Existing opposite
/// connections become `StairsBoth` rather than being erased (FIXLOG 2026-10-31, #483 review).
pub fn built_stair_shapes(w: &World, p: TilePos) -> Option<(Shape, Shape)> {
    let above = p.offset(0, 0, 1);
    if !w.grid.walkable(p) || w.structures.iter().any(|s| s.pos == p || s.pos == above) {
        return None;
    }
    let lower = match w.grid.get(p).shape {
        Shape::Open => Shape::StairsUp,
        Shape::StairsDown => Shape::StairsBoth,
        _ => return None,
    };
    let upper = match w.grid.get(above).shape {
        Shape::Open => Shape::StairsDown,
        Shape::StairsUp => Shape::StairsBoth,
        _ => return None,
    };
    Some((lower, upper))
}

/// Is `p` under a roof (or under rock, underground)?
pub fn roofed(w: &World, p: TilePos) -> bool {
    w.roofs.contains_key(&p) || w.grid.get(p.offset(0, 0, 1)).shape == Shape::Wall
}

/// Is there a wall or rock anywhere above `p` in its column, as over a cellar or a tall cavern?
/// Rain cannot fall on it. A shaft open to the sky has none, so the rain falls down it. A roof
/// record is not a wall: what it keeps off is `roofed`'s to say (#1631).
pub fn walled_over(w: &World, p: TilePos) -> bool {
    (p.z + 1..=w.grid.z_max).any(|z| w.grid.get(TilePos::new(p.x, p.y, z)).shape == Shape::Wall)
}

/// Days a lean-to stands once its owner has a finished bed of their own (OST-601, #119).
pub const LEAN_TO_SPARE_DAYS: u64 = 3;
/// The hour of the day spare lean-tos are looked over: after the morning's bed claims.
const LEAN_TO_HOUR: u64 = 7;
/// A lean-to this near a camp its community left belongs to that camp (D41), as far as
/// `houses::lean_to_site` puts one from home.
const LEFT_CAMP_REACH: i32 = 12;

/// Hourly: snow builds up and melts; roofs that have lost their wall or bear too much fall.
/// Daily: lean-tos nobody needs any more are struck.
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_HOUR != 41 {
        return;
    }
    if !w.roofs.is_empty() {
        step_roofs(w);
    }
    collapse_unsupported_upper(w);
    if tick % TICKS_PER_DAY == LEAN_TO_HOUR * TICKS_PER_HOUR + 41 {
        strike_spare_lean_tos(w);
    }
}

/// A shared bed gives shelter only to someone who has used it, while it is
/// still dry and in their current settlement. It conveys no ownership.
pub(crate) fn uses_shared_bed(w: &World, a: &crate::agents::Agent) -> bool {
    let (Some(id), Some(cid)) = (a.last_bed, a.community) else {
        return false;
    };
    let Some(bed) = w.structures.iter().find(|s| s.id == id) else {
        return false;
    };
    bed.kind == crate::structures::StructureKind::Bed
        && bed.owner.is_none()
        && bed.progress >= 1.0
        && crate::systems::decide::safe_cover(w, bed.pos)
        && w.communities
            .iter()
            .find(|c| c.id == cid && !c.dissolved)
            .is_some_and(|c| crate::systems::settlement::Here::of(w, cid, c.home).holds(bed.pos))
}

/// A lean-to whose owner has had a bed for `LEAN_TO_SPARE_DAYS` is
/// struck (OST-601, #119): it goes, and a log is left on its tile. Only hide roofs return a hide.
/// One in a camp its community left stands with the camp (D41).
fn strike_spare_lean_tos(w: &mut World) {
    use crate::items::{ItemKind, ItemPlace};
    use crate::structures::StructureKind as K;
    let tick = w.meta.tick;
    let spare: Vec<_> = w
        .structures
        .iter()
        .filter(|s| matches!(s.kind, K::LeanTo | K::BarkShelter) && s.progress >= 1.0)
        .filter_map(|s| {
            let o = s.owner?;
            let bedded = w
                .structures
                .iter()
                .any(|b| b.kind == K::Bed && b.progress >= 1.0 && b.owner == Some(o))
                || (crate::houses::individual_plans(w)
                    && w.agents
                        .iter()
                        .find(|a| a.id == o && a.alive)
                        .is_some_and(|a| uses_shared_bed(w, a)));
            let left = w
                .left_sites
                .iter()
                .any(|l| l.home.dist(s.pos) <= LEFT_CAMP_REACH);
            (bedded && !left).then_some((s.id, s.pos, s.kind))
        })
        .collect();
    w.spare_lean_tos
        .retain(|id, _| spare.iter().any(|(s, _, _)| s == id));
    for (id, pos, shelter) in spare {
        let since = *w.spare_lean_tos.entry(id).or_insert(tick);
        if tick - since < LEAN_TO_SPARE_DAYS * TICKS_PER_DAY {
            continue;
        }
        w.spare_lean_tos.remove(&id);
        w.structures.retain(|s| s.id != id);
        for kind in [
            Some(ItemKind::Log),
            (shelter == K::LeanTo).then_some(ItemKind::Hide),
        ]
        .into_iter()
        .flatten()
        {
            w.create_lone_item(kind, 1, ItemPlace::Ground(pos), 0.5, "lean-to struck");
        }
    }
}

fn step_roofs(w: &mut World) {
    let tick = w.meta.tick;
    let snowing = w.weather.sky == crate::systems::weather::Sky::Snow;
    // The thaw is where the roof stands (#268): a roof on the heights keeps its snow longer.
    let valley = w.weather.temperature_c;
    let base = w
        .grid
        .ground_z(w.meta.founding_site.x, w.meta.founding_site.y);
    let grid = &w.grid;
    for (q, r) in w.roofs.iter_mut() {
        // A finished upper floor over a ceiling takes the snow, not the roof under it: that one
        // carries no load of its own, whatever lay on it before the floor went up (#1625).
        if grid.get(q.offset(0, 0, 1)).shape == Shape::Floor {
            r.snow = 0.0;
            continue;
        }
        let thaw = crate::thermal::lapse_c(valley, base, q.z) > 1.0;
        if snowing {
            // Thatch is steep and sheds a little of it.
            r.snow += if r.material == Material::THATCH {
                0.85
            } else {
                1.0
            };
        } else if thaw {
            r.snow = (r.snow - 2.0).max(0.0);
        } else {
            // Below freezing it still settles, blows off and slides.
            r.snow = (r.snow - 0.25).max(0.0);
        }
    }
    let mut falls: Vec<(TilePos, &'static str)> = Vec::new();
    for (p, r) in &w.roofs {
        if !supported(w, *p) {
            falls.push((*p, "with nothing left to hold it"));
        } else if r.snow > r.bears() {
            falls.push((*p, "under the weight of the snow"));
        }
    }
    if falls.is_empty() {
        return;
    }
    // One event per stretch of roof that came down together: tiles that touch (on the same
    // level) and fell for the same reason. A roof far off, or one that fell for another cause,
    // is its own event with its own place, cause, count and hurt (#1701).
    let mut groups: Vec<Vec<(TilePos, &'static str)>> = Vec::new();
    for (p, why) in falls {
        let touches = |g: &Vec<(TilePos, &'static str)>| {
            g.iter().any(|(q, qw)| {
                *qw == why && q.z == p.z && (q.x - p.x).abs() <= 1 && (q.y - p.y).abs() <= 1
            })
        };
        let mut joined: Option<usize> = None;
        let mut k = 0;
        while k < groups.len() {
            if touches(&groups[k]) {
                match joined {
                    None => {
                        joined = Some(k);
                        k += 1;
                    }
                    // This tile bridges two stretches: they came down as one.
                    Some(j) => {
                        let g = groups.remove(k);
                        groups[j].extend(g);
                    }
                }
            } else {
                k += 1;
            }
        }
        match joined {
            Some(j) => groups[j].push((p, why)),
            None => groups.push(vec![(p, why)]),
        }
    }
    for g in groups.iter_mut() {
        g.sort_by_key(|(p, _)| *p);
    }
    groups.sort_by_key(|g| g[0].0);
    for falls in groups {
        let because = falls[0].1;
        let mut hurt: Vec<AgentId> = Vec::new();
        for (p, _) in &falls {
            let m = w
                .roofs
                .remove(p)
                .map(|r| r.material)
                .unwrap_or(Material::WOOD);
            let m = &m;
            let under: Vec<usize> = (0..w.agents.len())
                .filter(|&i| w.agents[i].alive && w.agents[i].pos == *p)
                .collect();
            for i in under {
                let mut r = crate::rng::stream(
                    w.meta.seed,
                    &[crate::rng::purpose::BUILDING, w.agents[i].id.0 as u64, tick],
                );
                use rand::Rng;
                let part = [crate::body::Part::HEAD, crate::body::Part::TORSO][r.gen_range(0..2)];
                let kind = if crate::check::check(
                    w,
                    "building.step_roofs",
                    None,
                    &mut r,
                    crate::check::Mode::Bool(0.3),
                )
                .passed
                {
                    crate::body::WoundKind::Break
                } else {
                    crate::body::WoundKind::Bruise
                };
                crate::systems::health::wound(
                    w,
                    i,
                    part,
                    kind,
                    0.3 + r.gen::<f32>() * 0.4,
                    0.05,
                    "when the roof came down",
                    None,
                );
                hurt.push(w.agents[i].id);
            }
            // What it was made of lies where it fell, its wood and its cause recorded (#177).
            w.create_item_of(
                crate::items::ItemKind::Log,
                if *m == Material::THATCH {
                    Material::WOOD
                } else {
                    *m
                },
                1,
                crate::items::ItemPlace::Ground(*p),
                0.4,
                "roof fell",
            );
        }
        let at = falls[0].0;
        let row = w.events.push(
            tick,
            Some(at),
            Severity::Major,
            EventKind::RoofFell {
                at,
                tiles: falls.len() as u32,
                hurt,
                because: because.to_string(),
            },
        );
        // The rain comes in where it fell (cascade.rs, #319).
        for (p, _) in &falls {
            w.cascades.unroofed.insert(*p, (row, tick));
        }
    }
}

/// Remove a built upper-room component when its last lower support or stair connection is gone.
/// The component is deliberately found from real built tiles, never from a house template, so a
/// fire, battering or another physical removal can leave only the supported pieces behind.
fn collapse_unsupported_upper(w: &mut World) {
    let seeds: Vec<TilePos> = w
        .built_of
        .keys()
        .copied()
        .filter(|p| p.z > w.grid.ground_z(p.x, p.y))
        .filter(|p| match w.grid.get(*p).shape {
            Shape::Floor => !floor_supported(w, *p),
            Shape::StairsDown | Shape::StairsBoth => {
                !w.grid.get(p.offset(0, 0, -1)).shape.connects_up()
            }
            Shape::StairsUp => !w.grid.get(p.offset(0, 0, 1)).shape.connects_down(),
            _ => false,
        })
        .collect();
    let mut visited = std::collections::BTreeSet::new();
    for seed in seeds {
        if visited.contains(&seed) {
            continue;
        }
        let mut component = std::collections::BTreeSet::new();
        let mut pending = vec![seed];
        while let Some(p) = pending.pop() {
            if !is_upper_built_tile(w, p, seed.z) || !component.insert(p) {
                continue;
            }
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if dx != 0 || dy != 0 {
                        pending.push(p.offset(dx, dy, 0));
                    }
                }
            }
        }
        visited.extend(component.iter().copied());
        if !component.is_empty() {
            upper_component_fell(w, &component);
        }
    }
}

fn is_upper_built_tile(w: &World, p: TilePos, level: i32) -> bool {
    p.z == level
        && w.built_of.contains_key(&p)
        && matches!(
            w.grid.get(p).shape,
            Shape::Floor | Shape::Wall | Shape::StairsUp | Shape::StairsDown | Shape::StairsBoth
        )
}

fn upper_component_fell(w: &mut World, component: &std::collections::BTreeSet<TilePos>) {
    let tick = w.meta.tick;
    let at = *component
        .iter()
        .next()
        .expect("upper component is non-empty");
    let caught: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && component.contains(&w.agents[i].pos))
        .collect();
    // And whoever stands under it, in the room it lands in (#2008): the same hurt as those on it.
    let below: Vec<usize> = (0..w.agents.len())
        .filter(|&i| {
            let a = &w.agents[i];
            a.alive && !component.contains(&a.pos) && component.contains(&a.pos.offset(0, 0, 1))
        })
        .collect();
    // What it was made of comes down with it and lies where it lands, as a fallen roof's wood does
    // (#177, #2008): a log of what each built tile was made of (rough stone for a stone one), and
    // one of the roof's wood (thatch gives wood), a log or a stone a tile.
    let mut fallen: Vec<(TilePos, crate::items::ItemKind, Material)> = Vec::new();
    for p in component {
        if let Some(m) = w.built_of.get(p).copied() {
            let kind = if w.grid.get(*p).material == Material::STONE_BLOCK {
                crate::items::ItemKind::RoughStone
            } else {
                crate::items::ItemKind::Log
            };
            fallen.push((*p, kind, m));
        }
        if let Some(r) = w.roofs.get(p) {
            let m = if r.material == Material::THATCH {
                Material::WOOD
            } else {
                r.material
            };
            fallen.push((*p, crate::items::ItemKind::Log, m));
        }
    }
    for p in component {
        w.grid.set(*p, crate::world::Tile::AIR);
        w.built_of.remove(p);
        w.roofs.remove(p);
        for d in w.designations.iter_mut().filter(|d| d.pos == *p) {
            d.done = true;
        }
    }
    let structures: std::collections::BTreeSet<_> = w
        .structures
        .iter()
        .filter(|s| component.contains(&s.pos))
        .map(|s| s.id)
        .collect();
    w.structures.retain(|s| !structures.contains(&s.id));

    let clear: std::collections::BTreeSet<TilePos> = component
        .iter()
        .flat_map(|p| {
            (-3..=3).flat_map(move |dy| {
                (-3..=3).flat_map(move |dx| (-2..=0).map(move |dz| p.offset(dx, dy, dz)))
            })
        })
        .filter(|p| !component.contains(p) && w.grid.walkable(*p))
        .collect();
    // The material lies on the open tile it fell to: the one under its own tile when there is
    // ground to stand on there, else the nearest open tile beside it.
    for (p, kind, m) in fallen {
        let under = p.offset(0, 0, -1);
        let land = if w.grid.walkable(under) {
            Some(under)
        } else {
            clear.iter().copied().min_by_key(|q| (q.dist(p), *q))
        };
        if let Some(q) = land {
            w.create_item_of(
                kind,
                m,
                1,
                crate::items::ItemPlace::Ground(q),
                0.4,
                "upper floor fell",
            );
        }
    }
    let mut hurt = Vec::new();
    for i in caught.into_iter().chain(below) {
        if !w.grid.walkable(w.agents[i].pos) {
            if let Some(q) = clear
                .iter()
                .copied()
                .min_by_key(|q| (q.dist(w.agents[i].pos), *q))
            {
                w.agents[i].pos = q;
                w.agents[i].from = q;
                w.agents[i].path.clear();
                w.agents[i].move_total = 0;
            }
        }
        hurt.push(w.agents[i].id);
        crate::systems::health::wound(
            w,
            i,
            crate::body::Part::LEG_L,
            crate::body::WoundKind::Bruise,
            0.35,
            0.1,
            "when the upper room came down",
            None,
        );
    }
    w.events.push(
        tick,
        Some(at),
        Severity::Major,
        EventKind::UpperFloorFell {
            at,
            tiles: component.len() as u32,
            hurt,
            because: "when its lower support gave way".into(),
        },
    );
}

/// A save from before roofs: every house whose walls stand gets the roof it would have had.
pub fn roof_old_houses(w: &mut World) {
    let tick = w.meta.tick;
    let mut add = Vec::new();
    for c in &w.communities {
        for origin in &c.house_sites {
            // The enclosed part of each house (C69: a house in the middle of a room being
            // added to has a roofed old part and an unwalled new one, and was given no roof
            // at all): a floor tile every neighbour of which is floor or a standing wall.
            let floor = crate::systems::settlement::house_interior(w, *origin);
            let set: std::collections::BTreeSet<TilePos> = floor.iter().copied().collect();
            let wall = w.grid.get(*origin).material;
            let m = crate::systems::settlement::roof_style(w, c.id, wall);
            for p in floor {
                let enclosed = (-1..=1).all(|dy| {
                    (-1..=1).all(|dx| {
                        let q = p.offset(dx, dy, 0);
                        set.contains(&q) || w.grid.get(q).shape == crate::world::Shape::Wall
                    })
                });
                if enclosed {
                    add.push((p, m));
                }
            }
        }
    }
    for (p, m) in add {
        w.roofs.insert(
            p,
            Roof {
                material: m,
                quality: 0.6,
                built: tick,
                snow: 0.0,
            },
        );
    }
}

/// What a house at `p` has come to, for the screen: "A timber house with thatch: walls 18 of
/// 22, roof 4 of 20." Once roofed, how much snow lies on it and how much it will bear.
pub fn house_note(w: &World, p: TilePos) -> Option<String> {
    for c in &w.communities {
        for o in &c.house_sites {
            let plan = crate::houses::plan(w, *o);
            let ring = crate::houses::walls(&plan.floor);
            if !plan.floor.contains(&p) && !ring.iter().any(|(q, _)| *q == p) {
                continue;
            }
            let mut walls = 0;
            let mut edges = 0;
            let mut stone = false;
            // What most of its walls were built of (C56): "an oak house", "a granite house".
            let mut of: std::collections::BTreeMap<Material, u32> = Default::default();
            for (q, _) in ring {
                edges += 1;
                let t = w.grid.get(q);
                if t.shape == Shape::Wall {
                    walls += 1;
                    stone |= t.material == Material::STONE_BLOCK;
                    if let Some(m) = w.made_of(q) {
                        *of.entry(m).or_default() += 1;
                    }
                }
            }
            let most = of
                .iter()
                .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
                .map(|(m, _)| w.grid.materials.get(*m).name.clone());
            let inner = plan.floor;
            let roofs: Vec<&Roof> = inner.iter().filter_map(|q| w.roofs.get(q)).collect();
            let thatch = roofs.iter().any(|r| r.material == Material::THATCH);
            let built = most.unwrap_or_else(|| if stone { "stone" } else { "timber" }.to_string());
            let a = if built.starts_with(['a', 'e', 'i', 'o', 'u']) {
                "An"
            } else {
                "A"
            };
            let kind = match (stone, roofs.is_empty(), thatch) {
                (true, _, _) | (false, true, _) => format!("{a} {built} house"),
                (false, false, true) => format!("{a} {built} house with thatch"),
                (false, false, false) => format!("{a} {built} house with shingles"),
            };
            if walls < edges {
                return Some(format!("{kind} going up: walls {walls} of {edges}."));
            }
            if roofs.len() < inner.len() {
                return Some(format!(
                    "{kind}: walls up, roof {} of {}.",
                    roofs.len(),
                    inner.len()
                ));
            }
            let snow = roofs.iter().map(|r| r.snow).fold(0.0f32, f32::max);
            let bears = roofs.iter().map(|r| r.bears()).fold(f32::MAX, f32::min);
            return Some(if snow >= 1.0 {
                format!(
                    "{kind}, roofed. Snow on it {:.0} hours; its weakest part bears about {:.0}.",
                    snow, bears
                )
            } else {
                format!("{kind}, roofed.")
            });
        }
    }
    None
}
