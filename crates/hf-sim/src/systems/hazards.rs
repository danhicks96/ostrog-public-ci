//! Fire, flood and cold. Fire lives on tiles (a flag the walker avoids) and eats grass,
//! trees, wood and thatch; rain and buckets put it out. Lakes and streams rise with the rain
//! their ground gathers and draw back in dry weather (floods.rs, #393). Cold outside without clothes or a fire
//! drains warmth to frostbite and death. Someone whose head is under water makes for dry
//! ground and drowns if they are under too long (#390).

mod rooms;
pub use rooms::ROOM_TILE_BUDGET;
use rooms::{Rooms, Shelter};

use rand::Rng;

use crate::agents::{Agent, Species};
use crate::body::{Part, WoundKind};
use crate::events::{EventKind, Severity};
use crate::ids::TilePos;
use crate::items::ItemKind;
use crate::mind::ThoughtKind;
use crate::rng::{purpose, stream};
use crate::structures::StructureKind;
use crate::systems::weather::Sky;
use crate::time::TICKS_PER_HOUR;
use crate::world::{Material, Shape, TileFlags};
use crate::world_state::World;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct Fire {
    pub pos: TilePos,
    /// Ticks of fuel left.
    pub left: u32,
    pub since: u64,
}

pub const FIRE_STEP: u64 = 40;
pub use crate::floods::MAX_FLOOD;
/// Ticks someone can be under water before they drown: three minutes (a tick is three
/// seconds, docs/TIME.md), time to climb two levels of a flooded shaft and no more. A body
/// made for swimming holds out three times as long.
pub const BREATH_TICKS: u32 = 60;
/// How often the drowning are looked at, in ticks.
pub const DROWN_STEP: u64 = 5;
/// How often people look at the flood water round them, in ticks (five minutes).
pub const FLEE_STEP: u64 = 100;
/// Tiles from a fire at which flight is offered (#192). Safety is being farther
/// than this from every fire, so the tile that prompted the flight cannot also
/// complete it. One constant for the offer in decide.rs and the judgement here,
/// so the two cannot drift apart again.
// scaffold: forces the same four tiles on everyone, whatever the fire's size or the
// person's nerve, burns or knowledge of fire.
pub(super) const FIRE_WARY: i32 = 4;
/// Tiles from flood water at which someone awake gets out of its way (#418). A flood spreads a
/// ring of tiles an hour (floods.rs), so this is about two hours' warning. Asleep, only water
/// at their side wakes them.
pub const FLOOD_WARY: i32 = 2;
/// Tiles a place must be from flood water for someone getting out of its way to make for it.
pub const FLOOD_CLEAR: i32 = 4;
/// Levels above its usual surface at which a body's flood is run from: half a level short of
/// a spate (floods.rs `SPATE`), two hours or so before it is over a head on seed 2's stream.
pub const FLEE_STAGE: f32 = crate::floods::SPATE - 0.5;
/// How far someone looks for that place, in tiles.
pub const FLEE_RANGE: i32 = 20;

/// An open flame can draw a response farther away than the nearby
/// SawFire thought. Keep the existing 18-tile reach across open ground.
pub(super) fn can_locate_flame(w: &World, a: &crate::agents::Agent, at: TilePos) -> bool {
    let distance = a.pos.dist(at);
    if a.pos.z != at.z
        || distance > 18
        || a.activity.is_asleep()
        || (w.cry_wakes.0 == w.meta.tick && w.cry_wakes.1.contains(&a.id))
    {
        return false;
    }
    let sight = a.body.sensory_share([Part::EYE_L, Part::EYE_R]);
    sight > 0.0
        && crate::mind::perception::has_sight(a)
        && distance <= (18.0 * sight).round() as i32
        && crate::mind::perception::line_of_sight(&w.grid, a.pos, at)
}

pub(super) const DOUSE_AREA: [(i32, i32); 5] = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)];

/// Sweep and execution must agree about whether the target still burns.
/// A bucket can reach a neighbour. Beating flames only affects one tile.
pub(super) fn fire_order_is_moot(fires: &[Fire], d: &crate::work::Designation) -> bool {
    use crate::work::DesignationKind;
    match d.kind {
        DesignationKind::BeatOut => !fires.iter().any(|f| f.pos == d.pos),
        DesignationKind::Douse => !fires.iter().any(|f| {
            DOUSE_AREA
                .iter()
                .any(|&(dx, dy)| f.pos == d.pos.offset(dx, dy, 0))
        }),
        _ => false,
    }
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    reaction_step(w);
    if tick.is_multiple_of(FIRE_STEP) {
        fire_step(w);
    }
    if tick.is_multiple_of(DROWN_STEP) {
        drown_step(w);
    }
    if tick % FLEE_STEP == 50 {
        flee_step(w);
    }
    // Nobody is sent to a fire: whoever is near and knows what to do decides (decide.rs).
    // Undertakings on fires that have gone out are cleared.
    if tick % 200 == 7 {
        w.clear_moot_douse();
        w.clear_stale_undertakings();
    }
    if tick % TICKS_PER_HOUR == 300 {
        // What they see is the water as it stood before this hour's flood step.
        crossing_step(w);
        flood_step(w);
        cold_step(w);
        fade_scorch(w);
    }
}

/// How many days ash lies where it burned before the ground grows over it.
// scaffold: forces ten days on every mark, whatever the rain, the heat of the fire, the feet that
// cross it or the season's growth; to be replaced by fading that weighs them.
pub const SCORCH_DAYS: u64 = 10;

/// Ash older than ten days is gone (#1681): by its own age, whatever else has burned since and
/// however many marks there are, not only when a later fire finds the map past a size.
fn fade_scorch(w: &mut World) {
    let cut = w
        .meta
        .tick
        .saturating_sub(SCORCH_DAYS * crate::time::TICKS_PER_DAY);
    w.scorched.retain(|_, t| *t >= cut);
}

/// How near a hearth someone must be to see how the water by it stands (W691-S10).
// scaffold: the eight tiles are a feel choice, for the maintainer.
const LOOK: i32 = 8;

/// Hourly, while there is flood water about: an awake person who can see a hearth they know keeps
/// how the water by it looked, and when. Records only: nothing weighs it here. Dangerous is a full
/// spate; rising is anything short of it that people already get out of the way of (`FLEE_STAGE`).
fn crossing_step(w: &mut World) {
    use crate::mind::knowledge::{Known, CROSSING_CALM, CROSSING_DANGEROUS, CROSSING_RISING};
    if w.flooded.is_empty() && w.waters.full.is_empty() {
        return;
    }
    let now = w.meta.tick;
    let hearths: Vec<(crate::ids::StructureId, TilePos)> = w
        .structures
        .iter()
        .filter(|s| s.kind == crate::structures::StructureKind::Hearth)
        .map(|s| (s.id, s.pos))
        .collect();
    for (id, at) in hearths {
        let danger = flood_danger(w, at);
        let tag = if danger <= 0.0 {
            CROSSING_CALM
        } else if danger < 1.0 {
            CROSSING_RISING
        } else {
            CROSSING_DANGEROUS
        };
        for i in 0..w.agents.len() {
            let a = &w.agents[i];
            let sees = a.alive
                && !a.activity.is_asleep()
                && a.pos.z == at.z
                && a.pos.dist(at) <= LOOK
                && a.knowledge.get(Known::Structure(id)).is_some()
                && a.pos.dist(at) <= super::perceive::sight_radius(w, a, now)
                && crate::mind::perception::line_of_sight(&w.grid, a.pos, at);
            if sees {
                w.agents[i]
                    .knowledge
                    .note(Known::Crossing(at), at, now, tag);
            }
        }
    }
}

/// What burns at `p`, and for how long: 0 means nothing.
/// What would burn at `p`, for the tests (C71).
pub fn fuel_at(w: &World, p: TilePos) -> u32 {
    fuel(w, p)
}

fn fuel(w: &World, p: TilePos) -> u32 {
    let t = w.grid.get(p);
    // A denser wood burns longer: oak longer than pine (C56), by what the built tile was made of.
    let dense = |q: TilePos| {
        w.made_of(q)
            .map(|m| w.grid.materials.get(m).density / w.grid.materials.get(Material::WOOD).density)
            .filter(|f| f.is_finite() && *f > 0.0)
            .unwrap_or(1.0)
    };
    if t.shape == Shape::Wall {
        return match t.material {
            Material::WOOD => (1000.0 * dense(p)) as u32,
            Material::THATCH => 600,
            _ => 0,
        };
    }
    if t.shape == Shape::Floor && t.material == Material::WOOD {
        return (800.0 * dense(p)) as u32;
    }
    if matches!(
        t.shape,
        Shape::StairsUp | Shape::StairsDown | Shape::StairsBoth
    ) && t.material == Material::WOOD
    {
        return (900.0 * dense(p)) as u32;
    }
    if let Some(r) = w.roofs.get(&p) {
        return if r.material == Material::THATCH {
            700
        } else {
            900
        };
    }
    if t.is_water() || t.flags.has(TileFlags::SNOW) {
        return 0;
    }
    let mut f = 0;
    if w.plants.iter().any(|pl| pl.pos == p && pl.alive) {
        f = f.max(400);
    }
    if w.structures.iter().any(|s| s.pos == p && burns(w, s)) {
        f = f.max(700);
    }
    // Bare grass carries a fire only in dry heat (#258: a lightning fire crossed forty tiles
    // of summer ground overnight and took three houses' roofs; the C62 rule burns trees, wood
    // and thatch). The heat is where the grass stands (#268): heights run hotter. Snow lying on
    // the cover (the client's winter look, #289's ground overlay) keeps the bare ground from
    // carrying it at all; plants and wood above the snow are another matter.
    if t.shape == Shape::Open
        && w.temp_at(p) > 22.0
        && !w.weather.sky.wet()
        && !crate::cover::snow_lies(w, p.offset(0, 0, -1))
    {
        let below = w.grid.get(p.offset(0, 0, -1));
        if below.material.is_vegetated() {
            f = f.max(300);
        }
    }
    f
}

fn wooden(k: StructureKind) -> bool {
    matches!(
        k,
        StructureKind::Bed
            | StructureKind::Table
            | StructureKind::Chair
            | StructureKind::Stool
            | StructureKind::Chest
            | StructureKind::Shelf
            | StructureKind::Workbench
            | StructureKind::Loom
            | StructureKind::Barrel
            | StructureKind::Crate
            | StructureKind::FencePost
            | StructureKind::Lamp
            | StructureKind::CarpenterBench
            | StructureKind::BarkShelter
    )
}

/// A structure that burns: the wooden kinds, and a shrine of timber (#297).
fn burns(w: &World, s: &crate::structures::Structure) -> bool {
    wooden(s.kind)
        || (s.kind == StructureKind::Shrine
            && (s.material == Material::WOOD
                || w.grid.materials.get(s.material).kind
                    == crate::world::material::MaterialKind::Wood))
}

fn flammable_item(k: ItemKind) -> bool {
    matches!(
        k,
        ItemKind::Log
            | ItemKind::Plank
            | ItemKind::Cloth
            | ItemKind::Clothes
            | ItemKind::Fibre
            | ItemKind::GrainSheaf
            | ItemKind::Firewood
            | ItemKind::Hide
            | ItemKind::Poultice
    )
}

impl World {
    /// Start a fire at `p` if anything there burns. Returns true when it caught.
    pub fn ignite(&mut self, p: TilePos, cause: &str) -> bool {
        if self.fires.iter().any(|f| f.pos == p) {
            return false;
        }
        let f = fuel(self, p);
        if f == 0 {
            return false;
        }
        let tick = self.meta.tick;
        self.fires.push(Fire {
            pos: p,
            left: f,
            since: tick,
        });
        let mut t = self.grid.get(p);
        t.flags = TileFlags(t.flags.0 | TileFlags::FIRE);
        self.grid.set(p, t);
        if cause != "spread" {
            self.events.push(
                tick,
                Some(p),
                Severity::Major,
                EventKind::FireStarted {
                    at: p,
                    cause: cause.to_string(),
                },
            );
        } else {
            // A fire that has spread to something built is said once (#258: seventy-seven
            // "burned" rows with no row between the strike and the first roof).
            // A roof or a wall: a lamp or a pile burning outside the door is not the houses.
            let built =
                |q: TilePos| self.roofs.contains_key(&q) || self.grid.get(q).shape == Shape::Wall;
            if built(p) && !self.fires.iter().any(|f| f.pos != p && built(f.pos)) {
                self.events.push(
                    tick,
                    Some(p),
                    Severity::Major,
                    EventKind::FireStarted {
                        at: p,
                        cause: "spreading to the houses".to_string(),
                    },
                );
            }
        }
        crate::systems::work::step_off_fire(self, p);
        true
    }

    /// Put out the fire at `p` (and record it); returns true if one was there.
    pub fn extinguish(&mut self, p: TilePos) -> bool {
        let before = self.fires.len();
        self.fires.retain(|f| f.pos != p);
        if self.fires.len() == before {
            return false;
        }
        let mut t = self.grid.get(p);
        t.flags = TileFlags(t.flags.0 & !TileFlags::FIRE);
        self.grid.set(p, t);
        true
    }

    /// Douse orders whose tile is no longer burning are moot.
    /// Someone's own undertaking that they are no longer at (they died, or turned to something
    /// else an hour ago) is dropped, so it does not stand in anyone else's way. Not a work in
    /// a fey mood, which only the mood ends.
    pub fn clear_stale_undertakings(&mut self) {
        let now = self.meta.tick;
        let agents = &self.agents;
        let mut ds = std::mem::take(&mut self.designations);
        let gone = crate::work::split_off(&mut ds, |d| {
            let Some(o) = d.owner else { return true };
            if d.done {
                return false;
            }
            let Some(a) = agents.iter().find(|a| a.id == o) else {
                return false;
            };
            if !a.alive {
                return false;
            }
            // A work in a fey mood waits while they eat and sleep; the mood ends it
            // (systems/moods.rs).
            if a.fey.as_ref().is_some_and(|f| f.work == d.id) {
                return true;
            }
            // The morning request holds no supplies until the walk begins, and waits
            // through meals and sleep on later mornings too (life::take_up_still_valid).
            if matches!(d.kind, crate::work::DesignationKind::TakeUp(_)) {
                return crate::systems::life::take_up_still_valid(self, d);
            }
            // An order to lift a curse (#413) waits through meals and sleep as the morning request
            // does: it is the healer's own undertaking and the suspicion that posted it may have
            // left their short memory by the time they wake. It ends when the curse is lifted or
            // the healer is gone, leaving or changed settlement.
            if let crate::work::DesignationKind::Unbind(target) = d.kind {
                let cursed = agents
                    .iter()
                    .find(|p| p.id == target && p.alive)
                    .is_some_and(crate::conditions::cursed);
                return cursed
                    && a.species == crate::agents::Species::Person
                    && !a.leaving
                    && a.caravan.is_none()
                    && a.journey.is_none()
                    && a.community == d.community;
            }
            // A personal build often needs several separate delivery plans.
            // Retain progress through meals and sleep, but never after departure.
            if self.policy.projects && crate::initiative::is_project(d) {
                if a.leaving
                    || a.journey.is_some()
                    || a.caravan.is_some()
                    || a.community != d.community
                {
                    return false;
                }
                if matches!(&a.activity, crate::mind::Activity::Working { plan }
                    if plan.designation == d.id)
                {
                    return true;
                }
                let still_needed = !matches!(d.kind, crate::work::DesignationKind::BuildStructure(k, _)
                    if k.is_sleeping_place()
                        && !a.aims.holds(crate::aims::AimKind::OwnBed)
                        && !(crate::houses::individual_plans(self) && k.shelters_sleeper()));
                return still_needed
                    && d.failures < 3
                    && now.saturating_sub(d.created) < crate::time::TICKS_PER_DAY;
            }
            let on_it = matches!(&a.activity, crate::mind::Activity::Working { plan }
                if plan.steps.iter().any(|s| matches!(s, crate::work::Step::Work { designation, .. } if *designation == d.id)));
            on_it || now.saturating_sub(d.created) < crate::time::TICKS_PER_HOUR
        });
        self.designations = ds;
        self.give_back(gone);
    }

    pub fn clear_moot_douse(&mut self) {
        self.designations
            .retain(|d| !fire_order_is_moot(&self.fires, d));
    }
}

fn burn_out(w: &mut World, p: TilePos) {
    let tick = w.meta.tick;
    // Ash lies where it burned until it grows over (`fade_scorch`, ten days).
    w.scorched.insert(p.offset(0, 0, -1), tick);
    let t = w.grid.get(p);
    let mut t2 = t;
    t2.flags = TileFlags(t.flags.0 & !TileFlags::FIRE);
    if t.shape == Shape::Wall && matches!(t.material, Material::WOOD | Material::THATCH) {
        // The wall is gone; what is left is open ground on whatever supported it.
        t2.shape = Shape::Open;
        t2.material = Material::AIR;
    } else if matches!(
        t.shape,
        Shape::Floor | Shape::StairsUp | Shape::StairsDown | Shape::StairsBoth
    ) && t.material == Material::WOOD
    {
        // A raised wooden floor or stair burns away; it does not become a floating soil tile.
        t2.shape = Shape::Open;
        t2.material = Material::AIR;
    }
    w.grid.set(p, t2);
    let below_p = p.offset(0, 0, -1);
    let below = w.grid.get(below_p);
    if below.material.is_vegetated() && below.shape == Shape::Wall {
        let mut b = below;
        b.material = Material::SOIL;
        w.grid.set(below_p, b);
    }
    w.plants.retain(|pl| pl.pos != p);
    if w.roofs.remove(&p).is_some() {
        w.events.push(
            tick,
            Some(p),
            Severity::Notable,
            EventKind::Burned {
                at: p,
                what: "roof".into(),
            },
        );
    }
    let burned_structures: Vec<String> = w
        .structures
        .iter()
        .filter(|s| s.pos == p && burns(w, s))
        .map(|s| format!("{:?}", s.kind).to_lowercase())
        .collect();
    let gone: Vec<crate::ids::StructureId> = w
        .structures
        .iter()
        .filter(|s| s.pos == p && burns(w, s))
        .map(|s| s.id)
        .collect();
    w.structures.retain(|s| !gone.contains(&s.id));
    if !gone.is_empty() {
        w.note_end(p, crate::structures::End::Burned);
    }
    // Flammable supplies already delivered to an unfinished site here burn with the tile (#1668):
    // the order needs them again, and cancelling it refunds nothing for them.
    for d in w.designations.iter_mut().filter(|d| d.pos == p && !d.done) {
        for r in d.requirements.iter_mut() {
            if flammable_item(r.kind) && r.delivered > 0 {
                r.delivered = 0;
                r.quality = 0.0;
                r.material = Material::AIR;
                r.lots.clear();
            }
        }
    }
    let ids: Vec<(crate::ids::ItemId, u32, Option<String>)> = w
        .items
        .iter()
        .filter(|it| flammable_item(it.kind) && it.place == crate::items::ItemPlace::Ground(p))
        .map(|it| {
            // A thing with a story is named as it burns (#170, C62: it went as "1 hides").
            let named = it.story.as_ref().map(|s| {
                s.name
                    .as_deref()
                    .map(|n| n.trim_start_matches("the ").to_string())
                    .unwrap_or_else(|| crate::legend::noun(it.kind, it.material))
            });
            (it.id, it.count, named)
        })
        .collect();
    for (id, n, named) in ids {
        w.consume_item(id, n, "burned");
        if let Some(what) = named {
            w.events.push(
                tick,
                Some(p),
                Severity::Major,
                EventKind::Burned { at: p, what },
            );
        }
    }
    for what in burned_structures {
        w.events.push(
            tick,
            Some(p),
            Severity::Notable,
            EventKind::Burned { at: p, what },
        );
    }
}

/// Whether the rain falls on a fire at `p` (#1635): it is raining and nothing roofs the tile or
/// stands over it in its column. A fire under rock or a roof is not put out, slowed or burnt down
/// the faster by weather it is sealed from; a shaft open to the sky has nothing over it.
fn rained_on(w: &World, p: TilePos) -> bool {
    w.weather.sky.wet() && !crate::building::roofed(w, p) && !crate::building::walled_over(w, p)
}

/// What a person carries that burns goes up with them when they cannot leave a burning tile;
/// whatever does not burn is kept. A named thing is recorded by name as it goes (#1672).
fn burn_carried(w: &mut World, i: usize) {
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    let ids: Vec<(crate::ids::ItemId, u32, Option<String>)> = w
        .items
        .iter()
        .filter(|it| flammable_item(it.kind) && it.place == crate::items::ItemPlace::Carried(who))
        .map(|it| {
            let named = it.story.as_ref().map(|s| {
                s.name
                    .as_deref()
                    .map(|n| n.trim_start_matches("the ").to_string())
                    .unwrap_or_else(|| crate::legend::noun(it.kind, it.material))
            });
            (it.id, it.count, named)
        })
        .collect();
    for (id, n, named) in ids {
        w.consume_item(id, n, "burned");
        if let Some(what) = named {
            w.events.push(
                tick,
                Some(at),
                Severity::Major,
                EventKind::Burned { at, what },
            );
        }
    }
}

fn fire_step(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let raining = w.weather.sky.wet();
    let snowing = matches!(w.weather.sky, Sky::Snow);
    let temp = w.weather.temperature_c;
    let mut r = stream(seed, &[purpose::NAMES, 0xF1E, tick]);
    // Ignition: a hearth now and then when it is dry and warm where it stands (#268).
    if !raining {
        let hearths: Vec<TilePos> = w
            .structures
            .iter()
            .filter(|s| s.kind == StructureKind::Hearth && s.active && w.temp_at(s.pos) > 8.0)
            .map(|s| s.pos)
            .collect();
        for h in hearths {
            if crate::check::check(
                w,
                "hazards.fire_step",
                None,
                &mut r,
                crate::check::Mode::Float32(1.0 / 20_000.0),
            )
            .passed
            {
                // A spark lands beside the hearth, never in it.
                let (dx, dy) = [
                    (1, 0),
                    (-1, 0),
                    (0, 1),
                    (0, -1),
                    (1, 1),
                    (-1, -1),
                    (1, -1),
                    (-1, 1),
                ][r.gen_range(0..8)];
                w.ignite(h.offset(dx, dy, 0), "from the hearth");
            }
        }
    }
    // Dry thunder: lightning from a warm overcast sky with no rain to put it out.
    // A deity may lean it (deity.rs): likelier, and in milder weather.
    let storms = w.lean(crate::deity::Lever::DryStorms, crate::deity::Scope::Valley);
    let dry_storm =
        matches!(w.weather.sky, Sky::Overcast) && temp > if storms > 1.0 { 9.0 } else { 15.0 };
    // A storm's lightning (#279): it strikes, though the rain gives it little to take.
    let wet_storm = w.weather.sky == Sky::Storm;
    if (dry_storm
        && crate::check::check(
            w,
            "hazards.fire_step.2",
            None,
            &mut r,
            crate::check::Mode::Float32(storms / 3_000.0),
        )
        .passed)
        || (wet_storm
            && crate::check::check(
                w,
                "hazards.fire_step.3",
                None,
                &mut r,
                crate::check::Mode::Float32(1.0 / 900.0),
            )
            .passed)
    {
        let g = &w.grid;
        let x = r.gen_range(2..g.width - 2);
        let y = r.gen_range(2..g.height - 2);
        let p = g.surface(x, y);
        w.ignite(p, "by lightning");
    }
    if w.fires.is_empty() {
        return;
    }
    // Burn, spread, go out.
    let mut spread: Vec<TilePos> = Vec::new();
    let mut out: Vec<TilePos> = Vec::new();
    let fires = w.fires.clone();
    for f in &fires {
        let here = fuel(w, f.pos);
        let mut chance = if here >= 600 {
            0.04
        } else if here >= 400 {
            0.12
        } else {
            // Grass: slower than a wood, and only while the day is hot (#258: the night's cool
            // stops a grass fire now that the day's curve is the right way up).
            0.08
        };
        if rained_on(w, f.pos) {
            chance = 0.0;
        } else if snowing || temp < 2.0 {
            chance *= 0.3;
        } else if temp > 25.0 {
            chance *= 1.6;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let q = f.pos.offset(dx, dy, 0);
            if w.fires.iter().any(|g| g.pos == q) || spread.contains(&q) {
                continue;
            }
            if fuel(w, q) > 0
                && crate::check::check(
                    w,
                    "hazards.fire_step.4",
                    None,
                    &mut r,
                    crate::check::Mode::Float32(chance),
                )
                .passed
            {
                spread.push(q);
            }
        }
    }
    for q in spread {
        w.ignite(q, "spread");
    }
    let wet: Vec<bool> = w.fires.iter().map(|f| rained_on(w, f.pos)).collect();
    for (f, wet) in w.fires.iter_mut().zip(wet) {
        f.left = f
            .left
            .saturating_sub(FIRE_STEP as u32 + if wet { 200 } else { 0 });
        if f.left == 0 {
            out.push(f.pos);
        }
    }
    let out_count = out.len() as u32;
    for p in out {
        w.fires.retain(|f| f.pos != p);
        burn_out(w, p);
    }
    // People standing in fire are burned and pushed off it.
    let burning: Vec<TilePos> = w.fires.iter().map(|f| f.pos).collect();
    let n = w.agents.len();
    // A beast on a burning tile is burned as a person is (#1607), before the pass below moves
    // anyone off the tile, so what stands there when the fire reaches it is hurt whoever else
    // is with it. Its body decides what the burn lands on (`health::wound`); how a species
    // weighs it, and whether it shies from flame, are not decided here.
    for i in 0..n {
        if w.agents[i].alive
            && w.agents[i].species != Species::Person
            && burning.contains(&w.agents[i].pos)
        {
            crate::systems::health::wound(
                w,
                i,
                Part::LEG_L,
                WoundKind::Burn,
                0.35,
                0.0,
                "in the fire",
                None,
            );
        }
    }
    for i in 0..n {
        if !w.agents[i].alive || w.agents[i].species != Species::Person {
            continue;
        }
        if burning.contains(&w.agents[i].pos) {
            crate::systems::health::wound(
                w,
                i,
                Part::LEG_L,
                WoundKind::Burn,
                0.35,
                0.0,
                "in the fire",
                None,
            );
            burn_harm(w, i);
            let p = w.agents[i].pos;
            crate::systems::work::step_off_fire(w, p);
            // Someone who cannot get off the tile holds what they carry in the flames (#1672).
            if w.agents[i].pos == p {
                burn_carried(w, i);
            }
        }
        // A burn, a warning and a direct sighting are separate evidence. Keep the
        // location of each visible flame even if the observer moves between looks.
        let a = &w.agents[i];
        if a.activity.is_asleep() || (w.cry_wakes.0 == tick && w.cry_wakes.1.contains(&a.id)) {
            continue;
        }
        let from = a.pos;
        let range = super::perceive::sight_radius(w, a, tick).min(6);
        if range <= 0 {
            continue;
        }
        let mut seen = false;
        for &at in &burning {
            if at.z == from.z
                && at.dist(from) <= range
                && crate::mind::perception::line_of_sight(&w.grid, from, at)
            {
                observe_problem(w, i, crate::mind::ProblemKind::Fire, at, 0.7);
                seen = true;
            }
        }
        if seen {
            w.agents[i].thoughts.add(ThoughtKind::SawFire, tick, None);
        }
    }
    // The fire's end, with every tile it burned since the first start (#258: "burned 3" was
    // the tiles alight on the last step).
    w.fire_tiles += out_count;
    if w.fires.is_empty() && !fires.is_empty() {
        let burned = w.fire_tiles.max(fires.len() as u32);
        w.fire_tiles = 0;
        w.events.push(
            tick,
            Some(fires[0].pos),
            Severity::Notable,
            EventKind::FireOut {
                at: fires[0].pos,
                burned,
            },
        );
    }
}

fn flood_step(w: &mut World) {
    let raining = w.weather.sky.wet();
    if raining {
        w.rain_hours += 1;
        w.dry_hours = 0;
    } else {
        w.dry_hours += 1;
        if w.dry_hours >= 3 {
            w.rain_hours = 0;
        }
    }
    // The water rises with what its catchment gathers and falls back (floods.rs, #393).
    crate::floods::hour(w);
}

/// Under water: the tile is full to its roof, or there is water on it and on the one above,
/// so the head is under. Water standing shallow in a working (#272) is not.
pub fn under_water(w: &World, p: TilePos) -> bool {
    w.grid.over_head(p)
}

/// The hazard thresholds used by both perception and movement. Shallow lapping is wetness, not
/// an urgent personal problem (FIXLOG 2026-10-30, PR #476).
pub fn water_problem(
    w: &World,
    p: TilePos,
) -> Option<(crate::mind::ProblemKind, crate::mind::ObservationKind, f32)> {
    if w.flooded.contains(&p) && (under_water(w, p) || flood_near(w, p, 0)) {
        return Some((
            crate::mind::ProblemKind::Flooding,
            crate::mind::ObservationKind::Flooding,
            0.9,
        ));
    }
    let flags = w.grid.get(p).flags;
    if under_water(w, p) || flags.has(TileFlags::DEEP) {
        return Some((
            crate::mind::ProblemKind::WaterHazard,
            crate::mind::ObservationKind::WaterDepth,
            0.9,
        ));
    }
    None
}

/// Record only the personal danger of this person standing at this tile; no global alert is
/// made. The look's single water observation belongs to the perceive step's fused scan: a
/// second observation here double-noted deep water (FIXLOG 2026-10-31, c146, PR #476).
pub fn observe_water(w: &mut World, i: usize, p: TilePos) {
    if w.agents[i].pos != p {
        return;
    }
    let tick = w.meta.tick;
    if let Some((kind, _, urgency)) = water_problem(w, p) {
        let a = &mut w.agents[i];
        a.problems
            .observe(kind, p, crate::mind::Evidence::Direct, urgency, tick, None);
    }
}

fn observe_problem(
    w: &mut World,
    i: usize,
    kind: crate::mind::ProblemKind,
    at: TilePos,
    urgency: f32,
) -> crate::mind::ProblemId {
    let tick = w.meta.tick;
    let a = &mut w.agents[i];
    a.learning.observe(crate::mind::Observation {
        tick,
        pos: at,
        kind: kind.cue(),
        strength: urgency,
        evidence: crate::mind::Evidence::Direct,
        event: None,
        full: false,
        reading: None,
    });
    a.problems
        .observe(kind, at, crate::mind::Evidence::Direct, urgency, tick, None)
}

/// OST-474: note a chosen flight or response to a fire as an attempt against the open fire
/// problem it answers, so its real outcome can teach a lesson. A fire already being answered
/// is not recorded twice while its attempt is pending.
pub(crate) fn record_fire_response(
    w: &mut World,
    i: usize,
    reaction: crate::mind::ReactionKind,
    target: TilePos,
) -> bool {
    let me = w.agents[i].pos;
    let flee = reaction == crate::mind::ReactionKind::Flee;
    let id = {
        let records = &w.agents[i].problems.records;
        let open = |p: &&crate::mind::Problem| {
            p.kind == crate::mind::ProblemKind::Fire
                && matches!(
                    p.status,
                    crate::mind::ProblemStatus::Open | crate::mind::ProblemStatus::Attempted
                )
                && p.attempts.iter().rev().all(|a| a.actual.is_some())
        };
        // Responding names the fire tile. Fleeing names a destination, so answer the nearest
        // open fire problem instead.
        if flee {
            records
                .iter()
                .filter(open)
                .min_by_key(|p| (p.pos.dist(me), p.id.0))
                .map(|p| p.id)
        } else {
            records
                .iter()
                .filter(open)
                .find(|p| p.pos == target)
                .map(|p| p.id)
        }
    };
    let Some(id) = id else {
        return false;
    };
    let attempt = crate::mind::ReactionAttempt {
        tick: w.meta.tick,
        reaction,
        expected: Some(crate::mind::OutcomeKind::Safety),
        actual: None,
        success: false,
        event: None,
        target: Some(target),
    };
    w.agents[i].problems.record_attempt(id, attempt)
}

/// OST-474: a burn during a pending reaction to a fire ends that attempt in harm.
pub(crate) fn burn_harm(w: &mut World, i: usize) {
    let Some(id) = w.agents[i].problems.records.iter().rev().find_map(|p| {
        (p.kind == crate::mind::ProblemKind::Fire && p.attempts.iter().any(|a| a.actual.is_none()))
            .then_some(p.id)
    }) else {
        return;
    };
    finish_reaction_on(w, i, id, crate::mind::OutcomeKind::Harm, false, false);
}

fn finish_reaction(
    w: &mut World,
    i: usize,
    outcome: crate::mind::OutcomeKind,
    success: bool,
    abandoned: bool,
) {
    let Some((id, _)) = w.agents[i].problems.pending_any() else {
        return;
    };
    finish_reaction_on(w, i, id, outcome, success, abandoned);
}

fn finish_reaction_on(
    w: &mut World,
    i: usize,
    id: crate::mind::ProblemId,
    outcome: crate::mind::OutcomeKind,
    success: bool,
    abandoned: bool,
) {
    let tick = w.meta.tick;
    let Some((cue, at, flooding)) = w.agents[i].problems.get(id).map(|p| {
        (
            p.kind.cue(),
            p.pos,
            matches!(p.kind, crate::mind::ProblemKind::Flooding),
        )
    }) else {
        return;
    };
    let Some(attempt) = w.agents[i]
        .problems
        .complete_attempt(id, outcome, success, tick)
    else {
        return;
    };
    if abandoned {
        w.agents[i].problems.abandon(id, tick);
    }
    // OST-518: escaping the water, or failing to, leaves a thought and a memory of the place.
    if flooding
        && w.agents[i].alive
        && matches!(
            outcome,
            crate::mind::OutcomeKind::Safety | crate::mind::OutcomeKind::NoChange
        )
        && !w.agents[i].thoughts.has(ThoughtKind::FledTheWater)
    {
        let (weight, days) = if success { (-0.3, 3.0) } else { (-0.45, 3.0) };
        w.agents[i]
            .thoughts
            .add_shaped(ThoughtKind::FledTheWater, weight, days, tick);
        w.agents[i].remember(
            tick,
            crate::mind::MemKind::Hardship,
            crate::mind::Subject::Place(at),
            -0.5,
            if success { 0.7 } else { 0.9 },
            None,
        );
    }
    // The lesson comes from the actual outcome, including a blocked or abandoned escape; it is
    // never inferred from having emitted a choice event (FIXLOG 2026-10-30, PR #476).
    if w.agents[i].alive {
        w.agents[i]
            .learning
            .learn(cue, outcome, Some(at), success, tick, attempt.event);
    }
}

fn reaction_step(w: &mut World) {
    for i in 0..w.agents.len() {
        let Some((id, attempt)) = w.agents[i].problems.pending_any() else {
            continue;
        };
        if !w.agents[i].alive {
            finish_reaction_on(w, i, id, crate::mind::OutcomeKind::Death, false, false);
            continue;
        }
        let Some((kind, problem_pos)) = w.agents[i].problems.get(id).map(|p| (p.kind, p.pos))
        else {
            continue;
        };
        let here = w.agents[i].pos;
        let fleeing = attempt.reaction == crate::mind::ReactionKind::Flee;
        let safe = match kind {
            crate::mind::ProblemKind::Flooding => !under_water(w, here) && !in_floods_way(w, here),
            crate::mind::ProblemKind::WaterHazard => {
                water_problem(w, here).is_none() && !in_floods_way(w, here)
            }
            // Fleeing is safe once farther from every fire than the distance that
            // prompted it; responding is safe once the fire they chose to fight is out.
            crate::mind::ProblemKind::Fire if fleeing => {
                !w.fires.iter().any(|f| f.pos.dist(here) <= FIRE_WARY)
            }
            crate::mind::ProblemKind::Fire => !w.fires.iter().any(|f| f.pos == problem_pos),
            _ => false,
        };
        if safe {
            finish_reaction_on(w, i, id, crate::mind::OutcomeKind::Safety, true, false);
            continue;
        }
        if w.agents[i].path_blocked {
            finish_reaction_on(w, i, id, crate::mind::OutcomeKind::NoChange, false, false);
            continue;
        }
        let committed = match (kind, fleeing) {
            (crate::mind::ProblemKind::Fire, false) => {
                let who = w.agents[i].id;
                matches!(&w.agents[i].activity,
                    crate::mind::Activity::Working { plan }
                        if w.designations.iter().any(|d| d.id == plan.designation
                            && !d.done
                            && d.owner == Some(who)
                            && matches!(d.kind,
                                crate::work::DesignationKind::BeatOut
                                    | crate::work::DesignationKind::Douse)
                            && d.pos == problem_pos))
            }
            _ => matches!(&w.agents[i].activity,
                crate::mind::Activity::Going { to, .. } if Some(*to) == attempt.target),
        };
        if !committed {
            finish_reaction_on(w, i, id, crate::mind::OutcomeKind::NoChange, false, true);
        }
    }
}

/// A movement failure belongs to the pending personal attempt, not to an evictable record index.
pub fn path_failed(w: &mut World, i: usize) {
    if w.agents[i].problems.pending_any().is_some() {
        finish_reaction(w, i, crate::mind::OutcomeKind::NoChange, false, false);
    }
}

fn announcement(
    w: &mut World,
    i: usize,
    kind: crate::mind::ProblemKind,
) -> Option<crate::ids::EventId> {
    let tick = w.meta.tick;
    let key = match kind {
        crate::mind::ProblemKind::Flooding => 0x7400_0000,
        _ => 0xE160_0000,
    };
    let a = &mut w.agents[i];
    if a.work_cooldowns.get(&key).is_some_and(|t| *t > tick) {
        return None;
    }
    a.work_cooldowns
        .insert(key, tick + crate::time::TICKS_PER_DAY);
    let (id, at) = (a.id, a.pos);
    let (what, because) = match kind {
        crate::mind::ProblemKind::Flooding => ("made for higher ground", "the water was rising"),
        _ => (
            "responded to dangerous water by moving to safety",
            "they noticed dangerous water",
        ),
    };
    Some(w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::Chose {
            agent: id,
            what: what.into(),
            because: because.into(),
        },
    ))
}

fn attempt_escape(w: &mut World, i: usize, to: Option<TilePos>, kind: crate::mind::ProblemKind) {
    // scaffold: forces FLEE_STEP 100, FLOOD_WARY 2, FLOOD_CLEAR 4, FLEE_STAGE=SPATE-0.5, FLEE_RANGE 20; fixed 1h/120t stay-clear; 1d announcement cooldown.
    if w.agents[i].problems.pending_any().is_some() {
        finish_reaction(w, i, crate::mind::OutcomeKind::NoChange, false, true);
    }
    let at = w.agents[i].pos;
    let id = observe_problem(w, i, kind, at, 0.9);
    w.agents[i]
        .problems
        .choose(id, crate::mind::ReactionKind::MoveToSafety);
    if let Some(to) = to {
        let then = if kind == crate::mind::ProblemKind::Flooding {
            TICKS_PER_HOUR as u32
        } else {
            120
        };
        crate::systems::decide::commit(
            w,
            i,
            crate::mind::Activity::Going {
                to,
                then: Box::new(crate::mind::Activity::Staying {
                    why: crate::mind::Stay::HigherGround,
                    ticks_left: then,
                }),
            },
        );
    }
    let started = to.is_some_and(|to| {
        matches!(&w.agents[i].activity, crate::mind::Activity::Going { to: t, .. } if *t == to)
    });
    // A beast gets out of the water without a record in the feed: it is not a choice anyone
    // reads, and fourteen animals a day filled the feed (#1609).
    let event = if started && w.agents[i].species == Species::Person {
        announcement(w, i, kind)
    } else {
        None
    };
    let attempt = crate::mind::ReactionAttempt {
        tick: w.meta.tick,
        reaction: crate::mind::ReactionKind::MoveToSafety,
        expected: Some(crate::mind::OutcomeKind::Safety),
        actual: None,
        success: false,
        event,
        target: to,
    };
    w.agents[i].problems.record_attempt(id, attempt);
    if !started {
        finish_reaction(w, i, crate::mind::OutcomeKind::NoChange, false, false);
    }
}

/// #390: someone under water makes for the nearest dry ground they can reach, and drowns if
/// they are under for longer than they can hold their breath.
fn drown_step(w: &mut World) {
    // scaffold: forces BREATH_TICKS = 60 ticks (3 min), x3 if body plan can swim, then death.
    if w.drowning.is_empty() && !w.agents.iter().any(|a| a.alive && under_water(w, a.pos)) {
        return;
    }
    let mut drowned = Vec::new();
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        let id = a.id;
        if !a.alive || !under_water(w, a.pos) {
            w.drowning.remove(&id);
            continue;
        }
        let swims = a
            .species_def()
            .body_plan()
            .parts
            .iter()
            .any(|d| d.roles.contains(&crate::plan::Role::Swim));
        let breath = if swims {
            BREATH_TICKS * 3
        } else {
            BREATH_TICKS
        };
        let under = w.drowning.entry(id).or_insert(0);
        *under += DROWN_STEP as u32;
        if *under >= breath {
            drowned.push(id);
            continue;
        }
        // Out by the nearest way, not on to wherever they were going: on seed 2 a man whose
        // way to a meal went under kept walking on through the flood to it (#418).
        let here = w.agents[i].pos;
        let to = dry_ground_near(w, here);
        if let Some(to) = to {
            let heading = matches!(&w.agents[i].activity,
                crate::mind::Activity::Going { to: t, .. }
                    if !w.grid.get(*t).is_water() && t.dist(here) <= to.dist(here) + 1);
            if heading {
                continue;
            }
        }
        let kind = water_problem(w, here)
            .map(|p| p.0)
            .unwrap_or(crate::mind::ProblemKind::WaterHazard);
        attempt_escape(w, i, to, kind);
    }
    for id in drowned {
        w.drowning.remove(&id);
        let flood = w
            .agents
            .iter()
            .find(|a| a.id == id)
            .is_some_and(|a| w.waters.full.contains(&a.pos));
        let how = if flood {
            "drowned in the flood"
        } else {
            "drowned in the flooded workings"
        };
        crate::systems::life::die(w, id, how.into());
    }
}

/// Flood water within `r` tiles of `p` (and a level up or down) that is dangerous: water a
/// spate has put over a person's head, or a flood from a body risen to `FLEE_STAGE`. A pond
/// lapping a tile over its bank is not run from (the first version of this fled it fifty
/// times a day and left people hungry in `tests/autonomy.rs`).
fn flood_near(w: &World, p: TilePos, r: i32) -> bool {
    let wa = &w.waters;
    for dz in -1..=1 {
        for dy in -r..=r {
            for dx in -r..=r {
                let q = p.offset(dx, dy, dz);
                if wa.full.contains(&q)
                    || wa
                        .flood_of
                        .get(&q)
                        .and_then(|b| wa.bodies.get(*b as usize))
                        .is_some_and(|b| b.stage >= FLEE_STAGE)
                {
                    return true;
                }
            }
        }
    }
    false
}

/// How dangerous the flood water near `p` is, 0 for none to 1 for water over a head (W691-S3):
/// the worst of the water within `FLOOD_WARY` tiles, a body in spate by how far it has risen.
/// Someone choosing between a fire and the flood weighs this, not a bar.
pub fn flood_danger(w: &World, p: TilePos) -> f32 {
    if w.flooded.is_empty() && w.waters.full.is_empty() {
        return 0.0;
    }
    let wa = &w.waters;
    let mut worst = 0.0f32;
    for dz in -1..=1 {
        for dy in -FLOOD_WARY..=FLOOD_WARY {
            for dx in -FLOOD_WARY..=FLOOD_WARY {
                let q = p.offset(dx, dy, dz);
                if wa.full.contains(&q) {
                    return 1.0;
                }
                if let Some(b) = wa.flood_of.get(&q).and_then(|b| wa.bodies.get(*b as usize)) {
                    if b.stage >= FLEE_STAGE {
                        worst = worst.max((b.stage / crate::floods::SPATE).min(1.0));
                    }
                }
            }
        }
    }
    worst
}

/// How much `a` dreads the flood water near `p`, against their own cold (W691-S3): nothing with no
/// flood near, more the more dangerous the water and the warmer they are, less with company at the
/// water (W691-S6). At 1 the water and the cold weigh the same.
// scaffold: the 3.0 is a feel constant (how much more a full spate weighs than their last
// warmth), the same for the bold and the careful, for the maintainer to set.
pub fn flood_dread(w: &World, a: &Agent, p: TilePos) -> f32 {
    let danger = flood_danger(w, p);
    if danger <= 0.0 {
        return 0.0;
    }
    let warmth = a.needs.warmth.clamp(0.0, 1.0);
    // Company helps someone face the water for a fire they need. The warmer they are the less it
    // counts, so friends at a hearth do not keep each other there as the river rises.
    let ease = crate::systems::decide::company_by(w, a, p) * (1.0 - warmth * warmth);
    3.0 * danger * warmth / (1.0 + ease)
}

/// Whether `a` would leave a fire at `p` for the flood by it, or not set out for it: the water is
/// at its side, or weighs more than the cold they are in. One rule for going and for staying, so
/// nobody walks to a fire only to run from it.
pub fn flood_outweighs_cold(w: &World, a: &Agent, p: TilePos) -> bool {
    in_floods_way(w, p) && (flood_near(w, p, 1) || flood_dread(w, a, p) > 1.0)
}

/// Whether `a`, awake, is warming at a fire, or on the way to one, that is worth the flood.
fn worth_the_flood(w: &World, a: &Agent) -> bool {
    use crate::mind::{Activity, Stay};
    let at = match &a.activity {
        Activity::Going { to, then }
            if matches!(
                then.as_ref(),
                Activity::Staying {
                    why: Stay::Warming,
                    ..
                }
            ) =>
        {
            *to
        }
        Activity::Going { .. } => return false,
        _ => a.pos,
    };
    crate::systems::decide::by_a_fire(w, at) && !flood_outweighs_cold(w, a, at)
}

/// Whether `p` is in a dangerous flood's way (#418): nobody chooses to go there (decide.rs).
pub fn in_floods_way(w: &World, p: TilePos) -> bool {
    !(w.flooded.is_empty() && w.waters.full.is_empty()) && flood_near(w, p, FLOOD_WARY)
}

/// #418: people who see flood water close by get out of its way to dry ground clear of it,
/// higher where there is higher ground, before it is over their heads: whatever they were at
/// waits, as it would for a fire. The sleeping wake only when it is at their side, so the
/// flood can still catch someone asleep. (FIXLOG 2026-10-27: on seed 2, 31 drowned; people
/// stood and worked at the flood's edge as it rose and walked into it on their way to bed.)
fn flee_step(w: &mut World) {
    if w.flooded.is_empty() && w.waters.full.is_empty() {
        return;
    }
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        if !a.alive || !flees_rising_flood(a) || w.drowning.contains_key(&a.id) {
            continue;
        }
        let r = if a.activity.is_asleep() {
            1
        } else {
            FLOOD_WARY
        };
        if !flood_near(w, a.pos, r) {
            continue;
        }
        // Someone chilled through does not leave a fire for the dark because there is water a few
        // steps off. They go when it is at their side, or once they are warm enough to mind it.
        // A beast does not weigh it: it gets out (#1609).
        if a.species == Species::Person && !a.activity.is_asleep() && worth_the_flood(w, a) {
            continue;
        }
        // Already on the way to ground clear of it.
        if let crate::mind::Activity::Going { to, .. } = &a.activity {
            if on_flood_errand(a, !flood_near(w, *to, FLOOD_CLEAR)) {
                continue;
            }
        }
        // This remains the sole flood-escape movement owner; E16 records its actual attempt and
        // result rather than scoring a second escape for idle people (FIXLOG 2026-10-30, PR #476).
        let to = high_ground_near(w, a.pos);
        attempt_escape(w, i, to, crate::mind::ProblemKind::Flooding);
    }
}

/// Whether `a` gets out of a rising flood before it is under (#1609): people, and beasts that
/// are not built to swim (the body plan's Swim role: they are at home in the water, as the
/// submerged pass already treats them).
pub fn flees_rising_flood(a: &crate::agents::Agent) -> bool {
    a.species == Species::Person
        || !a
            .species_def()
            .body_plan()
            .parts
            .iter()
            .any(|d| d.roles.contains(&crate::plan::Role::Swim))
}

/// Whether `a`, walking to a place `clear` of the flood, is on its way out. A person walking
/// anywhere clear is; a beast's wandering is a Going too, so for a beast only its own errand
/// for higher ground counts (the Going `attempt_escape` sets, which ends in Stay::HigherGround).
pub fn on_flood_errand(a: &crate::agents::Agent, clear: bool) -> bool {
    use crate::mind::{Activity, Stay};
    clear
        && match &a.activity {
            Activity::Going { then, .. } => {
                a.species == Species::Person
                    || matches!(
                        **then,
                        Activity::Staying {
                            why: Stay::HigherGround,
                            ..
                        }
                    )
            }
            _ => false,
        }
}

/// The nearest dry tile someone at `p` can walk to that is `FLOOD_CLEAR` tiles from any flood
/// water, the highest of the nearest ring that has one.
fn high_ground_near(w: &World, p: TilePos) -> Option<TilePos> {
    let nav = w.nav.as_ref()?;
    for d in 1..=FLEE_RANGE {
        let mut best: Option<(i32, TilePos)> = None;
        for dz in (-1..=3).rev() {
            for dy in -d..=d {
                for dx in -d..=d {
                    if dx.abs().max(dy.abs()) != d {
                        continue;
                    }
                    let q = p.offset(dx, dy, dz);
                    if best.is_some_and(|(bz, bq)| (-dz, q) >= (-bz, bq))
                        || !w.grid.walkable(q)
                        || w.grid.get(q).is_water()
                        || flood_near(w, q, FLOOD_CLEAR)
                        || !nav.reach(p, q)
                    {
                        continue;
                    }
                    best = Some((dz, q));
                }
            }
        }
        if let Some((_, q)) = best {
            return Some(q);
        }
    }
    None
}

/// The nearest dry tile someone at `p` can walk to, up to twelve tiles across and six levels
/// up (the way out of a flooded shaft is up).
fn dry_ground_near(w: &World, p: TilePos) -> Option<TilePos> {
    let nav = w.nav.as_ref()?;
    let mut best: Option<(i32, TilePos)> = None;
    for dz in 0..=6 {
        for dy in -12..=12 {
            for dx in -12..=12 {
                let q = p.offset(dx, dy, dz);
                let d = dx.abs().max(dy.abs()) + dz;
                if best.is_some_and(|(bd, bq)| (d, q) >= (bd, bq))
                    || !w.grid.walkable(q)
                    || w.grid.get(q).is_water()
                    || !nav.reach(p, q)
                {
                    continue;
                }
                best = Some((d, q));
            }
        }
    }
    best.map(|b| b.1)
}

/// Indoors: standing on a built floor.
/// Under a roof (building.rs), or under rock. A floor without a roof over it is not indoors.
pub fn indoors(w: &World, p: TilePos) -> bool {
    crate::building::roofed(w, p)
}

struct Air {
    temperature: f32,
    direct_heat: bool,
    by_fire: bool,
}

impl Air {
    fn loses_warmth(&self, cold_below: f32) -> bool {
        self.temperature < cold_below && !self.direct_heat
    }
}

/// Share room searches within a step. A decision only needs the air where
/// the person stands. Looking for a hearth still uses their own knowledge.
#[derive(Default)]
pub(super) struct Heat {
    cache: Option<(Rooms, Vec<TilePos>)>,
}

impl Heat {
    fn at(&mut self, w: &World, p: TilePos, below: bool) -> Air {
        let (rooms, exposed) = self.cache.get_or_insert_with(|| {
            let mut rooms = Rooms::new(w);
            let exposed = rooms.exposed_sources(w);
            (rooms, exposed)
        });
        let shelter = if below { Shelter::Open } else { rooms.at(w, p) };
        let direct_heat = !matches!(shelter, Shelter::Room { .. })
            && exposed
                .iter()
                .any(|&q| q.dist(p) <= 3 && crate::mind::perception::line_of_sight(&w.grid, p, q));
        Air {
            temperature: shelter.temperature(w.temp_at(p)),
            direct_heat,
            by_fire: direct_heat || matches!(shelter, Shelter::Room { heated: true }),
        }
    }

    /// Whether a fire or furnace in sight within three tiles, or one heating the closed tunnel they are in, warms the person at `p` (#1638:
    /// below ground the thirst rule has only this to go by, no lapse of warmth by depth).
    pub(super) fn beside_fire(&mut self, w: &World, p: TilePos) -> bool {
        self.at(w, p, false).by_fire
    }

    /// Degrees below this person's comfort where they are losing warmth.
    /// A cool enclosed room can be colder than the air outside.
    pub(super) fn cold_by(&mut self, w: &World, a: &crate::agents::Agent) -> Option<f32> {
        if crate::underground::below(w, a.pos) {
            return None;
        }
        let limit = a.species_def().climate.comfort_c[0] - a.hardened;
        let air = self.at(w, a.pos, false);
        air.loses_warmth(limit).then_some(limit - air.temperature)
    }
}

pub fn cold_step(w: &mut World) {
    // scaffold: forces frostbite at warmth < 0.1; death if frostbitten, warmth <= 0 & frozen >= 8h (warmth loss itself is well-modified).
    let tick = w.meta.tick;
    let mut heat = Heat::default();
    let people: Vec<TilePos> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Person)
        .map(|a| a.pos)
        .collect();
    // Shade: the columns of living mature trees (OST-900). A person stood on the ground under
    // one of these, or its eight neighbours, is out of the sun even outdoors.
    let tree_columns: std::collections::BTreeSet<(i32, i32)> = w
        .plants
        .iter()
        .filter(|p| p.alive && p.kind.is_tree() && p.mature())
        .map(|p| (p.pos.x, p.pos.y))
        .collect();
    let n = w.agents.len();
    let mut dead = Vec::new();
    for i in 0..n {
        if !w.agents[i].alive || w.agents[i].species != Species::Person {
            continue;
        }
        let p = w.agents[i].pos;
        // Rain cover, room temperature and direct warmth are distinct.
        let below = crate::underground::below(w, p);
        let covered = if crate::houses::individual_plans(w) {
            super::decide::rain_cover(w, p)
        } else {
            indoors(w, p) || below
        };
        let air = heat.at(w, p, below);
        let temp = air.temperature;
        let by_fire = air.by_fire;
        let clothed = w.agents[i].clothes_wear > 0.2;
        // Huddling: someone else within a tile shares the warmth.
        let huddled = people
            .iter()
            .filter(|q| q.z == p.z && q.dist(p) <= 1)
            .count()
            >= 2;
        let raining = w.weather.sky.wet();
        let rainfall = w.weather.rainfall();
        let a = &mut w.agents[i];
        // Wetness (OST-903): rain soaks whoever is out in it; a roof dries, a hearth dries faster, the open air does not.
        // No rng.
        if raining && !covered {
            a.wet = (a.wet + 0.35 * rainfall).min(1.0);
        } else if covered || by_fire {
            // Drying needs shelter or a fire; out in the open without rain, clothes stay damp.
            a.wet = (a.wet - if by_fire { 0.4 } else { 0.15 }).max(0.0);
        }
        // Each people feels cold below its own comfort, and heat above it (P4).
        let [cold_below, hot_above] = a.species_def().climate.comfort_c;
        // Hardened to the cold by a winter out in it (#346).
        let cold_below = cold_below - a.hardened;
        if !below && air.loses_warmth(cold_below) {
            let mut loss = 0.035;
            loss *= match (clothed, a.furred) {
                (true, true) => 0.3,
                (true, false) => 0.5,
                _ => 1.5,
            };
            // Wet clothes and fur strip heat faster: soaked through (wet 1.0) loses
            // heat at 1.8x the dry rate.
            loss *= 1.0 + 0.8 * a.wet;
            if temp < cold_below - 7.0 {
                loss *= 1.4;
            }
            if a.activity.is_asleep() {
                loss *= 1.3;
            }
            if huddled {
                loss *= 0.6;
            }
            // A small body loses heat faster than a big one (genetics.rs, P1).
            loss *= a.heat_loss();
            a.needs.warmth = (a.needs.warmth - loss).max(0.0);
        } else {
            a.needs.warmth = (a.needs.warmth + 0.2).min(1.0);
        }
        if temp > hot_above && !below && !a.activity.is_asleep() {
            // Heat wears them down: comfort goes, and far above their comfort, rest too.
            // A grown tree's canopy is shade, even outdoors (OST-900): halve the
            // degrees over comfort when standing on the ground under one.
            let shaded = p.z == w.grid.ground_z(p.x, p.y) + 1
                && [
                    (-1, -1),
                    (-1, 0),
                    (-1, 1),
                    (0, -1),
                    (0, 0),
                    (0, 1),
                    (1, -1),
                    (1, 0),
                    (1, 1),
                ]
                .iter()
                .any(|(dx, dy)| tree_columns.contains(&(p.x + dx, p.y + dy)));
            let mut over = temp - hot_above;
            if shaded {
                over /= 2.0;
            }
            a.needs.comfort = (a.needs.comfort - 0.02 * (1.0 + over / 5.0)).max(0.0);
            if over > 8.0 {
                a.needs.rest = (a.needs.rest - 0.01).max(0.0);
            }
            // Only shade quiets the thought; open ground keeps it at any heat over comfort.
            if !shaded || over > 4.0 {
                a.thoughts.add(ThoughtKind::Hot, tick, None);
            }
            // The heat is noticed where it was felt (OST-472): the first link toward a lesson
            // about shade, water or shelter. An unchanged reading refreshes the same entry.
            a.learning.observe(crate::mind::Observation {
                tick,
                pos: p,
                kind: crate::mind::ObservationKind::Heat,
                strength: (over / 10.0).min(1.0),
                evidence: crate::mind::Evidence::Direct,
                event: None,
                full: false,
                reading: None,
            });
        }
        if a.needs.warmth < 0.35 {
            a.thoughts.add(ThoughtKind::Cold, tick, None);
        }
        // Frostbite first; death only after hours frozen with it already set in. The hours are
        // the body's own freezing clock, which full warmth stops (#1628), not the age of the
        // wound: an old frostbite wound alone does not kill someone who has since warmed through
        // the moment they are cold again, and the wound itself is left as it is.
        let frozen_for = a.frozen_ticks as u64;
        if a.needs.warmth >= 1.0 {
            a.frozen_ticks = 0;
        } else if a.needs.warmth < 0.1 {
            a.frozen_ticks = a.frozen_ticks.saturating_add(TICKS_PER_HOUR as u32);
        }
        let frostbitten = a
            .body
            .wounds
            .iter()
            .any(|wd| wd.kind == WoundKind::Frostbite);
        match frostbitten {
            true if a.needs.warmth <= 0.0 && frozen_for >= TICKS_PER_HOUR * 8 => {
                dead.push(a.id);
            }
            false if a.needs.warmth < 0.1 => {
                crate::systems::health::wound(
                    w,
                    i,
                    Part::ARM_R,
                    WoundKind::Frostbite,
                    0.3,
                    0.0,
                    "from the cold",
                    None,
                );
            }
            _ => {}
        }
    }
    for id in dead {
        crate::systems::life::die(w, id, "froze".into());
    }
}

/// Use the same physical enclosure and active heat sources as `cold_step`
/// for the `warmth_census` example. Sleeping shelters have their own bucket.
pub fn warmth_bucket(w: &World, p: TilePos) -> &'static str {
    if crate::underground::below(w, p) {
        return "below ground";
    }
    match Rooms::new(w).at(w, p) {
        Shelter::Room { heated: true } => return "hearth",
        Shelter::Room { heated: false } => return "roofed, no hearth",
        Shelter::Roof => return "roofed, open side",
        Shelter::Open => {}
    }
    if w.structures.iter().any(|s| {
        s.pos == p
            && s.progress >= 1.0
            && (s.kind.shelters_sleeper() || s.kind == StructureKind::Nest)
    }) {
        return "tent/nest";
    }
    "open"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oak_wall_burns_longer_than_a_pine_one() {
        let mut w = World::generate(5604, crate::world::gen::GenParams::small());
        w.flatten(2, 2, 40, 40, 1);
        let (oak, pine, plain) = (
            TilePos::new(10, 10, 2),
            TilePos::new(12, 10, 2),
            TilePos::new(14, 10, 2),
        );
        for p in [oak, pine, plain] {
            w.grid.set(p, crate::world::Tile::solid(Material::WOOD));
        }
        w.built_of.insert(oak, Material::OAK);
        w.built_of.insert(pine, Material::PINE);
        assert!(
            fuel(&w, oak) > fuel(&w, plain),
            "oak is denser than plain timber"
        );
        assert!(
            fuel(&w, pine) < fuel(&w, oak),
            "pine burns out sooner than oak"
        );
        assert_eq!(
            fuel(&w, plain),
            1000,
            "a wall of unknown wood burns as before"
        );
    }

    /// #1368: every warmth bucket the census needs is distinguishable by `warmth_bucket`.
    /// Without the fix there is no such function to call, so this fails to compile on master.
    #[test]
    fn warmth_bucket_tells_apart_every_shelter() {
        let mut w = World::generate(5604, crate::world::gen::GenParams::small());
        w.flatten(2, 2, 40, 40, 1);
        let z = 2;
        let open = TilePos::new(5, 5, z);
        assert_eq!(warmth_bucket(&w, open), "open");
        for (dx, kind) in [
            StructureKind::Tent,
            StructureKind::Nest,
            StructureKind::LeanTo,
            StructureKind::BarkShelter,
        ]
        .into_iter()
        .enumerate()
        {
            let at = open.offset(dx as i32, 0, 0);
            w.place_structure(kind, at, Material::WOOD, true);
            assert_eq!(warmth_bucket(&w, at), "tent/nest", "{kind:?}");
            w.structures.last_mut().unwrap().progress = 0.5;
            assert_eq!(warmth_bucket(&w, at), "open", "unfinished {kind:?}");
        }

        // A fully walled 3x3 room with a floor and a roof, no hearth.
        let room = TilePos::new(10, 10, z);
        for dy in -1..=1 {
            for dx in -1..=1 {
                let p = room.offset(dx, dy, 0);
                if dx == 0 && dy == 0 {
                    continue;
                }
                w.grid.set(p, crate::world::Tile::solid(Material::WOOD));
            }
        }
        w.roofs.insert(
            room,
            crate::building::Roof {
                material: Material::THATCH,
                quality: 0.6,
                built: 0,
                snow: 0.0,
            },
        );
        assert_eq!(
            warmth_bucket(&w, room),
            "roofed, no hearth",
            "enclosed and roofed but nothing warm near"
        );

        // The same room, with a lit hearth inside.
        w.structures.push(crate::structures::Structure {
            id: crate::ids::StructureId(0),
            kind: StructureKind::Hearth,
            pos: room,
            material: Material::STONE_BLOCK,
            progress: 1.0,
            active: true,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        });
        assert_eq!(warmth_bucket(&w, room), "hearth");

        // Knock one wall tile out: the room is roofed but no longer enclosed.
        w.grid.set(room.offset(1, 0, 0), crate::world::Tile::AIR);
        assert_eq!(warmth_bucket(&w, room), "roofed, open side");
    }
}
