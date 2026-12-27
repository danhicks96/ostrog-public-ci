//! Plant growth. Striped: each plant advances once per 60 ticks (a game-hour has 20 stripes),
//! so growth is cheap and still smooth at observation scale.

use crate::world_state::World;

pub const STRIPE: u64 = 60;

pub fn step(w: &mut World) {
    let t = w.meta.tick;
    let gf = w.weather.growth_factor;
    let stride = STRIPE as usize;
    let stripe = (t % STRIPE) as usize;
    // The hollow by the portal stone checks only the plants due to grow.
    let hollow = crate::thin::stone(w)
        .filter(|_| w.thin.strength > 0.3)
        .map(|s| (s, crate::thin::radius(w) * 0.5));
    // Crops beside water grow a third faster and escape drought.
    let drought = crate::spells::now(w) == Some(crate::spells::SpellKind::Drought);
    let season = w.calendar().season;
    // The weeds alive right now: a crop within a step of one is crowded and grows at half
    // rate until it is pulled. Gathered once (weeds are few) so the crop scan below stays
    // cheap (#286).
    let weeds: Vec<crate::ids::TilePos> = w
        .plants
        .iter()
        .filter(|p| p.alive && p.kind.is_weed())
        .map(|p| p.pos)
        .collect();
    // Each crop to its own ground and season (#286): how well it suits the biome it is sown
    // in, rye on into autumn, the thirsty ones slow away from water. A thistle within a step
    // crowds the crop: it grows at half the rate until the weed is pulled.
    // Store one site's inputs per plant in the active stripe. Slot n belongs to
    // plant stripe + n * stride, including inactive or dead plants in that stripe.
    struct Site {
        watered: bool,
        crop_fit: f32,
        hollow: bool,
    }

    // Light for crops (#1786): a crop under a roof or rock, or beside a mature green tree, grows
    // at `CROP_SHADE` of its rate, as wild plants lose to shade. The trees are listed only when
    // this stripe has a crop to ask about.
    // scaffold: one flat 0.6 for every crop; what shade costs a crop is a design question on the
    // board (#1786), not a tuning decision.
    const CROP_SHADE: f32 = 0.6;
    let canopy: Vec<crate::ids::TilePos> = if w
        .plants
        .iter()
        .skip(stripe)
        .step_by(stride)
        .any(|p| p.alive && p.kind.is_crop())
    {
        w.plants
            .iter()
            .filter(|q| q.alive && q.kind.is_green_tree() && q.mature())
            .map(|q| q.pos)
            .collect()
    } else {
        Vec::new()
    };
    let sites: Vec<Site> = w
        .plants
        .iter()
        .skip(stripe)
        .step_by(stride)
        .map(|p| {
            let is_crop = p.kind.is_crop();
            let watered = p.alive
                && (p.kind == crate::plants::PlantKind::Root || is_crop)
                && watered(w, p.pos);
            let mut crop_fit = 1.0;
            if p.alive && is_crop {
                let crowded = weeds.iter().any(|t| t.z == p.pos.z && t.dist(p.pos) <= 1);
                let ground = w
                    .grid
                    .biome_at(p.pos.x, p.pos.y)
                    .map(|b| crate::plants::crop_suits(p.kind, b))
                    .unwrap_or(1.0);
                let ground_material = w.grid.get(p.pos.offset(0, 0, -1)).material;
                let material_factor = crate::plants::crop_ground_factor(p.kind, ground_material);
                let thirst = if crate::plants::thirsty(p.kind) && !watered {
                    0.5
                } else {
                    1.0
                };
                let weed = if crowded { 0.5 } else { 1.0 };
                let shaded = crate::building::roofed(w, p.pos)
                    || crate::building::walled_over(w, p.pos)
                    || canopy.iter().any(|t| {
                        t.z == p.pos.z && (t.x - p.pos.x).abs() <= 1 && (t.y - p.pos.y).abs() <= 1
                    });
                let light = if shaded { CROP_SHADE } else { 1.0 };
                crop_fit = light
                    * ground
                    * material_factor
                    * thirst
                    * weed
                    * crate::plants::crop_season(p.kind, season);
            }
            Site {
                watered,
                crop_fit,
                hollow: hollow
                    .is_some_and(|(s, reach)| p.pos.z == s.z && p.pos.dist(s) as f32 <= reach),
            }
        })
        .collect();
    // Wild plants read the site as crops do: ground, water, shade under a mature tree, and a
    // crowd of living plants within a tile. Trees take ground and crowding only. This runs every
    // tick but asks about one stripe of plants, so one pass over the plants fills a small
    // open-addressed table of the tiles beside the stripe's wild plants (no hashing of floats, no
    // sorting, nothing sized by the whole valley) and counts into it.
    // Root is irrigated like a crop above but is wild ground cover here.
    let wild_of = |p: &crate::plants::Plant| p.alive && !p.kind.is_crop() && p.kind.grows();
    let asked: Vec<usize> = (stripe..w.plants.len())
        .step_by(stride)
        .filter(|&i| wild_of(&w.plants[i]))
        .collect();
    let wild: Vec<f32> = if asked.is_empty() {
        Vec::new()
    } else {
        // Tile key: exact for any in-bounds position.
        let key = |x: i32, y: i32, z: i32| -> u64 {
            ((x as u64 & 0xF_FFFF) << 42) | ((y as u64 & 0xF_FFFF) << 21) | (z as u64 & 0x1F_FFFF)
        };
        // Nine tiles per asked plant, at most half full.
        let slots = (asked.len() * 18).next_power_of_two().max(64);
        let shift = 64 - slots.trailing_zeros();
        let at = |k: u64| (k.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> shift) as usize;
        // slot -> (key, index into `asked`); key 0 with owner u32::MAX is empty.
        let mut table: Vec<(u64, u32)> = vec![(0, u32::MAX); slots];
        // One bit per (x, y) modulo 128, set beside each asked plant: most plants are nowhere near
        // an asked one and are turned away by a read of this 2 KB array.
        let mut seen = [0u64; 256];
        let bit = |x: i32, y: i32| (((x & 127) << 7) | (y & 127)) as usize;
        for (s, &i) in asked.iter().enumerate() {
            let q = w.plants[i].pos;
            for dx in -1..=1 {
                for dy in -1..=1 {
                    let k = key(q.x + dx, q.y + dy, q.z);
                    let mut h = at(k);
                    while table[h].1 != u32::MAX {
                        h = (h + 1) & (slots - 1);
                    }
                    table[h] = (k, s as u32);
                    let b = bit(q.x + dx, q.y + dy);
                    seen[b >> 6] |= 1 << (b & 63);
                }
            }
        }
        {
            let mut crowd = vec![0u32; asked.len()];
            let mut shaded = vec![false; asked.len()];
            for q in w.plants.iter().filter(|q| q.alive) {
                // Probe by tile first: the kind tests (`is_tree` builds a lore row) are only
                // worth running for the few plants that stand beside an asked one.
                let k = key(q.pos.x, q.pos.y, q.pos.z);
                let b = bit(q.pos.x, q.pos.y);
                if seen[b >> 6] & (1 << (b & 63)) == 0 {
                    continue;
                }
                let mut h = at(k);
                let mut tested = false;
                let (mut living, mut tree) = (false, false);
                while table[h].1 != u32::MAX {
                    if table[h].0 == k {
                        if !tested {
                            living = q.kind.grows();
                            tree = q.kind.is_green_tree() && q.mature();
                            tested = true;
                        }
                        let s = table[h].1 as usize;
                        if living {
                            crowd[s] += 1;
                        }
                        if tree {
                            shaded[s] = true;
                        }
                    }
                    h = (h + 1) & (slots - 1);
                }
            }
            let mut out = vec![1.0f32; asked.len()];
            for (s, &i) in asked.iter().enumerate() {
                let p = &w.plants[i];
                let mut f =
                    crate::plants::ground_factor(w.grid.get(p.pos.offset(0, 0, -1)).material);
                if !p.kind.is_tree() {
                    f *= if sites[i / stride].watered {
                        1.0 // already drunk above (Root)
                    } else if crate::systems::plants::watered(w, p.pos) {
                        1.2
                    } else {
                        0.8
                    };
                    if shaded[s] {
                        f *= if matches!(
                            p.kind,
                            crate::plants::PlantKind::Fern | crate::plants::PlantKind::Mushroom
                        ) {
                            1.1
                        } else {
                            0.6
                        };
                    }
                }
                if crowd[s] > 3 {
                    f *= 0.7;
                }
                out[s] = f;
            }
            out
        }
    };
    // `wild` has one factor for each of `asked`, in plant order; `next` walks it.
    let mut next = 0;
    for (n, p) in w.plants.iter_mut().skip(stripe).step_by(stride).enumerate() {
        let i = stripe + n * stride;
        let site = if asked.get(next) == Some(&i) {
            next += 1;
            wild.get(next - 1).copied().unwrap_or(1.0)
        } else {
            1.0
        };
        let Site {
            watered,
            crop_fit,
            hollow,
        } = sites[n];
        if p.alive && !hollow {
            let g = if watered {
                (if drought { gf / 0.4 } else { gf }) * 1.3
            } else {
                gf
            };
            p.grow(STRIPE, g * crop_fit * site, season);
        }
    }
    // #286: thistle, the weed of worked ground. A worked field picks it up: each empty field
    // tile of a living community rolls a small chance in every eighth stripe, i.e. about sixty
    // times a day (~0.5 thistles per empty tile per day at this rate), from a stream of its
    // own so the rest of the world is where it was. Left alone it crowds the crops beside it;
    // the planner orders it pulled where it presses them (settlement.rs). The block runs once
    // per stripe, not once per tick: the filter and the roll key both used t / STRIPE, so the
    // sixty ticks of a stripe re-tested the same tiles with the same stream — sixty identical
    // answers and sixty scans of w.plants per tile (coordinator review, #676).
    if t.is_multiple_of(STRIPE) {
        let mut seed_at: Vec<crate::ids::TilePos> = Vec::new();
        for c in &w.communities {
            if c.dissolved {
                continue;
            }
            for (n, f) in c.field_tiles.iter().enumerate() {
                if !(n as u64 + t / STRIPE).is_multiple_of(8) {
                    continue;
                }
                let mut r = crate::rng::stream(
                    w.meta.seed,
                    &[
                        crate::rng::purpose::PLANTS,
                        0x7715,
                        c.id.0 as u64,
                        f.x as u64,
                        f.y as u64,
                        f.z as u64,
                        t / STRIPE,
                    ],
                );
                if !crate::check::check(
                    w,
                    "plants.step",
                    None,
                    &mut r,
                    crate::check::Mode::Bool(0.008),
                )
                .passed
                {
                    continue;
                }
                if w.plants.iter().any(|p| p.alive && p.pos == *f) {
                    continue;
                }
                seed_at.push(*f);
            }
        }
        for f in seed_at {
            let variant = (f.x * 31 + f.y * 17) as u32;
            w.plants.push(crate::plants::Plant::new(
                f,
                crate::plants::PlantKind::Thistle,
                0.15,
                variant,
            ));
        }
    }
}

/// Water within three tiles at the same level, or the level below (#325), or reached there by
/// a dug channel (channels.rs). The sea's salt water irrigates nothing, beside a shore or down
/// a ditch (#1676); water not yet surveyed, fresh and brackish all do.
pub fn watered(w: &World, p: crate::ids::TilePos) -> bool {
    if !w.channels.is_empty() && crate::channels::waters(w, p) {
        return true;
    }
    if !w.grid.water_near(p, 3) {
        return false;
    }
    if !w
        .waters
        .bodies
        .iter()
        .any(|b| b.quality == crate::floods::WaterQuality::Salt)
    {
        return true;
    }
    fresh_water_near(w, p, 3)
}

/// Whether any water tile within `r` tiles of `p`, on its level or the one below, is not the
/// sea's (`water_near`'s reach, tile by tile).
fn fresh_water_near(w: &World, p: crate::ids::TilePos, r: i32) -> bool {
    for z in [p.z, p.z - 1] {
        for y in p.y - r..=p.y + r {
            for x in p.x - r..=p.x + r {
                let q = crate::ids::TilePos::new(x, y, z);
                if w.grid.in_bounds(q)
                    && w.grid.get(q).is_water()
                    && crate::floods::quality(w, q) != Some(crate::floods::WaterQuality::Salt)
                {
                    return true;
                }
            }
        }
    }
    false
}

/// Whether the people who farm `pos` (the standing community whose home is nearest, within 45)
/// have a loom that can still be used within 45 tiles of it (#1674): a finished one, not worn
/// to nothing, that lies on their own ground and not nearer another community's home.
fn own_loom_near(w: &World, pos: crate::ids::TilePos) -> bool {
    let nearest = |p: crate::ids::TilePos| {
        w.communities
            .iter()
            .filter(|c| !c.dissolved)
            .min_by_key(|c| (c.home.dist(p), c.id))
    };
    let Some(owner) = nearest(pos).filter(|c| c.home.dist(pos) <= 45) else {
        return false;
    };
    w.structures.iter().any(|s| {
        s.kind == crate::structures::StructureKind::Loom
            && s.progress >= 1.0
            && s.condition > 0.0
            && s.pos.dist(pos) <= 45
            && nearest(s.pos).is_some_and(|c| c.id == owner.id)
    })
}

/// What farmers sow at `pos` (#286): the food crop that does best on its ground (plants.rs
/// `best_crop`), or flax on one tile in six of a field whose people have a loom and no reeds
/// or nettles within reach to cut for it.
pub fn crop_for(w: &World, pos: crate::ids::TilePos) -> crate::plants::PlantKind {
    // scaffold: forces (pos.x*7 + pos.y*3).rem_euclid(6) == 0 forces Flax when loom exists & no wild fibre within 50.
    use crate::plants::{Gives, PlantKind};
    let biome = w
        .grid
        .biome_at(pos.x, pos.y)
        .unwrap_or(crate::world::gen::biome::Biome::Grassland);
    let wet = watered(w, pos);
    if (pos.x * 7 + pos.y * 3).rem_euclid(6) == 0
        && own_loom_near(w, pos)
        && !w.plants.iter().any(|p| {
            p.alive
                && p.mature()
                && !p.kind.is_crop()
                && matches!(p.kind.lore().gives, Gives::Fibre(_))
                && p.pos.dist(pos) <= 50
        })
    {
        return PlantKind::Flax;
    }
    crate::plants::best_crop(biome, wet)
}

/// A single planting of the camp's actual field. The farmer may still sow
/// from it, and a hungry resident may eat it. Cooking, brewing and trade
/// only use the surplus. Recheck at pickup because two plans may overlap.
pub(crate) fn spare_seed(
    w: &World,
    pos: crate::ids::TilePos,
    lot: crate::ids::ItemId,
    kind: crate::items::ItemKind,
    material: crate::world::Material,
    worker: Option<crate::ids::AgentId>,
) -> u32 {
    use crate::items::{ItemKind as K, ItemPlace};
    use crate::world::Material;
    if !(matches!(kind, K::Root | K::GrainSheaf)
        || (kind == K::Fibre && material == Material::FLAX))
    {
        return u32::MAX;
    }
    let Some(c) = w
        .communities
        .iter()
        .filter(|c| !c.dissolved && pos.dist(c.home) <= 45)
        .min_by_key(|c| (pos.dist(c.home), c.id))
    else {
        return u32::MAX;
    };
    if c.field_tiles.is_empty() {
        return u32::MAX;
    }
    let here = super::settlement::Here::of(w, c.id, c.home);
    let planting = c
        .field_tiles
        .iter()
        // Settlement sows its first 24-tile plot even in years of plenty.
        .take(24)
        .filter(|&&p| {
            crate::work::planner::seed_for(w, p)
                .is_some_and(|(k, want)| k == kind && want.is_none_or(|m| m == material))
        })
        .count() as u32;
    if planting == 0 {
        return u32::MAX;
    }
    // A sale has no individual picker. Require a living member of this
    // camp who knows and can collect the lot. A cook uses their own memory.
    let mut offered = false;
    let mut stock = 0u32;
    for it in &w.items {
        let ItemPlace::Ground(p) = it.place else {
            continue;
        };
        if it.kind != kind
            || (kind == K::Fibre && it.material != material)
            || !here.holds(p)
            || w.reservations
                .holder(crate::work::ResKey::Item(it.id))
                .is_some_and(|id| Some(id) != worker)
            || crate::work::planner::on_work_site(w, p)
        {
            continue;
        }
        let available = w.agents.iter().any(|a| {
            a.alive
                && worker.map_or(a.community == Some(c.id), |id| a.id == id)
                && a.knowledge
                    .get(crate::mind::Known::Item(it.id))
                    .is_some_and(|b| b.pos == p)
                && w.nav.as_ref().is_some_and(|nav| nav.reach(a.pos, p))
                && crate::work::planner::pickup_possible(w, a, p)
        });
        if available {
            offered |= it.id == lot;
            stock = stock.saturating_add(it.count);
        }
    }
    if offered {
        stock.saturating_sub(planting)
    } else {
        0
    }
}
