//! Drinking water (#433): where people can drink, and whether the water serves.
//!
//! Fresh water is a body of the valley's surveyed waters (a stream, a lake, a pond, #393) where
//! it still stands, or a well. Flood water spread over the land and water standing in the
//! workings (let in from the rock or a broken-in pond) is muddy and does not serve. In a hard
//! frost the open water is ice (as fishing has it, below -2 C): then a well serves, and so does
//! a hearth, where snow and ice are melted to drink.

use crate::ids::TilePos;
use crate::structures::{Structure, StructureKind};
use crate::World;

/// Below this the open water is ice (fish.rs reads the same).
pub const ICE_C: f32 = -2.0;
/// Drinks a carried vessel holds (a bucket or a pot of water).
pub const VESSEL: u32 = 6;
/// The most a household's barrel holds, in drinks.
pub const STORE_MAX: u32 = 60;
/// Water nearer home than this and no store is kept: they walk to it.
pub const STORE_BEYOND: i32 = 6;

/// The chance a drink from a fouled tile brings the flux, before the Sickness deity lever
/// leans it. One foul drink is a day's unlucky living near a corpse (health.rs daily rolls:
/// 0.05 the flux near the dead lying, 0.2 a sickness close by) condensed into the moment of
/// drinking.
const FLUX_CHANCE: f32 = 0.2;

/// A community's water barrel: a finished, sound barrel within four tiles of home. A ruined one
/// (no condition left, as everywhere else a structure is usable) serves nothing and keeps
/// nothing (#1966).
pub fn barrel(w: &World, home: TilePos) -> Option<TilePos> {
    barrels(w, home).min_by_key(|at| (at.dist(home), *at))
}

/// Every barrel that can receive this store's water. A worker can still
/// pour at the posted tile if a nearer barrel was built during the trip.
pub(crate) fn barrels(w: &World, home: TilePos) -> impl Iterator<Item = TilePos> + '_ {
    w.structures
        .iter()
        .filter(move |s| {
            s.kind == StructureKind::Barrel
                && s.progress >= 1.0
                && s.condition > 0.0
                && s.pos.dist(home) <= 4
        })
        .map(|s| s.pos)
}

/// Whether someone standing at `at` can drink from `source` (#608, FIXLOG 2026-11-03): on it or
/// beside it (diagonals too, as a barrel or a well is reached), at its level or one level above
/// it (a lake lies a level under its bank). Every stand `spots` offers holds this, and every
/// check of whether a drink can be had beside a structure reads it, so the place a person is
/// sent to drink and the place a drink is taken cannot disagree. `TilePos::dist` counts a level
/// as four, so `dist <= 1` refused a stand one level up: a whole town stood on a wall beside its
/// full barrel until it died of thirst.
pub fn reaches(at: TilePos, source: TilePos) -> bool {
    (at.x - source.x).abs() <= 1
        && (at.y - source.y).abs() <= 1
        && (0..=1).contains(&(at.z - source.z))
}

/// How long a stand where a drink failed is not offered to that person again (#608): a quarter
/// of a day, long enough to drink somewhere else and come back. See `dry_key`.
pub const DRY_STAND_TICKS: u64 = crate::time::TICKS_PER_DAY / 4;

/// The `work_cooldowns` key for "no drink was had standing here lately" (#608): the tile packed
/// as `decide::no_way_key` packs it, 0xD marking it.
pub fn dry_key(p: TilePos) -> u32 {
    0xD000_0000 | ((p.x as u32 & 0x7FF) << 17) | ((p.y as u32 & 0x7FF) << 6) | (p.z as u32 & 0x3F)
}

/// A place to drink: where to stand, and what is drunk from there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Spot {
    pub stand: TilePos,
    pub source: TilePos,
    pub well: bool,
    pub(crate) drink_from: DrinkSource,
}

/// A committed drink source. Only open water leaves a water belief or can bring the flux.
#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize)]
pub enum DrinkSource {
    OpenWater(TilePos),
    Well(TilePos),
    Hearth(TilePos),
    Barrel {
        at: TilePos,
        community: crate::ids::CommunityId,
    },
}

impl DrinkSource {
    pub(crate) fn tile(self) -> TilePos {
        match self {
            Self::OpenWater(at) | Self::Well(at) | Self::Hearth(at) | Self::Barrel { at, .. } => at,
        }
    }
}

/// A spot, checked (#608): its stand reaches its source, or the stand is a place where no drink
/// can be had and whoever is sent there stands thirsty.
fn spot(stand: TilePos, drink_from: DrinkSource) -> Spot {
    let source = drink_from.tile();
    debug_assert!(
        reaches(stand, source),
        "a stand at {stand} does not reach {source} (#608)"
    );
    Spot {
        stand,
        source,
        well: matches!(drink_from, DrinkSource::Well(_)),
        drink_from,
    }
}

/// Whether the open water is frozen over, valley-wide: the sky's snow-or-rain call and the
/// hearth-water offers stay on the valley reading (#268's lapse is a per-tile rule).
pub fn frozen(w: &World) -> bool {
    w.weather.temperature_c < ICE_C
}

/// Check the source again on arrival. A dry place to stand is not enough
/// to melt snow when the fire has gone out or water has reached it.
fn melts_snow(w: &World, s: &Structure) -> bool {
    s.kind == StructureKind::Hearth && frozen(w) && s.hearth_status(&w.grid).is_ok()
}

/// Whether the water at `p` is iced over (#268): a tarn on the heights freezes in a cold
/// the valley floor does not.
pub fn frozen_at(w: &World, p: TilePos) -> bool {
    w.temp_at(p) < ICE_C
}

/// Whether `p` is fresh water to drink from now: a tile of a surveyed body that still holds
/// water (not dried by drought), not flood water, not in the workings, and not iced over.
pub fn fresh(w: &World, p: TilePos) -> bool {
    let t = w.grid.get(p);
    t.is_water()
        && !w.flooded.contains(&p)
        && !w.waters.left.contains_key(&p)
        && !w.dug.contains(&p)
        && !frozen_at(w, p)
}

/// Somewhere beside `p` a person can stand to drink: a walkable tile next to it, at its level
/// or one above (a lake lies a level under the grass of its shore).
fn stand_by(w: &World, p: TilePos) -> Option<TilePos> {
    stand_by_where(w, p, |_| true)
}

/// The bank a person can drink from at the water tile `p` (#1708): a stand beside it, else one
/// beside the tile under it when `p` is a surface lying above the bank. Frozen or not.
pub(crate) fn bank_of(w: &World, p: TilePos) -> Option<TilePos> {
    stand_by(w, p).or_else(|| {
        let lower = p.offset(0, 0, -1);
        (w.grid.in_bounds(lower) && w.grid.get(lower).is_water())
            .then(|| stand_by(w, lower))
            .flatten()
    })
}

fn stand_by_where(w: &World, p: TilePos, usable: impl Fn(TilePos) -> bool) -> Option<TilePos> {
    for dz in [1, 0] {
        for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let q = p.offset(dx, dy, dz);
            if w.grid.in_bounds(q)
                && w.grid.walkable(q)
                && !w.grid.get(q).is_water()
                && !w.grid.get(q.offset(0, 0, -1)).is_water()
                && usable(q)
            {
                debug_assert!(reaches(q, p));
                return Some(q);
            }
        }
    }
    None
}

/// Every place to drink within `radius` of `near`, nearest first by the straight line: the
/// shores of the valley's waters where they serve, and finished wells.
pub fn spots(w: &World, near: TilePos, radius: i32) -> Vec<Spot> {
    let mut out: Vec<(i32, Spot)> = Vec::new();
    for s in w
        .structures
        .iter()
        .filter(|s| s.kind == StructureKind::Well && s.progress >= 1.0)
    {
        let d = s.pos.dist(near);
        if d <= radius {
            if let Some(stand) = stand_by(w, s.pos).or(Some(s.pos)) {
                out.push((d, spot(stand, DrinkSource::Well(s.pos))));
            }
        }
    }
    // Frozen over, a hearth melts snow and ice (#433): what anyone does in a hard winter.
    if frozen(w) {
        for s in w.structures.iter().filter(|s| melts_snow(w, s)) {
            let d = s.pos.dist(near);
            if d <= radius {
                // A hearth can serve the people below it even if the ledge
                // above it belongs to a different navigation region.
                if let Some(stand) = stand_by_where(w, s.pos, |p| {
                    p == near || w.nav.as_ref().is_none_or(|nav| nav.reach(near, p))
                }) {
                    out.push((d, spot(stand, DrinkSource::Hearth(s.pos))));
                }
            }
        }
    }
    if !frozen(w) {
        for b in w.waters.bodies.iter() {
            // Every water tile of it, not only its surveyed shore: in a drought the shore dries
            // and the water's edge is what was its middle.
            for &p in &b.tiles {
                let d = p.dist(near);
                if d > radius || !fresh(w, p) {
                    continue;
                }
                // A surface standing above the bank (a river two tiles deep over ground the
                // bank shares): the bank reaches the water tile at its own level, which is where
                // `can_drink_at` looks, so use the one below the listed surface when the surface
                // itself has no stand.
                let found = stand_by(w, p).map(|st| (st, p)).or_else(|| {
                    let lower = p.offset(0, 0, -1);
                    if w.grid.in_bounds(lower) && fresh(w, lower) {
                        stand_by(w, lower).map(|st| (st, lower))
                    } else {
                        None
                    }
                });
                if let Some((stand, p)) = found {
                    // A river in spate is drunk from only where the bank stands above any
                    // flood yet seen: nobody goes down into a flood to drink.
                    if b.high && w.waters.flooded_once(stand.x, stand.y) {
                        continue;
                    }
                    out.push((d, spot(stand, DrinkSource::OpenWater(p))));
                }
            }
        }
    }
    // A household's store, while it holds water, and only when there is no other water to
    // drink at within a short walk clear of any flood (#433: drunk from by all whose way
    // passed it, the store of seed 4 stood empty when its stream flooded).
    let water_near = out
        .iter()
        .any(|(d, s)| *d <= 12 && !crate::systems::hazards::in_floods_way(w, s.stand));
    if !water_near {
        for c in w.communities.iter().filter(|c| !c.dissolved && c.water > 0) {
            if let Some(b) = barrel(w, c.home) {
                let d = b.dist(near);
                if d <= radius {
                    if let Some(stand) = stand_by(w, b) {
                        out.push((
                            d,
                            spot(
                                stand,
                                DrinkSource::Barrel {
                                    at: b,
                                    community: c.id,
                                },
                            ),
                        ));
                    }
                }
            }
        }
    }
    out.sort_by_key(|(d, s)| (*d, s.source));
    out.into_iter().map(|(_, s)| s).collect()
}

/// The nearest place to drink within `radius` of `from` that can be walked to.
pub fn nearest(w: &World, from: TilePos, radius: i32) -> Option<Spot> {
    candidates(w, from, radius, |_| false).into_iter().next()
}

/// The nearest place within `radius` of `from` to fetch water for household `cid`'s barrel
/// (#1937): any place to drink that can be walked to except that barrel, which is the store
/// being filled and no source for it. Another household's barrel is only a last resort, however
/// near it is: two households filling from each other would carry the same water back and forth
/// and never go to the well. Where their own barrel is all the water there is, there is nothing
/// to fetch, and whoever is thirsty drinks from it.
pub fn nearest_for_store(
    w: &World,
    from: TilePos,
    radius: i32,
    cid: crate::ids::CommunityId,
) -> Option<Spot> {
    let any = |s: &Spot| matches!(s.drink_from, DrinkSource::Barrel { .. });
    let own = |s: &Spot| matches!(s.drink_from, DrinkSource::Barrel { community, .. } if community == cid);
    candidates(w, from, radius, any)
        .into_iter()
        .next()
        .or_else(|| candidates(w, from, radius, own).into_iter().next())
}

/// The nearest 48 reachable, distinct stands outside flood danger, in straight-line order,
/// leaving out any spot `left_out` names. The leaving out is done before the 48 are kept, so a
/// spot nobody would use (water already believed salt) does not use up a place that the water
/// beyond it needed (#1928). It is asked only of a spot that would otherwise be kept, so only
/// as far down the list as the 48 are filled.
fn candidates(
    w: &World,
    from: TilePos,
    radius: i32,
    left_out: impl Fn(&Spot) -> bool,
) -> Vec<Spot> {
    let Some(nav) = &w.nav else {
        return Vec::new();
    };
    let mut tried = std::collections::BTreeSet::new();
    spots(w, from, radius)
        .into_iter()
        .filter(|s| tried.insert(s.stand))
        // Not into a flood's way (#418): the next bank clear of it serves.
        .filter(|s| !crate::systems::hazards::in_floods_way(w, s.stand))
        // A component lookup, not a path search. A distant bank across a cliff must
        // not use up the shortlist before the first accessible well (#1201).
        .filter(|s| s.stand == from || nav.reach(from, s.stand))
        .filter(|s| !left_out(s))
        .take(48)
        .collect()
}

/// What `knowledge` believes of a spot's water, as a `TAG_WATER_*` value (#453, epic #477
/// part 4): the belief of the spot's own tile, else of a tile of the same body of water.
/// A foul belief anywhere taints the whole body for them — one foul shore noted is the
/// pond remembered foul. None where the water was never perceived.
fn believed_tag(w: &World, knowledge: &crate::mind::knowledge::Knowledge, s: &Spot) -> Option<u16> {
    use crate::mind::knowledge::Known;
    let mut tag = knowledge.get(Known::Water(s.source)).map(|b| b.tag);
    // A salt belief for this exact source cannot be downgraded by an inferred
    // association with another shore. A later reinspection can replace it.
    if matches!(
        tag,
        Some(crate::floods::TAG_WATER_FOUL | crate::floods::TAG_WATER_SALT)
    ) {
        return tag;
    }
    let body = crate::floods::body_at(w, s.source)?;
    for (k, b) in knowledge.iter_kind(|k| matches!(k, Known::Water(_))) {
        if let Known::Water(p) = k {
            if *p == s.source {
                continue;
            }
            // Same column of the same surveyed body (body_at matches by column).
            let same = crate::floods::body_at(w, *p).is_some_and(|ob| std::ptr::eq(ob, body));
            if !same {
                continue;
            }
            // Foul taints the whole body for them; else the first belief by key order.
            match (tag, b.tag) {
                (_, crate::floods::TAG_WATER_FOUL) => return Some(b.tag),
                (None, t) => tag = Some(t),
                _ => {}
            }
        }
    }
    tag
}

/// The nearest place to drink within `radius` of `from`, chosen by what `knowledge`
/// believes of each water (#453, epic #477 part 4, FIXLOG 2026-10-30): a spot whose water is
/// known salt is never worth the walk; one known foul is shunned unless `desperate` — thirst
/// past the parched mark (decide.rs), or nothing they could believe fresh within reach.
/// Water never perceived is assumed fresh: they can be wrong, and part 3's flux roll, ground
/// truth at drink time, is the punishment.
///
/// A stand where agent `i` lately failed to drink (`dry_key`, #608) is passed over: they go to
/// the next water, not back to stand where no drink was had.
pub fn nearest_knowing(
    w: &World,
    i: usize,
    from: TilePos,
    radius: i32,
    knowledge: &crate::mind::knowledge::Knowledge,
    desperate: bool,
) -> Option<Spot> {
    w.nav.as_ref()?;
    drink_choices(w, i, from, radius, knowledge, desperate).next()
}

/// Reuse the same flood, quality and dry-stand exclusions when several
/// sources compete. The single-target path still stops at the first match.
pub(crate) fn drink_choices<'a>(
    w: &'a World,
    i: usize,
    from: TilePos,
    radius: i32,
    knowledge: &'a crate::mind::knowledge::Knowledge,
    desperate: bool,
) -> impl Iterator<Item = Spot> + 'a {
    let now = w.meta.tick;
    let cooldowns = &w.agents[i].work_cooldowns;
    let tag = move |s: &Spot| believed_tag(w, knowledge, s);
    let salt = move |s: &Spot| tag(s) == Some(crate::floods::TAG_WATER_SALT);
    // Water they believe salt and stands they lately found dry are left out before the nearest
    // 48 are kept, not after, so a long shore known for what it is cannot fill the shortlist
    // and leave the fresh water beyond it out of it (#1928).
    let left_out = |s: &Spot| salt(s) || cooldowns.get(&dry_key(s.stand)).is_some_and(|t| *t > now);
    let spots: Vec<Spot> = candidates(w, from, radius, left_out);
    let foul = move |s: &Spot| tag(s) == Some(crate::floods::TAG_WATER_FOUL);
    // Nothing they could believe fresh in reach is its own desperation: foul water or none.
    let desperate = desperate || !spots.iter().any(|s| !foul(s));
    spots.into_iter().filter(move |s| desperate || !foul(s))
}

/// Whether someone standing at `at` can drink there now: fresh water or a well beside them.
pub fn can_drink_at(w: &World, at: TilePos) -> bool {
    (-1..=0).any(|dz| {
        [(0, 0), (0, 1), (1, 0), (0, -1), (-1, 0)]
            .iter()
            .any(|(dx, dy)| {
                let q = at.offset(*dx, *dy, dz);
                w.grid.in_bounds(q)
                    && (fresh(w, q)
                        || w.structures.iter().any(|s| {
                            s.kind == StructureKind::Well && s.progress >= 1.0 && s.pos == q
                        }))
            })
    }) || w.structures.iter().any(|s| {
        ((s.kind == StructureKind::Well && s.progress >= 1.0) || melts_snow(w, s))
            && reaches(at, s.pos)
    })
}

/// The water kept for a community lasts as long as a sound barrel by home to keep it in (#1966).
/// The count is one number for the household, not a tally per barrel, so it is read each hour
/// against the barrel: with none left (burned, fallen, crushed, buried or ruined, or the camp
/// moved off from it) the water went with it and the count goes to nothing. It is not left to
/// be drunk at the next barrel, which would serve water nobody had carried to it. With a sound
/// barrel left, whatever else was lost, the count is kept as it was.
pub fn keep_store(w: &mut World) {
    if w.meta.tick % crate::time::TICKS_PER_HOUR != 41 {
        return;
    }
    let unkept: Vec<usize> = (0..w.communities.len())
        .filter(|&k| w.communities[k].water > 0 && barrel(w, w.communities[k].home).is_none())
        .collect();
    let tick = w.meta.tick;
    for k in unkept {
        // Recorded once as spilled, so a store emptied by losing its barrel (or found with a
        // count and no barrel in a save made before barrels held it) leaves a line behind.
        let amount = std::mem::take(&mut w.communities[k].water);
        let (id, at) = (w.communities[k].id, w.communities[k].home);
        w.events.push(
            tick,
            Some(at),
            crate::events::Severity::Minor,
            crate::events::EventKind::WaterSpilled {
                community: id,
                at,
                amount,
            },
        );
    }
}

fn barrel_store_at(w: &World, at: TilePos) -> Option<usize> {
    w.communities.iter().position(|c| {
        !c.dissolved && c.water > 0 && barrel(w, c.home).is_some_and(|b| reaches(at, b))
    })
}

pub(crate) fn has_drink_at(w: &World, at: TilePos) -> bool {
    can_drink_at(w, at) || barrel_store_at(w, at).is_some()
}

/// Whether `source` still gives water (#1937): open water that is still fresh, a finished well,
/// a hearth that still melts snow, or a household's barrel that still holds water and still
/// stands where it did. The one rule a drink and the filling of a vessel both ask.
fn gives(w: &World, source: DrinkSource) -> bool {
    let p = source.tile();
    match source {
        DrinkSource::OpenWater(_) => w.grid.in_bounds(p) && fresh(w, p),
        DrinkSource::Well(_) => w
            .structures
            .iter()
            .any(|s| s.pos == p && s.kind == StructureKind::Well && s.progress >= 1.0),
        DrinkSource::Hearth(_) => w.structures.iter().any(|s| s.pos == p && melts_snow(w, s)),
        DrinkSource::Barrel { community, .. } => w.communities.iter().any(|c| {
            c.id == community && !c.dissolved && c.water > 0 && barrel(w, c.home) == Some(p)
        }),
    }
}

/// Finish the chosen drink, with no substitution if its source changed while walking.
pub(crate) fn drink_from(w: &mut World, i: usize, source: DrinkSource) -> bool {
    let p = source.tile();
    if !reaches(w.agents[i].pos, p) || !gives(w, source) {
        return false;
    }
    let open_water = match source {
        DrinkSource::OpenWater(_) => Some(p),
        DrinkSource::Barrel { community, .. } => {
            if let Some(c) = w.communities.iter_mut().find(|c| c.id == community) {
                c.water -= 1;
            }
            None
        }
        DrinkSource::Well(_) | DrinkSource::Hearth(_) => None,
    };
    receive_drink(w, i, open_water);
    true
}

/// Whether household `cid`, at `home`, still has something to carry water in: a bucket, a pot,
/// or a hide sewn up for a skin.
pub(crate) fn has_vessel(w: &World, cid: crate::ids::CommunityId, home: TilePos) -> bool {
    let here = crate::systems::settlement::Here::of(w, cid, home);
    w.items.iter().any(|it| {
        matches!(
            it.kind,
            crate::items::ItemKind::Bucket
                | crate::items::ItemKind::Vessel
                // A hide sewn up is a water skin.
                | crate::items::ItemKind::Hide
                | crate::items::ItemKind::Leather
        ) && here.holds_item(it)
    })
}

/// Agent `i`, standing beside `source`, fills household `cid`'s vessel there (#1937). Returns
/// the drinks taken, 0 if nothing was: the water is not there (dried, taken down, frozen), the
/// household has no vessel left, or the source is the household's own barrel, which is not
/// water to fetch but the store itself. A barrel that is another household's is drawn on: a
/// vessel of it, or what is left.
pub fn fill(w: &mut World, i: usize, source: DrinkSource, cid: crate::ids::CommunityId) -> u32 {
    let Some(home) = w
        .communities
        .iter()
        .find(|c| c.id == cid && !c.dissolved)
        .map(|c| c.home)
    else {
        return 0;
    };
    if !reaches(w.agents[i].pos, source.tile())
        || !has_vessel(w, cid, home)
        || !gives(w, source)
        || matches!(source, DrinkSource::Barrel { community, .. } if community == cid)
    {
        return 0;
    }
    match source {
        DrinkSource::Barrel { community, .. } => {
            let Some(c) = w.communities.iter_mut().find(|c| c.id == community) else {
                return 0;
            };
            let taken = c.water.min(VESSEL);
            c.water -= taken;
            taken
        }
        _ => VESSEL,
    }
}

/// Agent `i` drinks from what is beside them (#433): fresh water or a well, else a
/// household's barrel with water in it. True if they drank.
pub fn drink(w: &mut World, i: usize) -> bool {
    let at = w.agents[i].pos;
    if !can_drink_at(w, at) {
        let Some(k) = barrel_store_at(w, at) else {
            return false;
        };
        w.communities[k].water -= 1;
    }
    // Where they drank is water they know of (#433): a lake a level under its bank was not
    // seen by the eye's scan of their own level.
    let source = (-1..=0).find_map(|dz| {
        [(0, 1), (1, 0), (0, -1), (-1, 0)]
            .iter()
            .map(|(dx, dy)| at.offset(*dx, *dy, dz))
            .find(|q| w.grid.in_bounds(*q) && fresh(w, *q))
    });
    receive_drink(w, i, source);
    true
}

fn receive_drink(w: &mut World, i: usize, source: Option<TilePos>) {
    // scaffold: forces r.gen::<f32>() < FLUX_CHANCE (0.2) * Sickness lean * how foul the tile is (NOTE: RNG keyed by agent+day, not per drink).
    let tick = w.meta.tick;
    // Tagged with what the drink taught them (#453 part 4): a fouled tile tasted is
    // remembered foul.
    let who = w.agents[i].id;
    let tag = source.map(|p| {
        if w.waters.foul.contains_key(&p) && crate::systems::water_quality::noticed(w, who, p) {
            crate::floods::TAG_WATER_FOUL
        } else {
            crate::floods::quality(w, p)
                .map(|q| q.tag())
                .unwrap_or(crate::floods::TAG_WATER_FRESH)
        }
    });
    {
        let a = &mut w.agents[i];
        a.needs.thirst = 1.0;
        a.needs.parched_ticks = 0;
        if let (Some(p), Some(tag)) = (source, tag) {
            a.knowledge
                .note(crate::mind::knowledge::Known::Water(p), p, tick, tag);
        }
    }
    // FIXLOG 2026-10-30 #453 (epic #477, part 3): a drink from a fouled tile can bring the
    // flux. The foul map is read first — a salt or brackish tile fouls the same as fresh, and
    // salt's own effects are part 4. Wells and barrel stores never reach here: `source` is a
    // tile of open water, and they are none. The roll is once per drink, keyed by agent and
    // day like health.rs's daily rolls, and the Sickness lever leans it.
    if let Some(p) = source {
        if w.waters.foul.contains_key(&p) {
            let sickness = w.lean(crate::deity::Lever::Sickness, crate::deity::Scope::Valley);
            let mut r = crate::rng::stream(
                w.seed(),
                &[
                    crate::rng::purpose::DRINK_FLUX,
                    w.agents[i].id.0 as u64,
                    tick / crate::time::TICKS_PER_DAY,
                ],
            );
            // W852-L: how foul it is weighs the chance (water_quality::strength).
            let strength = crate::systems::water_quality::strength(w, p);
            if crate::check::check(
                w,
                "water.receive_drink",
                None,
                &mut r,
                crate::check::Mode::Float32(FLUX_CHANCE * sickness * strength),
            )
            .passed
            {
                crate::systems::health::catch_at(
                    w,
                    i,
                    crate::body::IllnessKind::Flux,
                    0.35,
                    "the flux from foul water",
                );
            }
        }
    }
}

/// The planner's part (systems/settlement.rs): a household whose water is more than a few
/// steps from home keeps a day's water in a barrel by home, filled a vessel at a time by
/// whoever takes the order, while it has a bucket, a pot or a skin (a hide) to carry it in.
pub fn plan_store(w: &mut World, cid: crate::ids::CommunityId, home: TilePos) {
    // A store with no barrel left holds nothing: the water went with it, and a barrel built
    // later starts empty (#1966).
    let Some(far) = crate::wells::water_within(w, home, 40) else {
        return;
    };
    // Water near home that floods (#433: in seed 4 every bank within reach lay in the
    // flood's way for a day at a time, and all were parched): keep water in as well.
    let floods =
        (-8..=8).any(|dy| (-8..=8).any(|dx| w.waters.flooded_once(home.x + dx, home.y + dy)));
    if far <= STORE_BEYOND && !floods {
        return;
    }
    let posted = |w: &World, k: crate::work::DesignationKind| {
        w.designations
            .iter()
            .filter(|d| !d.done && d.kind == k && d.pos.dist(home) <= 6)
            .count()
    };
    let Some(b) = barrel(w, home) else {
        let wood = crate::world::Material::WOOD;
        if posted(
            w,
            crate::work::DesignationKind::BuildStructure(StructureKind::Barrel, wood),
        ) == 0
        {
            if let Some(p) =
                crate::systems::settlement::find_flat_area(w, home.offset(2, 2, 0), 1, 1, 0)
            {
                let d = crate::systems::settlement::make(
                    w,
                    crate::work::DesignationKind::BuildStructure(StructureKind::Barrel, wood),
                    p,
                    6,
                );
                w.designations.push(d);
            }
        }
        return;
    };
    let vessel = has_vessel(w, cid, home);
    if !vessel {
        return;
    }
    let Some(c) = w.communities.iter().find(|c| c.id == cid) else {
        return;
    };
    // A day's water: four drinks a head.
    let want = (c.members.len() as u32 * 4).clamp(VESSEL, STORE_MAX);
    let open = posted(w, crate::work::DesignationKind::FetchWater) as u32;
    if c.water + open * VESSEL < want && open < 2 {
        let mut d =
            crate::systems::settlement::make(w, crate::work::DesignationKind::FetchWater, b, 5);
        d.community = Some(cid);
        w.designations.push(d);
    }
}
