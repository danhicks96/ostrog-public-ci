//! Personal initiatives are proposals, never an assignment. Once every two
//! daylight hours a person can turn a goal or recent observation into a normal
//! designation. No stack is leased and no activity is interrupted at this stage.
//! Work competes in decide, acquires its normal leases and consumes real inputs.

use crate::agents::{Agent, Species};
use crate::aims::AimKind;
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId, ItemId, StructureId, TilePos};
use crate::intent::{Outcome, Purpose};
use crate::items::{ItemKind as Item, ItemPlace};
use crate::mind::{Known, ObservationKind, Reading, Skill};
use crate::structures::StructureKind as Place;
use crate::systems::{decide, settlement, work};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::work::{
    designation::structure_cost, recipes, Designation, DesignationKind as Job, ResKey,
};
use crate::world::{Material, Shape};
use crate::World;
use std::collections::{BTreeMap, BTreeSet};

/// A personal project survives several separate deliveries. Other
/// personal jobs, such as tending, keep their own expiry rules.
pub fn is_project(d: &Designation) -> bool {
    d.owner.is_some() && personal_job(d.kind)
}

fn personal_job(job: Job) -> bool {
    matches!(
        job,
        Job::BuildStructure(..) | Job::Craft(recipes::LEATHER_CLOTHES)
    )
}

/// Recheck at the work site, after a potentially long interruption. An invalid
/// project is cancelled and its inputs are returned through World::give_back.
pub(crate) fn still_useful(w: &World, i: usize, d: &Designation) -> bool {
    let Job::BuildStructure(k, _) = d.kind else {
        return true;
    };
    if decide::unsafe_ground(w, d.pos)
        || !w.grid.walkable(d.pos)
        || w.structures.iter().any(|s| s.pos == d.pos)
        || w.plants
            .iter()
            .any(|p| p.alive && p.pos == d.pos && (p.kind.is_crop() || p.kind.is_tree()))
        || w.fires.iter().any(|f| f.pos == d.pos)
    {
        return false;
    }
    match k {
        Place::Chest => w
            .items
            .iter()
            .any(|it| it.kind.is_food() && it.place == ItemPlace::Ground(d.pos)),
        k if k.is_sleeping_place() => {
            (w.agents[i].aims.holds(AimKind::OwnBed)
                || (crate::houses::individual_plans(w)
                    && k.shelters_sleeper()
                    && !crate::building::uses_shared_bed(w, &w.agents[i])))
                && !w
                    .structures
                    .iter()
                    .any(|s| s.owner == d.owner && s.progress >= 1.0 && s.kind.is_sleeping_place())
        }
        _ => true,
    }
}

/// Competence (the execution skill) and habit (work actually undertaken)
/// remain separate. An older unattended job progressively loses the penalty
/// for stepping outside a trade. Keep legacy arithmetic for policy v1.
pub fn work_fit(w: &World, i: usize, d: &Designation, legacy: f32) -> (f32, f32) {
    let a = &w.agents[i];
    let p = &w.policy;
    let level = a.skills.level(work::skill_for(d.kind));
    let competence = if p.version == 1 || d.kind == Job::Haul {
        legacy
    } else {
        0.6 + level / 20.0
    };
    let old = crate::duties::fit(&a.duties.held, d.kind);
    let mut habit = if old > 1.0 {
        if p.familiar == 1.5 {
            old
        } else {
            p.familiar
        }
    } else if old < 1.0 {
        p.unfamiliar
    } else {
        1.0
    };
    if p.learning && habit != 1.0 {
        // Small bands need generalists. A highly practiced worker gains
        // little from another routine task, while a novice still learns.
        let small = a.community.is_some_and(|cid| {
            w.communities
                .iter()
                .any(|c| c.id == cid && c.members.len() < 6)
        });
        let urgency =
            (w.meta.tick.saturating_sub(d.created) as f32 / TICKS_PER_DAY as f32).min(1.0);
        let taper = if habit > 1.0 { level / 40.0 } else { urgency };
        habit = 1.0 + (habit - 1.0) * (1.0 - taper) * if small { 0.5 } else { 1.0 };
    }
    (competence, habit)
}

// One snapshot per review. The indices verify remembered locations and
// quantities; the only things a person can suggest using come from their
// own (bounded) knowledge. Equivalent requests share one workshop order.
#[derive(Default)]
struct Board {
    ground: BTreeMap<ItemId, (TilePos, Item, u32, f32)>,
    stations: BTreeMap<StructureId, (TilePos, Place)>,
    occupied: BTreeSet<TilePos>,
    owners: BTreeSet<AgentId>,
    setbacks: BTreeSet<CommunityId>,
    sleepers: BTreeSet<AgentId>,
    workshops: BTreeSet<TilePos>,
    requested: BTreeSet<(CommunityId, u8)>,
    hearth_orders: BTreeSet<CommunityId>,
    bench_orders: BTreeSet<CommunityId>,
    benches: BTreeSet<TilePos>,
    materials: BTreeMap<(CommunityId, Item), u32>,
    missing: BTreeSet<(CommunityId, TilePos, Item)>,
    homes: BTreeMap<CommunityId, TilePos>,
}

impl Board {
    fn new(w: &World) -> Self {
        let mut b = Self {
            occupied: settlement::occupied(w, true),
            homes: w
                .communities
                .iter()
                .filter(|c| !c.dissolved)
                .map(|c| (c.id, c.home))
                .collect(),
            ..Self::default()
        };
        b.occupied.extend(
            w.plants
                .iter()
                .filter(|p| p.alive && p.kind.is_crop())
                .map(|p| p.pos),
        );
        b.occupied.extend(w.fires.iter().map(|f| f.pos));
        for c in &w.communities {
            b.occupied.extend(c.field_tiles.iter().copied());
            b.occupied
                .extend(c.house_plans.iter().flat_map(|p| p.doors.iter().copied()));
        }
        for it in &w.items {
            if let ItemPlace::Ground(pos) = it.place {
                if w.reservations.holder(ResKey::Item(it.id)).is_none() && it.kept_by.is_none() {
                    b.ground.insert(it.id, (pos, it.kind, it.count, it.rot));
                }
            }
        }
        for s in w.structures.iter().filter(|s| s.progress >= 1.0) {
            if s.kind.is_sleeping_place() {
                b.sleepers.extend(s.owner);
            }
            if s.kind == Place::CarpenterBench {
                b.benches.insert(s.pos);
            }
            b.stations.insert(s.id, (s.pos, s.kind));
        }
        for d in w.designations.iter().filter(|d| !d.done) {
            b.post(d);
        }
        b
    }

    fn post(&mut self, d: &Designation) {
        // A request for clothing reserves neither a building site nor a builder.
        if matches!(d.kind, crate::work::DesignationKind::TakeUp(_)) {
            return;
        }
        self.occupied.insert(d.pos);
        self.owners.extend(d.owner);
        if let Some(cid) = d.community {
            if d.failures >= 2 && !d.materials_complete() {
                self.setbacks.insert(cid);
            }
            if let Job::BuildStructure(Place::Hearth, _) = d.kind {
                self.hearth_orders.insert(cid);
            }
            if let Job::BuildStructure(Place::CarpenterBench, _) = d.kind {
                self.bench_orders.insert(cid);
            }
            if let Job::Craft(r) = d.kind {
                self.requested.insert((cid, r));
                self.workshops.insert(d.pos);
            }
            for (kind, n) in d.missing() {
                self.missing.insert((cid, d.pos, kind));
                *self.materials.entry((cid, kind)).or_default() += n;
            }
        }
    }

    /// Prefer a dry, sheltered tile off a busy route. Never build over a
    /// door, crop, existing proposal or the supplies required to build it.
    fn site(&self, w: &World, a: &Agent, home: TilePos, known: &Supplies) -> Option<TilePos> {
        let nav = w.nav.as_ref()?;
        let family = a.aims.wants.iter().find_map(|goal| match goal.kind {
            AimKind::NearFamily(at) if w.policy.ambitions => Some(at),
            _ => None,
        });
        (-5..=5)
            .flat_map(|y| (-5..=5).map(move |x| a.pos.offset(x, y, 0)))
            .filter(|p| {
                p.dist(home) <= 24
                    && w.grid.walkable(*p)
                    && matches!(w.grid.get(*p).shape, Shape::Open | Shape::Floor)
                    && !self.occupied.contains(p)
                    && !known.stacks.contains(p)
                    && !known.blocked.contains(p)
                    && !decide::unsafe_ground(w, *p)
                    && nav.reach(a.pos, *p)
            })
            .min_by_key(|&p| {
                (
                    !crate::building::roofed(w, p),
                    w.wear.get(&(p.x, p.y)).copied().unwrap_or_default() >= crate::paths::TRAMPLE,
                    family.map(|at| p.dist(at)),
                    p.dist(a.pos),
                    p,
                )
            })
    }
}

#[derive(Default)]
struct Supplies {
    available: BTreeMap<Item, u32>,
    covered: BTreeSet<Item>,
    blocked: BTreeSet<TilePos>,
    stalled: BTreeSet<u32>,
    stacks: BTreeSet<TilePos>,
    stations: Vec<(TilePos, Place)>,
    deteriorating: Option<TilePos>,
}

impl Supplies {
    fn known(w: &World, a: &Agent, cid: CommunityId, b: &Board) -> Self {
        let mut s = Self::default();
        // A failed lease is only a wait. Repeated actual failures can
        // motivate a different site or a prerequisite order for a day.
        if w.policy.version >= 3 && w.policy.learning && w.policy.intentions {
            let mut failures = BTreeSet::new();
            let mut blocked = BTreeSet::new();
            for r in a.intent.history.iter().rev() {
                if r.target.purpose != Purpose::Work
                    || w.meta.tick.saturating_sub(r.tick) >= TICKS_PER_DAY
                {
                    continue;
                }
                let Some(id) = r.target.id else { continue };
                if matches!(r.outcome, Outcome::Missing | Outcome::PlanningFailed)
                    && !failures.insert(id)
                {
                    s.stalled.insert(id);
                }
                if r.outcome == Outcome::Blocked && !blocked.insert(r.target.at) {
                    s.blocked.insert(r.target.at);
                }
            }
        }
        for (key, m) in &a.knowledge.map {
            if m.confidence < 0.4 || a.pos.dist(m.pos) > 30 {
                continue;
            }
            match key {
                Known::Item(id) => {
                    let Some(&(p, k, n, rot)) = b.ground.get(id) else {
                        continue;
                    };
                    if p != m.pos
                        || w.meta.tick.saturating_sub(m.seen_tick) > TICKS_PER_DAY
                        || !w.nav.as_ref().is_some_and(|nav| nav.reach(a.pos, p))
                    {
                        continue;
                    }
                    s.stacks.insert(p);
                    *s.available.entry(k).or_default() += n;
                    if k.is_food()
                        && rot >= 0.65
                        && p.dist(a.pos) <= 1
                        && !b.occupied.contains(&p)
                        && matches!(w.grid.get(p).shape, Shape::Open | Shape::Floor)
                    {
                        s.deteriorating = Some(p);
                    }
                }
                Known::Structure(id) => {
                    if let Some(&(p, k)) = b.stations.get(id) {
                        if p == m.pos
                            && !b.workshops.contains(&p)
                            && !s.blocked.contains(&p)
                            && (w.policy.version < 3
                                || (w.nav.as_ref().is_some_and(|nav| nav.reach(a.pos, p))
                                    && w.reservations.holder(ResKey::Station(*id)).is_none()))
                        {
                            s.stations.push((p, k));
                        }
                    }
                }
                _ => {}
            }
        }
        for (kind, n) in &mut s.available {
            let needed = b.materials.get(&(cid, *kind)).copied().unwrap_or(0);
            if *n >= needed {
                s.covered.insert(*kind);
            }
            *n = n.saturating_sub(needed);
        }
        s
    }

    fn enough(&self, inputs: &[(Item, u32)]) -> bool {
        inputs
            .iter()
            .all(|(k, n)| self.available.get(k).copied().unwrap_or(0) >= *n)
    }

    fn supply(
        &self,
        a: &Agent,
        b: &Board,
        cid: CommunityId,
        item: Item,
        cause: &'static str,
    ) -> Option<Proposal> {
        let r = match item {
            Item::Clothes => recipes::LEATHER_CLOTHES,
            Item::BedFrame => recipes::BED_FRAME,
            Item::Door => recipes::DOOR,
            Item::Chest => recipes::CHEST,
            Item::Table => recipes::TABLE,
            Item::Stool => recipes::STOOL,
            Item::Plank => recipes::PLANK,
            Item::StoneBlock => recipes::DRESS_STONE,
            Item::Thatch => recipes::THATCH,
            _ => return None,
        };
        // One prerequisite at a time. A carpenter can volunteer for work
        // suggested by someone who does not know the technique.
        let r = if recipes::recipe(r)
            .inputs
            .first()
            .is_some_and(|input| input.0 == Item::Plank)
            && !self.enough(recipes::recipe(r).inputs)
        {
            recipes::PLANK
        } else {
            r
        };
        let recipe = recipes::recipe(r);
        if b.requested.contains(&(cid, r)) || !self.enough(recipe.inputs) {
            return None;
        }
        let (at, _) = self
            .stations
            .iter()
            .filter(|(_, k)| *k == recipe.station)
            .min_by_key(|(p, _)| (p.dist(a.pos), *p))?;
        Some(Proposal {
            replaces: None,
            at: *at,
            job: Job::Craft(r),
            cause,
        })
    }
}

struct Proposal {
    replaces: Option<crate::work::DesignationId>,
    at: TilePos,
    job: Job,
    cause: &'static str,
}

/// A witnessed shortage can change one unstarted order. Keep supply
/// estimates local to the proposer and leave all leased or delivered work alone.
fn alternative(
    w: &World,
    a: &Agent,
    cid: CommunityId,
    b: &Board,
    s: &Supplies,
) -> Option<Proposal> {
    let sight = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
    if sight <= 0 {
        return None;
    }
    let here = settlement::Here::of(w, cid, *b.homes.get(&cid)?);
    for d in &w.designations {
        if d.done
            || d.community != Some(cid)
            || d.owner.is_some()
            || d.work_left != d.work_total
            || w.meta.tick.saturating_sub(d.created) < 2 * TICKS_PER_HOUR
            || d.pos.z != a.pos.z
            || d.pos.dist(a.pos) > sight
            || d.requirements
                .iter()
                .any(|r| r.delivered > 0 || r.want.is_some())
            || w.reservations.holder(ResKey::Designation(d.id)).is_some()
        {
            continue;
        }
        let (job, short, substitute, units, cause) = match d.kind {
            Job::BuildWall(Material::WOOD) => (
                Job::BuildWall(Material::STONE_BLOCK),
                Item::Plank,
                Item::StoneBlock,
                1,
                "short of planks, with a dressed block to hand",
            ),
            Job::BuildWall(Material::STONE_BLOCK) => (
                Job::BuildWall(Material::WOOD),
                Item::StoneBlock,
                Item::Plank,
                2,
                "short of blocks, with timber to hand",
            ),
            Job::BuildFloor(Material::WOOD) => (
                Job::BuildFloor(Material::STONE_BLOCK),
                Item::Plank,
                Item::StoneBlock,
                1,
                "short of floorboards, with stone to hand",
            ),
            Job::BuildFloor(Material::STONE_BLOCK) => (
                Job::BuildFloor(Material::WOOD),
                Item::StoneBlock,
                Item::Plank,
                1,
                "short of paving blocks, with a plank to hand",
            ),
            // The outstanding roof order already counts its batten. Switching
            // to shingles can use that same plank when the thatch runs out.
            Job::BuildRoof(Material::THATCH) if s.covered.contains(&Item::Plank) => (
                Job::BuildRoof(Material::WOOD),
                Item::Thatch,
                Item::Plank,
                0,
                "no thatch to finish the roof, but enough planks for shingles",
            ),
            _ => continue,
        };
        if s.covered.contains(&short)
            || !s.enough(&[(substitute, units)])
            || !crate::mind::perception::can_see(&w.grid, a.pos, d.pos)
            || !w.nav.as_ref().is_some_and(|n| n.reach(a.pos, d.pos))
        {
            continue;
        }
        // Keep an existing order if its own community still has enough.
        // A neighbour's stock or a private cache cannot fund this change.
        let available = |kind| {
            b.ground
                .iter()
                .filter(|(id, (p, k, _, _))| {
                    *k == kind
                        && here.holds(*p)
                        && w.nav.as_ref().is_some_and(|n| n.reach(a.pos, *p))
                        // Stock the settler has seen or been told of, as everywhere else in
                        // this module (#1445): not a stack they have never perceived.
                        && a.knowledge
                            .get(Known::Item(**id))
                            .is_some_and(|m| m.confidence >= 0.4 && m.pos == *p)
                })
                .map(|(_, (_, _, n, _))| *n)
                .sum::<u32>()
        };
        let owed = |kind| b.materials.get(&(cid, kind)).copied().unwrap_or_default();
        if available(short) < owed(short) && available(substitute) >= owed(substitute) + units {
            return Some(Proposal {
                replaces: Some(d.id),
                at: d.pos,
                job,
                cause,
            });
        }
    }
    None
}

fn propose(w: &World, a: &Agent, cid: CommunityId, b: &Board) -> Option<Proposal> {
    // scaffold: forces 2h stripe; 2h d.created wait; 4h PROPOSED cooldown; 1d recency cutoffs.
    let home = *b.homes.get(&cid)?;
    if a.pos.dist(home) > 25 {
        return None;
    }
    let personal =
        w.policy.ambitions && a.aims.holds(AimKind::OwnBed) && !b.sleepers.contains(&a.id);
    let s = Supplies::known(w, a, cid, b);
    if crate::houses::individual_plans(w) {
        if let Some(change) = alternative(w, a, cid, b, &s) {
            return Some(change);
        }
    }
    let cooperative = w.policy.version >= 3 && w.policy.cooperation;
    let needs_carpenter = |kind| {
        matches!(
            kind,
            Item::Plank | Item::BedFrame | Item::Door | Item::Table | Item::Stool | Item::Chest
        )
    };
    let mut stalled_carpentry = false;
    // A worker remembers their own attempts. Neighbours must actually
    // see a repeatedly stalled project before offering a prerequisite.
    // An owner may request shared help without starting a second project.
    if cooperative && w.policy.learning && (!s.stalled.is_empty() || b.setbacks.contains(&cid)) {
        let radius = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
        for d in w
            .designations
            .iter()
            .filter(|d| !d.done && d.community == Some(cid))
        {
            let witnessed = d.failures >= 2
                && a.pos.dist(d.pos) <= radius
                && crate::mind::perception::line_of_sight(&w.grid, a.pos, d.pos);
            if !s.stalled.contains(&d.id.0) && !witnessed {
                continue;
            }
            if w.reservations.holder(ResKey::Designation(d.id)).is_some() {
                continue;
            }
            for (kind, _) in d.missing() {
                if !s.covered.contains(&kind) && kind != Item::Clothes {
                    stalled_carpentry |= needs_carpenter(kind);
                    if let Some(p) = s.supply(
                        a,
                        b,
                        cid,
                        kind,
                        "after repeated setbacks left the project waiting for supplies",
                    ) {
                        return Some(p);
                    }
                }
            }
        }
    }
    // A second bench is justified only if the first has work waiting.
    let bench = || {
        if !b.bench_orders.contains(&cid)
            && s.enough(&structure_cost(Place::CarpenterBench))
            && !s.stations.iter().any(|(_, k)| *k == Place::CarpenterBench)
        {
            let mut nearby = b.benches.iter().filter(|p| p.dist(home) <= 30);
            let first = nearby.next();
            if first.is_none()
                || first.is_some_and(|p| b.workshops.contains(p) && nearby.next().is_none())
            {
                if let Some(at) = b.site(w, a, home, &s) {
                    return Some(Proposal {
                        replaces: None,
                        at,
                        job: Job::BuildStructure(Place::CarpenterBench, Material::WOOD),
                        cause: "because carpentry was needed and no free bench was known",
                    });
                }
            }
        }

        None
    };
    if stalled_carpentry {
        if let Some(p) = bench() {
            return Some(p);
        }
    }
    if b.owners.contains(&a.id) {
        return None;
    }
    let short = a
        .learning
        .observations
        .iter()
        .filter(|o| {
            o.kind == ObservationKind::Joint && w.meta.tick.saturating_sub(o.tick) < TICKS_PER_DAY
        })
        .filter_map(|o| match o.reading {
            Some(Reading::Lacks { kind, .. })
                if b.missing.contains(&(cid, o.pos, kind))
                    && (!cooperative || !s.covered.contains(&kind)) =>
            {
                Some((o.tick, kind))
            }
            _ => None,
        })
        .max();
    if crate::houses::individual_plans(w)
        && !b.sleepers.contains(&a.id)
        && ((w.weather.sky.wet() && a.wet > 0.0) || decide::damp_after_rest(a))
        && !decide::rain_cover(w, a.pos)
        && decide::nearby_cover(w, a).is_none()
        && !crate::building::uses_shared_bed(w, a)
    {
        // A wet person can act before acquiring a long-term ambition for a bed.
        for kind in [Place::LeanTo, Place::Tent, Place::BarkShelter] {
            if !s.enough(&structure_cost(kind)) {
                continue;
            }
            if let Some(at) = b.site(w, a, home, &s) {
                return Some(Proposal {
                    replaces: None,
                    at,
                    job: Job::BuildStructure(kind, Material::WOOD),
                    cause: if !w.weather.sky.wet() {
                        "still damp after sleeping rough, to have cover ready for another night"
                    } else if kind == Place::BarkShelter {
                        "to strip bark from spare poles for a roof with no hides to hand"
                    } else {
                        "to get out of the rain with no dry place in sight"
                    },
                });
            }
        }
    }
    if personal {
        use crate::project::HomeForm;
        let form = HomeForm::of(&a.species_def().habitat.builds);
        let preferred = match form {
            HomeForm::Tent => Place::Tent,
            HomeForm::Nest => Place::Nest,
            _ => Place::Bed,
        };
        let cause = "after wanting a sleeping place of their own";
        for place in [preferred, Place::LeanTo] {
            if s.enough(&structure_cost(place)) {
                if let Some(at) = b.site(w, a, home, &s) {
                    return Some(Proposal {
                        replaces: None,
                        at,
                        job: Job::BuildStructure(place, Material::WOOD),
                        cause,
                    });
                }
            }
        }
        // A tent uses one fewer hide than a lean-to. After several
        // nights outside, accept it even in a bed-building community.
        if w.policy.version >= 3
            && a.rough_nights >= 3
            && preferred == Place::Bed
            && s.enough(&structure_cost(Place::Tent))
        {
            if let Some(at) = b.site(w, a, home, &s) {
                return Some(Proposal {
                    replaces: None,
                    at,
                    job: Job::BuildStructure(Place::Tent, Material::WOOD),
                    cause: "after sleeping rough with only enough hides for a tent",
                });
            }
        }
        if preferred == Place::Bed {
            if let Some(p) = s.supply(a, b, cid, Item::BedFrame, cause) {
                return Some(p);
            }
        }
    }
    if let Some((_, kind)) = short {
        if let Some(p) = s.supply(
            a,
            b,
            cid,
            kind,
            "after seeing what the building site still lacked",
        ) {
            return Some(p);
        }
    }
    if personal || short.is_some_and(|(_, kind)| needs_carpenter(kind)) {
        if let Some(p) = bench() {
            return Some(p);
        }
    }
    // A craft ambition can generate its own practice. Leather clothing is
    // a storied product: the simulation records the real maker and quality.
    // Do not keep making spares while usable clothing lies in store.
    if w.policy.ambitions
        && a.aims.holds(AimKind::MakeFine(Skill::Crafting))
        && a.techniques.knows(crate::mind::Technique::Weaving)
        && s.available.get(&Item::Clothes).copied().unwrap_or(0) == 0
    {
        if let Some(p) = s.supply(a, b, cid, Item::Clothes, "to practice making a fine piece") {
            return Some(p);
        }
    }
    if w.policy.ambitions
        && a.aims.holds(AimKind::GatheringPlace)
        && !b.hearth_orders.contains(&cid)
        && !s.stations.iter().any(|(_, k)| *k == Place::Hearth)
        && crate::systems::culture::hearth_of(w, cid).is_none()
        && s.enough(&structure_cost(Place::Hearth))
    {
        if let Some(at) = b.site(w, a, home, &s).filter(|p| p.dist(home) <= 12) {
            return Some(Proposal {
                replaces: None,
                at,
                job: Job::BuildStructure(Place::Hearth, Material::STONE_BLOCK),
                cause: "to give the community a place to gather",
            });
        }
    }
    // The food must be here to inspect. A chest slows decay on its actual
    // tile (systems/spoil), and consumes a real fitting from a different tile.
    if let Some(at) = s.deteriorating {
        if !decide::unsafe_ground(w, at)
            && w.grid.walkable(at)
            && s.enough(&structure_cost(Place::Chest))
        {
            return Some(Proposal {
                replaces: None,
                at,
                job: Job::BuildStructure(Place::Chest, Material::WOOD),
                cause: "after noticing food going off here",
            });
        }
    }
    None
}

pub(crate) const PROPOSED: u32 = 0x5000_0002;

pub fn step(w: &mut World) {
    let now = w.meta.tick;
    if !w.policy.projects || !now.is_multiple_of(2 * TICKS_PER_HOUR) {
        return;
    }
    let mut board = Board::new(w);
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        let Some(cid) = a.community else { continue };
        if !a.alive
            || a.species != Species::Person
            || !a.of_age(now)
            || a.rest_time_at(now)
            || a.leaving
            || a.journey.is_some()
            || a.caravan.is_some()
            || a.fey.is_some()
            || a.activity.is_asleep()
            || a.withdrawn_until > now
            || a.needs.hunger < 0.35
            || a.needs.thirst < 0.35
            || a.needs.rest < 0.25
            || (board.owners.contains(&a.id)
                && !(w.policy.version >= 3 && w.policy.cooperation && w.policy.learning))
            || a.work_cooldowns.get(&PROPOSED).is_some_and(|t| *t > now)
        {
            continue;
        }
        let Some(p) = propose(w, a, cid, &board) else {
            continue;
        };
        let who = a.id;
        let mut d = settlement::make(w, p.job, p.at, 6);
        d.community = Some(cid);
        let shared_bench = w.policy.version >= 3
            && w.policy.cooperation
            && matches!(p.job, Job::BuildStructure(Place::CarpenterBench, _));
        if personal_job(p.job)
            && !shared_bench
            && !matches!(p.job, Job::BuildStructure(Place::Hearth, _))
        {
            d.owner = Some(who);
        }
        let what = if let Some(old_id) = p.replaces {
            let Some(old) = w.designations.iter_mut().find(|old| old.id == old_id) else {
                continue;
            };
            let what = format!("changed the materials for the {}", d.label());
            // The order keeps its identity (#1446): its id, creation, failure record and the
            // work done so far stay with it, so what is keyed to the id is not orphaned. Only an order
            // nobody has started on is switched; one with work done is left as it is.
            d.priority = old.priority;
            d.id = old.id;
            d.created = old.created;
            d.failures = old.failures;
            *old = d;
            board = Board::new(w);
            what
        } else {
            let what = format!("proposed work on {}", d.label());
            board.post(&d);
            w.designations.push(d);
            what
        };
        w.agents[i]
            .work_cooldowns
            .insert(PROPOSED, now + 4 * TICKS_PER_HOUR);
        w.events.push(
            now,
            Some(p.at),
            Severity::Minor,
            EventKind::Chose {
                agent: who,
                what,
                because: p.cause.into(),
            },
        );
    }
}
