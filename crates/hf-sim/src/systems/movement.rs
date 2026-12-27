//! Agents follow their paths. Each tile step takes its nav cost in ticks (docs/TIME.md), and
//! the renderer interpolates between `from` and `pos` using `move_ticks / move_total`.

use crate::agents::Agent;
use crate::nav::step_cost;
use crate::world_state::World;

/// How a step related to water, shared by the crossing census and the person's response.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wade {
    /// Stepped from dry ground (or another level) onto a water tile.
    Entered,
    /// Stepped from one water tile onto another.
    Along,
}

/// Whether a person who was on `before` and is now on `after` has just waded: the position
/// changed and the new tile has water on it. Stepping out onto dry ground is not a wade.
pub fn wading_kind(
    before: crate::ids::TilePos,
    after: crate::ids::TilePos,
    grid: &crate::world::WorldGrid,
) -> Option<Wade> {
    if before == after || !grid.get(after).is_water() {
        return None;
    }
    Some(if grid.get(before).is_water() {
        Wade::Along
    } else {
        Wade::Entered
    })
}

/// Any wading step, entered or along.
pub fn wading_step(
    before: crate::ids::TilePos,
    after: crate::ids::TilePos,
    grid: &crate::world::WorldGrid,
) -> bool {
    wading_kind(before, after, grid).is_some()
}

/// Dirt one person leaves on a house floor walking in off mud (OST-318): fifty muddy entries
/// make a house a fifth dirty.
pub const DIRT_PER_MUDDY_ENTRY: f32 = 0.004;
/// Steps of other ground the mud stays on someone's feet after stepping off it (OST-318):
/// enough to cross a yard and a doorway, not a walk across the valley.
pub const MUD_STEPS: u8 = 6;

pub fn step(w: &mut World) {
    let mut trodden: Vec<(i32, i32)> = Vec::new();
    let mut tracked: Vec<crate::ids::TilePos> = Vec::new();
    step_inner(w, &mut trodden, &mut tracked);
    // #84: footsteps on open ground, counted toward a path.
    for k in trodden {
        let e = w.wear.entry(k).or_insert(0);
        *e = e.saturating_add(1);
    }
    // OST-318: mud walked in onto a house floor.
    for p in tracked {
        let e = w.floor_dirt.entry(p).or_insert(0.0);
        *e = (*e + DIRT_PER_MUDDY_ENTRY).min(1.0);
    }
}

/// Whether `p` is a ground-floor tile of a community's house with a roof over it (OST-318):
/// the inside of a built house, not a plot only marked out, which people cross from any side.
/// The ground floor only, the floor `houses::room_stats` reads.
fn house_floor(
    communities: &[crate::society::Community],
    grid: &crate::world::WorldGrid,
    roofs: &std::collections::BTreeMap<crate::ids::TilePos, crate::building::Roof>,
    p: crate::ids::TilePos,
) -> bool {
    let roofed =
        roofs.contains_key(&p) || grid.get(p.offset(0, 0, 1)).shape == crate::world::Shape::Wall;
    roofed
        && communities
            .iter()
            .any(|c| c.house_plans.iter().any(|h| h.floor.contains(&p)))
}

/// OST-318: what a person's step onto `next` does to the mud on their feet. Mud underfoot
/// loads them for `MUD_STEPS` more steps; water washes it off; each step on other ground wears
/// one off; the first house floor tile they step onto takes it all, pushed to `tracked`. Only
/// someone with mud on their feet, or stepping onto mud, looks the house up.
fn carry_mud(
    a: &mut Agent,
    next: crate::ids::TilePos,
    grid: &crate::world::WorldGrid,
    communities: &[crate::society::Community],
    roofs: &std::collections::BTreeMap<crate::ids::TilePos, crate::building::Roof>,
    tracked: &mut Vec<crate::ids::TilePos>,
) {
    // Water over a muddy bed is water first (#1761): it washes the feet and loads nothing.
    let mud = !grid.get(next).is_water()
        && grid.get(next.offset(0, 0, -1)).material == crate::world::Material::MUD;
    if a.mud_on_feet == 0 && !mud {
        return;
    }
    if house_floor(communities, grid, roofs, next) {
        if a.mud_on_feet > 0 {
            tracked.push(next);
        }
        a.mud_on_feet = 0;
    } else if mud {
        a.mud_on_feet = MUD_STEPS;
    } else if grid.get(next).is_water() {
        a.mud_on_feet = 0;
    } else {
        a.mud_on_feet -= 1;
    }
}

fn enter_ford(a: &mut Agent, now: u64, air: f32) {
    use crate::mind::dispositions::underfoot_liking;
    use crate::mind::thoughts::ThoughtKind::{SplashedThrough, WadedCold};
    if air >= 10.0 && underfoot_liking(a, now) > 0.25 {
        a.thoughts.add(SplashedThrough, now, None);
    } else {
        // Refresh the weight as well as the time. It may be warmer on the way back.
        let (normal, days) = WadedCold.shape();
        let weight = if air < 8.0 { -0.2 } else { normal };
        a.thoughts.add_shaped(WadedCold, weight, days, now);
    }
}

fn step_inner(
    w: &mut World,
    trodden: &mut Vec<(i32, i32)>,
    tracked: &mut Vec<crate::ids::TilePos>,
) {
    let pool = &w.survivor_pool;
    let tick_now = w.meta.tick;
    let seed = w.meta.seed;
    let grid = &w.grid;
    let communities = &w.communities;
    let roofs = &w.roofs;
    let mut entering_ford = Vec::new();
    // (#324) Falls this tick: (agent index, levels fallen, into water, cause).
    let mut falls: Vec<(usize, i32, bool, &'static str)> = Vec::new();
    for (ai, a) in w.agents.iter_mut().enumerate() {
        if !a.alive {
            continue;
        }
        // Safety net: if the ground was built or dug away under someone, step to the nearest
        // walkable neighbour rather than being stuck inside a wall forever.
        if !a.is_moving() && !grid.walkable(a.pos) {
            // #324: open air under them (the floor dug or burned away): they fall to whatever
            // they can stand on below, and are hurt by the height. Only down through air or
            // water, never through rock (#444, FIXLOG 2026-10-28: on seed 4 a grass fire made
            // three people's tile unwalkable and they "fell" through six levels of soil and
            // slate into a closed cave). Standing on ground, it is the step aside below.
            if !grid.get(a.pos).shape.is_solid() && !grid.get(a.pos.offset(0, 0, -1)).is_solid() {
                let mut water = false;
                let mut land = None;
                for d in 1..=12 {
                    let q = a.pos.offset(0, 0, -d);
                    let t = grid.get(q);
                    if t.is_solid() {
                        break;
                    }
                    water |= t.is_water();
                    // Deep water takes them in; they swim out from there.
                    if grid.walkable(q) || t.flags.has(crate::world::TileFlags::DEEP) {
                        land = Some(d);
                        break;
                    }
                }
                if let Some(d) = land {
                    a.pos = a.pos.offset(0, 0, -d);
                    a.from = a.pos;
                    a.path.clear();
                    a.path_blocked = true;
                    falls.push((ai, d, water, "fell through the floor"));
                    continue;
                }
            }
            let mut found = None;
            'search: for r in 1..=2 {
                for dy in -r..=r {
                    for dx in -r..=r {
                        for dz in [0, -1, 1] {
                            let q = a.pos.offset(dx, dy, dz);
                            if grid.walkable(q) {
                                found = Some(q);
                                break 'search;
                            }
                        }
                    }
                }
            }
            if let Some(q) = found {
                a.pos = q;
                a.from = q;
                a.path.clear();
                a.path_blocked = true;
            }
            continue;
        }
        if a.is_moving() {
            a.move_ticks += 1;
            continue;
        }
        // Arrived at `pos`; take the next tile if any.
        let Some(next) = a.path.last().copied() else {
            a.move_total = 0;
            a.move_ticks = 0;
            a.from = a.pos;
            continue;
        };
        let adjacent = (next.x - a.pos.x).abs() <= 1
            && (next.y - a.pos.y).abs() <= 1
            && (next.z - a.pos.z).abs() <= 1;
        // Water risen over the head on the way ahead stops someone still on dry ground (#418).
        let into_flood = grid.over_head(next) && !grid.over_head(a.pos);
        if !grid.walkable(next) || !adjacent || into_flood {
            a.path.clear();
            a.path_blocked = true;
            a.move_total = 0;
            a.from = a.pos;
            continue;
        }
        a.path.pop();
        let diagonal = next.x != a.pos.x && next.y != a.pos.y;
        let mut cost = if next.z != a.pos.z {
            crate::time::LEVEL_CHANGE_TICKS
        } else {
            step_cost(grid, next, diagonal)
        };
        if a.injured_until > tick_now {
            cost *= 2;
        }
        // #324: going down a level, now and then someone slips; more often when hurt.
        if next.z < a.pos.z && a.species == crate::agents::Species::Person {
            use rand::Rng;
            let mut r = crate::rng::stream(
                seed,
                &[
                    crate::rng::purpose::AGENT_WORK,
                    a.id.0 as u64,
                    tick_now,
                    0xFA11,
                ],
            );
            let p = if a.injured_until > tick_now {
                1e-4
            } else {
                3e-5
            };
            if r.gen_bool(p) {
                falls.push((ai, 1, false, "slipped going down and fell"));
            }
        }
        a.facing = Agent::facing_toward(a.pos, next);
        a.from = a.pos;
        a.pos = next;
        let undiscovered = a.species == crate::agents::Species::Person && pool.iter().any(|slot|
            matches!(slot.state, crate::opening::SurvivorState::Lost{agent,found:false} if agent==a.id));
        if !undiscovered && !grid.get(next).is_water() {
            use crate::residue::{spill, Kind};
            if a.species == crate::agents::Species::Slime {
                spill(&mut w.residue, next, Kind::Slime, tick_now, 38);
            } else if grid.get(a.from).is_water() {
                spill(&mut w.residue, next, Kind::Water, tick_now, 88);
            } else if a.mud_on_feet > 0 && !house_floor(communities, grid, roofs, next) {
                spill(
                    &mut w.residue,
                    next,
                    Kind::Mud,
                    tick_now,
                    9u8.saturating_mul(a.mud_on_feet),
                );
            }
            if a.body
                .wounds
                .iter()
                .any(|wd| wd.bleeding > 0.0 && wd.tissue != crate::body::Tissue::Organ)
            {
                spill(&mut w.residue, next, Kind::Blood, tick_now, 21);
            }
        }
        if a.species == crate::agents::Species::Person
            && next.z == grid.ground_z(next.x, next.y) + 1
        {
            trodden.push((next.x, next.y));
        }
        if a.species == crate::agents::Species::Person {
            if wading_kind(a.from, next, grid) == Some(Wade::Entered) {
                entering_ford.push(ai);
            }
            if !undiscovered {
                carry_mud(a, next, grid, communities, roofs, tracked);
            }
        }
        a.move_total = cost.max(1);
        a.move_ticks = 1;
    }
    for i in entering_ford {
        let air = w.temp_at(w.agents[i].pos);
        enter_ford(&mut w.agents[i], tick_now, air);
    }
    for (i, levels, water, cause) in falls {
        fall(w, i, levels, water, cause);
    }
}

/// #324, #444: a fall of `levels` storeys, hurting steeply by the height: one level bruises or
/// sprains, two or three can break bones and now and then kill, four or more most likely kill.
/// Deep water under them takes the first three levels of it. Death is recorded as "fell".
pub fn fall(w: &mut World, i: usize, levels: i32, into_water: bool, cause: &str) {
    // scaffold: forces h >= 2 && r.gen::<f32>() < 0.3 + 0.2*h (break vs bruise).
    use crate::body::{Part, WoundKind};
    use rand::Rng;
    if w.agents[i].species != crate::agents::Species::Person {
        return;
    }
    let h = if into_water {
        (levels - WATER_LEVELS).max(0)
    } else {
        levels
    };
    if h == 0 {
        return;
    }
    let mut r = crate::rng::stream(
        w.meta.seed,
        &[
            crate::rng::purpose::AGENT_WORK,
            w.agents[i].id.0 as u64,
            w.meta.tick,
            0xFA12,
        ],
    );
    let death = FALL_DEATH[(h as usize).min(FALL_DEATH.len() - 1)];
    if crate::check::check(
        w,
        "movement.fall",
        None,
        &mut r,
        crate::check::Mode::Float32(death),
    )
    .passed
    {
        // scaffold: forces r.gen::<f32>() < FALL_DEATH[h] ([0, 0, 0.05, 0.25, 0.6, 0.8, 0.95]).
        let id = w.agents[i].id;
        crate::systems::life::die(w, id, "fell".into());
        return;
    }
    // Survived: a bruise or a sprain from a storey; from higher, breaks, more than one from
    // four or more, and bleeding inside.
    let wounds = if h >= 4 { 2 } else { 1 };
    for k in 0..wounds {
        let sev = (0.1 + 0.15 * h as f32 + r.gen::<f32>() * 0.15).min(1.0);
        let kind = if h >= 2
            && crate::check::check(
                w,
                "movement.fall.2",
                None,
                &mut r,
                crate::check::Mode::Float32(0.3 + 0.2 * h as f32),
            )
            .passed
        {
            WoundKind::Break
        } else {
            WoundKind::Bruise
        };
        let part = if k == 0 && h == 1 {
            [Part::LEG_L, Part::LEG_R][r.gen_range(0..2)]
        } else {
            [
                Part::LEG_L,
                Part::LEG_R,
                Part::ARM_L,
                Part::ARM_R,
                Part::HEAD,
            ][r.gen_range(0..5)]
        };
        let bleeding = if h >= 4 { 0.3 } else { 0.0 };
        crate::systems::health::wound(w, i, part, kind, sev, bleeding, cause, None);
    }
}

/// The chance a fall kills, by the storeys fallen (0 to 6 and more).
pub const FALL_DEATH: [f32; 7] = [0.0, 0.0, 0.05, 0.25, 0.6, 0.8, 0.95];
/// Storeys of a fall that deep water under them takes.
pub const WATER_LEVELS: i32 = 3;
