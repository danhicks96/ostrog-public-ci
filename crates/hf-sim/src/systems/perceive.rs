//! Perception into knowledge. Striped so each agent looks around once a game-minute. Agents
//! only ever learn what is within sight on their own level.

use crate::ids::TilePos;
use crate::items::ItemPlace;
use crate::mind::knowledge::Known;
use crate::mind::perception::line_of_sight_by;
use crate::mind::{Evidence, Observation, ObservationKind};
use crate::structures::StructureKind;
use crate::world::TileFlags;
use crate::world_state::World;

pub const STRIPE: u32 = 20;

thread_local! {
    static STORE_WALKS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static WATER_READS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The quality tag a looker notes for a water tile: foul if the tile is fouled (the nose or
/// the eye makes that of it), else the surveyed quality, else fresh.
fn perceived_tag(w: &World, p: TilePos) -> u16 {
    if w.waters.foul.contains_key(&p) {
        return crate::floods::TAG_WATER_FOUL;
    }
    crate::floods::quality(w, p)
        .map(|q| q.tag())
        .unwrap_or(crate::floods::TAG_WATER_FRESH)
}

/// How many times the shared-store gather has walked the world's structures and items, for
/// the cost tests (#238): at most once a tick, however many people look.
pub fn store_walks() -> u64 {
    STORE_WALKS.with(|c| c.get())
}

/// Grid reads in the fused visible/foul water scan, for the cost tests (#428). Counted per
/// look and committed once from whichever thread ran the look, so on the parallel path it
/// holds one thread's reads; the cost tests use a single-looker world, which runs serially
/// and sees the exact count.
pub fn water_reads() -> u64 {
    WATER_READS.with(|c| c.get())
}

/// Side of the square cells the perception index buckets things into.
const CELL: i32 = 16;

fn cell(p: TilePos) -> (i32, i32, i32) {
    (p.x.div_euclid(CELL), p.y.div_euclid(CELL), p.z)
}

/// What there is to see, bucketed by cell and built once a tick for everyone looking that
/// tick: each person then looks only at the cells within sight instead of the whole valley,
/// and checks what they remember against lookups instead of whole lists (at 300 people the
/// full scans made `perceive` most of the ticks over 5 ms).
type Cell = (i32, i32, i32);
type Bucket = std::collections::BTreeMap<Cell, Vec<(Known, TilePos, u16)>>;

#[derive(Default)]
struct Index {
    items: Bucket,
    plants: Bucket,
    structures: Bucket,
    agents: std::collections::BTreeMap<Cell, Vec<(usize, Known, TilePos, u16)>>,
    ground: std::collections::BTreeMap<crate::ids::ItemId, TilePos>,
    fruit: std::collections::BTreeSet<TilePos>,
    standing: std::collections::BTreeSet<crate::ids::StructureId>,
    /// Food on the ground, which a nose finds without sight (P4).
    food: std::collections::BTreeSet<crate::ids::ItemId>,
    /// People and beasts awake: moving and working make the noise hearing picks up (P4).
    awake: std::collections::BTreeSet<usize>,
}

impl Index {
    /// Only the cells someone looks into this tick: everything else is skipped, not bucketed
    /// (the M4 review's profile: building the whole index every tick was most of `perceive`).
    fn build(w: &World, needed: &std::collections::BTreeSet<Cell>) -> Index {
        let mut ix = Index::default();
        let want = |p: TilePos| needed.contains(&cell(p));
        for it in &w.items {
            if let ItemPlace::Ground(p) = it.place {
                if !want(p) {
                    continue;
                }
                ix.items
                    .entry(cell(p))
                    .or_default()
                    .push((Known::Item(it.id), p, it.kind as u16));
                ix.ground.insert(it.id, p);
                if it.kind.is_food() {
                    ix.food.insert(it.id);
                }
            }
        }
        for pl in w
            .plants
            .iter()
            .filter(|pl| pl.alive && pl.kind.bears_fruit() && pl.fruit > 0.3 && want(pl.pos))
        {
            ix.plants.entry(cell(pl.pos)).or_default().push((
                Known::FoodPlant(pl.pos),
                pl.pos,
                pl.kind as u16,
            ));
            ix.fruit.insert(pl.pos);
        }
        for s in w.structures.iter().filter(|s| want(s.pos)) {
            ix.structures.entry(cell(s.pos)).or_default().push((
                Known::Structure(s.id),
                s.pos,
                s.kind as u16,
            ));
            ix.standing.insert(s.id);
        }
        for (j, o) in w
            .agents
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive && want(o.pos))
        {
            if !o.activity.is_asleep() {
                ix.awake.insert(j);
            }
            ix.agents.entry(cell(o.pos)).or_default().push((
                j,
                Known::Agent(o.id),
                o.pos,
                o.species as u16,
            ));
        }
        ix
    }

    /// The cells within `r` tiles of `me`, in a fixed order.
    fn near(me: TilePos, r: i32) -> impl Iterator<Item = (i32, i32, i32)> {
        let (x0, x1) = ((me.x - r).div_euclid(CELL), (me.x + r).div_euclid(CELL));
        let (y0, y1) = ((me.y - r).div_euclid(CELL), (me.y + r).div_euclid(CELL));
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (x, y, me.z)))
    }
}

/// What members of a community know without looking: its hearths and the contents of its
/// stockpiles within 40 of home. Gathered once a tick for everyone looking that tick,
/// indexed by community, instead of re-walked per looker (#238: the per-looker walk of
/// every structure and every item grew with the days' buildings and filled stockpiles).
#[derive(Default)]
struct SharedStore {
    /// Hearths near home, in the world's structure order.
    hearths: Vec<(Known, TilePos, u16)>,
    /// Stockpiles near home, in the world's structure order, each with what sits on it.
    piles: Vec<(TilePos, Vec<(crate::ids::ItemId, u16)>)>,
}

impl SharedStore {
    /// One walk of the world for every community (fix-238-perceive-growth): ground items
    /// bucketed by tile, then the structures walked once, filed by home distance. The note
    /// order within a community is the same as the per-looker walk this replaced, so
    /// noting — digest-visible — is byte-identical.
    fn gather(w: &World) -> std::collections::BTreeMap<crate::ids::CommunityId, SharedStore> {
        STORE_WALKS.with(|c| c.set(c.get() + 1));
        let mut on_ground: std::collections::BTreeMap<TilePos, Vec<(crate::ids::ItemId, u16)>> =
            Default::default();
        for it in &w.items {
            if let ItemPlace::Ground(p) = it.place {
                on_ground
                    .entry(p)
                    .or_default()
                    .push((it.id, it.kind as u16));
            }
        }
        let mut stores: std::collections::BTreeMap<crate::ids::CommunityId, SharedStore> =
            Default::default();
        for c in &w.communities {
            let mut store = SharedStore::default();
            for s in &w.structures {
                if s.pos.dist(c.home) > 40 {
                    continue;
                }
                if s.kind == StructureKind::Hearth && s.progress >= 1.0 {
                    store
                        .hearths
                        .push((Known::Structure(s.id), s.pos, s.kind as u16));
                }
                if s.kind == StructureKind::Stockpile {
                    store
                        .piles
                        .push((s.pos, on_ground.get(&s.pos).cloned().unwrap_or_default()));
                }
            }
            stores.insert(c.id, store);
        }
        stores
    }
}

/// The strongest an expert cue can be: an attention below `NOTICE / EXPERT_MAX` cannot notice
/// any, so its scan is skipped (#569).
const EXPERT_MAX: f32 = 0.9;
/// How far the reading eye reaches for animal sign and stuck sites (#569).
const SIGN_RANGE: i32 = 10;
const SITE_RANGE: i32 = 8;
/// A reading like one made within this range in the last day is habituated (#569).
const HABIT_RANGE: i32 = 6;
/// The reading eye looks on one look in this many (#569): attention is limited, and it keeps
/// the cost of expertise to a fraction of perception's (measured at 500 people, FIXLOG).
pub const EXPERT_EVERY: u64 = 4;

/// A building site stuck for want of something (#569), gathered once a tick for every expert
/// looking that tick instead of each walking the designations.
struct StuckSite {
    pos: TilePos,
    id: u32,
    kind: crate::items::ItemKind,
    count: u32,
}

fn stuck_sites(w: &World) -> Vec<StuckSite> {
    use crate::work::DesignationKind as K;
    w.designations
        .iter()
        .filter(|d| {
            !d.done
                && matches!(
                    d.kind,
                    K::BuildWall(_)
                        | K::BuildDoor
                        | K::BuildStairs(_)
                        | K::BuildFloor(_)
                        | K::BuildRoof(_)
                        | K::BuildStructure(..)
                )
        })
        .filter_map(|d| {
            d.missing_wants().next().map(|(kind, count, _)| StuckSite {
                pos: d.pos,
                id: d.id.0,
                kind,
                count,
            })
        })
        .collect()
}

/// Expertise shapes what is noticed (#569, mind/attention.rs): for one looker, the ground under
/// them, the nearest animal that passed unseen, and the nearest building site they can see that
/// is stuck for want of something. Each is weighed against their attention for it; what reaches
/// `NOTICE` comes back as an observation with its reading, and for the traced person every cue
/// also comes back as a percept, noticed or not. A domain their attention cannot reach is not
/// scanned at all unless they are traced, which keeps the look's cost to the experts.
fn expert_look(
    w: &World,
    i: usize,
    ix: &Index,
    sees: &dyn Fn(TilePos) -> bool,
    traced: bool,
    stuck: &[StuckSite],
) -> (Vec<Observation>, Vec<crate::why::Percept>) {
    use crate::mind::attention::{attention, salience, Domain, NOTICE};
    use crate::mind::Reading;
    use crate::work::DesignationKind as K;
    let a = &w.agents[i];
    let me = a.pos;
    let tick = w.meta.tick;
    let task = match &a.activity {
        crate::mind::Activity::Working { plan } => w
            .designations
            .iter()
            .find(|d| d.id == plan.designation)
            .and_then(|d| match d.kind {
                K::Sow | K::Harvest => Some(Domain::Ground),
                K::Hunt(_) | K::Snare | K::Tame(_) => Some(Domain::Sign),
                K::BuildWall(_)
                | K::BuildDoor
                | K::BuildStairs(_)
                | K::BuildFloor(_)
                | K::BuildRoof(_)
                | K::BuildStructure(..) => Some(Domain::Building),
                _ => None,
            }),
        _ => None,
    };
    let mut noticed = Vec::new();
    let mut percepts = Vec::new();
    for domain in [Domain::Ground, Domain::Sign, Domain::Building] {
        let att = attention(a, domain, task == Some(domain));
        if att * EXPERT_MAX < NOTICE && !traced {
            continue;
        }
        let cue: Option<(ObservationKind, TilePos, f32, Reading)> = match domain {
            Domain::Ground => {
                use crate::world::Material as M;
                let below = me.offset(0, 0, -1);
                let ground = w.grid.in_bounds(below).then(|| w.grid.get(below).material);
                ground
                    .filter(|m| {
                        matches!(
                            *m,
                            M::MEADOW
                                | M::SOIL
                                | M::GRASS
                                | M::PEAT
                                | M::WET_SOIL
                                | M::MOSS
                                | M::MUD
                                | M::CLAY
                                | M::PACKED_EARTH
                                | M::SAND
                                | M::GRAVEL
                                | M::SCREE
                                | M::FROZEN_SOIL
                                | M::SNOW
                                | M::BONE_MOSS
                        )
                    })
                    .map(|m| {
                        let f =
                            crate::plants::crop_ground_factor(crate::plants::PlantKind::Oats, m);
                        let pct = (f * 100.0).round().clamp(0.0, 255.0) as u8;
                        (ObservationKind::Soil, me, 0.8, Reading::Ground { pct })
                    })
            }
            Domain::Sign => Index::near(me, SIGN_RANGE)
                .flat_map(|c| ix.agents.get(&c).into_iter().flatten())
                .filter(|&&(j, _, p, _)| {
                    j != i
                        && p.z == me.z
                        && p.dist(me) <= SIGN_RANGE
                        && w.agents[j].species != crate::agents::Species::Person
                        && !w.agents[j].denned
                        && !sees(p)
                })
                .min_by_key(|&&(j, _, p, _)| (p.dist(me), j))
                .map(|&(j, _, p, _)| {
                    let near = 1.0 - p.dist(me) as f32 / (2.0 * SIGN_RANGE as f32);
                    (
                        ObservationKind::Tracks,
                        p,
                        EXPERT_MAX * near,
                        Reading::Passed(w.agents[j].species),
                    )
                }),
            Domain::Building => stuck
                .iter()
                .filter(|s| s.pos.z == me.z && s.pos.dist(me) <= SITE_RANGE && sees(s.pos))
                .min_by_key(|s| (s.pos.dist(me), s.id))
                .map(|s| {
                    (
                        ObservationKind::Joint,
                        s.pos,
                        0.85,
                        Reading::Lacks {
                            kind: s.kind,
                            count: s.count,
                        },
                    )
                }),
        };
        let Some((kind, pos, strength, reading)) = cue else {
            continue;
        };
        // Habituation: the same reading made near here within the day has faded from notice;
        // a changed reading is noticed again.
        let habituated = a.learning.observations.iter().any(|o| {
            o.kind == kind
                && o.pos.z == pos.z
                && o.pos.dist(pos) <= HABIT_RANGE
                && o.reading == Some(reading)
                && tick.saturating_sub(o.tick) < crate::time::TICKS_PER_DAY
        });
        let s = salience(att, strength, habituated);
        if s >= NOTICE {
            noticed.push(Observation {
                tick,
                pos,
                kind,
                strength,
                evidence: Evidence::Direct,
                event: None,
                full: false,
                reading: Some(reading),
            });
        }
        if traced {
            percepts.push(crate::why::Percept {
                tick,
                domain: domain.name(),
                what: crate::view::experience::reading_label(reading),
                salience: s,
                noticed: s >= NOTICE,
                habituated,
            });
        }
    }
    (noticed, percepts)
}

/// This person's current sight radius, by the same light rules as a striped perception pass: day
/// or moonlight above ground, and below it only their own tile's light, not the moon (#1741).
pub fn sight_radius(w: &World, a: &crate::agents::Agent, tick: u64) -> i32 {
    // Below ground the lamps and the dark are the whole story, at any hour: a lit tile at
    // night is lit (#1824). Above ground the sky is: fog, storm and a darkened sky
    // shorten sight (#1741), and dusk fades to moonlight across twilight instead of
    // falling off the night clock cliff at 22:00. What the sky does NOT do is follow
    // the weather daylight number through the day: that number is the growth curve
    // (a parabola peaking at 13:00, 0.56 at 08:00 and 18:00, nothing at 20:30) with
    // the sky dimming already multiplied in, and read as the light eyes see by it
    // halved sight through the whole working day, though the clock day runs 06:00
    // to 22:00. Food is learned and forgotten inside this radius, so a settler whose
    // nearby bushes were picked bare lost their whole food map by evening and
    // starved among fruiting bushes at dusk (seed 11, #1852). So the daylight number
    // is split back into its shares: the sky share, lean included, is the day light
    // for as long as the sun is up, and the curve share only marks twilight, the
    // stretch after the curve reaches nothing (20:30) and before the night clock
    // flips (22:00), across which sight fades from the day light to the moonlight
    // floor. A forced weather is a staged sky whose daylight already IS the light
    // meant, so it is taken at face value. The moonlight floor is scaled by the same
    // sky and lean, or a full moon would clamp a foggy or darkened noon UP to
    // clear-night light.
    let light = if crate::underground::below(w, a.pos) {
        crate::underground::light_at(w, a.pos)
    } else {
        // The weather at `tick` itself, worked out the way weather::current works it out
        // for the world's own tick: the cached weather is only as fresh as the last weather
        // step, and a caller who jumps the clock (a test, a striped look) would otherwise
        // read whatever sky the world was generated with. The raw sky and daylight are
        // kept from before the lean, so the curve can be recovered from the leaned
        // weather below (the lean rewrites the sky and halves daylight under a dark sky).
        let mut raw_daylight = 0.0;
        let mut raw_factor = 0.0;
        let wx = if let Some(f) = w.force_weather {
            f
        } else {
            let mut wx = crate::systems::weather::Weather::at(w.meta.seed, tick);
            raw_daylight = wx.daylight;
            raw_factor = match wx.sky {
                crate::systems::weather::Sky::Clear => 1.0,
                crate::systems::weather::Sky::Fog | crate::systems::weather::Sky::Storm => 0.45,
                _ => 0.7,
            };
            wx.temperature_c += w.lean(crate::deity::Lever::Cold, crate::deity::Scope::Valley);
            crate::spells::lean(w, &mut wx);
            if wx.sky.wet() && wx.temperature_c < 0.0 {
                wx.sky = crate::systems::weather::Sky::Snow;
            }
            wx
        };
        let sky_vis = match wx.sky {
            crate::systems::weather::Sky::Clear => 1.0,
            crate::systems::weather::Sky::Fog | crate::systems::weather::Sky::Storm => 0.45,
            _ => 0.7,
        };
        let dim = if matches!(
            crate::spells::now(w),
            Some(crate::spells::SpellKind::DarkSky)
        ) {
            0.5
        } else {
            1.0
        };
        let night_floor = (0.4 + 0.3 * crate::time::Calendar::moon(tick)) * sky_vis * dim;
        if w.force_weather.is_some() {
            wx.daylight.max(night_floor)
        } else if crate::time::Calendar::is_night(tick) {
            night_floor
        } else {
            // The curve share of the raw daylight (0 at 20:30, 1 at 13:00), and the
            // sky share: the raw sky factor with the dark-sky lean halving, which is
            // what is left of the leaned daylight once the hour is divided back out
            // (a dark sky at noon leaves 0.5, as staged).
            let curve = if raw_factor > 0.0 {
                raw_daylight / raw_factor
            } else {
                0.0
            };
            let day_dim = raw_factor * dim;
            if curve > 0.0 {
                day_dim.max(night_floor)
            } else {
                // Twilight: the sun is down but the night clock has not flipped.
                // Fade across the hour and a half that is left of the day.
                let into = (tick % crate::time::TICKS_PER_DAY) as f32
                    - 20.5 * crate::time::TICKS_PER_HOUR as f32;
                let fade = (into / (1.5 * crate::time::TICKS_PER_HOUR as f32)).clamp(0.0, 1.0);
                (day_dim * (1.0 - fade)).max(night_floor)
            }
        }
    };
    use crate::body::Part;
    (a.species_def().sight_radius(light) as f32 * a.body.sensory_share([Part::EYE_L, Part::EYE_R]))
        .round() as i32
}
fn hearing(a: &crate::agents::Agent) -> f32 {
    use crate::body::Part;
    a.body.sensory_share([Part::EAR_L, Part::EAR_R])
}

/// What one looker takes away from a look. Computed from a shared read-only view of the
/// world (parallel over the lookers), then applied on the calling thread in looker order,
/// so the thread count changes only how long a look takes, never what it notes (#428, D55;
/// WP-01 slice 1.2: the per-looker work is ~75 % of the 500-person mean tick).
struct LookOut {
    contacts: crate::view::senses::Contacts,
    /// The community whose map-cells this looker explores.
    community: Option<crate::ids::CommunityId>,
    /// Expert observations, in the order they were noticed.
    expert: Vec<Observation>,
    /// Things noted from the senses, in the order sensed.
    notes: Vec<(Known, TilePos, u16)>,
    /// Visible water, with its perceived tag.
    water_note: Option<(TilePos, u16)>,
    /// The learning observation water noting makes.
    water_obs: Option<Observation>,
    /// Fouled-water tiles noted foul.
    foul: Vec<TilePos>,
    /// Beliefs in sight that are gone.
    forgets: Vec<Known>,
    /// Standing water the hazard pass reacts to.
    wet: Option<TilePos>,
    /// Expert cues for the traced person only.
    percepts: Vec<crate::why::Percept>,
    /// The death of the nearest body left lying that this looker smells (OST-466, D116).
    stench: Option<crate::ids::EventId>,
    meal_scent: Option<TilePos>,
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    let stripe = (tick % STRIPE as u64) as usize;
    let n = w.agents.len();
    // Who looks this tick, and the cells they look into.
    let lookers: Vec<usize> = (0..n)
        .filter(|&i| {
            i % STRIPE as usize == stripe
                && w.agents[i].alive
                && !w.agents[i].activity.is_asleep()
                && w.agents[i].species == crate::agents::Species::Person
        })
        .collect();
    if lookers.is_empty() {
        return;
    }
    let needed: std::collections::BTreeSet<Cell> = lookers
        .iter()
        .flat_map(|&i| {
            // As far as any of their senses could reach (P4), a meal's smell included (D116).
            let sp = w.agents[i].species_def();
            let reach = sp
                .sight_radius(1.0)
                .max(sp.hearing_radius())
                .max(COOKING_REACH + sp.smell_radius());
            Index::near(w.agents[i].pos, reach)
        })
        .collect();
    // Built once a tick for everyone looking that tick, as before; the lookers then share
    // them read-only across the pool.
    let index = Index::build(w, &needed);
    let stores = SharedStore::gather(w);
    // Gathered when some looker is due an expert look (the only reader), as the lazy
    // per-tick gather did; the walk is pure, so when it runs changes nothing but its cost.
    let stuck: Vec<StuckSite> = if lookers
        .iter()
        .any(|&i| (tick / STRIPE as u64 + i as u64).is_multiple_of(EXPERT_EVERY))
    {
        stuck_sites(w)
    } else {
        Vec::new()
    };
    let bodies = lying(w, tick);
    let mut outs = crate::par::map(&lookers, |&i| {
        look(w, i, tick, &index, &stores, &stuck, &bodies)
    });
    if let Some(trace) = &mut w.sense_trace {
        if tick.is_multiple_of(200) {
            trace
                .looks
                .retain(|_, c| c.0.iter().any(|r| tick.saturating_sub(r.tick) <= 40));
            trace
                .sounds
                .retain(|_, c| c.iter().any(|r| tick.saturating_sub(r.tick) <= 100));
        }
        for (&i, out) in lookers.iter().zip(&mut outs) {
            trace
                .looks
                .insert(w.agents[i].id, std::mem::take(&mut out.contacts));
        }
    }
    // Small batches are cheaper to apply directly. For a crowd, no two jobs own the
    // same looking agent. Keep exploration, the inspect trace, and hazards ordered.
    let learning = w.policy.learning;
    let senses = w.policy.remembers_senses();
    let travel = learning && w.policy.version >= 4;
    let notes: usize = outs.iter().map(|out| out.notes.len()).sum();
    if lookers.len() < 4 || notes < 256 {
        for (&i, out) in lookers.iter().zip(outs) {
            let shared = apply_agent(&mut w.agents[i], tick, out, learning, senses, travel);
            apply_shared(w, i, shared);
        }
        return;
    }
    let mut tail = &mut w.agents[..];
    let mut next = 0;
    let jobs: Vec<_> = lookers
        .iter()
        .copied()
        .zip(outs)
        .map(|(i, out)| {
            // Lookers are in ascending roster index and contain no duplicates.
            let (a, rest) = std::mem::take(&mut tail)[i - next..]
                .split_first_mut()
                .expect("looker's roster index");
            tail = rest;
            next = i + 1;
            (a, out)
        })
        .collect();
    let shared = crate::par::map_owned(jobs, |(a, out)| {
        apply_agent(a, tick, out, learning, senses, travel)
    });
    for (i, out) in lookers.into_iter().zip(shared) {
        apply_shared(w, i, out);
    }
}

/// One looker's pass over the world: everything the senses take, worked out from the shared
/// read-only view; no writes (the par idiom, see par.rs).
fn look(
    w: &World,
    i: usize,
    tick: u64,
    ix: &Index,
    st: &std::collections::BTreeMap<crate::ids::CommunityId, SharedStore>,
    stuck: &[StuckSite],
    bodies: &[(TilePos, crate::ids::EventId)],
) -> LookOut {
    use crate::view::senses::Channel;
    let tracing = w.sense_trace.is_some();
    let mut out = LookOut {
        contacts: Default::default(),
        community: None,
        expert: Vec::new(),
        notes: Vec::new(),
        water_note: None,
        water_obs: None,
        foul: Vec::new(),
        forgets: Vec::new(),
        wet: None,
        percepts: Vec::new(),
        stench: None,
        meal_scent: None,
    };
    let me = w.agents[i].pos;
    out.community = w.agents[i].community;
    let mut seen: Vec<(Known, TilePos, u16)> = Vec::new();
    // Their kind's senses (P4): sight shortened by the dark unless their eyes are made
    // for it, hearing of people moving and working through walls, a nose for food and
    // living things.
    let sp = w.agents[i].species_def();
    let sight = sight_radius(w, &w.agents[i], tick);
    let hear = (sp.hearing_radius() as f32 * hearing(&w.agents[i])).round() as i32;
    let smell = sp.smell_radius();
    // Strong smells (D110, D116): the hungry heed a meal's smell, everyone a body's.
    let cooking = cooking_reach(&w.agents[i], smell);
    let reach = sight.max(hear).max(smell).max(cooking);
    let grid = &w.grid;
    let d = |p: TilePos| (p.x - me.x).abs().max((p.y - me.y).abs());
    // Line of sight is most of a look's cost, and many things share a tile (a stockpile's
    // items, a crowd): each tile's answer is worked out once a look (#205).
    let side = (2 * sight + 1).max(1) as usize;
    let los_memo = std::cell::RefCell::new(vec![0u8; side * side]);
    let slot = |p: TilePos| (p.y - me.y + sight) as usize * side + (p.x - me.x + sight) as usize;
    // Rays across this same immutable square share intermediate tiles. Cache a tile's
    // opacity as well as a target's visibility, keeping the identical Bresenham path.
    let sees = |p: TilePos| {
        if p.z != me.z || d(p) > sight {
            return false;
        }
        const VISIBLE: u8 = 1;
        const HIDDEN: u8 = 2;
        const TARGET: u8 = VISIBLE | HIDDEN;
        const VISITED: u8 = 4;
        const BLOCKED: u8 = 8;
        let at = slot(p);
        let mut memo = los_memo.borrow_mut();
        if memo[at] & TARGET == 0 {
            let lit = line_of_sight_by(me, p, |through| {
                let m = &mut memo[slot(through)];
                if *m & VISITED == 0 {
                    *m |= VISITED;
                    if grid.get(through).blocks_sight() {
                        *m |= BLOCKED;
                    }
                }
                *m & BLOCKED != 0
            });
            memo[at] |= if lit { VISIBLE } else { HIDDEN };
        }
        memo[at] & VISIBLE != 0
    };
    let near = |p: TilePos, r: i32| p.z == me.z && d(p) <= r;
    // Items on the ground: seen, or food smelled (keen smell), or a meal smelled by the
    // hungry (OST-467).
    for c in Index::near(me, reach) {
        for &(k, p, tag) in ix.items.get(&c).into_iter().flatten() {
            let food = matches!(k, Known::Item(id) if ix.food.contains(&id));
            if w.policy.remembers_senses()
                && cooking > 0
                && tag == crate::items::ItemKind::Meal as u16
                && out.meal_scent.is_none_or(|at| me.dist(p) < me.dist(at))
                && smells(grid, p, me, cooking)
            {
                out.meal_scent = Some(p);
            }
            if (food && near(p, smell))
                || sees(p)
                || (cooking > 0
                    && tag == crate::items::ItemKind::Meal as u16
                    && smells(grid, p, me, cooking))
            {
                seen.push((k, p, tag));
            }
        }
    }
    out.stench = stench(grid, me, smell, bodies);
    if tracing {
        for &(k, p, tag) in &seen {
            if sees(p) {
                out.contacts.note(me, p, Channel::Sight, "item", tick);
            }
            if matches!(k,Known::Item(id) if ix.food.contains(&id)) && near(p, smell) {
                out.contacts.note(me, p, Channel::Smell, "food", tick);
            } else if cooking > 0
                && tag == crate::items::ItemKind::Meal as u16
                && smells(grid, p, me, cooking)
            {
                out.contacts.note(me, p, Channel::Smell, "meal", tick);
            }
        }
        if let Some((p, _)) = bodies.iter().find(|(_, id)| Some(*id) == out.stench) {
            out.contacts.note(me, *p, Channel::Smell, "stench", tick);
        }
    }
    // The community's store is shared knowledge: members know what sits on their own
    // stockpile tiles, on any level, without having to look. Gathered once a tick for
    // all lookers (#238, FIXLOG 2026-10-28 fix-238-perceive-growth), not walked per
    // looker.
    if let Some(cid) = w.agents[i].community {
        if let Some(store) = st.get(&cid) {
            // Nobody forgets where home's fire is: the community's hearths are known to
            // all of it, wherever they are (a memory full of berry bushes once pushed the
            // only hearth out of mind, and people froze looking for it).
            for &(k, p, tag) in &store.hearths {
                seen.push((k, p, tag));
            }
            for &(p, ref items) in &store.piles {
                for &(id, tag) in items {
                    seen.push((Known::Item(id), p, tag));
                }
            }
        }
    }
    let local_start = seen.len();
    // Food plants with fruit, structures (beds, hearths, stockpiles), and other people.
    for c in Index::near(me, reach) {
        for &(k, p, tag) in ix.plants.get(&c).into_iter().flatten() {
            if near(p, smell) || sees(p) {
                seen.push((k, p, tag));
            }
        }
    }
    for c in Index::near(me, sight) {
        for &(k, p, tag) in ix.structures.get(&c).into_iter().flatten() {
            if sees(p) {
                seen.push((k, p, tag));
            }
        }
    }
    let mut others: Vec<(Known, TilePos, u16)> = Vec::new();
    for c in Index::near(me, reach) {
        for &(j, k, p, tag) in ix.agents.get(&c).into_iter().flatten() {
            if j != i && (near(p, smell) || (near(p, hear) && ix.awake.contains(&j)) || sees(p)) {
                others.push((k, p, tag));
            }
        }
    }
    // In a crowd, the nearest `PEOPLE_CAP` of them. Noting everyone sensed, a full mind
    // forgot people as fast as it noted them and kept whoever had the highest ids (all
    // were seen on the same tick, and ties go by key), and the churn was most of a fed
    // 500-person tick (C55). Fewer than that, all of them, in the order sensed.
    if others.len() > crate::mind::knowledge::PEOPLE_CAP {
        // The same nearest set as a full sort by (distance, key), found by selection (#205).
        let mut by_near: Vec<(i32, Known, usize)> = others
            .iter()
            .enumerate()
            .map(|(n, o)| (d(o.1), o.0, n))
            .collect();
        by_near.select_nth_unstable(crate::mind::knowledge::PEOPLE_CAP - 1);
        let mut keep = vec![false; others.len()];
        for &(_, _, n) in &by_near[..crate::mind::knowledge::PEOPLE_CAP] {
            keep[n] = true;
        }
        let mut n = 0;
        others.retain(|_| {
            n += 1;
            keep[n - 1]
        });
    }
    if tracing {
        for &(key, p, _) in &seen[local_start..] {
            let fruit = matches!(key, Known::FoodPlant(_));
            if sees(p) {
                out.contacts.note(
                    me,
                    p,
                    Channel::Sight,
                    if fruit { "fruit" } else { "structure" },
                    tick,
                );
            }
            if fruit && near(p, smell) {
                out.contacts.note(me, p, Channel::Smell, "fruit", tick);
            }
        }
        for &(_, p, _) in &others {
            if sees(p) {
                out.contacts.note(me, p, Channel::Sight, "creature", tick);
            }
            if near(p, smell) {
                out.contacts.note(me, p, Channel::Smell, "creature", tick);
            }
            if near(p, hear)
                && ix.agents.get(&cell(p)).is_some_and(|group| {
                    group
                        .iter()
                        .any(|(j, _, q, _)| *q == p && *j != i && ix.awake.contains(j))
                })
            {
                out.contacts.note(me, p, Channel::Hearing, "activity", tick);
            }
        }
    }
    seen.extend(others);
    // A look-alike plant is food to whoever does not know it for one (#286): filtered
    // here, reading only this looker's own mind.
    let a = &w.agents[i];
    out.notes = seen
        .into_iter()
        .filter(|&(k, _, tag)| {
            if let Known::FoodPlant(_) = k {
                !crate::plants::recognizes_danger(a, tag)
            } else {
                true
            }
        })
        .collect();
    // Water within a smaller radius (cheap scan). The belief is tagged with the quality
    // as perceived (#453 part 4, FIXLOG 2026-10-30): what the eye takes of it by sight
    // (salt, brackish, fresh — floods.rs `TAG_WATER_*`), and a fouled tile seen or smelled
    // is noted foul even where a sight line fails (humans have no nose to speak of; the
    // smell pass is for those who do). The tile underfoot is considered before the first
    // other scan hit, so another visible water tile cannot hide current danger
    // (FIXLOG 2026-10-30, PR #476).
    let mut water: Option<TilePos> = None;
    let wr = sight.min(6);
    // Only individually sensed foul tiles participate in observation selection.
    // The bounded component pass below does not consult hidden body provenance.
    let sr = smell.max(wr);
    // Refresh already-known foul water beside an intended drink, in addition
    // to the bounded representatives of locally sensed water components.
    let drink_stand = match &a.activity {
        crate::mind::Activity::Going { to, then }
            if matches!(then.as_ref(), crate::mind::Activity::Drinking { .. }) =>
        {
            Some(*to)
        }
        crate::mind::Activity::Drinking { .. } => Some(me),
        _ => None,
    };
    // Counted per look and committed once: the scan runs on pool threads, where a
    // thread-local would only ever see the calling thread's reads (the cost tests read it
    // from the serial single-looker path, which sees the exact count).
    let mut reads: u64 = 0;
    // The sight scan is at most 13 by 13; keep it on the stack for clean looks.
    let mut local_water = [false; 13 * 13];
    // One sr-radius grid read per tile; the wr subsequence keeps first-visible order
    // (#428, FIXLOG 2026-10-31). The underfoot tile overrides an earlier scan hit
    // (PR #476): standing in visible water, the current tile is the danger to note.
    for dy in -sr..=sr {
        for dx in -sr..=sr {
            let p = me.offset(dx, dy, 0);
            if !w.grid.in_bounds(p) {
                continue;
            }
            reads += 1;
            let tile = w.grid.get(p);
            if !tile.flags.has(TileFlags::WATER) {
                continue;
            }
            if dx.abs() <= wr && dy.abs() <= wr {
                local_water[((dy + 6) * 13 + dx + 6) as usize] = true;
                if (water.is_none() || p == me) && sees(p) {
                    water = Some(p);
                }
            }
            if !w.waters.foul.contains_key(&p) {
                continue;
            }
            let smelled = smell > 0 && near(p, smell);
            if !smelled && !sees(p) {
                continue;
            }
            out.foul.push(p);
        }
    }
    if out.foul.len() > 1 {
        // One representative per connected patch made entirely of individually
        // visible water or independently smelled foul water. No body ids or unsensed
        // cells participate. Intended known shores remain separately rechecked.
        const FOUL_NOTES_PER_LOOK: usize = 8;
        let intended = |p: TilePos| {
            drink_stand.is_some_and(|at| crate::water::reaches(at, p))
                && a.knowledge.get(Known::Water(p)).is_some()
        };
        // A compact array spans exactly the already-scanned local square. Only
        // individually seen water and independently smelled foul water are marked.
        // The four-connected traversal need only begin at foul cells.
        let side = (2 * sr + 1) as usize;
        let index = |p: TilePos| (p.y - me.y + sr) as usize * side + (p.x - me.x + sr) as usize;
        let mut cells = vec![0u8; side * side];
        for dy in -wr..=wr {
            for dx in -wr..=wr {
                if local_water[((dy + 6) * 13 + dx + 6) as usize] {
                    let p = me.offset(dx, dy, 0);
                    if sees(p) {
                        cells[index(p)] = 1;
                    }
                }
            }
        }
        for &p in &out.foul {
            cells[index(p)] = 2;
        }
        let mut chosen = Vec::new();
        for &start in &out.foul {
            let start_index = index(start);
            if cells[start_index] == 0 {
                continue;
            }
            let mut pending = vec![start];
            let mut component = Vec::new();
            while let Some(p) = pending.pop() {
                let at = index(p);
                if cells[at] == 0 {
                    continue;
                }
                if cells[at] == 2 {
                    component.push(p);
                }
                cells[at] = 0;
                for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                    let q = p.offset(dx, dy, 0);
                    if (q.x - me.x).abs() <= sr && (q.y - me.y).abs() <= sr && cells[index(q)] != 0
                    {
                        pending.push(q);
                    }
                }
            }
            component.sort_by_key(|p| (!intended(*p), p.y, p.x));
            chosen.push(component[0]);
            chosen.extend(component.into_iter().skip(1).filter(|p| intended(*p)));
        }
        chosen.sort_by_key(|p| (!intended(*p), p.y, p.x));
        // Refresh every already-known intended shore, plus at most eight other
        // components. This look scans one level, so at most nine positions can
        // reach the drink stand; component partitioning prevents duplicates.
        let mut other_count = 0;
        chosen.retain(|p| {
            if intended(*p) {
                true
            } else {
                other_count += 1;
                other_count <= FOUL_NOTES_PER_LOOK
            }
        });
        out.foul = chosen;
    }
    WATER_READS.with(|c| c.set(c.get() + reads));
    out.water_note = water.map(|p| (p, perceived_tag(w, p)));
    if let Some(p) = water {
        out.water_obs = Some(Observation {
            tick,
            pos: p,
            kind: if w.grid.get(p).flags.has(TileFlags::DEEP)
                || w.grid.get(p).flags.has(TileFlags::FULL)
            {
                ObservationKind::WaterDepth
            } else {
                ObservationKind::Wetness
            },
            strength: if w.grid.get(p).flags.has(TileFlags::DEEP)
                || w.grid.get(p).flags.has(TileFlags::FULL)
            {
                1.0
            } else {
                0.55
            },
            evidence: Evidence::Direct,
            event: None,
            full: false,
            reading: None,
        });
        out.wet = Some(p);
        if tracing {
            if me == p {
                out.contacts.note(me, p, Channel::Touch, "water", tick);
            } else if sees(p) {
                out.contacts.note(me, p, Channel::Sight, "water", tick);
            }
        }
    }
    let traced = w.why_target() == Some(w.agents[i].id);
    let due = (tick / STRIPE as u64 + i as u64).is_multiple_of(EXPERT_EVERY);
    if due {
        let (expert, percepts) = expert_look(w, i, ix, &sees, traced, stuck);
        out.expert = expert;
        if traced {
            out.percepts = percepts;
        }
    }
    // Beliefs about things in sight range that are no longer there get corrected: what is
    // no longer where it was believed to be, checked against the index first and by line
    // of sight only then: a sight line for every belief in range was a third of a look
    // (#205). The same per-look tile memo answers a missing belief on a tile already
    // checked above without tracing that tile again.
    //
    // A belief this look re-notes is not a candidate: the serial pass noted it before the
    // sweep, so the sweep saw the fresh position (which matches the index wherever it is
    // visible) and kept it. Skipping noted keys here is the same outcome without applying
    // the notes twice.
    // Missing people or water are not corrected by this sweep.
    let tracks_missing = |k: &Known| {
        matches!(
            k,
            Known::Item(_) | Known::FoodPlant(_) | Known::Structure(_)
        )
    };
    let noted: std::collections::BTreeSet<Known> = out
        .notes
        .iter()
        .filter_map(|&(k, _, _)| tracks_missing(&k).then_some(k))
        .collect();
    let a = &w.agents[i];
    out.forgets = a
        .knowledge
        .iter_kind(tracks_missing)
        .filter(|(k, b)| {
            if noted.contains(*k) {
                return false;
            }
            if b.pos.z != me.z || (b.pos.x - me.x).abs().max((b.pos.y - me.y).abs()) > sight {
                return false;
            }
            let missing = match k {
                Known::Item(id) => ix.ground.get(id) != Some(&b.pos),
                Known::FoodPlant(p) => !ix.fruit.contains(p),
                Known::Structure(id) => !ix.standing.contains(id),
                _ => false,
            };
            missing && sees(b.pos)
        })
        .map(|(k, _)| *k)
        .collect();
    out
}

struct SharedLook {
    community: Option<crate::ids::CommunityId>,
    percepts: Vec<crate::why::Percept>,
    wet: Option<TilePos>,
}

/// These writes concern only one person's own knowledge and learning.
fn apply_agent(
    a: &mut crate::agents::Agent,
    tick: u64,
    out: LookOut,
    learning: bool,
    senses: bool,
    travel: bool,
) -> SharedLook {
    if travel {
        a.experience.visit(a.pos, tick);
    }
    if senses {
        use crate::experience::senses::{notice, Sense};
        if let Some(p) = out.meal_scent {
            notice(a, tick, Sense::Cooking, p, 1.);
        }
        if out.stench.is_some() {
            notice(a, tick, Sense::Stench, a.pos, -1.);
        }
        if let Some(p) = out.wet.filter(|p| *p == a.pos) {
            notice(a, tick, Sense::WetGround, p, -(1. - 0.6 * a.needs.warmth));
        }
    }
    for o in out.expert {
        a.learning.observe(o);
    }
    for (k, p, tag) in out.notes {
        a.knowledge.note(k, p, tick, tag);
    }
    if let Some((p, tag)) = out.water_note {
        a.knowledge.note(Known::Water(p), p, tick, tag);
    }
    if let Some(obs) = out.water_obs {
        a.learning.observe(obs);
    }
    for p in out.foul {
        a.knowledge
            .note(Known::Water(p), p, tick, crate::floods::TAG_WATER_FOUL);
    }
    for k in out.forgets {
        // A bare bush contradicts a particular tip even if seen before
        // starting to gather. Ordinary peripheral changes are not failures.
        if learning && a.experience.reported(k) {
            if let Known::FoodPlant(pos) = k {
                crate::experience::depleted(a, tick, k, pos);
            }
        }
        a.knowledge.forget(k);
    }
    // Refreshed while it is smelled, never stacked: one thought, not one a look.
    if let Some(death) = out.stench {
        a.thoughts
            .add(crate::mind::ThoughtKind::Stench, tick, Some(death));
    }
    SharedLook {
        community: out.community,
        percepts: out.percepts,
        wet: out.wet,
    }
}

/// Apply shared consequences in roster order, after the independent personal updates.
fn apply_shared(w: &mut World, i: usize, out: SharedLook) {
    let me = w.agents[i].pos;
    // What the community has seen of the map: the cell stood in and its neighbours.
    if let Some(cid) = out.community {
        if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
            let (cx, cy) = (me.x.div_euclid(8), me.y.div_euclid(8));
            for dx in -1..=1 {
                for dy in -1..=1 {
                    c.explored.insert((cx + dx, cy + dy, me.z));
                }
            }
        }
    }
    let traced = w.why_target() == Some(w.agents[i].id);
    if traced {
        if let Some(t) = w.why.as_mut() {
            for p in out.percepts {
                t.perceive(p);
            }
        }
    }
    if let Some(p) = out.wet {
        crate::systems::hazards::observe_water(w, i, p);
    }
}

// ---- Smell (OST-466, OST-467, D110, D116) ----
//
// Ordinary smell for every kind with a nose, humans included: a strong smell reaches out to its
// own reach, less `SMELL_WALL_COST` tiles for each solid tile on the line from it, plus the
// smeller's keen smell radius (`SpeciesDef::smell_radius`, 0 for humans). On one level only.
// Smelled on each person's striped look (once a game-minute): what smells lingers, unlike a
// scream. Two smells so far: a body left lying, and a meal on the ground, which only the hungry
// heed.

/// How far the smell of a body left lying carries in the open, in tiles (D116).
pub const CARRION_REACH: i32 = 8;
/// How far the smell of a meal carries in the open, in tiles (D116).
pub const COOKING_REACH: i32 = 4;
/// Tiles of reach a smell loses for each solid tile on the line (D116): air gets through the
/// cracks of a built wall and under a shut door. Rock and soil cost the same, so only distance
/// and the count of solid tiles stop a smell; there is no cost by material.
pub const SMELL_WALL_COST: i32 = 1;
/// A body smells once it has lain this long: half an hour, so it smells before the hour the
/// dead lie ahead of their rite is up (#255) and anyone comes for it.
pub const STINK_AFTER: u64 = crate::time::TICKS_PER_HOUR / 2;
/// Fullness below which a person heeds the smell of food (OST-467). Mirrors the literal 0.5 of
/// `hungry` in `systems/decide.rs` (the scoring context's `a.needs.hunger < 0.5`); change both
/// together.
pub const HEEDS_FOOD_BELOW: f32 = 0.5;

/// Does a smell at `from` with `reach` reach `to`: same level, Chebyshev distance plus
/// `SMELL_WALL_COST` for each solid tile between within reach. The wall trace only in range.
fn smells(grid: &crate::world::WorldGrid, from: TilePos, to: TilePos, reach: i32) -> bool {
    let d = (from.x - to.x).abs().max((from.y - to.y).abs());
    if from.z != to.z || d > reach {
        return false;
    }
    let most = (reach - d) / SMELL_WALL_COST.max(1);
    d + SMELL_WALL_COST * walls_between(grid, from, to, most) <= reach
}

/// How far a meal's smell reaches this looker (OST-467): the cooking reach and their keen
/// smell if they are hungry, else 0 (the fed pay it no heed).
fn cooking_reach(a: &crate::agents::Agent, keen: i32) -> i32 {
    if a.needs.hunger < HEEDS_FOOD_BELOW {
        COOKING_REACH + keen
    } else {
        0
    }
}

/// The death of the nearest body left lying whose smell reaches a looker at `me` with keen
/// smell `keen` (OST-466), the first of equals in rite order.
fn stench(
    grid: &crate::world::WorldGrid,
    me: TilePos,
    keen: i32,
    bodies: &[(TilePos, crate::ids::EventId)],
) -> Option<crate::ids::EventId> {
    bodies
        .iter()
        .filter(|&&(p, _)| smells(grid, p, me, CARRION_REACH + keen))
        .min_by_key(|&&(p, _)| (p.x - me.x).abs().max((p.y - me.y).abs()))
        .map(|&(_, death)| death)
}

/// The dead lying in the valley waiting for their rite, half an hour or more (the same bodies whose
/// lying a day sickens those near, `health.rs`), with their deaths, in rite order. Gone to
/// their rite or left unrested, they are off the list and smell no more.
fn lying(w: &World, tick: u64) -> Vec<(TilePos, crate::ids::EventId)> {
    w.rites_due
        .iter()
        .filter(|r| !r.away && tick.saturating_sub(r.since) >= STINK_AFTER)
        .filter_map(|r| {
            w.agents
                .iter()
                .find(|a| a.id == r.dead)
                .map(|a| (a.pos, r.death))
        })
        .collect()
}

// ---- Hearing (OST-462, D110, D111) ----
//
// Ordinary hearing for every kind with ears, humans included: a loud sound reaches out to its
// own loudness, less `WALL_COST` tiles for each solid tile on the line from it, plus the
// listener's keen hearing radius (`SpeciesDef::hearing_radius`, 0 for humans). It is heard
// whole or not at all, as a `Noise` observation at the source tile, awake or asleep: what a
// sleeper does with it is OST-463's, what a parent does is OST-464's, and what it does to an
// awake listener's feelings is `feel::heard`'s (OST-465, D118).

/// How far a scream carries in the open, in tiles (D111).
pub const SCREAM_LOUDNESS: i32 = 16;
/// Tiles of reach a sound loses for each solid tile on the straight line from it (D111).
pub const WALL_COST: i32 = 6;

/// Whether `a` would hear a call or a step made at `from` that carries `reach` tiles in the open
/// (#2026): the hearing pass's own terms, for a sound that wakes people outside that pass. Nobody
/// with both ears lost hears it; one ear lost cuts the reach to three quarters of it; it crosses
/// no level; and each solid tile on the line from it costs `WALL_COST` tiles of reach.
pub(crate) fn hears_call(
    grid: &crate::world::WorldGrid,
    from: TilePos,
    a: &crate::agents::Agent,
    reach: i32,
) -> bool {
    let share = hearing(a);
    if share == 0.0 {
        return false;
    }
    let reach = (reach as f32 * share).round() as i32;
    let d = (from.x - a.pos.x).abs().max((from.y - a.pos.y).abs());
    if from.z != a.pos.z || d > reach {
        return false;
    }
    d + WALL_COST * walls_between(grid, from, a.pos, (reach - d) / WALL_COST) <= reach
}

thread_local! {
    static HEAR_CHECKS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static HEAR_TRACES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Sound-to-listener distance checks the hearing pass has made on this thread (cost tests).
pub fn hear_checks() -> u64 {
    HEAR_CHECKS.with(|c| c.get())
}

/// Wall traces the hearing pass has made on this thread: one per listener in a sound's reach.
pub fn hear_traces() -> u64 {
    HEAR_TRACES.with(|c| c.get())
}

/// One loud sound this tick: where it is, how far it carries in the open, and what made it.
/// Transient (`World::sounds`), never saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sound {
    pub at: TilePos,
    pub loudness: i32,
    pub kind: crate::mind::SoundKind,
    /// Who made it, who then does not hear it as a noise.
    pub source: Option<crate::ids::AgentId>,
    /// The event it came with, kept on the observation so a later pass can tell whose cry.
    pub event: Option<crate::ids::EventId>,
}

impl Sound {
    pub fn scream(
        at: TilePos,
        source: Option<crate::ids::AgentId>,
        event: Option<crate::ids::EventId>,
    ) -> Sound {
        Sound {
            at,
            loudness: crate::mind::SoundKind::Scream.loudness(),
            kind: crate::mind::SoundKind::Scream,
            source,
            event,
        }
    }
}

/// Deaths that come without a cry: the body gives out. Every other death of a person in the
/// valley is sudden (a fall, a beast, rock, water) and is screamed.
fn quiet_death(cause: &str) -> bool {
    matches!(
        cause,
        "old age" | "starvation" | "thirst" | "fever" | "poisoning" | "bled out" | "froze"
    ) || cause.starts_with("turned to stone")
}

/// The tick's screams, from its events: a person wounded (not by frostbite, which creeps) or
/// dying a sudden death cries out where it happened. One scream a person a tick, the first.
fn screams(w: &World, out: &mut Vec<Sound>) {
    use crate::events::EventKind;
    for e in &w.last_events {
        let agent = match &e.kind {
            EventKind::Wounded { agent, kind, .. }
                if kind != crate::body::WoundKind::Frostbite.label() =>
            {
                *agent
            }
            EventKind::Died { agent, cause } if !quiet_death(cause) => *agent,
            _ => continue,
        };
        let Some(at) = e.at else {
            continue;
        };
        if out.iter().any(|s| s.source == Some(agent)) {
            continue;
        }
        let person = w
            .agents
            .iter()
            .any(|a| a.id == agent && a.species == crate::agents::Species::Person);
        if person {
            out.push(Sound::scream(at, Some(agent), Some(e.id)));
        }
    }
}

/// The tick's singing (OST-465, D118), from its events: each `HearthTale` is sung once, at the
/// tile it was told at, by its teller, who does not hear it as a noise. A hearth tells at most
/// one tale a community an hour (`culture::hearth_evening`, on the half hour), so a listener
/// holds one `Noise` a tale, never one a tick; one song a tile a tick besides.
fn songs(w: &World, out: &mut Vec<Sound>) {
    use crate::events::EventKind;
    use crate::mind::SoundKind;
    for e in &w.last_events {
        let EventKind::HearthTale { teller, .. } = &e.kind else {
            continue;
        };
        let Some(at) = e.at else {
            continue;
        };
        if out
            .iter()
            .any(|s| s.kind == SoundKind::Singing && s.at == at)
        {
            continue;
        }
        out.push(Sound {
            at,
            loudness: SoundKind::Singing.loudness(),
            kind: SoundKind::Singing,
            source: Some(*teller),
            event: Some(e.id),
        });
    }
}

/// Solid tiles on the Bresenham line between two tiles of one level, the ends not counted
/// (the same line `line_of_sight` walks). Stops counting past `most`.
fn walls_between(grid: &crate::world::WorldGrid, from: TilePos, to: TilePos, most: i32) -> i32 {
    let (mut x0, mut y0) = (from.x, from.y);
    let (x1, y1) = (to.x, to.y);
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    let mut walls = 0;
    loop {
        if (x0, y0) == (x1, y1) {
            return walls;
        }
        if (x0, y0) != (from.x, from.y) && grid.get(TilePos::new(x0, y0, from.z)).blocks_sight() {
            walls += 1;
            if walls > most {
                return walls;
            }
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
}

/// The hearing pass (OST-462), after `flush` and before `feel_observe`: every living person,
/// awake or asleep, against every sound of the tick. A distance check first (same level, within
/// the sound's loudness plus their keen radius); only then the wall trace. Serial: a tick has
/// at most a handful of sounds, most have none, and 20 sounds over 500 people is 10,000
/// subtractions, less than handing the work to the pool would cost. Heard noises are applied in
/// roster order, each listener's in sound order, each felt as it is written (`feel::heard`).
pub fn hear(w: &mut World) {
    let mut sounds = std::mem::take(&mut w.sounds);
    screams(w, &mut sounds);
    if w.policy.remembers_senses() {
        use crate::{events::EventKind, mind::SoundKind};
        for e in &w.last_events {
            let (agent, at) = match e.kind {
                EventKind::Built { agent, at, .. } => (agent, at),
                EventKind::Crafted { agent, .. } => {
                    let Some(at) = e.at else { continue };
                    (agent, at)
                }
                _ => continue,
            };
            sounds.push(Sound {
                at,
                loudness: SoundKind::Workshop.loudness(),
                kind: SoundKind::Workshop,
                source: Some(agent),
                event: Some(e.id),
            });
        }
    }
    songs(w, &mut sounds);
    if sounds.is_empty() {
        return;
    }
    let tick = w.meta.tick;
    let (mut checks, mut traces) = (0u64, 0u64);
    let mut heard: Vec<(usize, usize, Observation)> = Vec::new();
    for (i, a) in w.agents.iter().enumerate() {
        if !a.alive || a.species != crate::agents::Species::Person {
            continue;
        }
        let keen = a.species_def().hearing_radius();
        let share = hearing(a);
        if share == 0.0 {
            continue;
        }
        for (k, s) in sounds.iter().enumerate() {
            checks += 1;
            let reach = ((s.loudness + keen) as f32 * share).round() as i32;
            let d = (s.at.x - a.pos.x).abs().max((s.at.y - a.pos.y).abs());
            if s.at.z != a.pos.z || d > reach || s.source == Some(a.id) {
                continue;
            }
            traces += 1;
            let felt = d + WALL_COST * walls_between(&w.grid, s.at, a.pos, (reach - d) / WALL_COST);
            if felt > reach {
                continue;
            }
            heard.push((
                i,
                k,
                Observation {
                    tick,
                    pos: s.at,
                    kind: ObservationKind::Noise,
                    // How loud it came: 1 at the source, falling to near 0 at the edge of reach.
                    strength: 1.0 - felt as f32 / (reach + 1) as f32,
                    evidence: Evidence::Direct,
                    event: s.event,
                    full: false,
                    reading: Some(crate::mind::Reading::Heard(s.kind)),
                },
            ));
        }
    }
    HEAR_CHECKS.with(|c| c.set(c.get() + checks));
    HEAR_TRACES.with(|c| c.set(c.get() + traces));
    let reactions: Vec<(usize, usize, f32)> =
        heard.iter().map(|(i, k, o)| (*i, *k, o.strength)).collect();
    for (i, _, o) in heard {
        if let Some(trace) = &mut w.sense_trace {
            let a = &w.agents[i];
            let label = if matches!(
                o.reading,
                Some(crate::mind::Reading::Heard(crate::mind::SoundKind::Scream))
            ) {
                if w.policy.version >= 4 && w.policy.learning {
                    use crate::experience::Response;
                    match crate::experience::appraisal(a, w.policy.personality).0 {
                        Response::Ignore => "cry · low interest",
                        Response::Observe => "cry · curiosity",
                        Response::Concern => "cry · concern",
                        Response::Check => "cry",
                    }
                } else {
                    "cry"
                }
            } else if matches!(
                o.reading,
                Some(crate::mind::Reading::Heard(crate::mind::SoundKind::Singing))
            ) {
                "singing"
            } else {
                "workshop"
            };
            trace.transient(
                a.id,
                a.pos,
                o.pos,
                label,
                tick,
                crate::view::senses::Channel::Hearing,
            );
        }
        w.agents[i].learning.observe(o);
        // What it does to the mood of the moment (OST-465): singing gladdens, a scream unsettles.
        crate::systems::feel::heard(w, i, &o);
    }
    react(w, &sounds, &reactions);
}

// ---- What a heard scream does (OST-463, OST-464, D117) ----

/// The faintest scream that wakes a light sleeper (`Trait::LightSleeper`), as heard strength
/// (D117): under the faintest a scream is ever heard at (1/17, felt 16 of 16), so any scream
/// they hear wakes them.
pub const LIGHT_SLEEP_WAKES: f32 = 0.05;
/// The faintest scream that wakes anyone else (D117): 7/17 (4 tiles behind a wall) wakes them,
/// 1/17 (9 tiles behind one) does not; in the open, out to 12 tiles.
pub const SOUND_SLEEP_WAKES: f32 = 0.25;
/// How long a heard cry stays one to answer (OST-464): ten minutes.
pub const CRY_WINDOW: u64 = 10 * crate::time::TICKS_PER_MINUTE;

/// How loud a scream must come to wake this sleeper (D117).
pub fn wakes_at(a: &crate::agents::Agent) -> f32 {
    if a.traits.has(crate::mind::Trait::LightSleeper) {
        LIGHT_SLEEP_WAKES
    } else {
        SOUND_SLEEP_WAKES
    }
}

/// How strongly a cry from `src` pulls `a` toward it (OST-464, D117), or `None` when it is not
/// theirs to answer: a child does not run toward a scream, and a grown-up runs only toward
/// someone of their own. Their own child pulls most (1); partner, parent or brother or sister
/// 0.8; anyone else they hold dear (liked above 0.6) by how much. Then their warmth (0.5 to
/// 1.5 from the warmth disposition) and how loud it came (0.5 to 1).
pub fn cry_pull(
    a: &crate::agents::Agent,
    src: &crate::agents::Agent,
    strength: f32,
    now: u64,
) -> Option<f32> {
    if a.is_child(now) || a.id == src.id {
        return None;
    }
    let bond =
        if a.children.contains(&src.id) || src.mother == Some(a.id) || src.father == Some(a.id) {
            1.0
        } else if a.partner == Some(src.id)
            || a.mother == Some(src.id)
            || a.father == Some(src.id)
            || (a.mother.is_some() && a.mother == src.mother)
            || (a.father.is_some() && a.father == src.father)
        {
            0.8
        } else {
            let liking = a.opinion_of(src.id);
            if liking > 0.6 {
                liking
            } else {
                return None;
            }
        };
    Some(bond * (0.5 + a.warmth()) * (0.5 + 0.5 * strength.clamp(0.0, 1.0)))
}

/// What the tick's heard screams do (after the observations are written): a sleeper they come
/// loud enough to wakes (OST-463), and one awake (or just woken) who hears someone of their
/// own cry out keeps it as a cry to answer (OST-464) for `decide` to weigh.
fn react(w: &mut World, sounds: &[Sound], heard: &[(usize, usize, f32)]) {
    let now = w.meta.tick;
    for &(i, k, strength) in heard {
        // A workshop, or any other sound in the same tick, is not a cry.
        if sounds[k].kind != crate::mind::SoundKind::Scream {
            continue;
        }
        if let crate::mind::Activity::Sleeping { bed, until } = w.agents[i].activity {
            if strength >= wakes_at(&w.agents[i]) {
                if w.cry_wakes.0 != now {
                    w.cry_wakes.0 = now;
                    w.cry_wakes.1.clear();
                }
                w.cry_wakes.1.push(w.agents[i].id);
                crate::intent::failed(w, i, crate::intent::Outcome::Interrupted);
                crate::systems::act::rise(w, i, until, bed);
            }
        }
        // A sleeper it did not wake has not heard it as a call.
        if w.agents[i].activity.is_asleep() {
            continue;
        }
        let Some(src) = sounds[k].source else {
            continue;
        };
        let Some(j) = w.agents.iter().position(|o| o.id == src) else {
            continue;
        };
        let Some(pull) = cry_pull(&w.agents[i], &w.agents[j], strength, now) else {
            continue;
        };
        let a = &mut w.agents[i];
        // The same voice again is news of where they are now; another voice takes its place
        // only by pulling harder.
        let keep = a.heard_cry.is_none_or(|c| {
            c.who == src || now.saturating_sub(c.tick) > CRY_WINDOW || c.pull < pull
        });
        if keep {
            a.heard_cry = Some(crate::agents::HeardCry {
                who: src,
                at: sounds[k].at,
                tick: now,
                pull,
            });
        }
    }
}
