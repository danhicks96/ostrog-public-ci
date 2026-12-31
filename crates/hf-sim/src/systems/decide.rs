//! Decision: an idle agent scores candidate goals from needs × traits × knowledge and
//! commits to one activity. Targets come only from the agent's own knowledge and must be
//! reachable (checked before scoring). A critical need interrupts a running activity.
//!
//! Phase 3 goals: eat, forage, sleep, talk, wander, loiter. Work goals arrive in Phase 4
//! through the planner; this scorer stays the entry point.

mod deliberation;
use crate::intent::{self, Outcome};
use rand::Rng;

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, StructureId, TilePos};
use crate::items::ItemPlace;
use crate::mind::knowledge::Known;
use crate::mind::needs::Need;
use crate::mind::{Activity, MemKind, Stay, Subject};
use crate::rng::{purpose, stream};
use crate::structures::StructureKind;
use crate::time::{Calendar, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use crate::work::{DesignationKind, Step};
use crate::world_state::World;

/// Minimum ticks between re-decisions when nothing finished (oscillation guard).
pub const RETHINK_TICKS: u32 = 200;

// Work burns hunger faster than ordinary motion. Wait no more than two game minutes
// to check for a break once a need turns critical, while keeping the normal rethink guard.
const WORK_BREAK_CHECK_TICKS: u64 = 2 * TICKS_PER_MINUTE;

/// Knowledge of a structure keeps only its kind's tag (`Known::Structure`'s `b.tag`), so this
/// checks a known tag against `StructureKind::is_sleeping_place` without an unsafe cast
/// (#1081, correction on #1081: three hard-coded `Bed | Tent | Nest` lists here missed the
/// lean-to).
fn tag_is_sleeping_place(tag: u16) -> bool {
    [
        StructureKind::Bed,
        StructureKind::Tent,
        StructureKind::Nest,
        StructureKind::LeanTo,
        StructureKind::BarkShelter,
    ]
    .iter()
    .any(|k| *k as u16 == tag)
}

/// Days of food a community must hold for tomorrow to count as secured (#415).
pub const SECURE_DAYS: f32 = 2.0;
/// Leisure's weight (talk, wander, loiter, the hearth, study) while today's food, tomorrow's
/// or tonight's shelter is not secured (#415): near nothing, not nothing.
pub const LEISURE_UNSECURED: f32 = 0.05;
/// How far from camp one with nothing secured goes before walking back to it (#415).
pub const GROUP_RANGE: i32 = 24;
/// How near camp one with no bed or roof beds down for the night (#415).
pub const SETTLE_RANGE: i32 = 8;

/// The most pieces of firewood one person lays on a small fire.
// scaffold: forces the most firewood laid on one small fire to 4 pieces (an armful), four hours of burning.
const LAY_PIECES_MAX: u32 = 4;

#[derive(Clone, Debug)]
#[allow(dead_code)]
enum Goal {
    /// Go and look for one of the party who is not here.
    // None means scouting for the group without a reported location.
    Search(Option<u8>, TilePos),
    EatItem(crate::ids::ItemId, TilePos),
    Forage(TilePos),
    SleepBed(crate::ids::StructureId, TilePos),
    SleepHere,
    SleepUnder(TilePos),
    Talk(AgentId, TilePos),
    Wander(TilePos),
    /// Walk with a purpose while something is not secured (#415): back to the group or camp,
    /// or out to where food was found before. The same walk as `Wander`, but not leisure.
    Seek(TilePos),
    Investigate(TilePos, crate::experience::Response),
    Revisit(TilePos),
    /// Gather from a food plant for the store, not for their own hunger (#415).
    Stock(TilePos),
    Loiter,
    Work(crate::work::DesignationId),
    /// Get to a fire or under a roof.
    Warm(TilePos),
    /// Take up a fire with a technique they know (or are about to try).
    Respond(TilePos, crate::mind::Technique),
    /// Get away from a fire.
    Flee(TilePos),
    /// Tend someone hurt or sick (they know how and chose to).
    Tend(AgentId, TilePos),
    /// Go after one of a band of strangers (threat.rs).
    Confront(AgentId, TilePos),
    /// Go to a band's camp and tell them they may eat.
    Welcome(u32, TilePos),
    /// Sit over a record or a tool from the old valley and try to learn its craft (C13).
    Study(crate::ids::ItemId, TilePos),
    /// Go after a beast that has hurt people (creatures.rs).
    Avenge(AgentId, TilePos),
    /// Sit at the hearth in the evening, where someone may tell what they remember.
    Gather(TilePos),
    /// Sit by the portal stone and try to understand what is happening there (thin.rs).
    StudyThin(TilePos),
    /// Go to water (a shore, a well) and drink there (#433).
    Drink(TilePos, crate::water::DrinkSource),
    /// Appended (OST-217): go and stand at the grave of someone they lost.
    VisitGrave(TilePos, AgentId),
    /// Appended (OST-539): keep the night watch beside the stores while strangers are about.
    Watch(TilePos),
    /// Appended (OST-308, #483): a chore nobody posted, taken up of their own.
    Chore(ChoreKind, TilePos),
    /// Appended (OST-228): go and find kin of someone whose death they saw, and tell them.
    Tell(AgentId, TilePos),
    /// Appended (OST-464): go toward where one of their own was heard to cry out.
    Answer(AgentId, TilePos),
    /// Appended (OST-379): take food to kin or a friend going hungry. The walk is first to the
    /// `TilePos`: the food, when it lies on the ground, else the one it is for (`give_food`).
    GiveFood(AgentId, crate::ids::ItemId, TilePos),
    /// Appended (OST-387): go back for one's own treasure, a cherished tool or a jewel, known to
    /// lie on the ground (`legend::fetchable`), and take it up.
    Fetch(crate::ids::ItemId, TilePos),
    Shade(TilePos),
    /// Appended (#1819): go and see whose grave it is, for someone who mourns a person they
    /// cannot place.
    LookAtGrave(TilePos),
    /// Lay a small fire at this tile, beside where they stand, from firewood they carry
    /// (FROZE-3c): the cold with no fire or roof to go to.
    LightFire(TilePos),
}

impl Goal {
    /// OST-1544: which goals count as leisure for the unsecured gate. Exhaustive and
    /// wildcard-free, so a goal added later must be classified here or the build fails; the
    /// old list in `choose` silently gave any new goal full weight. Chores and grave visits
    /// stay leisure (#415, OST-308, OST-217); the rest is work or need, gated at full weight.
    fn is_leisure(&self) -> bool {
        match self {
            Goal::Talk(..)
            | Goal::Wander(_)
            | Goal::Loiter
            | Goal::Gather(_)
            | Goal::VisitGrave(..)
            | Goal::LookAtGrave(_)
            | Goal::StudyThin(_)
            | Goal::Chore(..)
            | Goal::Study(..) => true,
            Goal::Search(..)
            | Goal::EatItem(..)
            | Goal::Forage(_)
            | Goal::SleepBed(..)
            | Goal::SleepHere
            | Goal::SleepUnder(_)
            | Goal::Seek(_)
            | Goal::Investigate(..)
            | Goal::Revisit(_)
            | Goal::Stock(_)
            | Goal::Work(_)
            | Goal::Shade(_)
            | Goal::Warm(_)
            | Goal::LightFire(_)
            | Goal::Respond(..)
            | Goal::Flee(_)
            | Goal::Tend(..)
            | Goal::Confront(..)
            | Goal::Welcome(..)
            | Goal::Avenge(..)
            | Goal::Drink(..)
            | Goal::Watch(_)
            | Goal::Tell(..)
            | Goal::Answer(..)
            | Goal::GiveFood(..)
            | Goal::Fetch(..) => false,
        }
    }
}

/// A chore someone takes up without an order (OST-308, D29). Append-only.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ChoreKind {
    /// Mend a worn structure they know of.
    Mend(crate::ids::StructureId),
    /// Appended (OST-820, #279): sweep the dirty floor of a house of their community, the tile
    /// its heart (`houses::heart`).
    Sweep(TilePos),
    Discard(crate::ids::ItemId, TilePos),
    MendTool(crate::ids::ItemId, StructureId),
    /// Appended (W852-J): take what they picked and still hold to the store at the tile.
    Bring(crate::ids::ItemId, StructureId),
}

/// Below this a structure is worn enough that someone may take it upon themselves to mend it.
pub const MEND_BELOW: f32 = 0.8;

/// Above this a house's floor (`houses::RoomStats::dirt`) is dirty enough that someone of its
/// community may take it upon themselves to sweep it (OST-820).
pub const SWEEP_ABOVE: f32 = 0.4;

/// How much of a house's dirt one sweeping takes out (OST-820): a floor at 0.7 is left at 0.2.
pub const SWEPT: f32 = 0.5;

/// The cooldown key for a structure someone could not mend lately (no plank to hand, no way):
/// apart from designation ids, as Study's are.
fn mend_key(sid: crate::ids::StructureId) -> u32 {
    0x4D00_0000 | (sid.0 & 0x00FF_FFFF)
}

/// The stable cycle name and the words of a goal, for the Why? lens (#567). Read only when
/// the person is traced, so its lookups cost nothing otherwise.
fn goal_words(w: &World, i: usize, g: &Goal) -> (&'static str, String) {
    let who = |id: AgentId| {
        w.agents
            .iter()
            .find(|o| o.id == id)
            .map(|o| o.name.clone())
            .unwrap_or_else(|| "someone".to_string())
    };
    match g {
        Goal::Search(None, at) => (
            "search_for_the_lost",
            format!("look for the missing on less explored ground near {at}"),
        ),
        Goal::Search(Some(_), at) => (
            "search_for_the_lost",
            format!("go looking for one of the lost near {at}"),
        ),
        Goal::EatItem(id, at) => {
            let kind = w
                .items
                .iter()
                .find(|it| it.id == *id)
                .map(|it| it.kind.label())
                .unwrap_or("food");
            ("go_for_meals", format!("eat the {kind} at {at}"))
        }
        Goal::Forage(at) => ("go_for_meals", format!("gather food at {at}")),
        Goal::SleepBed(_, at) => ("sleep", format!("sleep in the bed at {at}")),
        Goal::SleepUnder(at) => ("sleep", format!("sleep under cover at {at}")),
        Goal::SleepHere => ("sleep", "sleep where they are".to_string()),
        Goal::Watch(at) => ("keep_watch", format!("keep the night watch at {at}")),
        Goal::Talk(id, _) => ("talk", format!("talk with {}", who(*id))),
        Goal::Tell(id, _) => ("bring_news", format!("find {} and tell them", who(*id))),
        Goal::Wander(at) => ("wander", format!("wander toward {at}")),
        Goal::Revisit(at) => ("visit_home", format!("revisit the old camp at {at}")),
        Goal::Investigate(at, reason) => ("investigate", format!("{} at {at}", reason.words())),
        Goal::Seek(at) => ("keep_together", format!("walk with a purpose to {at}")),
        Goal::Stock(at) if crate::cooperation::gathering(w, i) => (
            "stock_the_store",
            format!("gather a promised portion at {at}"),
        ),
        Goal::Stock(at) => ("stock_the_store", format!("gather for the store at {at}")),
        Goal::Loiter => ("rest_a_moment", "rest a moment".to_string()),
        Goal::Work(did) => {
            let what = w
                .designations
                .iter()
                .find(|d| d.id == *did)
                .map(|d| d.label())
                .unwrap_or_else(|| "work".to_string());
            ("work", format!("work: {what}"))
        }
        Goal::Shade(at) => ("cool_off", format!("rest out of the heat at {at}")),
        Goal::Warm(at) => ("keep_warm", format!("get warm or under a roof at {at}")),
        Goal::LightFire(at) => ("keep_warm", format!("light a fire at {at}")),
        Goal::Respond(at, t) => (
            "fight_fire",
            format!("fight the fire at {at} by {}", t.name()),
        ),
        Goal::Flee(at) => ("flee_fire", format!("get away from the fire to {at}")),
        Goal::Tend(id, _) => ("tend", format!("tend {}", who(*id))),
        Goal::Confront(id, _) => ("confront", format!("go after {}", who(*id))),
        Goal::Welcome(_, at) => ("welcome", format!("go out to the strangers' camp at {at}")),
        Goal::Study(_, at) => ("study", format!("study the old thing at {at}")),
        Goal::Chore(ChoreKind::Mend(sid), at) => {
            let what = w
                .structures
                .iter()
                .find(|s| s.id == *sid)
                .map(|s| format!("{:?}", s.kind).to_lowercase())
                .unwrap_or_else(|| "thing".to_string());
            ("chore", format!("mend the worn {what} at {at}"))
        }
        Goal::Chore(ChoreKind::Discard(_, to), at) => (
            "chore",
            format!("carry spoiled food from {at} to the midden at {to}"),
        ),
        Goal::Chore(ChoreKind::Bring(..), to) => (
            "chore",
            format!("take what they picked to the store at {to}"),
        ),
        Goal::Chore(ChoreKind::MendTool(..), at) => {
            ("chore", format!("mend the worn tool at {at}"))
        }
        Goal::Chore(ChoreKind::Sweep(_), at) => {
            ("chore", format!("sweep the floor of the house at {at}"))
        }
        Goal::Avenge(id, _) => ("avenge", format!("go after {}", who(*id))),
        Goal::Answer(id, _) => ("answer_a_cry", format!("go toward {}'s cry", who(*id))),
        Goal::Gather(at) => ("hearth", format!("sit at the hearth at {at}")),
        Goal::StudyThin(at) => (
            "study_the_stone",
            format!("sit by the portal stone at {at}"),
        ),
        Goal::Drink(at, _) => ("drink", format!("drink at {at}")),
        Goal::VisitGrave(at, dead) => (
            "visit_grave",
            format!("stand at {}'s grave at {at}", who(*dead)),
        ),
        Goal::LookAtGrave(at) => (
            "look_at_grave",
            format!("go and see whose grave is at {at}"),
        ),
        Goal::GiveFood(to, _, _) => ("give_food", format!("take food to {}", who(*to))),
        Goal::Fetch(_, at) => (
            "fetch_treasure",
            format!("fetch back their treasure at {at}"),
        ),
    }
}

/// How far one goes back for their own treasure (OST-387): a short walk, not a journey.
pub const FETCH_RANGE: i32 = 30;
/// What going back for it weighs (OST-387): one's own property, not leisure, under any pressing
/// need and most work.
pub const FETCH_WEIGHT: f32 = 0.5;

/// OST-387: the nearest of `i`'s own treasures (`legend::fetchable`: a cherished tool when their
/// hand is empty, or a jewel) that they know of on the ground within `FETCH_RANGE` and can walk
/// to, with nobody else set on it. Where they last saw it, not where it is: one moved since is
/// found gone on arrival.
fn fetch_treasure(w: &World, i: usize) -> Option<(f32, Goal)> {
    let a = &w.agents[i];
    let nav = w.nav.as_ref()?;
    let me = a.pos;
    w.items
        .iter()
        .filter(|it| crate::legend::fetchable(a, it))
        .filter(|it| {
            w.reservations
                .is_free_for(crate::work::ResKey::Item(it.id), a.id)
        })
        .filter_map(|it| {
            let at = a.knowledge.get(Known::Item(it.id))?.pos;
            (me.dist(at) <= FETCH_RANGE && nav.reach(me, at)).then_some((me.dist(at), it.id, at))
        })
        .min_by_key(|&(d, id, _)| (d, id))
        .map(|(_, id, at)| (FETCH_WEIGHT, Goal::Fetch(id, at)))
}

/// How far a regretted quarrel must lean someone toward helping before they go to tend the other
/// though neither healer nor kin (#568).
pub const AMENDS: f32 = 1.15;

/// How thirsty someone lying hurt must be for a second visit while their nursing still holds
/// (#198).
// scaffold: forces a fixed thirst and a fixed wait before a second visit, whoever it is and
// however they are; to be weighed by what another visit would do for them (W1169).
pub const DOWN_COMFORT_THIRST: f32 = 0.35;

/// The least time between two such visits. Nursing itself keeps the full `tended_until` window,
/// so kin can't hold someone's pain down by coming back at every decision.
pub const DOWN_COMFORT_TICKS: u64 = 4 * TICKS_PER_HOUR;

/// The `work_cooldowns` key on a patient for the last visit while they lay hurt (#198).
pub(crate) fn down_comfort_key(patient: AgentId) -> u32 {
    0x4E00_0000 | (patient.0 & 0x00FF_FFFF)
}

/// At most this many people rethink in one tick. When a whole settlement wakes at once,
/// everyone deciding in the same tick made it the slowest of the day (85 ms at 500 people,
/// about half a millisecond each);
/// the rest decide in the ticks after, a few seconds of game time later.
pub const DECISIONS_PER_TICK: usize = 24;

thread_local! {
    static SLEEP_PLACE_WALKS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Full sleeping-place structure walks, for the decision-cost guard (#469).
pub fn sleep_place_walks() -> u64 {
    SLEEP_PLACE_WALKS.with(|c| c.get())
}

const SLEEP_CELL: i32 = 16;
type SleepCell = (i32, i32, i32);

/// Completed sleeping places by local cell and their current claims, built at most once per
/// decision tick (#469, FIXLOG 2026-10-31 c144 review).
#[derive(Default)]
struct SleepingPlaces {
    owners: std::collections::BTreeMap<StructureId, AgentId>,
    by_cell: std::collections::BTreeMap<SleepCell, Vec<(usize, StructureId, TilePos)>>,
    claims: std::collections::BTreeMap<StructureId, std::collections::BTreeSet<AgentId>>,
    /// The sleeping places within 40 of each community's home, in structure order, gathered
    /// on the first sleepy decision of one of its people (#469, FIXLOG 2026-11-02).
    homes: std::collections::BTreeMap<crate::ids::CommunityId, Vec<(StructureId, TilePos)>>,
    /// What a bed's room adds to choosing it (OST-319), by the house it stands in, worked out
    /// on the first sleepy decision that weighs a bed there in this tick.
    rooms: std::cell::RefCell<std::collections::BTreeMap<(TilePos, bool), f32>>,
}

impl SleepingPlaces {
    fn build(w: &World) -> Self {
        SLEEP_PLACE_WALKS.with(|c| c.set(c.get() + 1));
        let mut places = Self::default();
        for (order, s) in w.structures.iter().enumerate() {
            if s.progress >= 1.0 && s.kind.is_sleeping_place() {
                if w.policy.projects {
                    if let Some(owner) = s.owner {
                        places.owners.insert(s.id, owner);
                    }
                }
                places
                    .by_cell
                    .entry(Self::cell(s.pos))
                    .or_default()
                    .push((order, s.id, s.pos));
            }
        }
        for a in &w.agents {
            if let Some(id) = Self::claim_of(&a.activity) {
                places.claims.entry(id).or_default().insert(a.id);
            }
        }
        places
    }

    /// The beds of home: within 40 of the community's home, as its hearths are counted
    /// (perceive.rs `SharedStore`).
    fn home_beds(
        &mut self,
        cid: crate::ids::CommunityId,
        home: TilePos,
    ) -> &[(StructureId, TilePos)] {
        let by_cell = &self.by_cell;
        self.homes.entry(cid).or_insert_with(|| {
            let mut v: Vec<(usize, StructureId, TilePos)> = by_cell
                .values()
                .flatten()
                .filter(|(_, _, p)| p.dist(home) <= 40)
                .copied()
                .collect();
            v.sort_by_key(|(order, _, _)| *order);
            v.into_iter().map(|(_, id, p)| (id, p)).collect()
        })
    }

    fn cell(p: TilePos) -> SleepCell {
        (p.x.div_euclid(SLEEP_CELL), p.y.div_euclid(SLEEP_CELL), p.z)
    }

    fn near(me: TilePos, r: i32) -> impl Iterator<Item = SleepCell> {
        let (x0, x1) = (
            (me.x - r).div_euclid(SLEEP_CELL),
            (me.x + r).div_euclid(SLEEP_CELL),
        );
        let (y0, y1) = (
            (me.y - r).div_euclid(SLEEP_CELL),
            (me.y + r).div_euclid(SLEEP_CELL),
        );
        (y0..=y1).flat_map(move |y| (x0..=x1).map(move |x| (x, y, me.z)))
    }

    fn claim_of(act: &Activity) -> Option<StructureId> {
        match act {
            Activity::Sleeping { bed: Some(id), .. } => Some(*id),
            Activity::Going { then, .. } => match **then {
                Activity::Sleeping { bed: Some(id), .. } => Some(id),
                _ => None,
            },
            _ => None,
        }
    }

    /// How much better a bed at `at` is to choose for its room (OST-319): `1 + 0.2 ×` the
    /// impressiveness of the house whose floor it stands on (`houses::room_stats`, for as many
    /// sleepers as the house has sleeping places), so between two beds the same walk away the
    /// one in the better room wins. A bed in no house's floor is 1.
    fn room_factor(&self, w: &World, at: TilePos) -> f32 {
        let Some((origin, upper)) = w.communities.iter().find_map(|c| {
            c.house_sites.iter().enumerate().find_map(|(k, o)| {
                let Some(p) = c.house_plans.get(k).filter(|p| !p.floor.is_empty()) else {
                    return crate::houses::old_plan(*o)
                        .floor
                        .contains(&at)
                        .then_some((*o, false));
                };
                if p.floor.contains(&at) {
                    Some((*o, false))
                } else if p.upper_floor.contains(&at) {
                    Some((*o, true))
                } else {
                    None
                }
            })
        }) else {
            return 1.0;
        };
        *self
            .rooms
            .borrow_mut()
            .entry((origin, upper))
            .or_insert_with(|| {
                let plan = crate::houses::plan(w, origin);
                // A room with no cover left, or an upper one nobody can see, is no better than
                // none (#1649).
                crate::houses::room_in_plan(w, &plan, at, |k| k.is_sleeping_place())
                    .map_or(1.0, |r| 1.0 + 0.2 * r.impressiveness())
            })
    }

    fn is_taken(&self, id: StructureId, by: AgentId) -> bool {
        self.claims
            .get(&id)
            .is_some_and(|claims| claims.iter().any(|who| *who != by))
    }

    fn replace_claim(&mut self, who: AgentId, old: Option<StructureId>, new: Option<StructureId>) {
        if old == new {
            return;
        }
        if let Some(id) = old {
            let empty = self
                .claims
                .get_mut(&id)
                .map(|claims| {
                    claims.remove(&who);
                    claims.is_empty()
                })
                .unwrap_or(false);
            if empty {
                self.claims.remove(&id);
            }
        }
        if let Some(id) = new {
            self.claims.entry(id).or_default().insert(who);
        }
    }
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let n = w.agents.len();
    // Round robin: each tick starts where the last one's budget ran out, so everyone waiting
    // is served within a few ticks (a start that only crept forward one place a tick left
    // some waiting hundreds of ticks, and at 500 people some starved beside full stores).
    let start = if n == 0 { 0 } else { w.decide_cursor % n };
    let mut decided = 0usize;
    // The walks chosen this tick, searched together after the loop (#428): see `commit_later`.
    let mut walks: Vec<Walk> = Vec::new();
    // Days of food each community holds (#415), counted once in a tick and only when someone
    // decides in it.
    let mut stores: Option<Vec<(crate::ids::CommunityId, f32)>> = None;
    let mut sleeping_places: Option<SleepingPlaces> = None;
    let mut heat = super::hazards::Heat::default();
    // Anyone home from the road within the hour (OST-275). Almost always nobody, so the sight
    // checks for a greeting run only when there is a homecoming to see.
    let homecoming = w.agents.iter().any(|o| {
        o.alive && o.home_from_road > 0 && tick.saturating_sub(o.home_from_road) < GREET_WINDOW
    });
    for k in 0..n {
        let i = (start + k) % n;
        if w.policy.intentions && w.agents[i].intent.active.is_some() {
            intent::reconcile(w, i);
        }
        if !w.agents[i].alive {
            continue;
        }
        // A cry not answered in its window is let go (OST-464).
        if w.agents[i]
            .heard_cry
            .is_some_and(|c| tick.saturating_sub(c.tick) > crate::systems::perceive::CRY_WINDOW)
        {
            w.agents[i].heard_cry = None;
        }
        note_empty_meal_site(w, i, tick);
        let a = &w.agents[i];
        if a.species != crate::agents::Species::Person {
            continue;
        }
        // Someone walking out of the valley for good is walked by society::leavers alone; a
        // goal chosen here sent a hurt raider wandering back inland from the edge every time
        // they paused there, so the edge check (every 200 ticks) never caught them.
        // Unless a need has turned critical: someone on the road who is parched, starving or
        // out on their feet drinks, eats or sleeps first, and goes on once it is met (OST-1313,
        // six leavers died of thirst on one tile). One waiting at a sealed way isn't walking out.
        if a.leaving && a.community.is_none() && !crate::taken::waits_at_stone(w, a.id) {
            let critical = a.needs.hunger < 0.08 || a.needs.thirst < 0.15 || a.needs.rest < 0.05;
            // An adult already at the edge can depart at the next poll. Don't send them
            // back inland between polls. Children may still need to wait for kin.
            let ready_to_leave = a.of_age(tick)
                && super::society::at_departure_edge(a.pos, w.grid.width, w.grid.height);
            if !critical || ready_to_leave {
                continue;
            }
        }
        // In a beast's shape under the full moon they go where the hunger takes them
        // (systems/combat.rs, `shifted`), not where they would choose.
        if w.creatures.shifted.iter().any(|x| x.0 == a.id) {
            continue;
        }
        // In a hard cold they are freezing: warmth drains whenever the temperature sits
        // below their comfort, not only under 2 C, so an awake forager or stocker out in
        // it gets to re-decide before frostbite takes them, whatever they walk toward
        // (#467, FIXLOG 2026-10-29).
        let freezing = a.needs.warmth < 0.4
            && a.activity_ticks > RETHINK_TICKS
            && heat.cold_by(w, a).is_some();
        // Interrupt: critical hunger or exhaustion while doing something non-essential.
        let hungry = a.needs.hunger < 0.08;
        let thirsty = a.needs.thirst < 0.15;
        let critical = (hungry
            && !matches!(
                a.activity,
                Activity::Eating { .. } | Activity::Foraging { .. }
            ))
            || (thirsty && !matches!(a.activity, Activity::Drinking { .. }))
            || (a.needs.rest < 0.05 && !a.activity.is_asleep())
            || (a.needs.warmth < 0.25 && a.activity.is_asleep())
            || freezing;
        // Wandering was left alone on the belief that when starving it is already the search
        // for food; one who wanders on past food they know of is not searching (#415), so a
        // starving wanderer who knows of food stops and goes to it.
        let interruptible = a.activity.interruptible_rest()
            || (matches!(a.activity, Activity::Wandering { .. }) && knows_food(w, a))
            // A starving sleeper wakes once rested enough, if there is food to go to.
            || (a.activity.is_asleep() && a.needs.hunger < 0.05 && a.needs.rest > 0.4 && knows_food(w, a))
            // A parched sleeper wakes to drink once rested enough (#433).
            || (a.activity.is_asleep() && a.needs.thirst < 0.05 && a.needs.rest > 0.4)
            // A sleeper out in the cold wakes before it kills them.
            || (a.activity.is_asleep() && a.needs.warmth < 0.25)
            // A freezer turns back, but freezing alone must not restart a 300-tick meal at
            // the 200-tick rethink; walking to food remains interruptible (#467, FIXLOG
            // 2026-10-31). Nor does it lift someone lying down hurt (#198).
            || (freezing
                && !a.activity.is_asleep()
                && !matches!(a.activity, Activity::Eating { .. } | Activity::Down { .. }));
        if let Some(cv) = a.caravan {
            // Committed to a journey: keep walking to the gathering place, and once there
            // wait for the others (eat only when really hungry, drink when thirsty: #433, one
            // waiting at the gathering place died of thirst there).
            let dry = a.needs.thirst < 0.3;
            if a.needs.hunger > 0.3 && !dry && !matches!(a.activity, Activity::Idle) {
                continue;
            }
            let at_gathering = w
                .overworld
                .caravans
                .iter()
                .find(|c| c.id == cv)
                .map(|c| a.pos.dist(c.depart_tile) <= 2)
                .unwrap_or(false);
            if at_gathering && a.needs.hunger > 0.15 && !dry {
                continue;
            }
        }
        let idle = matches!(a.activity, Activity::Idle);
        // One who heard someone of their own cry out thinks again at once, whatever they were
        // at but sleep or urgent work (OST-464, `answerable`).
        let crying = answerable(w, a);
        // Check a possible break at most once every two game minutes. A worker with no
        // usable meal or drink keeps working, rather than reconsidering every tick.
        let interval = WORK_BREAK_CHECK_TICKS;
        let work_break = !crying
            && (hungry || thirsty)
            && a.activity_ticks > RETHINK_TICKS
            && tick % interval == u64::from(a.id.0) % interval
            && pausable_work(w, a)
            && (thirsty || knows_food(w, a));
        let pressed = critical && interruptible && a.activity_ticks > RETHINK_TICKS;
        // One standing about, at the hearth or strolling who sees someone dear walk in from
        // the road thinks again, and may go to greet them (OST-275, `back_in_sight`).
        let greeting = homecoming && a.activity.can_greet() && back_in_sight(w, a).is_some();
        // A fire in sight stops someone at a task, once an hour at most (#440, `Interrupt::Fire`).
        let alarmed = !idle && !w.fires.is_empty() && fire_alarm(w, a, tick);
        let may_rethink = idle || work_break || pressed || greeting || crying || alarmed;
        if !may_rethink {
            continue;
        }
        if idle && a.idle_ticks > 0 && !greeting && !crying {
            w.agents[i].idle_ticks -= 1;
            continue;
        }
        if decided >= DECISIONS_PER_TICK {
            // The first one left waiting is where the next tick begins.
            w.decide_cursor = i;
            break;
        }
        decided += 1;
        let mut r = stream(seed, &[purpose::AGENT_DECISION, a.id.0 as u64, tick]);
        let a_id = a.id;
        let old_claim = SleepingPlaces::claim_of(&a.activity);
        let stores = stores.get_or_insert_with(|| {
            w.communities
                .iter()
                .filter(|c| !c.dissolved)
                .map(|c| (c.id, crate::systems::settlement::food_days(w, c.id)))
                .collect()
        });
        let by = if crying && !pressed {
            "a cry from one of their own"
        } else if let (Some(why), false, false) =
            (opportunity(greeting, alarmed), pressed, work_break)
        {
            why.word()
        } else {
            interrupted_by(&w.agents[i], freezing)
        };
        // Only a fire in sight stopped them: they look, and the log hears of it below only if
        // they really leave the task.
        let looks_only = alarmed && !idle && !pressed && !work_break && !greeting && !crying;
        // The Why? lens (#567): the traced person's cycle is written down as it is weighed.
        let mut cycle = (w.why_target() == Some(a_id)).then(|| {
            let a = &w.agents[i];
            crate::why::Cycle {
                tick,
                mode: if idle {
                    crate::why::Mode::Deliberate
                } else {
                    crate::why::Mode::Interrupted {
                        was: a.activity.describe(),
                        by: by.to_string(),
                    }
                },
                conditions: Vec::new(),
                options: Vec::new(),
                chosen: String::new(),
                because: Vec::new(),
                put_off: Vec::new(),
                interaction: None,
            }
        });
        let need_break = work_break.then_some(BreakNeeds { hungry, thirsty });
        let mut ranking = deliberation::Ranking::default();
        let mut goal = choose(
            w,
            i,
            &mut r,
            stores,
            &mut sleeping_places,
            cycle.as_mut(),
            ChoiceContext {
                census: None,
                ranking: &mut ranking,
                heat: &mut heat,
                need_break,
                homecoming,
                alarm: alarmed,
            },
        );
        ranking.report(w);
        if need_break.is_some_and(|needs| !goal.as_ref().is_some_and(|g| needs.permits(w, g))) {
            continue;
        }
        // A fire stopped them only to weigh it: unless they flee it or go to it, they carry on.
        // scaffold: once an hour at most, and carry on unless they flee or fight it, are fixed
        // rules until a fire's score can be weighed against the task.
        if looks_only {
            w.agents[i]
                .work_cooldowns
                .insert(FIRE_ALARM_KEY, tick + TICKS_PER_HOUR);
            if !matches!(goal, Some(Goal::Respond(..)) | Some(Goal::Flee(_))) {
                continue;
            }
        }
        // Try at most three plans. An unsuccessful atomic lease leaves nothing to unwind.
        // Delay the historical and observation effects until we know the selected fallback.
        let mut prepared = None;
        let mut chosen = 0;
        // Water is already in custody. A rethink neither starts the same
        // job twice nor abandons it to try a job that cannot be leased.
        let fetching = match &w.agents[i].activity {
            Activity::Working { plan } if super::work::continues_fetch(w, i, plan.designation) => {
                Some(plan.designation)
            }
            _ => None,
        };
        let mut continuing = false;
        let mut refused = false;
        if (w.policy.intentions || fetching.is_some()) && matches!(goal, Some(Goal::Work(_))) {
            let attempts = if w.policy.intentions { 3 } else { 1 };
            for (k, ranked) in ranking.top.iter().take(attempts).enumerate() {
                let Some(ranked) = ranked else { break };
                chosen = k;
                refused = false;
                goal = Some(ranked.goal.clone());
                let Goal::Work(did) = ranked.goal else {
                    prepared = None;
                    break;
                };
                if let Some(held) = fetching {
                    if held == did {
                        continuing = true;
                        break;
                    }
                    let next = try_work(w, i, did, tick, true);
                    if !matches!(next, Activity::Working { .. }) {
                        refused = true;
                        continue;
                    }
                    intent::begin(w, i, ranked.offer);
                    prepared = Some(next);
                    break;
                }
                intent::begin(w, i, ranked.offer);
                let attempt = start_work(w, i, did, tick);
                let success = matches!(attempt, Activity::Working { .. });
                prepared = Some(attempt);
                if success {
                    break;
                }
            }
        }
        if refused {
            continuing = true;
            goal = fetching.map(Goal::Work);
        }
        if crate::debuglog::enabled() && !idle && !continuing && !work_break {
            let a = &w.agents[i];
            let reason = format!("interrupted by {by}");
            crate::debuglog::abandoned(w, a.id.0, a.activity.name(), &reason);
        }
        let selection = ranking.top[chosen].as_ref().filter(|_| !refused);
        if let Some(r) = selection {
            if !continuing && !work_break && prepared.is_none() {
                intent::begin(w, i, r.offer);
            }
        }
        if let Some(c) = cycle.as_mut() {
            if continuing {
                c.mode = crate::why::Mode::Deliberate;
            }
            let denied = &ranking.top[..chosen + usize::from(refused)];
            for (idx, opt) in c.options.iter_mut().enumerate() {
                opt.chosen = selection.is_some_and(|r| idx == r.index);
                if denied.iter().flatten().any(|x| x.index == idx) {
                    opt.rejected = Some("plan or reservation unavailable");
                }
            }
        }
        // A rethink can select food, sleep or another response instead
        // of answering. Ordinary breaks release only after a path succeeds.
        if !work_break && !matches!(goal, Some(Goal::Work(_))) {
            leave_work(w, i);
        }
        // A cry weighed is a cry answered or let go (OST-464).
        if w.agents[i].heard_cry.take().is_some() {
            if let Some(Goal::Answer(who, _)) = &goal {
                answer_cry(w, i, *who, tick);
            }
        }
        if let Some(g) = &goal {
            observe_knowing(w, i, g);
        }
        // Weigh a chosen talk's social act once at choice time (OST-832): kept on the agent
        // until that talk completes so hours of walking cannot rewrite why they set out.
        let talk_act = match &goal {
            Some(Goal::Talk(who, _)) => w
                .agents
                .iter()
                .position(|o| o.id == *who && o.alive)
                .map(|j| crate::mind::interactions::ChosenAct::weigh(w, i, j, *who)),
            _ => None,
        };
        w.agents[i].talk_act = talk_act.clone();
        if let Some(mut c) = cycle {
            if let Some(act) = &talk_act {
                c.interaction = Some(crate::why::InteractionTrace {
                    with: act.with,
                    who: crate::mind::interactions::target_name(w, act.with).to_string(),
                    interaction: act.interaction,
                    because: act.because.clone(),
                });
            }
            crate::why::explain(&mut c);
            if continuing {
                if refused {
                    c.chosen = "continue fetching water".into();
                }
                c.because.push(format!("{by}, but kept fetching water"));
            }
            if let Some(r) = selection {
                let o = r.offer;
                for (name, delta) in [
                    "ambition",
                    "unfinished intention",
                    "anticipated cost",
                    "experience",
                    "personal strategy",
                ]
                .iter()
                .zip(o.terms)
                {
                    if delta != 0.0 {
                        c.because.push(format!("{name} {delta:+.3}"));
                    }
                }
                if w.policy.anticipation && o.duration > 0 {
                    c.because.push(format!(
                        "estimated {} min, risk {:.0}%",
                        o.duration / 20,
                        o.risk * 100.0
                    ));
                }
                if let Goal::Investigate(_, reason) = r.goal {
                    if w.policy.version >= 4 {
                        c.because.push(reason.words().to_owned());
                    }
                }
                if ranking.explored && chosen == 0 {
                    c.because.push(
                        if w.policy.version >= 4 {
                            "wanted a change after repeated successes"
                        } else {
                            "tried a close alternative"
                        }
                        .to_owned(),
                    );
                }
            }
            put_off_work(w, i, &mut c);
            if let Some(t) = w.why.as_mut() {
                t.push(c);
            }
        }
        if continuing {
            if let Some(did) = fetching {
                crate::debuglog::work(
                    w,
                    i,
                    did,
                    "continued",
                    if refused {
                        "alternative unavailable"
                    } else {
                        "same order"
                    },
                );
            }
            continue;
        }
        // Make memory-driven choices visible: a strong liking or dislike that shaped the pick.
        if let Some(Goal::EatItem(iid, _)) = &goal {
            if let Some(it) = w.items.iter().find(|it| it.id == *iid) {
                let a = &w.agents[i];
                let liking = a.memories.bias(MemKind::Meal, Subject::Food(it.kind));
                // Said once a day for each food, not at every meal (it was 30% of a 30-year
                // chronicle).
                let key = 0x7000_0000 | it.kind as u32;
                let said = a.work_cooldowns.get(&key).is_some_and(|t| *t > tick);
                if !(0.6..=1.4).contains(&liking) && !said {
                    w.agents[i].work_cooldowns.insert(key, tick + TICKS_PER_DAY);
                    let a = &w.agents[i];
                    // The item's words, not its variant (#215: "went for grainsheaf").
                    let what = format!("went for {}", it.kind.label());
                    let because = if liking > 1.4 {
                        "remembering good meals of it".to_string()
                    } else {
                        "though not fond of it".to_string()
                    };
                    let pos = a.pos;
                    let id = a.id;
                    w.events.push(
                        tick,
                        Some(pos),
                        Severity::Minor,
                        EventKind::Chose {
                            agent: id,
                            what,
                            because,
                        },
                    );
                }
            }
        }
        // Seen home from the road (OST-275): thought of once, whatever they chose; and if
        // they went to greet them, that is on record.
        let mut greeted = false;
        if let Some(j) = homecoming.then(|| back_in_sight(w, &w.agents[i])).flatten() {
            let (them, name) = (w.agents[j].id, w.agents[j].name.clone());
            w.agents[i]
                .work_cooldowns
                .insert(greet_key(them), tick + TICKS_PER_DAY);
            if matches!(&goal, Some(Goal::Talk(who, _)) if *who == them) {
                greeted = true;
                let (pos, id) = (w.agents[i].pos, w.agents[i].id);
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Minor,
                    EventKind::Chose {
                        agent: id,
                        what: format!("went to greet {name}, back from the road"),
                        because: "glad to see them home".into(),
                    },
                );
            }
        }
        if let Some(Goal::Talk(who, _)) = goal.as_ref().filter(|_| !greeted) {
            let a = &w.agents[i];
            let op = a.opinion_of(*who);
            // Said once a day, not on every decision pass of the walk there (#212: a quarter
            // of a 300-day chronicle was this line, up to 32 times a day; once a friend a day
            // was still 38,000 rows in 600 days of a village of eighty).
            let key = 0x7100_0000;
            let said = a.work_cooldowns.get(&key).is_some_and(|t| *t > tick);
            if op > 0.35 && !said {
                let pos = a.pos;
                let id = a.id;
                w.agents[i].work_cooldowns.insert(key, tick + TICKS_PER_DAY);
                let name = w
                    .agents
                    .iter()
                    .find(|o| o.id == *who)
                    .map(|o| o.name.clone())
                    .unwrap_or_default();
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Minor,
                    EventKind::Chose {
                        agent: id,
                        what: format!("sought out {name}"),
                        because: "a good friend".into(),
                    },
                );
            }
        }
        if let Ok(name) = std::env::var("HF_TRACE_AGENT") {
            let a = &w.agents[i];
            if a.name == name {
                let foods = a
                    .knowledge
                    .map
                    .keys()
                    .filter(|k| matches!(k, Known::FoodPlant(_)))
                    .count();
                eprintln!("DECIDE {} tick {} hour {} pos {} hunger {:.2} rest {:.2} food_plants {} known {} prev {} -> {:?}", a.name, tick, (tick % 28800) / 1200, a.pos, a.needs.hunger, a.needs.rest, foods, a.knowledge.map.len(), a.activity.name(), goal);
            }
        }
        if let Some(Goal::Confront(raider, _)) = &goal {
            crate::threat::pursue(w, a_id, *raider);
            let pos = w.agents[i].pos;
            w.events.push(
                tick,
                Some(pos),
                Severity::Notable,
                EventKind::Chose {
                    agent: a_id,
                    what: "went after the strangers".to_string(),
                    because: confront_reason(&w.agents[i]),
                },
            );
        }
        if let Some(Goal::LightFire(at)) = &goal {
            // Lay the pieces they carry and light them: the pieces are used up and the fire
            // burns as long as they last (FROZE-3c). No pieces, no fire.
            let held: Vec<(crate::ids::ItemId, u32)> = w
                .items
                .iter()
                .filter(|it| {
                    it.kind == crate::items::ItemKind::Firewood
                        && it.place == ItemPlace::Carried(a_id)
                })
                .map(|it| (it.id, it.count))
                .collect();
            let total: u32 = held.iter().map(|h| h.1).sum();
            let laid = total.min(LAY_PIECES_MAX);
            let lit = (laid > 0)
                .then(|| crate::systems::fuel::light_campfire(w, *at, laid))
                .flatten();
            if let Some(fire) = lit {
                // Whoever lit it knows of it.
                let (kind, now) = (
                    crate::structures::StructureKind::Campfire as u16,
                    w.meta.tick,
                );
                w.agents[i]
                    .knowledge
                    .note(Known::Structure(fire), *at, now, kind);
                let mut left = laid;
                for (id, n) in held {
                    let take = n.min(left);
                    w.consume_item(id, take, "campfire fuel");
                    left -= take;
                }
                let tick_now = w.meta.tick;
                w.events.push(
                    tick_now,
                    Some(*at),
                    Severity::Notable,
                    EventKind::Chose {
                        agent: a_id,
                        what: "lit a small fire".to_string(),
                        because: "cold, with no fire or roof to go to".to_string(),
                    },
                );
            }
        }
        if let Some(Goal::Welcome(band, _)) = &goal {
            // Setting out is chosen once per errand; picking the errand up again after an
            // interruption is the same errand, not a new choice on record (W1399).
            let under_way = w
                .bands
                .iter()
                .find(|x| x.id == *band)
                .is_some_and(|b| b.envoys.contains(&a_id));
            crate::threat::send_envoy(w, a_id, *band);
            let pos = w.agents[i].pos;
            if !under_way {
                w.events.push(
                    tick,
                    Some(pos),
                    Severity::Notable,
                    EventKind::Chose {
                        agent: a_id,
                        what: "went out to the strangers' camp".to_string(),
                        because: crate::mind::beliefs::phrase(
                            crate::mind::beliefs::Topic::Strangers,
                            -1.0,
                        )
                        .to_string(),
                    },
                );
            }
        }
        let a2 = &mut w.agents[i];
        if let (Some(c), Some(Goal::Search(who, at))) = (&mut w.meta.crossing, &goal) {
            if let Some((what, because)) = c.depart(a2, *who, *at, w.meta.tick) {
                w.events.push(
                    w.meta.tick,
                    Some(a2.pos),
                    crate::events::Severity::Notable,
                    crate::events::EventKind::Chose {
                        agent: a_id,
                        what,
                        because,
                    },
                );
            }
        } else if let Some(Goal::Search(Some(who), at)) = &goal {
            let church = crate::opening::Search {
                by: a_id,
                who: *who,
                at: *at,
                started: w.meta.tick,
                tries: 0,
            };
            if !w
                .searches
                .iter()
                .any(|s| s.by == church.by && s.who == church.who)
            {
                w.searches.push(church);
            }
            let name = w
                .survivor_pool
                .iter()
                .find(|s| s.index == *who)
                .map(|s| crate::opening::slot_name(w.meta.seed, *who, s.rerolls))
                .unwrap_or_else(|| "someone".to_string());
            w.events.push(
                w.meta.tick,
                Some(a2.pos),
                crate::events::Severity::Notable,
                crate::events::EventKind::Chose {
                    agent: a_id,
                    what: format!("set out to look for {name}"),
                    because: "word came they were seen that way".to_string(),
                },
            );
        }
        let a = &mut w.agents[i];
        let gate_walk = matches!(
            goal,
            Some(Goal::Seek(_) | Goal::Revisit(_) | Goal::Investigate(..))
                | Some(Goal::Stock(_))
                | Some(Goal::Shade(_) | Goal::Warm(_))
        );
        let pause = |to, ticks_left, why| Activity::Going {
            to,
            then: Box::new(Activity::Staying { ticks_left, why }),
        };
        let next = match goal {
            Some(Goal::Search(_, at)) => pause(at, 120, Stay::Searching),
            Some(Goal::EatItem(id, at)) => Activity::Going {
                to: at,
                then: Box::new(Activity::Eating {
                    item: id,
                    ticks_left: 15 * TICKS_PER_MINUTE as u32,
                }),
            },
            Some(Goal::Drink(at, source)) => Activity::Going {
                to: at,
                then: Box::new(Activity::Drinking {
                    ticks_left: 2 * TICKS_PER_MINUTE as u32,
                    source: Some(source),
                    // A walk off for water is a walk back after it (#433); not in the
                    // evening, when the hearth is where they gather after.
                    back: (a.pos.dist(at) > 4
                        && !crate::systems::culture::HEARTH_HOURS
                            .contains(&((tick % TICKS_PER_DAY) / TICKS_PER_HOUR)))
                    .then_some(a.pos),
                }),
            },
            Some(Goal::Forage(at)) | Some(Goal::Stock(at)) => Activity::Going {
                to: at,
                then: Box::new(Activity::Foraging {
                    plant: at,
                    ticks_left: 8 * TICKS_PER_MINUTE as u32,
                }),
            },
            Some(Goal::SleepBed(id, at)) => Activity::Going {
                to: at,
                then: Box::new(Activity::Sleeping {
                    bed: Some(id),
                    until: tick + (a.traits.sleep_hours() * TICKS_PER_HOUR as f32) as u64,
                }),
            },
            Some(Goal::Watch(at)) => pause(at, 20 * TICKS_PER_MINUTE as u32, Stay::KeepingWatch),
            Some(Goal::SleepUnder(to)) => Activity::Going {
                to,
                then: Box::new(Activity::Sleeping {
                    bed: None,
                    until: tick + (a.traits.sleep_hours() * TICKS_PER_HOUR as f32) as u64,
                }),
            },
            Some(Goal::SleepHere) => Activity::Sleeping {
                bed: None,
                until: tick + (a.traits.sleep_hours() * TICKS_PER_HOUR as f32) as u64,
            },
            Some(Goal::Talk(who, at)) | Some(Goal::Tell(who, at)) => Activity::Going {
                to: at,
                then: Box::new(Activity::Talking {
                    with: who,
                    ticks_left: 6 * TICKS_PER_MINUTE as u32,
                }),
            },
            Some(Goal::Wander(to)) => Activity::Wandering { to },
            // A walk with a purpose reads as going somewhere, and they think again on arrival.
            Some(Goal::Investigate(to, crate::experience::Response::Observe))
                if w.policy.intentions =>
            {
                pause(to, 3 * TICKS_PER_MINUTE as u32, Stay::LookingAbout)
            }
            Some(
                Goal::Seek(to)
                | Goal::Revisit(to)
                | Goal::Investigate(to, _)
                | Goal::LookAtGrave(to),
            ) => pause(to, TICKS_PER_MINUTE as u32, Stay::LookingAbout),
            Some(Goal::StudyThin(to)) => {
                if !w.thin.studying.iter().any(|(x, _)| *x == a_id) {
                    w.thin.studying.push((a_id, tick));
                }
                pause(to, TICKS_PER_HOUR as u32, Stay::StudyingThin)
            }
            Some(Goal::VisitGrave(to, _)) => Activity::Going {
                to,
                then: Box::new(Activity::Mourning {
                    at: to,
                    ticks_left: TICKS_PER_HOUR as u32,
                }),
            },
            Some(Goal::Gather(to)) => pause(to, 30 * TICKS_PER_MINUTE as u32, Stay::AtHearth),
            Some(Goal::Shade(to)) => pause(to, 90 * TICKS_PER_MINUTE as u32, Stay::CoolingOff),
            // They stay where they are: the fire is laid beside them.
            Some(Goal::LightFire(_)) => pause(a.pos, TICKS_PER_HOUR as u32, Stay::Warming),
            Some(Goal::Warm(to)) => {
                // The same goal also sends a soaked or roofless person to cover.
                // Only a known hearth or campfire at the end of this walk warrants the fire label.
                let fire = w.structures.iter().any(|s| {
                    matches!(s.kind, StructureKind::Hearth | StructureKind::Campfire)
                        && s.progress >= 1.0
                        && warming_sides(s.pos).contains(&to)
                        && a.knowledge.get(Known::Structure(s.id)).is_some()
                });
                pause(
                    to,
                    TICKS_PER_HOUR as u32,
                    if fire {
                        Stay::Warming
                    } else {
                        Stay::TakingCover
                    },
                )
            }
            Some(Goal::Work(did)) => {
                let attempt = prepared.unwrap_or_else(|| start_work(w, i, did, tick));
                // Both the ranked fallback and the direct planner can fail to lease
                // the order. Only a committed plan earns the daily choice line.
                if matches!(&attempt, Activity::Working { plan } if plan.designation == did) {
                    explain_ice_choice(w, i, did, stores);
                }

                attempt
            }
            Some(Goal::Respond(p, t)) => {
                let kind = match t {
                    crate::mind::Technique::CarryWater => crate::work::DesignationKind::Douse,
                    _ => crate::work::DesignationKind::BeatOut,
                };
                let mut d = crate::systems::settlement::make(w, kind, p, 9);
                d.owner = Some(a_id);
                d.community = w.agents[i].community;
                let did = d.id;
                w.designations.push(d);
                // OST-474: the response is a real attempt against the fire they saw.
                crate::systems::hazards::record_fire_response(
                    w,
                    i,
                    crate::mind::ReactionKind::Other,
                    p,
                );
                let because = {
                    let ag = &w.agents[i];
                    let b = ag.beliefs.get(crate::mind::beliefs::Topic::Fire);
                    match (ag.techniques.knows(t), b) {
                        (false, _) => "nobody else was doing anything".to_string(),
                        (true, Some(b)) if b.stance < 0.0 => format!(
                            "they knew how, and believe {}",
                            crate::mind::beliefs::phrase(b.topic, b.stance)
                        ),
                        _ => "they knew how".to_string(),
                    }
                };
                // Said once per fire, not each time they go back to it.
                let key = 0x7F1E_0000u32;
                let said = w.agents[i]
                    .work_cooldowns
                    .get(&key)
                    .is_some_and(|t| *t > tick);
                if !said {
                    let at = w.agents[i].pos;
                    w.events.push(
                        tick,
                        Some(at),
                        crate::events::Severity::Notable,
                        crate::events::EventKind::Chose {
                            agent: a_id,
                            what: format!("went to fight the fire by {}", t.name()),
                            because,
                        },
                    );
                }
                w.agents[i]
                    .work_cooldowns
                    .insert(key, tick + 2 * TICKS_PER_HOUR);
                start_work(w, i, did, tick)
            }
            Some(Goal::Avenge(beast, at)) => {
                let mut d = crate::systems::settlement::make(
                    w,
                    crate::work::DesignationKind::Hunt(beast),
                    at,
                    9,
                );
                d.requirements = vec![];
                d.owner = Some(a_id);
                d.community = w.agents[i].community;
                let did = d.id;
                w.designations.push(d);
                let (bname, hurt) = (
                    w.agents
                        .iter()
                        .find(|x| x.id == beast)
                        .map(|x| x.name.clone())
                        .unwrap_or_default(),
                    crate::creatures::wounds_by(w, beast),
                );
                let here = w.agents[i].pos;
                w.events.push(
                    tick,
                    Some(here),
                    Severity::Notable,
                    EventKind::Chose {
                        agent: a_id,
                        what: format!("went after {bname}"),
                        because: format!("it has hurt {hurt} people"),
                    },
                );
                start_work(w, i, did, tick)
            }
            Some(Goal::Study(item, at)) => {
                let mut d = crate::systems::settlement::make(
                    w,
                    crate::work::DesignationKind::Study(item),
                    at,
                    5,
                );
                d.owner = Some(a_id);
                d.community = w.agents[i].community;
                let did = d.id;
                w.designations.push(d);
                start_work(w, i, did, tick)
            }
            Some(Goal::Chore(chore, at)) => {
                if let ChoreKind::Discard(id, to) = chore {
                    super::midden::begin(w, i, id, at, to)
                } else if let ChoreKind::Bring(id, marker) = chore {
                    super::bring::begin(w, i, id, marker, at).unwrap_or_else(|cause| {
                        intent::failed(w, i, cause);
                        Activity::Idle
                    })
                } else {
                    let (kind, key) = match chore {
                        ChoreKind::Discard(..) | ChoreKind::Bring(..) => unreachable!(),
                        ChoreKind::Mend(sid) => {
                            (crate::work::DesignationKind::Mend(sid), mend_key(sid))
                        }
                        ChoreKind::MendTool(id, bench) => {
                            (DesignationKind::MendTool(id), mend_key(bench))
                        }
                        ChoreKind::Sweep(heart) => (
                            crate::work::DesignationKind::Sweep(heart),
                            no_way_key(heart),
                        ),
                    };
                    let mut d = crate::systems::settlement::make(w, kind, at, 5);
                    d.owner = Some(a_id);
                    d.community = w.agents[i].community;
                    let did = d.id;
                    w.designations.push(d);
                    let next = start_work(w, i, did, tick);
                    if !matches!(next, Activity::Working { .. }) {
                        // No plank to hand or no way to it: not this one again for a while.
                        w.agents[i]
                            .work_cooldowns
                            .insert(key, tick + 2 * TICKS_PER_HOUR);
                    }
                    next
                }
            }
            Some(Goal::Tend(pid, ppos)) => {
                let mut d = crate::systems::settlement::make(
                    w,
                    crate::work::DesignationKind::Tend(pid),
                    ppos,
                    8,
                );
                d.owner = Some(a_id);
                d.community = w.agents[i].community;
                let did = d.id;
                w.designations.push(d);
                start_work(w, i, did, tick)
            }
            Some(Goal::GiveFood(who, item, at)) => Activity::Going {
                to: at,
                then: Box::new(Activity::Giving {
                    to: who,
                    item,
                    tries: 0,
                }),
            },
            Some(Goal::Fetch(item, at)) => Activity::Going {
                to: at,
                then: Box::new(Activity::Fetching { item }),
            },
            Some(Goal::Flee(to)) => {
                // OST-474: fleeing a fire they saw is a real attempt against it.
                crate::systems::hazards::record_fire_response(
                    w,
                    i,
                    crate::mind::ReactionKind::Flee,
                    to,
                );
                pause(to, 120, Stay::Sheltering)
            }
            // To where the cry came from, and a look about there (OST-464): seeing them hurt,
            // the next choice is to tend them.
            Some(Goal::Answer(_, to)) => pause(to, 2 * TICKS_PER_MINUTE as u32, Stay::LookingAbout),
            Some(Goal::Confront(_, to)) => pause(to, 40, Stay::Confronting),
            Some(Goal::Welcome(_, to)) => pause(to, 200, Stay::Parleying),
            Some(Goal::Loiter) | None => Activity::Loitering {
                ticks_left: r.gen_range(3..12) * TICKS_PER_MINUTE as u32,
            },
        };
        if work_break {
            commit_work_break(w, i, next, by);
            if !matches!(w.agents[i].activity, Activity::Working { .. }) {
                if let Some(r) = selection {
                    intent::begin(w, i, r.offer);
                    intent::committed(w, i);
                }
            }
        } else {
            let queued = walks.len();
            commit_later(
                w,
                i,
                next,
                (
                    gate_walk,
                    matches!(&goal, Some(Goal::Warm(t)) if by_a_fire(w, *t)),
                ),
                &mut walks,
            );
            if walks.len() == queued && selection.is_some() {
                intent::committed(w, i);
            }
        }
        if let Some(places) = sleeping_places.as_mut() {
            let new_claim = SleepingPlaces::claim_of(&w.agents[i].activity);
            places.replace_claim(a_id, old_claim, new_claim);
        }
    }
    finish_walks(w, walks);
}

struct ChoiceContext<'a> {
    census: Option<&'a mut Vec<crate::work::DesignationId>>,
    heat: &'a mut super::hazards::Heat,
    ranking: &'a mut deliberation::Ranking,
    need_break: Option<BreakNeeds>,
    homecoming: bool,
    /// A fire in sight has stopped them (`Interrupt::Fire`): a task they own no longer shuts
    /// them out of answering it (#440).
    alarm: bool,
}

#[derive(Clone, Copy)]
struct BreakNeeds {
    hungry: bool,
    thirsty: bool,
}

impl BreakNeeds {
    fn permits(self, w: &World, goal: &Goal) -> bool {
        // scaffold: forces during a work break only EatItem/Forage/Drink may be weighed (Forage only if plant alive && fruit>0.3); every other goal class is filtered before scoring.
        match *goal {
            Goal::EatItem(..) => self.hungry,
            // A remembered bush can already be picked bare. Do not leave a job to
            // try it. This still scores only plants the worker actually knows about.
            Goal::Forage(at) => {
                self.hungry
                    && w.plants
                        .iter()
                        .any(|p| p.pos == at && p.alive && p.fruit > 0.3)
            }
            Goal::Drink(..) => self.thirsty,
            _ => false,
        }
    }
}

fn pausable_work(w: &World, a: &crate::agents::Agent) -> bool {
    let Activity::Working { plan } = &a.activity else {
        return false;
    };
    // Pause at the work itself, not while fetching or delivering materials. Keep urgent
    // aid, fire fighting, hunts and fey work on their existing interruption rules.
    matches!(plan.current(), Some(Step::Work { .. }))
        && !crate::systems::moods::is_fey_work(w, plan.designation)
        && w.designations.iter().any(|d| {
            d.id == plan.designation
                && !d.done
                && !matches!(
                    d.kind,
                    DesignationKind::Douse
                        | DesignationKind::BeatOut
                        | DesignationKind::Tend(_)
                        | DesignationKind::TakeLimb(_)
                        | DesignationKind::Unbind(_)
                        | DesignationKind::Hunt(_)
                )
        })
}

fn commit_work_break(w: &mut World, i: usize, next: Activity, by: &str) {
    let Activity::Going { to, .. } = &next else {
        return;
    };
    // Navigation reachability is only a coarse gate. Keep the work and its leases if
    // there is no actual route to the need. A successful break leaves work_left and
    // the delivered inputs on the designation for the next worker.
    if *to != w.agents[i].pos && !w.path_agent_to(i, *to) {
        return;
    }
    // Log the break only after a viable alternative actually displaced work.
    if let Activity::Working { plan } = &w.agents[i].activity {
        crate::debuglog::work(w, i, plan.designation, "interrupted", "needs break");
        if crate::debuglog::enabled() {
            let a = &w.agents[i];
            crate::debuglog::abandoned(
                w,
                a.id.0,
                a.activity.name(),
                &format!("interrupted by {by}"),
            );
        }
    }
    super::work::interrupt_cargo(w, i);
    let a = &mut w.agents[i];
    if *to == a.pos {
        a.path.clear();
    }
    w.reservations.release_all(a.id);
    a.activity = next;
    a.path_blocked = false;
    a.activity_ticks = 0;
    a.switches += 1;
}

/// Why someone thinks again about what they are doing when nothing in their body forces it (OST-272,
/// #440): something in sight that outranks the task. Not saved: it is read each tick from what the
/// person can perceive. The plumbing only: `opportunity` returns `Arrival` (the greeting of OST-275)
/// and nothing else yet; each further trigger is its own slice (Fire, Fight, Threat, Better).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interrupt {
    Fire,
    Fight,
    Threat,
    Arrival,
    Better,
}

impl Interrupt {
    /// The words the Why? lens and the debug log use for "interrupted by ...".
    pub fn word(self) -> &'static str {
        match self {
            Self::Fire => "a fire in sight",
            Self::Fight => "a fight in sight",
            Self::Threat => "a raider in sight",
            Self::Arrival => "someone dear home from the road",
            Self::Better => "something better to do",
        }
    }
}

/// An interrupted person keeps what they were doing unless the best new goal scores at least this
/// many times what the current one would score now, so nobody thrashes between two near ties.
pub const INTERRUPT_HYSTERESIS: f32 = 1.5;

/// Whether the current goal stands against `best` after an interrupt (`current` is what it would
/// score now). A goal worth nothing never holds.
pub fn keeps_goal(current: f32, best: f32) -> bool {
    current > 0.0 && best < INTERRUPT_HYSTERESIS * current
}

/// The opportunity that lets someone thinks again this tick, if any. `greeting` is the OST-275
/// homecoming test already made by `step`.
pub fn opportunity(greeting: bool, fire: bool) -> Option<Interrupt> {
    if fire {
        Some(Interrupt::Fire)
    } else {
        greeting.then_some(Interrupt::Arrival)
    }
}

/// The work-cooldown slot that spaces a person's fire alarms (once an hour at most).
const FIRE_ALARM_KEY: u32 = 0x7F1F_0000;

/// Whether a live fire in sight within 18 tiles (`hazards::can_locate_flame`) should stop `a` now:
/// awake, not at a meal or a drink, and not already stopped by a fire in the last hour. The cooldown
/// is the person's own `work_cooldowns` (saved already), so no new state.
fn fire_alarm(w: &World, a: &crate::agents::Agent, tick: u64) -> bool {
    // A second alarm for the same flame would replace a flight still
    // being judged against its destination. Other flames can still warn.
    let answering = if let Activity::Going { to, .. } = &a.activity {
        a.problems.pending_any().and_then(|(id, attempt)| {
            let problem = a.problems.get(id)?;
            (problem.kind == crate::mind::ProblemKind::Fire
                && attempt.reaction == crate::mind::ReactionKind::Flee
                && attempt.target == Some(*to))
            .then_some(problem.pos)
        })
    } else {
        None
    };
    !matches!(
        a.activity,
        Activity::Eating { .. } | Activity::Drinking { .. }
    ) && !at_urgent_work(w, a)
        && a.work_cooldowns
            .get(&FIRE_ALARM_KEY)
            .is_none_or(|until| *until <= tick)
        && w.fires
            .iter()
            .any(|f| Some(f.pos) != answering && super::hazards::can_locate_flame(w, a, f.pos))
}

/// What cut into an activity for a rethink (#567): the same tests as `critical` in `step`.
fn interrupted_by(a: &crate::agents::Agent, freezing: bool) -> &'static str {
    if a.needs.hunger < 0.08 {
        "starving"
    } else if a.needs.thirst < 0.15 {
        "parched"
    } else if a.needs.rest < 0.05 {
        "exhausted"
    } else if a.needs.warmth < 0.25 && a.activity.is_asleep() {
        "cold in their sleep"
    } else if freezing {
        "freezing"
    } else {
        "a pressing need"
    }
}

/// Work this person gave up on for now and walks that found no way (#567), from their own
/// `work_cooldowns`: what they mean to come back to, and when.
fn put_off_work(w: &World, i: usize, c: &mut crate::why::Cycle) {
    let a = &w.agents[i];
    let now = w.meta.tick;
    for (&key, &until) in &a.work_cooldowns {
        if until <= now {
            continue;
        }
        let left = until - now;
        let when = format!(
            "{}h {:02}m from now",
            left / TICKS_PER_HOUR,
            (left % TICKS_PER_HOUR) / TICKS_PER_MINUTE
        );
        if key >> 28 == 0xB {
            let (x, y, z) = ((key >> 17) & 0x7FF, (key >> 6) & 0x7FF, key & 0x3F);
            c.put_off.push(format!(
                "found no way to ({x},{y},{z}); not trying it again for {when}"
            ));
        } else if key >> 28 == 0xD {
            let (x, y, z) = ((key >> 17) & 0x7FF, (key >> 6) & 0x7FF, key & 0x3F);
            c.put_off.push(format!(
                "found no drink standing at ({x},{y},{z}); not going there for water for {when}"
            ));
        } else if key < 0x1000_0000 {
            if let Some(d) = w.designations.iter().find(|d| d.id.0 == key && !d.done) {
                c.put_off.push(format!(
                    "gave up on {} for now; back to it {when}",
                    d.label()
                ));
            }
        }
    }
}

/// Throttle key for setting out to fish despite a fear of ice (OST-351), once a day per person. In
/// the 0x7 block of said-once keys (0x7000_0000 to 0x7400_0000, 0x7F1E_0000), clear of the
/// designation ids below 0x1000_0000 and the tile keys under 0xB and 0xD.
const AFRAID_KEY: u32 = 0x7C1E_0000;

fn explain_ice_choice(
    w: &mut World,
    i: usize,
    did: crate::work::DesignationId,
    stores: &[(crate::ids::CommunityId, f32)],
) {
    let tick = w.meta.tick;
    let a = &w.agents[i];
    let days = a
        .community
        .and_then(|c| stores.iter().find(|s| s.0 == c))
        .map(|s| s.1);
    if a.fears.strength(crate::mind::fears::FearOf::Ice) > 0.0
        && crate::fears::starving(a, days)
        && a.work_cooldowns.get(&AFRAID_KEY).is_none_or(|t| *t <= tick)
        && crate::fears::ice_fishing(w, did)
    {
        let (pos, id) = (a.pos, a.id);
        w.agents[i]
            .work_cooldowns
            .insert(AFRAID_KEY, tick + TICKS_PER_DAY);
        w.events.push(
            tick,
            Some(pos),
            Severity::Minor,
            EventKind::Chose {
                agent: id,
                what: "set out to fish on the ice".into(),
                because: "though afraid of it, with nothing else to eat".into(),
            },
        );
    }
}

/// How long a walk that found no way is not chosen again (#553, FIXLOG 2026-11-01): an hour.
pub const NO_WAY_TICKS: u64 = TICKS_PER_HOUR;

/// The `work_cooldowns` key for "no way to this tile lately" (#553): the tile packed below
/// the high bits used by the other keys (0xB marks it).
pub fn no_way_key(p: TilePos) -> u32 {
    0xB000_0000 | ((p.x as u32 & 0x7FF) << 17) | ((p.y as u32 & 0x7FF) << 6) | (p.z as u32 & 0x3F)
}

/// A walk committed to in this tick's decisions, its path not yet searched.
struct Walk {
    agent: usize,
    from: TilePos,
    to: TilePos,
    /// A walk the #415 gate ordered: not made across wet ground (`wet`).
    gate: bool,
    /// A walk to get warm: it is not barred by flood ground on the way, only by water over a
    /// head (W691-S3: the flood is weighed in wanting to go, `flood_reluctance`).
    warm: bool,
}

/// `commit`, with the path search left to `finish_walks` (#428, 2026-10-27): the activity is
/// taken up at once, as `commit` does, and the walk is queued in decision order. A path
/// depends only on the grid and the two ends, and nothing in the decision loop changes the
/// grid or where anyone stands, so the searches can run together, across threads, after it.
/// The one difference from `commit`: one who cannot find the way is seen by those deciding
/// after them in the same tick as setting off, until `finish_walks` sets them loitering.
fn commit_later(
    w: &mut World,
    i: usize,
    next: Activity,
    (gate, warm): (bool, bool),
    walks: &mut Vec<Walk>,
) {
    let target = match &next {
        Activity::Going { to, .. } | Activity::Wandering { to } => Some(*to),
        _ => None,
    };
    let from = w.agents[i].pos;
    match target {
        Some(to) if to != from => {
            walks.push(Walk {
                agent: i,
                from,
                to,
                gate,
                warm,
            });
            let a = &mut w.agents[i];
            a.activity = next;
            a.activity_ticks = 0;
            a.switches += 1;
        }
        _ => commit(w, i, next),
    }
}

/// Search the queued walks' paths in parallel and apply them in the order they were queued:
/// a path found is followed; a walk with no way through becomes loitering, as in `commit`.
fn finish_walks(w: &mut World, walks: Vec<Walk>) {
    if walks.is_empty() {
        return;
    }
    w.ensure_nav();
    let requests: Vec<(TilePos, TilePos)> = walks.iter().map(|k| (k.from, k.to)).collect();
    let found = crate::par::paths(w, &requests);
    for (walk, path) in walks.into_iter().zip(found) {
        // Safety before everything the gate orders (#415, FIXLOG 2026-10-28): a walk back to
        // camp, under a roof or out to gather for the store is not made across water or flooding
        // ground; they stay where they are instead (seed 1: walking back to camp, eight drowned
        // crossing a spate between them and it).
        let was_found = path.is_some();
        let path = path.filter(|p| {
            !(walk.gate
                && p.iter().any(|t| {
                    if walk.warm {
                        crate::systems::hazards::under_water(w, *t)
                    } else {
                        wet(w, *t)
                    }
                }))
        });
        if crate::debuglog::enabled() {
            let outcome = if path.is_some() {
                "found"
            } else if was_found {
                "wet_route_rejected"
            } else {
                "no_path"
            };
            crate::debuglog::path_attempt(
                w,
                w.agents[walk.agent].id.0,
                walk.from,
                walk.to,
                outcome,
            );
        }
        let a = &mut w.agents[walk.agent];
        match path {
            Some(p) => {
                a.path = p;
                a.path_blocked = false;
                intent::committed(w, walk.agent);
            }
            None => {
                if crate::debuglog::enabled() {
                    // The record says which failure it was: no way exists, or a way was
                    // found and the gate vetoed it for wet ground (`wet_route_rejected`,
                    // the flight recorder's word for the same event).
                    crate::debuglog::abandoned(
                        w,
                        w.agents[walk.agent].id.0,
                        w.agents[walk.agent].activity.name(),
                        if was_found {
                            "wet_route_rejected"
                        } else {
                            "no path"
                        },
                    );
                }
                crate::experience::blocked(w, walk.agent, walk.to);
                intent::failed(w, walk.agent, Outcome::Blocked);
                let a = &mut w.agents[walk.agent];
                a.activity = blocked_walk();
                // No way there now (the water over their head between, #553): not the same
                // walk again at the next thought, but after a while, as a normal person waits
                // for the water to go down or goes elsewhere. See `NO_WAY_TICKS`.
                let until = w.meta.tick + NO_WAY_TICKS;
                w.agents[walk.agent]
                    .work_cooldowns
                    .insert(no_way_key(walk.to), until);
            }
        }
    }
}

/// Back to camp is to its edge on the side they come from, `r` tiles out from its heart, not to
/// the hearthstone (#415): a walk back while unsecured is not an evening at the hearth.
fn edge_of_camp(w: &World, home: TilePos, me: TilePos, r: i32) -> TilePos {
    let d = me.dist(home).max(1);
    let k = r.min(d);
    let p = w.grid.surface(
        home.x + (me.x - home.x) * k / d,
        home.y + (me.y - home.y) * k / d,
    );
    if w.grid.walkable(p) {
        p
    } else {
        home
    }
}

/// Water on the way that is not safe ground (#415): a tile under water, or in a rising flood's
/// way (hazards.rs `in_floods_way`, #418). A walk the gate orders does not cross it; a shallow
/// stream in its banks it may (seed 4: refusing those left four out in the cold, re-choosing a
/// walk to the hearth and refused each time, until they froze).
pub fn wet(w: &World, p: TilePos) -> bool {
    crate::systems::hazards::under_water(w, p) || crate::systems::hazards::in_floods_way(w, p)
}

/// What the danger of flood water by a fire does to wanting to go there (W691-S3): a weighed
/// reluctance, not a bar. It grows with how dangerous the water is and shrinks as their own
/// warmth runs out (`hazards::flood_dread`): a comfortable person stays off flood ground, one
/// near freezing weighs the water against dying of cold and goes. 1 when no flood is near.
fn flood_reluctance(w: &World, a: &crate::agents::Agent, g: &Goal) -> f32 {
    let Goal::Warm(t) = g else { return 1.0 };
    1.0 / (1.0 + crate::systems::hazards::flood_dread(w, a, *t))
}

/// Whether the flood bars `g`, a place to get warm at `t`. A fire is weighed against the cold by
/// the same rule that decides whether they would stay by it (`hazards::flood_outweighs_cold`), so
/// nobody sets out for one they would run from. A roof without a fire is barred as ever.
fn flood_bars(w: &World, a: &crate::agents::Agent, g: &Goal, t: TilePos) -> bool {
    use crate::systems::hazards;
    if matches!(g, Goal::Warm(_)) && by_a_fire(w, t) {
        hazards::flood_outweighs_cold(w, a, t)
    } else {
        hazards::in_floods_way(w, t)
    }
}

/// Keep the walk veto the same when choosing among possible destinations
/// for one chore and when weighing that chore against other goals.
fn destination_veto(
    w: &World,
    a: &crate::agents::Agent,
    goal: &Goal,
    target: TilePos,
) -> Option<&'static str> {
    if a.pos != target && !w.nav.as_ref().is_some_and(|nav| nav.reach(a.pos, target)) {
        Some("no way there they know of")
    } else if flood_bars(w, a, goal, target) {
        Some("in the flood's way")
    } else if a
        .work_cooldowns
        .get(&no_way_key(target))
        .is_some_and(|until| *until > w.meta.tick)
    {
        Some("found no way there lately")
    } else {
        None
    }
}

pub(super) fn delivery_veto(
    w: &World,
    a: &crate::agents::Agent,
    lot: crate::ids::ItemId,
    marker: StructureId,
    target: TilePos,
) -> bool {
    let goal = Goal::Chore(ChoreKind::Bring(lot, marker), target);
    destination_veto(w, a, &goal, target).is_some()
}

/// Whether someone standing at `p` is beside a hearth or a campfire that gives heat now.
pub(super) fn by_a_fire(w: &World, p: TilePos) -> bool {
    warming_sides(p).into_iter().any(|q| {
        w.structures
            .iter()
            .any(|s| s.pos == q && s.gives_heat(&w.grid))
    })
}

/// Who `a` can count on at the flood water by `p` (W691-S6): a second person turns "if I slip I
/// am gone" into "someone can grab me". It takes somebody grown, awake and fit whom `a` can see, and who
/// will be there: by the fire already, or walking to it too. A friend who stays at camp is no help
/// at the water, so nobody sets out on the strength of company they are about to leave behind. Each
/// counts by how well `a` thinks of them (nobody disliked counts). 0 when alone.
// scaffold: the six tiles by the fire and the cap of two people are feel choices, for the
// maintainer.
pub(crate) fn company_by(w: &World, a: &crate::agents::Agent, p: TilePos) -> f32 {
    let now = w.meta.tick;
    let sight = crate::systems::perceive::sight_radius(w, a, now);
    let will_be_there = |o: &crate::agents::Agent| {
        let there = |q: TilePos, reach: i32| q.z == p.z && q.dist(p) <= reach;
        there(o.pos, 6) || matches!(&o.activity, Activity::Going { to, .. } if there(*to, 2))
    };
    w.agents
        .iter()
        .filter(|o| o.alive && o.id != a.id && !o.activity.is_asleep())
        .filter(|o| o.species == crate::agents::Species::Person && !o.is_child(now))
        .filter(|o| !o.body.needs_care())
        .filter(|o| o.pos.z == a.pos.z && o.pos.dist(a.pos) <= sight && will_be_there(o))
        .map(|o| (o, a.opinion_of(o.id).clamp(0.0, 1.0)))
        .filter(|(o, liked)| {
            *liked > 0.0 && crate::mind::perception::line_of_sight(&w.grid, a.pos, o.pos)
        })
        .map(|(_, liked)| liked)
        .sum::<f32>()
        .min(2.0)
}

/// Ground the #415 gate never sends anyone onto: water, a tile under water, or, while any of
/// the valley's waters is in spate, ground a flood has covered before (the high-water line).
pub fn unsafe_ground(w: &World, p: TilePos) -> bool {
    w.grid.get(p).is_water()
        || wet(w, p)
        || (w.waters.bodies.iter().any(|b| b.high) && w.waters.flooded_once(p.x, p.y))
}

// Sample bearings once per person and neighbourhood. Only distance,
// energy and personal visits affect their relative appeal. No tick-based
// reroll, and no inspection of unexplored resources.
fn scout(w: &World, i: usize, center: TilePos, radius: i32) -> Option<(TilePos, f32)> {
    let a = &w.agents[i];
    let nav = w.nav.as_ref()?;
    let me = a.pos;
    let d = a.current_dispositions().unwrap_or_default();
    let stamina = a.needs.rest.min(a.needs.thirst).clamp(0., 1.);
    let reach = radius as f32 * (0.35 + 0.4 * stamina + 0.25 * d.curiosity);
    let mut bearings = stream(
        w.meta.seed,
        &[
            purpose::DELIBERATION,
            u64::from(a.id.0),
            center.x as u64,
            center.y as u64,
            me.z as u64,
        ],
    );
    let mut best = None;
    for _ in 0..18 {
        let p = TilePos::new(
            center.x + bearings.gen_range(-radius..=radius),
            center.y + bearings.gen_range(-radius..=radius),
            me.z,
        );
        let dist = me.dist(p);
        if dist < 3
            || !w.grid.in_bounds(p)
            || !w.grid.walkable(p)
            || !nav.reach(me, p)
            || unsafe_ground(w, p)
            || crate::experience::avoiding(w, a, p)
            || w.fires.iter().any(|f| f.pos.dist(p) <= 1)
        {
            continue;
        }
        let fresh = a.experience.freshness(p, w.meta.tick);
        let fit = (1. - (dist as f32 - reach).abs() / radius as f32).max(0.);
        let score = 0.45 + 0.35 * fresh + 0.20 * fit;
        if best.is_none_or(|(_, s)| score > s) {
            best = Some((p, score));
        }
    }
    best
}

fn confront_reason(a: &crate::agents::Agent) -> String {
    use crate::mind::beliefs::{phrase, Topic};
    let v = a.beliefs.lean(Topic::Violence);
    let s = a.beliefs.lean(Topic::Strangers);
    if v > s.abs() {
        phrase(Topic::Violence, 1.0).to_string()
    } else if s > 0.0 {
        phrase(Topic::Strangers, 1.0).to_string()
    } else {
        "the stores are ours".to_string()
    }
}

/// One of a band (threat.rs): they keep to their camp, eat what they carry when they must, and
/// sleep there. Raiding and leaving are given to them by the band, not chosen here.
fn choose_band(w: &World, i: usize, r: &mut rand_chacha::ChaCha8Rng) -> Option<Goal> {
    let a = &w.agents[i];
    let me = a.pos;
    // An envoy with a demand is walked by tribute.rs, not chosen for here.
    if a.band == Some(crate::tribute::HERALD) {
        return Some(Goal::Loiter);
    }
    let band = crate::threat::band_of(w, a.id)?;
    let camp = band.camp;
    let camped = matches!(band.state, crate::threat::BandState::Camped(_));
    let needs_rest = a.needs.rest < 0.3;
    // Out after food: the band sends them on again at its next step.
    if band.raiders.iter().any(|x| x.0 == a.id) {
        return Some(Goal::Loiter);
    }
    // Thirsty: the nearest water they can walk to (#433), as anyone on the road drinks —
    // chosen by what they know of it (#453 part 4, FIXLOG 2026-10-30): salt never, foul only
    // when parched past desperation.
    if a.needs.thirst < 0.45 {
        let desperate = 1.0 - a.needs.thirst > 0.7;
        if let Some(s) = crate::water::nearest_knowing(w, i, me, 60, &a.knowledge, desperate) {
            return Some(Goal::Drink(s.stand, s.drink_from));
        }
        // Nothing in 60 tiles (#1949): head for water they remember, however far and not
        // salt, else go looking further afield. Nothing unseen is revealed to them.
        if let Some(nav) = w.nav.as_ref() {
            // A walk refused lately (deep water between, #553) is not set out on again at every
            // thought, which left a member standing at camp until they died.
            let refused = |p: TilePos| {
                a.work_cooldowns
                    .get(&no_way_key(p))
                    .is_some_and(|t| *t > w.meta.tick)
            };
            let remembered = a
                .knowledge
                .iter_kind(|k| matches!(k, Known::Water(_)))
                .filter(|(_, b)| b.tag != crate::floods::TAG_WATER_SALT)
                .map(|(_, b)| b.pos)
                // Not water they have just found dry: a stand they failed to drink at lately,
                // or one in plain sight now that is dry or frozen. They go on searching.
                .filter(|p| {
                    let lately_dry = (-1..=1).any(|dx| {
                        (-1..=1).any(|dy| {
                            a.work_cooldowns
                                .get(&crate::water::dry_key(p.offset(dx, dy, 0)))
                                .is_some_and(|t| *t > w.meta.tick)
                        })
                    });
                    let seen_dry = p.dist(me) <= 8
                        && crate::mind::perception::can_see(&w.grid, me, *p)
                        && !crate::water::fresh(w, *p);
                    !lately_dry && !seen_dry
                })
                // The memory names the water itself; they go to its bank, since no walk is made
                // into water over their head.
                .filter_map(|p| {
                    if w.grid.get(p).is_water() {
                        crate::water::bank_of(w, p)
                    } else {
                        Some(p)
                    }
                })
                .filter(|p| nav.reach(me, *p) && !refused(*p))
                .min_by_key(|p| p.dist(me));
            if let Some(p) = remembered {
                return Some(Goal::Seek(p));
            }
            // scaffold: the 0.3 thirst bar and the six random draws up to 40 tiles out are fixed. The
            // member's own weighing (thirst against loyalty and fear of leaving) and the band's
            // weighing of a move replace them (#1949, ruling W484).
            if a.needs.thirst < 0.3 {
                for _ in 0..6 {
                    let to = w.grid.surface(
                        (me.x + r.gen_range(-40..=40)).clamp(1, w.grid.width - 2),
                        (me.y + r.gen_range(-40..=40)).clamp(1, w.grid.height - 2),
                    );
                    if w.grid.walkable(to) && nav.reach(me, to) && !refused(to) {
                        return Some(Goal::Seek(to));
                    }
                }
            }
        }
    }
    // Hungry with food in hand: eat it. (Foraging again while carrying food piled up stacks a
    // carnivore could not live on: a Skarri band member carried 1,300 of berries, the C43 soak.)
    let carried = w
        .items
        .iter()
        .find(|it| it.kind.is_food() && it.place == ItemPlace::Carried(a.id));
    if 1.0 - a.needs.hunger > 0.55 {
        if let Some(it) = carried {
            return Some(Goal::EatItem(it.id, me));
        }
    }
    // Hungry and nothing in hand: forage what they have seen growing near the camp.
    if 1.0 - a.needs.hunger > 0.55 {
        let nav = w.nav.as_ref()?;
        // A starving leaver is already walking out, not living off the camp. Let them reach
        // a plant they know even when it lies beyond the band's usual forage limit.
        let leaving_hungry = a.leaving && a.community.is_none() && a.needs.hunger < 0.08;
        if let Some(p) = crate::plants::food_memories(a)
            .filter_map(|(k, _)| match k {
                Known::FoodPlant(p) => Some(*p),
                _ => None,
            })
            .filter(|p| (leaving_hungry || p.dist(camp) <= 25) && nav.reach(me, *p))
            .min_by_key(|p| p.dist(me))
        {
            return Some(Goal::Forage(p));
        }
        // Look for unknown food only while rested enough. Repeated searches otherwise keep
        // a depleted member from reaching the existing camp-return and sleep choices (#868).
        if camped && !needs_rest {
            for _ in 0..4 {
                let to = w.grid.surface(
                    (camp.x + r.gen_range(-12..=12)).clamp(1, w.grid.width - 2),
                    (camp.y + r.gen_range(-12..=12)).clamp(1, w.grid.height - 2),
                );
                if w.grid.walkable(to) && nav.reach(me, to) {
                    return Some(Goal::Seek(to));
                }
            }
        }
    }
    if !camped {
        return Some(Goal::Loiter);
    }
    if me.dist(camp) > 5 {
        return Some(Goal::Wander(camp));
    }
    if a.rest_time_at(w.meta.tick) || needs_rest {
        return Some(Goal::SleepHere);
    }
    if crate::check::check(
        w,
        "decide.choose_band",
        None,
        &mut *r,
        crate::check::Mode::Bool(0.4),
    )
    .passed
    {
        let to = w.grid.surface(
            (camp.x + r.gen_range(-4..=4)).clamp(1, w.grid.width - 2),
            (camp.y + r.gen_range(-4..=4)).clamp(1, w.grid.height - 2),
        );
        if w.grid.walkable(to) {
            return Some(Goal::Wander(to));
        }
    }
    Some(Goal::Loiter)
}

/// Strangers camped near the settlement: someone may go after a raider, or go out to tell them
/// they may eat. What they hold about strangers, force and sharing in hunger weights it; nobody
/// is sent.
fn consider_bands(w: &World, i: usize, consider: &mut impl FnMut(f32, Goal)) {
    use crate::mind::beliefs::Topic;
    let a = &w.agents[i];
    let me = a.pos;
    let old_enough = if a.people == crate::species::SpeciesId::HUMAN {
        a.age_years(w.meta.tick) >= 14
    } else {
        !a.is_child(w.meta.tick)
    };
    if a.community.is_none() || !old_enough || a.body.needs_care() {
        return;
    }
    for b in w.bands.iter().filter(|b| b.sighted) {
        let crate::threat::BandState::Camped(_) = b.state else {
            continue;
        };
        let rested = a
            .work_cooldowns
            .get(&crate::threat::confront_key(b.id))
            .map(|t| *t <= w.meta.tick)
            .unwrap_or(true);
        let chasing = b.pursuits.iter().any(|p| p.0 == a.id);
        // Strangers: a positive stance is "strangers bring harm". Violence: positive is "a fist
        // settles things". Once the band has been told it may eat, only the hardest go after it.
        let hostile = if !rested || chasing {
            0.0
        } else if b.welcomed {
            if a.beliefs.lean(Topic::Strangers) > 0.3 {
                // scaffold: forces hard belief cliffs lean(Strangers)>0.3, lean(Violence)>0.15, lean(Strangers)<-0.1; plus omniscient b.taken > 0 leak.
                0.5 * a.beliefs.weight(Topic::Violence, 1.0)
            } else {
                0.0
            }
        } else {
            a.beliefs.weight(Topic::Strangers, 1.0) * a.beliefs.weight(Topic::Violence, 1.0)
        };
        // A raider out among the stores, close enough to see: one in sight now, or where this
        // person themselves remember one (see `known_agent`). Someone else's glance at the band
        // does not put a raider's live tile in their head (#1817).
        let out = b
            .raiders
            .iter()
            .filter_map(|(r, _)| Some((*r, known_agent(w, a, me, *r)?)))
            .filter(|(_, at)| at.z == me.z && at.dist(me) <= 14)
            .min_by_key(|(_, at)| at.dist(me));
        if let Some((id, at)) = out {
            consider(1.6 * hostile, Goal::Confront(id, at));
        } else if b.taken > 0 && !b.welcomed && a.beliefs.lean(Topic::Violence) > 0.15 {
            // They have taken from us: someone who believes force settles it goes after one
            // they themselves know of (see `known_band_member`).
            if let Some((id, at)) = known_band_member(w, a, me, b, 40) {
                consider(0.9 * hostile, Goal::Confront(id, at));
            }
        }
        // Going out to the strangers takes knowing where they are: a member in sight now or
        // remembered, as with confronting. The band's `sighted` flag is anyone's glance, so a
        // person who has seen none of them has nothing to walk out to.
        // (An envoy already out is offered it too, to resume the walk after an interruption.)
        if !b.welcomed && a.beliefs.lean(Topic::Strangers) < -0.1 {
            if let Some((_, at)) = known_band_member(w, a, me, b, 45) {
                // "Strangers are welcome" and "in hunger you share" are the negative stances.
                let kind = a.beliefs.weight(Topic::Strangers, -1.0)
                    * a.beliefs.weight(Topic::Hunger, -1.0);
                consider(0.75 * kind, Goal::Welcome(b.id, at));
            }
        }
    }
}

/// The nearest member of band `b` that `a` themselves know of within `reach` tiles: one in sight
/// now, or where they remember them being. The band-level `sighted` flag is anyone's glance, not
/// theirs, and a member's true position is nobody's knowledge (#173; FIXLOG 2026-10-28
/// fix-173-pursuit-sight).
fn known_band_member(
    w: &World,
    a: &crate::agents::Agent,
    me: TilePos,
    b: &crate::threat::Band,
    reach: i32,
) -> Option<(AgentId, TilePos)> {
    b.members
        .iter()
        .filter_map(|m| Some((*m, known_agent(w, a, me, *m)?)))
        .filter(|(_, at)| at.dist(me) <= reach)
        .min_by_key(|(_, at)| at.dist(me))
}

/// Where `a` themselves take the living person `id` to be: the tile they stand on if `a` can
/// see it from `me`, otherwise the place `a` remembers (or was told of) them, if any. Never the
/// live position of someone `a` cannot see (#173, #1817).
fn known_agent(w: &World, a: &crate::agents::Agent, me: TilePos, id: AgentId) -> Option<TilePos> {
    let x = w.agents.iter().find(|x| x.id == id && x.alive)?;
    if crate::mind::perception::can_see(&w.grid, me, x.pos) {
        Some(x.pos)
    } else {
        Some(a.knowledge.get(Known::Agent(id))?.pos)
    }
}

/// Whether `at` is in sight from `me` for someone whose eyes carry `reach` tiles just now: on
/// their level, in the line of sight, and no farther than their own sight allows this tick (dusk,
/// a lost eye or blindness shorten it, keen eyes carry past twelve tiles, as the look about them
/// does). Someone who sees nothing sees nothing at their own feet either (#1904).
fn sees_within(w: &World, me: TilePos, at: TilePos, reach: i32) -> bool {
    reach > 0
        && at.z == me.z
        && me.dist(at) <= reach
        && crate::mind::perception::line_of_sight(&w.grid, me, at)
}

/// The nearest grave `a` knows of and has not looked into, for someone who can read a marker: it
/// is in sight from `me` with their own eyes as they are now, or they have noticed it or been
/// told of it before (#1819, #1904). Whose it is they do not know, and this does not say. One
/// that is `open` to them comes before any that is not, however near, so a marker with no way to
/// it does not hide one they could walk to.
fn unread_grave(
    w: &World,
    a: &crate::agents::Agent,
    me: TilePos,
    open: impl Fn(TilePos) -> bool,
) -> Option<TilePos> {
    if !crate::accounts::can_read(w, a) {
        return None;
    }
    let reach = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
    w.structures
        .iter()
        .filter(|s| {
            s.kind == StructureKind::Grave
                && !crate::accounts::looked_into(a, s.pos)
                && (a.knowledge.get(Known::Structure(s.id)).is_some()
                    || sees_within(w, me, s.pos, reach))
        })
        .map(|s| s.pos)
        .min_by_key(|p| (!open(*p), me.dist(*p), *p))
}

/// Whether this person will not fell a living tree (CutLivingTree, P7). The belief is a
/// reluctance weighed against how badly they themselves are cold or parched (#1944): a firm
/// refusal stands while they are comfortable, and gives way, as it does in a person, when the
/// need outweighs the scruple. No fixed cut-off forbids the work whatever the circumstances.
pub fn refuses_living_tree(a: &crate::agents::Agent) -> bool {
    let lean = a.beliefs.lean(crate::mind::beliefs::Topic::CutLivingTree);
    if lean > -0.4 {
        return false;
    }
    let need = (1.0 - a.needs.warmth).max(1.0 - a.needs.thirst);
    -lean > need
}

/// How long a bare meal site is left alone (#1950): long enough for fruit to come back.
// scaffold: three days for everyone and every plant. It should be what the person knows of how
// fast that food returns (berries seen ripening, a field tended), or being told or seeing that
// it is back (#1950).
const EMPTY_SITE_MEMORY: u64 = 3 * crate::time::TICKS_PER_DAY;

/// Whether this person found the place bare within the time food takes to return.
fn found_empty_lately(a: &crate::agents::Agent, p: TilePos, now: u64) -> bool {
    a.empty_meal_sites
        .iter()
        .any(|(q, t)| *q == p && now.saturating_sub(*t) < EMPTY_SITE_MEMORY)
}

/// A hungry person who has walked up to a place they remember eating at, and finds no food
/// there, remembers it bare (#1950), in their own memory and no one else's. Without this two
/// such places drew them back and forth indefinitely. Baseline policy only: the enhanced
/// policies judge a place by their recorded experience of it.
fn note_empty_meal_site(w: &mut World, i: usize, tick: u64) {
    let a = &w.agents[i];
    if w.policy.version >= 4 || a.species != crate::agents::Species::Person || a.needs.hunger >= 0.6
    {
        return;
    }
    let me = a.pos;
    let site = a
        .memories
        .short
        .iter()
        .filter_map(|m| match m.subject {
            Subject::Place(p) if m.kind == MemKind::Meal && m.valence > 0.0 => Some(p),
            _ => None,
        })
        .chain(a.memories.long.iter().filter_map(|m| match m.subject {
            Subject::Place(p) if m.kind == MemKind::Meal && m.valence > 0.0 => Some(p),
            _ => None,
        }))
        .find(|p| p.z == me.z && p.dist(me) <= 3 && !found_empty_lately(a, *p, tick));
    let Some(p) = site else {
        return;
    };
    let food_here = w
        .items
        .iter()
        .any(|it| it.kind.is_food() && matches!(it.place, ItemPlace::Ground(q) if q.dist(me) <= 3))
        || w.plants
            .iter()
            .any(|pl| pl.alive && pl.fruit > 0.3 && pl.pos.dist(me) <= 3);
    if food_here {
        return;
    }
    let a = &mut w.agents[i];
    a.empty_meal_sites.retain(|(q, _)| *q != p);
    if a.empty_meal_sites.len() >= 8 {
        a.empty_meal_sites.remove(0);
    }
    a.empty_meal_sites.push((p, tick));
}

/// Whether they know of food they could walk to (#1950): a source behind rock they cannot
/// pass is no food known, and must not stop a hungry person searching. With no navigation built
/// there is nothing to judge by, and every place counts, as before.
fn knows_food(w: &World, a: &crate::agents::Agent) -> bool {
    let reach = |p: TilePos| w.nav.as_ref().is_none_or(|n| n.reach(a.pos, p));
    crate::plants::food_memories(a).any(|(k, _)| match k {
        Known::FoodPlant(p) => reach(*p),
        _ => true,
    }) || w.items.iter().any(|it| {
        it.kind.is_food()
            && (matches!(it.place, ItemPlace::Carried(id) if id == a.id)
                || (a.knowledge.get(Known::Item(it.id)).is_some()
                    && !matches!(it.place, ItemPlace::Ground(p) if !reach(p))))
    })
}

/// Plan and lease a designation for agent `i`, or leave it for a while if that fails.
fn start_work(w: &mut World, i: usize, did: crate::work::DesignationId, tick: u64) -> Activity {
    try_work(w, i, did, tick, false)
}

/// A held fetch has only its designation lease. Plan a different job while
/// the old one is intact. A refusal can cool the attempted job but must
/// never suspend the fetcher's intention or discard their current load.
fn try_work(
    w: &mut World,
    i: usize,
    did: crate::work::DesignationId,
    tick: u64,
    holding_fetch: bool,
) -> Activity {
    if !holding_fetch
        && matches!(&w.agents[i].activity,Activity::Working{plan} if plan.designation != did)
    {
        leave_work(w, i);
    }
    let a_id = w.agents[i].id;
    let planned = w
        .designations
        .iter()
        .find(|d| d.id == did)
        .and_then(|d| crate::work::planner::plan_for(w, a_id, d));
    // (Planned, but someone else holds the station or the stack: busy, not failed.)
    let mut busy = false;
    let acquired = match planned {
        Some(p) => {
            let expires = tick + p.estimate as u64 + 600;
            // No scheduler can intervene here. Leaving can only release
            // claims, so checking every key before leaving is definitive.
            if holding_fetch
                && p.keys
                    .iter()
                    .all(|&key| w.reservations.is_free_for(key, a_id))
            {
                leave_work(w, i);
            }
            if w.reservations.acquire_all(a_id, &p.keys, expires) {
                Some(p.plan)
            } else {
                busy = true;
                None
            }
        }
        None => None,
    };
    match acquired {
        Some(plan) => Activity::Working { plan },
        None => {
            if !busy {
                if let Some(ix) = w.designations.iter().position(|d| d.id == did) {
                    if crate::work::planner::visibly_empty_chop(
                        w,
                        &w.agents[i],
                        &w.designations[ix],
                    ) {
                        w.designations[ix].done = true;
                        crate::debuglog::work(w, i, did, "failed", "no wood source remains");
                        if !holding_fetch {
                            intent::failed(w, i, Outcome::Superseded);
                        }
                        return Activity::Idle;
                    }
                }
            }
            // Could not plan or lease it: leave it alone for a while. Only a plan that could
            // not be made counts against the order: one kiln and two orders at it is a wait,
            // and counting each wait as a failure buried the second order (C39 review).
            if crate::debuglog::enabled() {
                // A failed start, for the day-shape census of what failures cost (#436).
                let reason = if busy {
                    "work busy"
                } else {
                    "work not planned"
                };
                crate::debuglog::abandoned(w, a_id.0, "working", reason);
            }
            let wait = if !busy && w.policy.version >= 3 && w.policy.learning {
                TICKS_PER_HOUR
            } else {
                TICKS_PER_HOUR / 4
            };
            w.agents[i].work_cooldowns.insert(did.0, tick + wait);
            if !holding_fetch {
                intent::failed(
                    w,
                    i,
                    if busy {
                        Outcome::Busy
                    } else {
                        Outcome::PlanningFailed
                    },
                );
            }
            if !busy {
                if let Some(d) = w.designations.iter_mut().find(|d| d.id == did) {
                    if !w.policy.learning || d.owner == Some(a_id) {
                        d.failures += 1;
                    }
                }
            }
            // An undertaking of their own that they cannot reach is given up, not left; a work
            // in a fey mood is the mood's to end (systems/moods.rs). What had been delivered to
            // it goes back first, as every other way an order leaves the list does, or the log
            // or planks it had taken in were gone from the world (#2024).
            if !busy && !crate::systems::moods::is_fey_work(w, did) {
                let projects = w.policy.projects;
                let gone = crate::work::split_off(&mut w.designations, |d| {
                    d.id != did
                        || d.owner != Some(a_id)
                        || (projects && crate::initiative::is_project(d))
                });
                w.give_back(gone);
            }
            Activity::Staying {
                why: crate::mind::Stay::Waiting,
                ticks_left: 40,
            }
        }
    }
}

fn blocked_walk() -> Activity {
    Activity::Staying {
        ticks_left: 40,
        why: crate::mind::Stay::NoWayThrough,
    }
}

/// Plan a route for Going or Wandering. If there is none, wait for a way through.
pub fn commit(w: &mut World, i: usize, next: Activity) {
    if matches!(w.agents[i].activity, Activity::Working { .. }) && next != w.agents[i].activity {
        super::work::change_cargo(w, i, Some(&next));
    }
    fn leads_to_talk(act: &Activity) -> bool {
        match act {
            Activity::Talking { .. } => true,
            Activity::Going { then, .. } => leads_to_talk(then),
            _ => false,
        }
    }
    let target = match &next {
        Activity::Going { to, .. } => Some(*to),
        Activity::Wandering { to } => Some(*to),
        _ => None,
    };
    if let Some(to) = target {
        let from = w.agents[i].pos;
        let attempted = from != to;
        let found = !attempted || w.path_agent_to(i, to);
        if attempted && crate::debuglog::enabled() {
            let outcome = if found { "found" } else { "no_path" };
            crate::debuglog::path_attempt(w, w.agents[i].id.0, from, to, outcome);
        }
        if !found {
            if crate::debuglog::enabled() {
                crate::debuglog::abandoned(w, w.agents[i].id.0, next.name(), "no path");
            }
            let a = &mut w.agents[i];
            a.activity = blocked_walk();
            a.activity_ticks = 0;
            a.switches += 1;
            a.talk_act = None;
            return;
        }
    }
    if let Activity::Working { plan } = &next {
        crate::debuglog::work(w, i, plan.designation, "started", &plan.label);
    }
    let a = &mut w.agents[i];
    if !leads_to_talk(&next) {
        a.talk_act = None;
    }
    a.activity = next;
    a.activity_ticks = 0;
    a.switches += 1;
}

/// Someone whose `Down` has run out while they still need care goes to a free, known or home
/// bed (or lies down hurt under cover when no bed can be reached) rather than standing up
/// into `Idle` and taking up work on a broken leg (#198, rule 7). A starving person eats
/// first, as with daytime sick rest. True when a rest was committed.
// scaffold: forces the badly hurt to bed when they get up, without weighing it against
// anything but hunger, until pain weighs on resting by day (#350).
pub(crate) fn wake_to_rest(w: &mut World, i: usize) -> bool {
    let tick = w.meta.tick;
    let a = &w.agents[i];
    if 1.0 - a.needs.hunger >= 0.5 {
        return false;
    }
    let me = a.pos;
    let until = tick + (a.traits.sleep_hours() * TICKS_PER_HOUR as f32) as u64;
    let sleeping = SleepingPlaces::build(w);
    let home = a
        .community
        .and_then(|c| w.communities.iter().find(|x| x.id == c))
        .map(|c| c.home);
    let sight = crate::systems::perceive::sight_radius(w, a, tick);
    // Cold wants a roofed bed or floor for the same reason rain does (#1278): a hurt
    // person waking in a heated room is not sent out to an exposed bed or into the open.
    let cold_out =
        a.needs.warmth < 0.6 && w.temp_at(me) < a.species_def().climate.comfort_c[0] - a.hardened;
    let wants_cover = crate::houses::individual_plans(w)
        && (w.weather.sky.wet() || damp_after_rest(a) || cold_out);
    let mut best: Option<(i32, TilePos, StructureId)> = None;
    for s in w.structures.iter().filter(|s| {
        s.progress >= 1.0 && s.kind.is_sleeping_place() && !sleeping.is_taken(s.id, a.id)
    }) {
        let reachable = w.nav.as_ref().is_some_and(|n| n.reach(me, s.pos));
        if !reachable
            || crate::systems::hazards::in_floods_way(w, s.pos)
            || unsafe_ground(w, s.pos)
            || (wants_cover && !rain_cover(w, s.pos) && safe_cover(w, me))
        {
            continue;
        }
        // Beds of home and beds they have seen are known to them; any other bed must be in
        // plain view beside them (the same knowledge rule as `choose`).
        let known = a.knowledge.get(Known::Structure(s.id)).is_some()
            || home.is_some_and(|h| s.pos.dist(h) <= 40)
            || (s.pos.z == me.z
                && me.dist(s.pos) <= sight
                && crate::mind::perception::line_of_sight(&w.grid, me, s.pos));
        if !known {
            continue;
        }
        let d = me.dist(s.pos)
            - if sleeping.owners.get(&s.id) == Some(&a.id) {
                4
            } else {
                0
            };
        if best.is_none_or(|(bd, _, _)| d < bd) {
            best = Some((d, s.pos, s.id));
        }
    }
    let next = if let Some((_, at, id)) = best {
        Activity::Going {
            to: at,
            then: Box::new(Activity::Sleeping {
                bed: Some(id),
                until,
            }),
        }
    } else if wants_cover {
        if let Some(to) = nearby_cover(w, a) {
            Activity::Going {
                to,
                then: Box::new(Activity::Sleeping { bed: None, until }),
            }
        } else {
            Activity::Sleeping { bed: None, until }
        }
    } else {
        Activity::Sleeping { bed: None, until }
    };
    commit(w, i, next);
    true
}

/// What bringing the news of a death to its kin weighs before the walk (OST-228, D123): above
/// an ordinary talk and a greeting.
const NEWS_BASE: f32 = 1.8;

/// Bringing the news while food or shelter is not secured (OST-228, rule 7): it gives way to
/// them, so a walk with a purpose (1.0) or getting warm comes first.
const NEWS_UNSECURED: f32 = 0.4;

/// How long a homecoming stays news to greet (OST-275): an hour from when they came back.
const GREET_WINDOW: u64 = TICKS_PER_HOUR;

/// What greeting someone dear back from the road weighs before liking (OST-275): above an
/// ordinary talk, so they break off sitting about for it.
const GREET_BASE: f32 = 1.2;

/// The `work_cooldowns` key for "went to greet this one, back from the road" (OST-275), so one
/// homecoming is greeted once (0xA marks it).
fn greet_key(who: AgentId) -> u32 {
    0xA000_0000 | (who.0 & 0x0FFF_FFFF)
}

/// What a cry from one of their own weighs before its pull (OST-464, D117): a child's cry
/// heard loud by a parent of middling warmth scores 3 to 4, over a tired night's sleep (about
/// 2 to 3); heard at the edge of hearing, about 2.
const CRY_BASE: f32 = 4.0;

/// Whether this person, holding a cry heard from one of their own, breaks off what they are
/// at to weigh it (OST-464): not asleep (a scream loud enough has woken them already,
/// `perceive::react`), not already on the way there, and not at urgent work (a fire, tending
/// the hurt, a hunt) or a fey mood's.
fn answerable(w: &World, a: &crate::agents::Agent) -> bool {
    let Some(c) = a.heard_cry else {
        return false;
    };
    match &a.activity {
        Activity::Sleeping { .. } | Activity::Down { .. } => false,
        Activity::Going { to, .. } => to.dist(c.at) > 1,
        Activity::Working { plan } => {
            !crate::systems::moods::is_fey_work(w, plan.designation) && !at_urgent_work(w, a)
        }
        _ => true,
    }
}

/// Whether they are at work that must not be dropped for a cry or a fire in sight: fighting a
/// fire, tending the hurt, taking a limb, lifting a curse, or a hunt. A fire alarm leaves them
/// to it, as a cry does (`answerable`), so a healer is not pulled off a patient.
fn at_urgent_work(w: &World, a: &crate::agents::Agent) -> bool {
    let Activity::Working { plan } = &a.activity else {
        return false;
    };
    w.designations.iter().any(|d| {
        d.id == plan.designation
            && matches!(
                d.kind,
                DesignationKind::Douse
                    | DesignationKind::BeatOut
                    | DesignationKind::Tend(_)
                    | DesignationKind::TakeLimb(_)
                    | DesignationKind::Unbind(_)
                    | DesignationKind::Hunt(_)
            )
    })
}

/// Leave completed deliveries in place and put loose inputs down before
/// reserving anything for the next job. A snack carried for later stays put.
pub(crate) fn leave_work(w: &mut World, i: usize) {
    super::work::interrupt_cargo(w, i);
    super::midden::interrupt(w, i);
    let me = w.agents[i].id;
    if matches!(w.agents[i].activity, Activity::Working { .. }) {
        let here = w.agents[i].pos;
        let tick = w.meta.tick;
        for it in w.items.iter_mut() {
            if it.place == ItemPlace::Carried(me) && !it.kind.is_food() {
                crate::legend::lay_down(it, here, tick);
            }
        }
        w.reservations.release_all(me);
    }
}

/// Record the choice to go toward a cry (OST-464).
fn answer_cry(w: &mut World, i: usize, who: AgentId, tick: u64) {
    let me = w.agents[i].id;
    let a = &w.agents[i];
    let theirs = a.children.contains(&who)
        || w.agents
            .iter()
            .any(|o| o.id == who && (o.mother == Some(me) || o.father == Some(me)));
    let name = w
        .agents
        .iter()
        .find(|o| o.id == who)
        .map(|o| o.name.clone())
        .unwrap_or_default();
    let pos = a.pos;
    w.events.push(
        tick,
        Some(pos),
        Severity::Minor,
        EventKind::Chose {
            agent: me,
            what: format!("ran toward {name}'s cry"),
            because: if theirs {
                "their child cried out".into()
            } else {
                "someone dear to them cried out".into()
            },
        },
    );
}

/// Someone dear to `a` (partner, parent, child, sibling, or liked above 0.6) who came home
/// from the road within the hour and whom `a` can see now (OST-275): their index, if `a` has
/// not gone to greet them already. Sight is the chooser's own (`perceive::sight_radius`, the
/// same level, a clear line), so a return behind a wall or past the light is not known until
/// it comes into view; the return itself is never read from afar. Index order, deterministic.
fn back_in_sight(w: &World, a: &crate::agents::Agent) -> Option<usize> {
    let now = w.meta.tick;
    if a.activity.is_asleep() {
        return None;
    }
    let mut sight = None;
    w.agents.iter().position(|o| {
        if o.id == a.id
            || !o.alive
            || o.species != crate::agents::Species::Person
            || o.home_from_road == 0
            || now.saturating_sub(o.home_from_road) >= GREET_WINDOW
            || o.pos.z != a.pos.z
        {
            return false;
        }
        let dear = a.partner == Some(o.id)
            || a.mother == Some(o.id)
            || a.father == Some(o.id)
            || a.children.contains(&o.id)
            || (a.mother.is_some() && a.mother == o.mother)
            || (a.father.is_some() && a.father == o.father)
            || a.opinion_of(o.id) > 0.6;
        if !dear
            || a.work_cooldowns
                .get(&greet_key(o.id))
                .is_some_and(|t| *t > now)
        {
            return false;
        }
        let r = *sight.get_or_insert_with(|| crate::systems::perceive::sight_radius(w, a, now));
        (o.pos.x - a.pos.x).abs().max((o.pos.y - a.pos.y).abs()) <= r
            && crate::mind::perception::line_of_sight(&w.grid, a.pos, o.pos)
    })
}

/// How far a survivor is from wanting that person's company: 0 seeks them out, 1 keeps away.
/// Combines what they remember about them with what they currently think of them.
fn aversion_flag(a: &crate::agents::Agent, who: crate::ids::AgentId) -> f32 {
    let thinks = -a.opinion_of(who);
    thinks.clamp(0.0, 1.0) * 0.5
}

/// What is not secured for a person (#415, rule 7): their own hunger, their community's
/// stores for tomorrow (under `SECURE_DAYS`, from `days`), tonight's shelter (night two hours
/// off or come, no bed known, no roof overhead).
pub struct Secured {
    /// Water before food (#433): thirst half run down; a drink goal outscores eating at the
    /// same need in `choose`.
    pub thirsty: bool,
    pub hungry: bool,
    pub short: bool,
    pub roofless: bool,
}

impl Secured {
    pub fn all(&self) -> bool {
        !(self.thirsty || self.hungry || self.short || self.roofless)
    }
}

/// A shower can pass while the camp sleeps. Damp clothes after a rough night
/// can still prompt work at the next review. Warming up, finding a bed or
/// losing the thought ends this reason to build.
pub(crate) fn damp_after_rest(a: &crate::agents::Agent) -> bool {
    a.wet >= 0.35 && a.rough_nights > 0 && a.thoughts.has(crate::mind::ThoughtKind::SleptRough)
}

/// A sleeping place can shed rain without a finished house around it.
pub fn rain_cover(w: &World, p: TilePos) -> bool {
    crate::building::roofed(w, p)
        || crate::underground::below(w, p)
        || w.structures
            .iter()
            .any(|s| s.pos == p && s.progress >= 1.0 && s.kind.shelters_sleeper())
}

pub(crate) fn safe_cover(w: &World, p: TilePos) -> bool {
    w.grid.in_bounds(p)
        && w.grid.walkable(p)
        && rain_cover(w, p)
        && !unsafe_ground(w, p)
        && !crate::systems::hazards::in_floods_way(w, p)
        && !w.fires.iter().any(|f| f.pos == p)
}

/// Search from the sleeper, including a partly roofed corner or the visible
/// mouth of a cave. Hidden ground never becomes a destination through this scan.
pub(crate) fn nearby_cover(w: &World, a: &crate::agents::Agent) -> Option<TilePos> {
    let me = a.pos;
    let nav = w.nav.as_ref()?;
    let sight = crate::systems::perceive::sight_radius(w, a, w.meta.tick).min(8);
    for r in 1..=sight {
        let mut best = None;
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r {
                    continue;
                }
                let p = me.offset(dx, dy, 0);
                if !w.grid.in_bounds(p)
                    || !crate::building::roofed(w, p)
                    || !crate::mind::perception::can_see(&w.grid, me, p)
                    || !safe_cover(w, p)
                    || !nav.reach(me, p)
                    || w.structures
                        .iter()
                        .any(|s| s.pos == p && s.kind.is_sleeping_place())
                    || a.work_cooldowns
                        .get(&no_way_key(p))
                        .is_some_and(|t| *t > w.meta.tick)
                {
                    continue;
                }
                let feel = a.place_multiplier(p, w.meta.tick);
                if feel < 0.5 {
                    continue;
                }
                let score = (feel * 100.0) as i32 - me.dist(p);
                if best.is_none_or(|(v, _)| score > v) {
                    best = Some((score, p));
                }
            }
        }
        if let Some((_, p)) = best {
            return Some(p);
        }
    }
    None
}

/// `days`: the days of food their community holds, if it has one (`settlement::food_days`).
pub fn secured(w: &World, a: &crate::agents::Agent, days: Option<f32>) -> Secured {
    // scaffold: forces binary unsecured (hunger<0.5, thirst<0.5, stores<SECURE_DAYS 2.0, dusk-without-bed) collapses all leisure weight to policy.unsecured (0.05).
    let now = w.meta.tick;
    let night = a.rest_time_at(now);
    // A child's stores are their parents' to see to.
    let short = !a.is_child(now) && days.is_some_and(|d| d < SECURE_DAYS);
    // Night is near: from two hours before their rest time until it ends.
    let dusk = night || a.rest_time_at(now + 2 * TICKS_PER_HOUR);
    let knows_bed = a
        .knowledge
        .iter_kind(|k| matches!(k, Known::Structure(_)))
        .any(|(_, b)| tag_is_sleeping_place(b.tag));
    Secured {
        thirsty: a.needs.thirst < 0.5,
        hungry: a.needs.hunger < 0.5,
        short,
        // A roof over flooding ground is no shelter (#415).
        roofless: (crate::houses::individual_plans(w)
            && w.weather.sky.wet()
            && !rain_cover(w, a.pos))
            || dusk
                && !knows_bed
                && (!crate::systems::hazards::indoors(w, a.pos) || unsafe_ground(w, a.pos)),
    }
}

/// Whether everything `secured` asks is secured for agent `i`, counting their community's
/// stores now: for systems outside the decision that call people to leisure (#415).
pub fn is_secured(w: &World, i: usize) -> bool {
    let a = &w.agents[i];
    let days = a
        .community
        .map(|c| crate::systems::settlement::food_days(w, c));
    secured(w, a, days).all()
}

/// A community roof is familiar. A canopy must be in sight, and the
/// ground under it must be somewhere this person can actually stand.
fn nearby_shade(w: &World, a: &crate::agents::Agent) -> Option<TilePos> {
    let me = a.pos;
    let nav = w.nav.as_ref()?;
    let viable = |p: TilePos| {
        w.grid.walkable(p)
            && nav.reach(me, p)
            && !unsafe_ground(w, p)
            && a.work_cooldowns
                .get(&no_way_key(p))
                .is_none_or(|t| *t <= w.tick())
    };
    let roofs = w
        .communities
        .iter()
        .filter(|c| Some(c.id) == a.community && !c.dissolved)
        .flat_map(|c| &c.house_sites)
        .filter_map(|o| crate::houses::heart(&crate::houses::plan(w, *o).floor))
        .filter(|p| super::hazards::indoors(w, *p) && viable(*p));
    let sight = super::perceive::sight_radius(w, a, w.tick()).min(12);
    let canopy = w
        .plants
        .iter()
        .filter(|tree| {
            tree.alive
                && tree.kind.is_tree()
                && tree.mature()
                && tree.pos.z == me.z
                && me.dist(tree.pos) <= sight
                && crate::mind::perception::can_see(&w.grid, me, tree.pos)
        })
        .flat_map(|tree| {
            (-1..=1).flat_map(move |dx| (-1..=1).map(move |dy| tree.pos.offset(dx, dy, 0)))
        })
        .filter(|p| viable(*p) && p.z == w.grid.ground_z(p.x, p.y) + 1);
    roofs.chain(canopy).min_by_key(|p| me.dist(*p))
}

/// The tiles beside a hearth a person may stand at to be warmed by it: the south side, where they
/// have always stood, then the north, east and west, in that order (#1627).
fn warming_sides(at: TilePos) -> [TilePos; 4] {
    [(0, 1), (0, -1), (1, 0), (-1, 0)].map(|(dx, dy)| at.offset(dx, dy, 0))
}

/// Where someone at `me` lays a small fire: the first tile beside them with bare dry ground under
/// the open sky. Not on a crop or a thing somebody built, nor on a site marked out for one.
fn fire_bed(w: &World, me: TilePos) -> Option<TilePos> {
    use crate::systems::hazards;
    warming_sides(me).into_iter().find(|p| {
        w.grid.walkable(*p)
            && !w.grid.get(*p).is_water()
            && !hazards::under_water(w, *p)
            && !hazards::indoors(w, *p)
            && !w.structures.iter().any(|s| s.pos == *p)
            && !w.plants.iter().any(|q| q.alive && q.pos == *p)
            && !w.designations.iter().any(|d| !d.done && d.pos == *p)
    })
}

/// Where a person flees to from a fire (#2067): the first usable stand from a small set, the
/// straight-away tile at eight, six and four tiles and then the two tiles eight off to either
/// side of straight away, each on the surface, clamped to the map, walkable and reachable from
/// where they are. A stand that is deep water or a pocket walled off from them used to cost the
/// pick the whole flight, as it was the only one offered.
fn flee_stand(w: &World, nav: &crate::nav::Nav, me: TilePos, away: (i32, i32)) -> Option<TilePos> {
    let (dx, dy) = away;
    let left = ((dx - dy).signum(), (dx + dy).signum());
    let right = ((dx + dy).signum(), (dy - dx).signum());
    [
        (dx, dy, 8),
        (dx, dy, 6),
        (dx, dy, 4),
        (left.0, left.1, 8),
        (right.0, right.1, 8),
    ]
    .into_iter()
    .map(|(ox, oy, n)| {
        w.grid.surface(
            (me.x + ox * n).clamp(1, w.grid.width - 2),
            (me.y + oy * n).clamp(1, w.grid.height - 2),
        )
    })
    .find(|to| w.grid.walkable(*to) && nav.reach(me, *to))
}

/// Where this person would stand to be warmed by the hearth at `at`: the first side that can be
/// stood on and walked to from where they are.
fn warming_stance(w: &World, nav: &crate::nav::Nav, me: TilePos, at: TilePos) -> Option<TilePos> {
    warming_sides(at).into_iter().find(|p| {
        w.grid.walkable(*p)
                // A side with water on it is no place to warm up; the next side is (FROZE-2).
                && !w.grid.get(*p).is_water()
                && !crate::systems::hazards::under_water(w, *p)
                && nav.reach(me, *p)
    })
}

/// How low warmth may fall before the Warm goal opens, in the cold they are in (#467):
/// the old flat 0.4 near their comfort, opening a fifth of a warmth-bar sooner for every
/// 12 C the cold runs below it, capped at 0.6 — in a killing cold they keep much closer
/// to the fire.
fn warm_gate(w: &World, a: &crate::agents::Agent, heat: &mut super::hazards::Heat) -> Option<f32> {
    // scaffold: forces warm opens on a fixed ladder: warmth>=0.6 never; else gate 0.4 + min(1, cold/12 C)·0.2, capped 0.6.
    if a.needs.warmth >= 0.6 {
        return None;
    }
    // Standing by a fire the air no longer takes warmth, but a body at the edge of frostbite
    // is still not warm: they do not wander off from the fire at warmth nothing (FROZE-2).
    let hard = match heat.cold_by(w, a) {
        Some(h) => h,
        None if a.needs.warmth < 0.25 => 0.0,
        None => return None,
    };
    let gate = (0.4 + (hard / 12.0).min(1.0) * 0.2).min(0.6);
    (a.needs.warmth < gate).then_some(gate)
}

/// The food plants and ground food that others are already set on (#553, FIXLOG 2026-11-01):
/// a plant someone is walking to or picking, and how many are going to eat from each stack.
/// Only those a person would know of: their own community, who say where they are off to, and
/// anyone in plain view near them on their level. A normal person does not walk to the bush
/// a neighbour is already picking; on seed 3, 1,315 of 4,124 "nothing to gather" failures in
/// 50 days were a second picker arriving at a bush another had reached first.
/// The census behind #940: record whether the target of a just-chosen Talk, Tend, Forage or
/// EatItem was in the chooser's line of sight at this tick. For Forage and EatItem the "target"
/// is whoever already claimed the plant or item (`spoken_for`); with no claimer there is
/// nothing to see or not see, so nothing is counted.
fn observe_knowing(w: &mut World, i: usize, goal: &Goal) {
    let me = w.agents[i].pos;
    let (watched, target) = match goal {
        Goal::Talk(_, at) => (crate::view::knowing::Watched::Talk, Some(*at)),
        Goal::Tend(_, at) => (crate::view::knowing::Watched::Tend, Some(*at)),
        Goal::Forage(at) => {
            let (plants, _) = spoken_for(w, i);
            (
                crate::view::knowing::Watched::Forage,
                plants
                    .contains(at)
                    .then_some(claimer_pos(w, i, *at, true))
                    .flatten(),
            )
        }
        Goal::EatItem(id, at) => {
            let (_, items) = spoken_for(w, i);
            (
                crate::view::knowing::Watched::EatItem,
                items
                    .contains_key(id)
                    .then_some(claimer_pos(w, i, *at, false))
                    .flatten(),
            )
        }
        _ => return,
    };
    let Some(target) = target else { return };
    let seen = crate::mind::perception::can_see(&w.grid, me, target);
    w.knowing.record(watched, seen);
}

/// Whoever else, known to `i`, is walking to or already picking the plant at `at` (or, for an
/// item, foraging anywhere and about to eat): their current position, the same test
/// `spoken_for` used to find the claim.
fn claimer_pos(w: &World, i: usize, at: TilePos, plant: bool) -> Option<TilePos> {
    let a = &w.agents[i];
    w.agents.iter().enumerate().find_map(|(j, o)| {
        if j == i || !o.alive || o.species != crate::agents::Species::Person {
            return None;
        }
        let known = (a.community.is_some() && o.community == a.community)
            || (o.pos.z == a.pos.z && o.pos.dist(a.pos) <= 8);
        if !known {
            return None;
        }
        let act = match &o.activity {
            Activity::Going { then, .. } => &**then,
            other => other,
        };
        match act {
            Activity::Foraging { plant: p, .. } if plant && *p == at => Some(o.pos),
            Activity::Eating { .. } if !plant => Some(o.pos),
            _ => None,
        }
    })
}

/// Fed enough to think of feeding another (OST-379): hunger (1 fed, 0 empty) at or above this.
pub const GIVE_FED: f32 = 0.6;
/// Going hungry enough to be brought food (OST-379): hunger under this.
pub const GIVE_HUNGRY: f32 = 0.3;
/// A friend, for a gift of food: the giver's opinion of them at or above this.
pub const GIVE_FRIEND: f32 = 0.5;
/// How far off (`TilePos::dist`) the hungry may be for a fed one to take them food.
pub const GIVE_RANGE: i32 = 30;
/// How far off food on the ground (the stores' too) may be for a giver to fetch it first.
/// Only food ready to eat is fetched: raw food a cook would make a meal of is worth three times
/// as much cooked (D33), and handed over raw it is eaten raw.
pub const GIVE_FETCH: i32 = 20;

/// OST-379: whom `i` would take food to, with what, and its weight. They are of `i`'s kin
/// (feuds.rs `kin`), or a friend (`GIVE_FRIEND`) not across a feud from `i`, within
/// `GIVE_RANGE` and a way there, going hungry (`GIVE_HUNGRY`), awake, not eating or on the way
/// to a meal, with no food of their own in hand, and nobody else already bringing them some.
/// The food is the most nourishing `i` carries, else the nearest food ready to eat (not raw
/// food for the cook) that `i` knows of on the ground within `GIVE_FETCH` and nobody else is set
/// on. The weight is `(GIVE_HUNGRY - their hunger) * 4 * (0.5 + warmth)`, warmth `i`'s opinion
/// of them held to 0..1; the hungriest and dearest first.
fn give_food(w: &World, i: usize) -> Option<(f32, Goal)> {
    // scaffold: forces kin qualify unconditionally on this relationship test.
    let a = &w.agents[i];
    if a.needs.hunger < GIVE_FED {
        return None;
    }
    let nav = w.nav.as_ref()?;
    let me = a.pos;
    let then = |o: &crate::agents::Agent| match &o.activity {
        Activity::Going { then, .. } => (**then).clone(),
        other => other.clone(),
    };
    let hungry: Vec<&crate::agents::Agent> = w
        .agents
        .iter()
        .filter(|p| {
            p.alive
                && p.id != a.id
                && p.species == crate::agents::Species::Person
                && p.needs.hunger < GIVE_HUNGRY
                && p.pos.dist(me) <= GIVE_RANGE
                && located(w, i, p)
                && !p.activity.is_asleep()
                && !matches!(then(p), Activity::Eating { .. })
        })
        .collect();
    if hungry.is_empty() {
        return None;
    }
    // Who already has food in hand, and what others are already taking to whom.
    let mut holding = std::collections::BTreeSet::new();
    for it in &w.items {
        if let ItemPlace::Carried(id) = it.place {
            if it.kind.is_food() {
                holding.insert(id);
            }
        }
    }
    let (mut brought, mut fetched) = (
        std::collections::BTreeSet::new(),
        std::collections::BTreeSet::new(),
    );
    for (j, o) in w.agents.iter().enumerate() {
        if let Activity::Giving { to, item, .. } = then(o) {
            if j != i {
                brought.insert(to);
                fetched.insert(item);
            }
        }
    }
    let kin = crate::feuds::kin(w, a.id);
    let (weight, to) = hungry
        .into_iter()
        .filter(|p| !holding.contains(&p.id) && !brought.contains(&p.id))
        .filter_map(|p| {
            let op = a.opinion_of(p.id);
            let ours =
                kin.contains(&p.id) || (op >= GIVE_FRIEND && !crate::feuds::across(w, a.id, p.id));
            (ours && nav.reach(me, p.pos)).then(|| {
                (
                    (GIVE_HUNGRY - p.needs.hunger) * 4.0 * (0.5 + op.clamp(0.0, 1.0)),
                    p,
                )
            })
        })
        .max_by(|x, y| x.0.total_cmp(&y.0).then(y.1.id.cmp(&x.1.id)))?;
    let carried = w
        .items
        .iter()
        .filter(|it| {
            it.kind.is_food()
                && it.place == ItemPlace::Carried(a.id)
                && w.reservations
                    .is_free_for(crate::work::ResKey::Item(it.id), a.id)
        })
        .max_by(|x, y| {
            x.kind
                .nutrition_hours()
                .total_cmp(&y.kind.nutrition_hours())
                .then(y.id.cmp(&x.id))
        });
    let (item, at) = match carried {
        Some(it) => (it.id, to.pos),
        None => {
            let (_, eaten) = spoken_for(w, i);
            w.items
                .iter()
                .filter_map(|it| match it.place {
                    ItemPlace::Ground(p) if it.kind.is_food() && !it.kind.is_cookable() => {
                        Some((it, p))
                    }
                    _ => None,
                })
                .filter(|(it, p)| {
                    p.dist(me) <= GIVE_FETCH
                        && a.knowledge
                            .get(Known::Item(it.id))
                            .is_some_and(|b| b.pos == *p)
                        && !fetched.contains(&it.id)
                        && eaten.get(&it.id).is_none_or(|n| it.count > *n)
                        && w.reservations
                            .is_free_for(crate::work::ResKey::Item(it.id), a.id)
                        && !crate::systems::hazards::under_water(w, *p)
                        && nav.reach(me, *p)
                })
                .min_by_key(|(it, p)| (p.dist(me), it.id))
                .map(|(it, p)| (it.id, p))?
        }
    };
    Some((weight, Goal::GiveFood(to.id, item, at)))
}

pub(super) fn spoken_for(
    w: &World,
    i: usize,
) -> (
    std::collections::BTreeSet<TilePos>,
    std::collections::BTreeMap<crate::ids::ItemId, u32>,
) {
    let a = &w.agents[i];
    let mut plants = std::collections::BTreeSet::new();
    let mut items: std::collections::BTreeMap<crate::ids::ItemId, u32> =
        std::collections::BTreeMap::new();
    for (j, o) in w.agents.iter().enumerate() {
        if j == i || !o.alive || o.species != crate::agents::Species::Person {
            continue;
        }
        let known = (a.community.is_some() && o.community == a.community)
            || (o.pos.z == a.pos.z && o.pos.dist(a.pos) <= 8);
        if !known {
            continue;
        }
        let act = match &o.activity {
            Activity::Going { then, .. } => &**then,
            other => other,
        };
        match act {
            Activity::Foraging { plant, .. } => {
                plants.insert(*plant);
            }
            Activity::Eating { item, .. } => *items.entry(*item).or_default() += 1,
            _ => {}
        }
    }
    (plants, items)
}

/// If asked to choose now, which orders could this person start? Observe
/// every accepted work option before ranking, including runners-up. As in
/// start_work, the plan must exist and all its leases must be available.
/// This snapshot ignores the round-robin budget and never commits a choice.
pub fn takeable(w: &World, i: usize) -> Vec<crate::work::DesignationId> {
    let a = &w.agents[i];
    let mut ids = Vec::new();
    if !a.alive
        || a.species != crate::agents::Species::Person
        || a.band.is_some()
        || w.creatures.shifted.iter().any(|x| x.0 == a.id)
    {
        return ids;
    }
    let tick = w.meta.tick;
    let mut r = stream(w.meta.seed, &[purpose::AGENT_DECISION, a.id.0 as u64, tick]);
    let stores: Vec<_> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| (c.id, crate::systems::settlement::food_days(w, c.id)))
        .collect();
    choose(
        w,
        i,
        &mut r,
        &stores,
        &mut None,
        None,
        ChoiceContext {
            census: Some(&mut ids),
            heat: &mut super::hazards::Heat::default(),
            ranking: &mut deliberation::Ranking::default(),
            need_break: None,
            homecoming: w.agents.iter().any(|o| {
                o.alive
                    && o.home_from_road > 0
                    && tick.saturating_sub(o.home_from_road) < GREET_WINDOW
            }),
            alarm: false,
        },
    );
    ids
}

fn choose(
    // scaffold: forces shade only while carrying ThoughtKind::Hot, outdoors, and over>4.0 C above comfort (flat 4 C).
    // scaffold: forces changing clothes only when clothes_wear<=0.25 && !night && !thirsty && rest_p<0.75 && hunger_p<0.55.
    // scaffold: forces once-a-day visit_key cooldown per bereaved entry, separate from the visit's 1-hour duration (A4-SOC-48) and the need gate (A4-SOC-47).
    // scaffold: forces evening hearth gathering only inside the fixed HEARTH_HOURS clock window && hunger_p<0.6 && rest_p<0.85.
    // scaffold: forces while news is owed, no other Talk goal is weighed (bringing_news skips the whole social pass).
    // scaffold: forces sleep opens at rest_p>0.92, night && rest_p>0.15, sick (ill>=0.4 && hunger_p<0.5), or "early" (roofless && rest_p>0.6 && temp >= 2.0 flat).
    // scaffold: forces under the single-target policy the first reachable source in iteration order wins (break at :3228), bypassing weight comparison.
    // scaffold: forces store-gathering opens only when (short \|\| provision) && !night.
    // scaffold: forces drink opens at thirst_p > 0.3/survive; walk cap jumps 60→120 tiles at thirst_p>0.7; foul water accepted only past 0.7.
    // scaffold: forces eat class opens only at hunger_p > 0.25/survive; night multiplier at hunger_p>0.45.
    // scaffold: forces baby visit limited by kin or .6 friendship cutoff.
    // scaffold: forces joy, grief and shame already modify talk.
    // scaffold: forces hunger pressure below .6 and rest below .85 to consider a visit.
    // scaffold: forces win requires an unpartnered eligible actor.
    // scaffold: forces watch_post() unconditionally returns Goal::Watch before goal scoring (unless threat::watch_pull is at or below zero).
    // scaffold: forces a.band.is_some() exits weighted deliberation into hard if/else (Loiter, thirst<0.45, hunger>0.55, rest<0.3, radius<=25).
    w: &World,
    i: usize,
    r: &mut rand_chacha::ChaCha8Rng,
    stores: &[(crate::ids::CommunityId, f32)],
    sleeping_places: &mut Option<SleepingPlaces>,
    mut trace: Option<&mut crate::why::Cycle>,
    ChoiceContext {
        mut census,
        heat,
        ranking,
        need_break,
        homecoming,
        alarm,
    }: ChoiceContext<'_>,
) -> Option<Goal> {
    if w.agents[i].band.is_some() {
        let g = choose_band(w, i, r);
        if crate::debuglog::enabled() {
            let chose = format!("{g:?}");
            let opts = vec![(chose.clone(), 0.0, true)];
            crate::debuglog::decision(w, w.agents[i].id.0, &chose, opts);
        }
        return g;
    }
    let a = &w.agents[i];
    let me = a.pos;
    let now = w.meta.tick;
    let nav = w.nav.as_ref()?;
    let hunger_p = 1.0 - a.needs.hunger;
    let rest_p = 1.0 - a.needs.rest;
    let social_p = 1.0 - a.needs.social;
    let night = a.rest_time_at(now);
    // Named for the night watch (OST-539): they stay up beside the stores while they weigh it
    // worth keeping (`threat::watch_pull`).
    if let Some(at) = crate::threat::watch_post(w, a, now) {
        if crate::threat::able_to_watch(w, a) && nav.reach(me, at) {
            return Some(Goal::Watch(at));
        }
    }
    // What would a normal person do here? (#415, rule 7, D56, FIXLOG 2026-10-27.) Nobody
    // wanders, loiters, talks or sits about while today's food, tomorrow's food or tonight's
    // shelter is not secured: leisure's weight falls to near nothing until it is, and the
    // walking left is a search with a direction (`Goal::Seek`), toward food or back to the group.
    let young = a.is_child(now);
    let hungry = hunger_p > 0.5;
    let days = a
        .community
        .and_then(|c| stores.iter().find(|s| s.0 == c))
        .map(|s| s.1);
    let Secured {
        thirsty,
        short,
        roofless,
        ..
    } = secured(w, a, days);
    let unsecured = thirsty || hungry || short || roofless;
    // Fresh through the portal, food, warmth and shelter come first (#392, QA 2026-10-26):
    // 1.5 on the day of the arrival, back to 1 as its shock fades; the survival-snap pole
    // runs a third stronger again (#395). The same urge divides leisure down below.
    let survive = crate::systems::strain::survival_urge(a, now);
    // While the arrival shock is fresh, the secured put leisure off too (#395, FIXLOG
    // 2026-11-01): the same urge that weights survival work up divides leisure down,
    // fading back to 1 as the shock does. The unsecured gate stays the stronger of the
    // two.
    let leisure = if unsecured {
        w.policy.unsecured
    } else {
        1.0 / survive
    };

    // A goal that means walking somewhere is only a choice if the walk can be made: commit
    // turns an unreachable target into a short loiter, and the same choice comes back after
    // it, so a goal that skipped the check could hold someone in place for days. Some goals
    // check for themselves (eating does); this is where every goal passes, so none can miss it.
    //
    // Work is enumerated in designation order. Pass its context along without a second linear
    // lookup per candidate or a change to the logged goal.
    let job = std::cell::Cell::<Option<&crate::work::Designation>>::new(None);
    let unreachable = |g: &Goal| -> Option<&'static str> {
        match g {
            Goal::Work(_) => {
                // An order on ground to be worked from beside it (a face of rock, a tree, a
                // patch to dig) is a choice only if somewhere to stand there can be reached,
                // as the planner will ask; a face buried in the rock has none, and the order
                // would be taken up and failed again and again.
                use crate::work::DesignationKind as K;
                let d = job.get()?;
                let beside = matches!(
                    d.kind,
                    K::Chop
                        | K::Mine
                        | K::Harvest
                        | K::DigEarth
                        | K::DigChannel
                        | K::Engrave
                        | K::ClearRoof
                        | K::Uproot
                );
                if beside && crate::work::planner::stand_tile(w, me, d.pos).is_none() {
                    Some("no way there they know of")
                } else {
                    None
                }
            }
            // A fire is fought from a place beside it, and for water from one beside the water
            // first, as the planner asks. A flame in plain view with no such place they can
            // reach (on an island, behind water too deep to cross) was taken up, failed and
            // taken up again for as long as it burned (#2062, D363).
            Goal::Respond(at, t) => {
                let way = if matches!(t, crate::mind::Technique::CarryWater) {
                    crate::work::planner::douse_route(w, me, *at).is_some()
                } else {
                    crate::work::planner::stand_tile(w, me, *at).is_some()
                };
                (!way).then_some("no way there they know of")
            }
            Goal::Search(_, t)
            | Goal::EatItem(_, t)
            | Goal::Forage(t)
            | Goal::SleepBed(_, t)
            | Goal::SleepUnder(t)
            | Goal::Talk(_, t)
            | Goal::Tell(_, t)
            | Goal::Wander(t)
            | Goal::Seek(t)
            | Goal::Revisit(t)
            | Goal::Investigate(t, _)
            | Goal::Stock(t)
            | Goal::Shade(t)
            | Goal::Warm(t)
            | Goal::Flee(t)
            | Goal::Confront(_, t)
            | Goal::Welcome(_, t)
            | Goal::Gather(t)
            | Goal::Tend(_, t)
            | Goal::Drink(t, _)
            | Goal::VisitGrave(t, _)
            | Goal::LookAtGrave(t)
            | Goal::Chore(_, t)
            | Goal::Answer(_, t)
            | Goal::GiveFood(_, _, t)
            | Goal::StudyThin(t) => destination_veto(w, a, g, *t),
            _ => None,
        }
    };
    let reachable = |g: &Goal| unreachable(g).is_none();
    // Feelings lean the choice, never make it (docs/design-feelings.md step 3): each a
    // multiplier between 0.7 and 1.4 on what the goal already scores.
    let feels = {
        use crate::mind::feelings::FeelingKind as F;
        let f = &a.feelings;
        [
            f.of(F::Fear),
            f.of(F::Grief),
            f.of(F::Anger),
            f.of(F::Joy),
            f.of(F::Awe),
            f.of(F::Shame),
        ]
    };
    // What the mourner can know of another's grief, not what that person feels (they cannot
    // read it): they think well of them, or saw or were told of the death of someone they
    // both lost (`accounts::knows_fellow_mourner`).
    let shares_grief = |o: crate::ids::AgentId| {
        a.opinion_of(o) > 0.6 || crate::accounts::knows_fellow_mourner(w, a, o)
    };
    let lean = |g: &Goal| -> f32 {
        let [fear, grief, anger, joy, awe, shame] = feels;
        let m = match g {
            Goal::Flee { .. } => 1.0 + 0.4 * fear,
            Goal::Confront { .. } | Goal::Avenge { .. } => 1.0 + 0.4 * anger - 0.3 * fear,
            // OST-251: grief is shared. A mourner is drawn to one they know lost the same dead
            // (they saw or were told of the death, and the other was the dead's kin), or whom
            // they think well of (opinion over 0.6), where grief otherwise quietens every talk
            // alike. That one arm may reach 1.6 (docs/design-feelings.md section 5).
            Goal::Talk(o, _) if grief > 0.0 && shares_grief(*o) => {
                1.0 + 0.3 * joy + 0.6 * grief - 0.3 * shame
            }
            Goal::Talk { .. } => 1.0 + 0.3 * joy - 0.3 * grief - 0.3 * shame,
            Goal::SleepBed { .. } | Goal::Warm { .. } => 1.0 + 0.2 * grief + 0.1 * fear,
            Goal::StudyThin { .. } | Goal::Study { .. } => 1.0 + 0.4 * awe - 0.2 * fear,
            Goal::Wander { .. } => 1.0 - 0.3 * fear + 0.2 * shame,
            Goal::Work { .. } | Goal::Chore { .. } => 1.0 - 0.15 * grief - 0.15 * shame,
            _ => 1.0,
        };
        let top = match g {
            Goal::Talk(o, _) if grief > 0.0 && shares_grief(*o) => 1.6,
            _ => 1.4,
        };
        let m = m.clamp(0.7, top);
        // OST-252: anger at the very person keeps one from seeking them out, below the band
        // above. A quarrel's anger (0.4 by temperament, so 0.2 to 0.6) starts at the floor,
        // 0.3; as it fades the lean lets go, and they come round within about a day.
        match g {
            Goal::Talk(o, _) => {
                let n = a
                    .feelings
                    .toward(crate::mind::feelings::FeelingKind::Anger, *o);
                (m * (1.0 - 2.5 * n)).max(0.3)
            }
            _ => m,
        }
    };
    let gate = |g: &Goal| {
        if g.is_leisure() {
            leisure
        } else {
            1.0
        }
    };
    // Food others are already set on is not a choice (#553): see `spoken_for`.
    let (picked, eaten) = spoken_for(w, i);
    let free = |g: &Goal| match g {
        Goal::Forage(p) | Goal::Stock(p) => !picked.contains(p),
        // Nor a stack someone's work has claimed (a hauler is coming for it): it is carried
        // off before they get there and the meal fails as "food moved".
        Goal::EatItem(id, at)
            if *at != me
                && !w
                    .reservations
                    .is_free_for(crate::work::ResKey::Item(*id), a.id) =>
        {
            false
        }
        Goal::EatItem(id, _) => eaten.get(id).is_none_or(|n| {
            w.items
                .iter()
                .find(|it| it.id == *id)
                .is_some_and(|it| matches!(it.place, ItemPlace::Carried(_)) || it.count > *n)
        }),
        _ => true,
    };
    // The Why? lens (#567): with this person traced, every option is written down with its
    // terms and, when it was not a choice, why not. The checks below are pure, so the choice
    // is the same traced or not.

    // What judging a quarrel afterwards taught them (#568, mind/conscience.rs): a regretted
    // quarrel makes them readier to tend and seek out that person, a rationalised one slower;
    // bounded and fading, 1 for everyone else.
    let learned = |g: &Goal| match g {
        Goal::Tend(id, _) | Goal::Talk(id, _) => a.conscience.help_toward(*id, now),
        _ => 1.0,
    };
    // What their mood does to the weight of an option (#885): the Why? lens's slot for the
    // inner-life lean that #886 onward fills. 1 for every goal for now, so no score changes.
    let spirits = |_g: &Goal| -> f32 { 1.0 };
    // What a disposition does to the weight of an option (#906): the Why? lens's slot for the
    // terms that later slices move out of `base` (`talk_weight`) one at a time.
    // Loiter's floor is the first (#907): the hardest worker now stands about less.
    // Work's weight is the next (#908): withdrawn since a breakdown still zeroes it.
    let work_w = if a.withdrawn_until > now {
        0.0
    } else {
        a.work_weight()
    };
    let expressed = a.current_dispositions().unwrap_or_default();
    let temperament = |g: &Goal| -> f32 {
        match g {
            Goal::Loiter => a.loiter_weight(),
            // #1760: a cheerful person is the one who stops for a word.
            Goal::Talk(..) => a.cheer_weight(),
            // #1758: when the stores run short, the hard workers are the first out with a
            // basket.
            Goal::Stock(_) => a.stock_weight(),
            // #1759: the self-reliant sit at the hearth less and wander more; both are
            // leisure goals, survival goals are untouched.
            Goal::Gather(_) => 1.2 - 0.4 * a.independence(),
            Goal::Wander(_) => 0.8 + 0.4 * a.independence(),
            // #1761 on top of #908: the orderly keep the stores and the pot; a haul or a cook
            // order weighs more the tidier they are, times Work's own weight.
            Goal::Work(_) => {
                let order = match job.get() {
                    Some(d)
                        if matches!(
                            d.kind,
                            crate::work::DesignationKind::Haul | crate::work::DesignationKind::Cook
                        ) =>
                    {
                        a.order_weight()
                    }
                    _ => 1.0,
                };
                work_w * order
            }
            _ => 1.0,
        }
    };
    // Every option weighed, for the debug log (#565); None, and so free, when it is off.
    let mut log = (census.is_none() && crate::debuglog::enabled()).then(Vec::new);
    let mut consider = |base: f32, g: Goal| {
        if need_break.is_some_and(|needs| !needs.permits(w, &g)) {
            return;
        }
        // Use the current designation directly. Non-work goals have no job or fear penalty.
        let (emotion, held, taught, fear, mood, disposition) = (
            lean(&g),
            gate(&g),
            learned(&g),
            job.get()
                .map_or(1.0, |d| crate::fears::lean_for_order(w, a, d, days)),
            spirits(&g),
            temperament(&g),
        );
        let vocation = match &g {
            Goal::Stock(_) => crate::vocation::fit(w, i, crate::vocation::Trade::Gatherer),
            Goal::Talk(..) => crate::vocation::fit(w, i, crate::vocation::Trade::Speaker),
            _ => 1.0,
        };
        let raw = base
            * emotion
            * held
            * taught
            * fear
            * mood
            * disposition
            * vocation
            * flood_reluctance(w, a, &g);
        let offer = deliberation::evaluate(w, i, &g, raw, held, job.get(), expressed);
        let score = offer.score;
        // Nor is the gate's ground under water or flooding (#415, safety first).
        let wet = match &g {
            Goal::Seek(t)
            | Goal::Revisit(t)
            | Goal::Investigate(t, _)
            | Goal::Stock(t)
            | Goal::SleepUnder(t)
            | Goal::Shade(t) => unsafe_ground(w, *t),
            // The cold's fire in the flood's way is weighed (`flood_reluctance`); only water
            // itself bars it.
            Goal::Warm(t) if by_a_fire(w, *t) => {
                w.grid.get(*t).is_water() || crate::systems::hazards::under_water(w, *t)
            }
            Goal::Warm(t) => unsafe_ground(w, *t),
            _ => false,
        };
        // Some policies defer planning until after ranking. A stranded cooking
        // order must not take the place of another usable fire in that ranking.
        let rejected = unreachable(&g)
            .or_else(|| {
                let d = job.get()?;
                if d.kind == crate::work::DesignationKind::Cook {
                    // Check a present fire here. A missing station still follows
                    // the policy's planning path, including late failure on replay.
                    crate::work::planner::hearth_at(w, d.pos)?
                        .hearth_status(&w.grid)
                        .err()
                } else {
                    None
                }
            })
            .or((w.policy.intentions
                && a.intent.blocked(offer.target, now)
                && !deliberation::protective(&g))
            .then_some("recent failed approach"))
            .or(wet.then_some("the ground there is under water"))
            .or((!free(&g)).then_some("someone else is already at it"))
            .or((score <= 0.0).then_some(
                if matches!(g, Goal::Work(_)) && a.withdrawn_until > now {
                    "off work since they broke down"
                } else {
                    "weighs nothing now"
                },
            ));
        if let Some(c) = trace.as_deref_mut() {
            let (cycle, what) = goal_words(w, i, &g);
            c.options.push(crate::why::Considered {
                cycle,
                what,
                base,
                emotion,
                gate: held,
                learned: taught,
                fear,
                spirits: mood,
                temperament: disposition,
                vocation,
                work_site: job.get().map(|d| d.pos),
                terms: offer.terms,
                recall: offer.recall,
                duration: offer.duration,
                risk: offer.risk,
                score,
                rejected,
                chosen: false,
            });
        }
        if let Some(t) = log.as_mut() {
            let detail = if w.policy.version >= 2 {
                serde_json::json!({
                  "target":offer.target,"aim":offer.aim,"belief":g.evidence(w,i),
                  "duration_ticks":offer.duration,"risk":offer.risk,"rejected":rejected,
                  "base":base,"emotion":emotion,"gate":held,"learned":taught,"fear":fear,
                  "mood":mood,"temperament":disposition,"vocation":vocation,"terms":offer.terms,"recall":offer.recall
                })
            } else {
                serde_json::Value::Null
            };
            t.push((format!("{g:?}"), score, rejected.is_none(), detail));
        }
        if let Some(ids) = census.as_deref_mut() {
            if let Some(d) = job.get().filter(|_| rejected.is_none()) {
                if crate::work::planner::plan_for(w, a.id, d)
                    .is_some_and(|p| p.keys.iter().all(|&k| w.reservations.is_free_for(k, a.id)))
                {
                    ids.push(d.id);
                }
            }
        }
        ranking.consider(offer, g, rejected.is_none(), w.autonomy_metrics.enabled);
    };
    let dist_discount = |to: TilePos| 1.0 / (1.0 + me.dist(to) as f32 / w.policy.distance_scale);
    // The cold they are in, weighed against the walk (#467, FIXLOG 2026-10-29): below
    // their comfort every hour out costs warmth (hazards.rs cold_step), so a long food
    // trip in a hard cold is worth less the farther and colder it is. Current
    // temperature and their own body only — no forecast of tomorrow's weather. The cold
    // is where they are (#268): the heights count colder than the valley floor.
    let cold = (a.species_def().climate.comfort_c[0] - a.hardened - w.temp_at(me)).max(0.0);
    // OST-475. This is the extra effort of the trip a person is considering,
    // independent of the cost of distance everyone already pays. No path search
    // or change to what they can reach. Keep urgent food ahead of routine work.
    let moving = a.body.capacities().moving;
    let trip_effort = |to: TilePos| {
        if moving >= 1.0 {
            1.0
        } else {
            1.0 / (1.0 + me.dist(to) as f32 * (1.0 - moving) / 10.0)
        }
    };
    let cold_trip = |to: TilePos| 1.0 / (1.0 + cold * me.dist(to) as f32 / 60.0);
    if !w.bands.is_empty() {
        consider_bands(w, i, &mut consider);
    }
    // A cry from one of their own (OST-464, D117): toward it, by how hard it pulls (their own
    // child, their warmth, how loud it came; `perceive::cry_pull`). Above a night's sleep for
    // a child's cry near at hand, and above most of a day's work for any.
    if let Some(c) = a.heard_cry {
        if now.saturating_sub(c.tick) <= crate::systems::perceive::CRY_WINDOW {
            consider(CRY_BASE * c.pull, Goal::Answer(c.who, c.at));
        }
    }

    let mut available_food = false;
    // Eat: known food items on the ground (or carried), else a known fruiting plant. The
    // newly arrived eat and gather sooner.
    if hunger_p > 0.25 / survive {
        // Eat before bed: at night a half-empty stomach outranks sleep.
        let urgency = hunger_p
            * hunger_p
            * 3.0
            * survive
            * if hunger_p > 0.5 { 2.0 } else { 1.0 }
            * if night && hunger_p > 0.45 { 1.6 } else { 1.0 };
        let mut meals = Shortlist::new(w.policy.multiple_targets);
        // Walking to a remembered stack and validating it are different
        // decisions. In learning mode even an empty tile may be worth a look
        // until the person has been there and seen the contradiction.
        let mut carried = Vec::new();
        let mut meal = |id, kind: crate::items::ItemKind, p, confidence: Option<f32>| {
            if let Some(confidence) = confidence {
                // No food in a flooded cellar is worth drowning for (#415).
                if !nav.reach(me, p) || crate::systems::hazards::under_water(w, p) {
                    return;
                }
                let g = Goal::EatItem(id, p);
                if (w.policy.multiple_targets || w.policy.learning) && (!free(&g) || !reachable(&g))
                {
                    return;
                }
                let liking = a.memories.bias(MemKind::Meal, Subject::Food(kind))
                    * crate::systems::culture::food_factor(w, a, kind);
                meals.offer(
                    urgency
                        * confidence
                        * dist_discount(p)
                        * (0.6 + kind.nutrition_hours() / 10.0)
                        * liking,
                    g,
                    false,
                    &mut consider,
                );
            } else {
                // Already carrying this lot saves a walk, but doesn't undo
                // this person's decision about eating that kind of food.
                let preference = crate::systems::culture::food_factor(w, a, kind);
                meals.offer(
                    urgency * 1.3 * preference,
                    Goal::EatItem(id, me),
                    true,
                    &mut consider,
                );
            }
            available_food = true;
        };
        for it in &w.items {
            if !it.kind.is_food() {
                continue;
            }
            match it.place {
                ItemPlace::Carried(id) if id == a.id => {
                    if w.policy.learning {
                        carried.push(it.id);
                    }
                    meal(it.id, it.kind, me, None);
                }
                ItemPlace::Ground(p) if !w.policy.learning => {
                    if let Some(b) = a.knowledge.get(Known::Item(it.id)) {
                        meal(it.id, it.kind, p, Some(b.confidence));
                    }
                }
                _ => {}
            }
        }
        if w.policy.learning {
            for (k, b) in a.knowledge.iter_kind(|k| matches!(k, Known::Item(_))) {
                let Known::Item(id) = *k else { continue };
                if carried.contains(&id) {
                    continue;
                }
                let mut kinds = crate::items::COOKABLE
                    .into_iter()
                    .chain([crate::items::ItemKind::Meal]);
                if let Some(kind) = kinds.find(|k| *k as u16 == b.tag) {
                    meal(
                        id,
                        kind,
                        b.pos,
                        Some(crate::experience::confidence(w, *k, b)),
                    );
                }
            }
        }
        meals.submit(&mut consider);
        let mut forage = Shortlist::new(w.policy.multiple_targets);
        for (k, b) in crate::plants::food_memories(a) {
            if let Known::FoodPlant(p) = k {
                if nav.reach(me, *p) {
                    let skill = 0.8 + a.skills.level(crate::mind::Skill::Foraging) / 40.0;
                    // What happened here last time counts as much as what grows here now.
                    let feel = a.memories.bias(MemKind::Meal, Subject::Place(*p))
                        * a.place_multiplier(*p, now);
                    // Those who learned to keep what they have in hunger go looking sooner.
                    let keep = a.beliefs.weight(crate::mind::beliefs::Topic::Hunger, 1.0);
                    let g = Goal::Forage(*p);
                    if (w.policy.multiple_targets || w.policy.learning)
                        && (!free(&g) || !reachable(&g))
                    {
                        continue;
                    }
                    available_food = true;
                    forage.offer(
                        urgency
                            * 0.9
                            * crate::experience::confidence(w, *k, b)
                            * dist_discount(*p)
                            * skill
                            * feel
                            * keep
                            * cold_trip(*p)
                            * if hungry { 1.0 } else { trip_effort(*p) },
                        g,
                        false,
                        &mut consider,
                    );
                }
            }
        }
        forage.submit(&mut consider);
    }
    // Drink (#433): water before food. The nearest shore or well they can walk to; a day
    // and a half without it kills, so thirst presses harder than hunger at the same need.
    let thirst_p = 1.0 - a.needs.thirst;
    if thirst_p > 0.3 / survive {
        // Twice eating's weight (#415: water before food), so the walk to water wins over a
        // meal in hand when both are as pressing.
        let urgency = thirst_p
            * thirst_p
            * 6.0
            * survive
            * if thirst_p > 0.5 { 2.0 } else { 1.0 }
            * if night && thirst_p > 0.45 { 1.6 } else { 1.0 };
        // Parched, they will walk twice as far for it. The water is chosen by what they
        // know of it (#453 part 4, FIXLOG 2026-10-30): a pond they remember salt is never
        // worth the walk, one they remember foul only when thirst passes desperation (0.7,
        // the parched mark above) — or nothing they could believe fresh stands in reach.
        let reach = if thirst_p > 0.7 { 120 } else { 60 };
        let mut water = Shortlist::new(w.policy.multiple_targets);
        for s in crate::water::drink_choices(w, i, me, reach, &a.knowledge, thirst_p > 0.7) {
            let key = Known::Water(s.source);
            let confidence = if w.policy.learning {
                // An unknown bank may still save a thirsty person. Prefer fresh evidence.
                a.knowledge.get(key).map_or(0.9, |b| {
                    0.7 + 0.3 * crate::experience::confidence(w, key, b)
                })
            } else {
                1.0
            };
            let g = Goal::Drink(s.stand, s.drink_from);
            if !w.policy.multiple_targets || reachable(&g) {
                water.offer(
                    urgency * dist_discount(s.stand) * confidence,
                    g,
                    false,
                    &mut consider,
                );
            }
            if !w.policy.multiple_targets {
                break;
            }
        }
        // scaffold: forces flat distance clamps (Talk 14, provision 14, Tend 25, Mend/Sweep 30, Revisit 40, Avenge 50 tiles) and search/wander need gates (hunger_p>0.4 without known food, camp….
        water.submit(&mut consider);
    }
    // Tomorrow's food (#415): with the stores under two days, those who know where food grows
    // go and gather it even before they are hungry; one not hungry leaves what they gathered
    // on the ground for the store (act.rs).
    let provision = crate::cooperation::gathering(w, i);
    if (short || provision) && !night {
        let mut stock = Shortlist::new(w.policy.multiple_targets);
        for (k, b) in crate::plants::food_memories(a) {
            if let Known::FoodPlant(p) = k {
                if nav.reach(me, *p) {
                    let skill = 0.8 + a.skills.level(crate::mind::Skill::Foraging) / 40.0;
                    if provision && !short && me.dist(*p) > 14 {
                        continue;
                    }
                    let g = Goal::Stock(*p);
                    if !w.policy.multiple_targets
                        || (free(&g) && reachable(&g) && !unsafe_ground(w, *p))
                    {
                        stock.offer(
                            (if provision && me.dist(*p) <= 14 {
                                1.7
                            } else {
                                0.9
                            }) * crate::experience::confidence(w, *k, b)
                                * dist_discount(*p)
                                * skill
                                * cold_trip(*p)
                                * if hungry { 1.0 } else { trip_effort(*p) },
                            g,
                            false,
                            &mut consider,
                        );
                    }
                }
            }
        }
        stock.submit(&mut consider);
    }
    // Night is near with no bed known and no roof overhead: go under the community's roof if
    // there is one (#415); else the work of shelter weighs more (below).
    let wet_weather = crate::houses::individual_plans(w) && w.weather.sky.wet();
    let wants_cover = wet_weather || (crate::houses::individual_plans(w) && damp_after_rest(a));
    let exposed = wants_cover && !rain_cover(w, me);
    let dry_spot = if exposed && (a.wet > 0.0 || night || rest_p > 0.6 || a.body.ill() >= 0.4) {
        nearby_cover(w, a)
    } else {
        None
    };
    if let Some(t) = dry_spot {
        // Short-term shelter competes with work and food. Sleep gets its own
        // destination below, so taking cover need not waste an hour loitering.
        // A soaked sleeper may wake past the point of wanting another sleep.
        // Let them take cover without sending a rested person back to bed.
        if (!night && rest_p <= 0.6 && a.wet > 0.0) || (night && rest_p <= 0.15 && a.wet >= 0.35) {
            consider((0.6 + a.wet) * dist_discount(t), Goal::Warm(t));
        }
    }
    if roofless && dry_spot.is_none() {
        let roofs = a
            .community
            .and_then(|c| w.communities.iter().find(|x| x.id == c))
            .into_iter()
            .flat_map(|c| &c.house_sites)
            .filter_map(|o| crate::houses::heart(&crate::houses::plan(w, *o).floor))
            .filter(|p| {
                w.grid.walkable(*p) && crate::systems::hazards::indoors(w, *p) && nav.reach(me, *p)
            });
        let found = if w.policy.multiple_targets {
            let mut shelter = Shortlist::new(true);
            let mut found = false;
            for t in roofs {
                let g = Goal::Warm(t);
                if reachable(&g) && !unsafe_ground(w, t) {
                    found = true;
                    shelter.offer(
                        1.3 * dist_discount(t).max(0.5) * a.place_multiplier(t, now),
                        g,
                        false,
                        &mut consider,
                    );
                }
            }
            shelter.submit(&mut consider);
            found
        } else if let Some(t) = roofs.min_by_key(|p| p.dist(me)) {
            consider(1.3 * dist_discount(t).max(0.5), Goal::Warm(t));
            true
        } else {
            false
        };
        if !found {
            if let Some(home) = a
                .community
                .and_then(|c| w.communities.iter().find(|x| x.id == c))
                .map(|c| c.home)
                .filter(|h| me.dist(*h) > SETTLE_RANGE && w.grid.walkable(*h))
            {
                // No roof to go to: bed down at the camp with the others, not out alone.
                consider(1.0, Goal::Seek(edge_of_camp(w, home, me, SETTLE_RANGE / 2)));
            }
        }
    }
    // Keep together while unsecured (#415): one far from their camp with nothing secured walks
    // back toward it rather than on alone.
    if unsecured && !young {
        if let Some(home) = a
            .community
            .and_then(|c| w.communities.iter().find(|x| x.id == c))
            .map(|c| c.home)
        {
            let d = me.dist(home);
            if d > GROUP_RANGE && w.grid.walkable(home) {
                consider(
                    0.5 + d as f32 / 80.0,
                    Goal::Seek(edge_of_camp(w, home, me, GROUP_RANGE / 2)),
                );
            }
        }
    }
    // Cold: get to a lit hearth or indoors before anything else but hunger. The gate is
    // the cold they are in against their own comfort, not a flat 2 C: warmth drains in
    // the whole band below comfort, so the goal opens there too, and the harder the cold,
    // the sooner it opens (#467, FIXLOG 2026-10-29).
    if let Some(gate) = warm_gate(w, a, heat) {
        let target = w
            .structures
            .iter()
            // A hearth or a campfire they know of (seen, or told): not every fire there is. It
            // must give heat now (finished, lit, not under water) and have a side to stand at
            // that they can reach (#1627): the nearest such one, not the nearest of all.
            .filter(|s| s.gives_heat(&w.grid) && a.knowledge.get(Known::Structure(s.id)).is_some())
            .filter_map(|s| warming_stance(w, nav, me, s.pos).map(|p| (s.pos.dist(me), p)))
            .filter(|(_, p)| {
                a.work_cooldowns
                    .get(&no_way_key(*p))
                    .is_none_or(|until| *until <= w.meta.tick)
            })
            // The nearest, but one clear of the flood before one they would not stay by.
            .min_by_key(|(d, p)| (super::hazards::flood_outweighs_cold(w, a, *p), *d))
            .map(|(_, p)| p)
            .or_else(|| {
                // If already under cover, do not keep walking to the roof
                // that failed to keep this person warm.
                if super::hazards::indoors(w, me) {
                    return None;
                }
                a.community
                    .and_then(|c| w.communities.iter().find(|x| x.id == c))
                    .and_then(|c| {
                        c.house_sites
                            .iter()
                            .filter_map(|o| crate::houses::heart(&crate::houses::plan(w, *o).floor))
                            .filter(|p| {
                                w.grid.walkable(*p)
                                    && crate::systems::hazards::indoors(w, *p)
                                    && nav.reach(me, *p)
                                    // A roof they just found no way to is not tried again
                                    // while they freeze: the next roof, or the camp, is
                                    // (FROZE-2).
                                    && a.work_cooldowns
    .get(&no_way_key(*p))
    .is_none_or(|until| *until <= w.meta.tick)
                            })
                            .min_by_key(|p| p.dist(me))
                    })
            });
        if let Some(t) = target {
            consider(
                (2.5 + (gate - a.needs.warmth) * 5.0) * survive,
                Goal::Warm(t),
            );
        } else if a.needs.warmth < 0.25 {
            // Cold with no fire or roof to go to: pieces of firewood in hand and the know-how
            // to light them make a small fire beside where they stand. The nearer the camp, the
            // more the walk wins; the farther, the more the fire does; a novice lights
            // badly (FROZE-3c slice 2).
            let pieces: u32 = w
                .items
                .iter()
                .filter(|it| {
                    it.kind == crate::items::ItemKind::Firewood
                        && it.place == ItemPlace::Carried(a.id)
                })
                .map(|it| it.count)
                .sum();
            let bed = (pieces > 0
                && !w.grid.over_head(me)
                && w.grid.walkable(me)
                && !crate::systems::hazards::in_floods_way(w, me)
                && !crate::systems::hazards::indoors(w, me))
            .then(|| fire_bed(w, me))
            .flatten();
            if let Some(bed) = bed {
                let to_camp = a
                    .community
                    .and_then(|c| w.communities.iter().find(|x| x.id == c))
                    .map_or(32, |c| c.home.dist(me));
                // scaffold: forces the pull of lighting a fire where they stand: 1.8 (a walk's worth) times ignition know-how (0.2 for a novice, plus a tenth per cooking level, to 1), times fuel (a third per piece to 1), times distance to camp over 16 tiles, between 0.3 and 1.6.
                let know_how = (0.2 + a.skills.level(crate::mind::Skill::Cooking) / 10.0).min(1.0);
                let fuel = (pieces as f32 / 3.0).min(1.0);
                let far = (to_camp as f32 / 16.0).clamp(0.3, 1.6);
                consider(1.8 * survive * know_how * fuel * far, Goal::LightFire(bed));
            }
        }
        if target.is_none() && a.needs.warmth < 0.25 {
            // No lit hearth or roof they know of: walk back toward the camp and the
            // others; close bodies lose less warmth (hazards.rs huddling). #467.
            if let Some(home) = a
                .community
                .and_then(|c| w.communities.iter().find(|x| x.id == c))
                .map(|c| c.home)
                .filter(|h| w.grid.walkable(*h))
            {
                // The edge of camp on their side. When the camp is in a flood's way (the flood
                // that put the hearth out), the nearest dry ground round it that they can reach
                // instead, where the others will have gone: people with no fire go toward the
                // group and the old place, not stand still in the cold (FROZE-2/3, seed 5).
                let edge = edge_of_camp(w, home, me, GROUP_RANGE / 2);
                let dry = |p: &TilePos| {
                    w.grid.walkable(*p)
                        && !crate::systems::hazards::in_floods_way(w, *p)
                        && !unsafe_ground(w, *p)
                        && nav.reach(me, *p)
                        && a.work_cooldowns
                            .get(&no_way_key(*p))
                            .is_none_or(|until| *until <= w.meta.tick)
                };
                let stand = if dry(&edge) {
                    edge
                } else {
                    // scaffold: forces the search for dry ground round a flooded camp to rings 2, 4, ... 16 tiles out in eight directions, nearest ring first.
                    (1..=8)
                        .flat_map(|k| {
                            let r = 2 * k;
                            [
                                (r, 0),
                                (-r, 0),
                                (0, r),
                                (0, -r),
                                (r, r),
                                (-r, r),
                                (r, -r),
                                (-r, -r),
                            ]
                            .map(|(dx, dy)| w.grid.surface(home.x + dx, home.y + dy))
                        })
                        .find(dry)
                        .unwrap_or(edge)
                };
                consider(1.8 * survive, Goal::Seek(stand));
            }
        }
    }
    if a.thoughts.has(crate::mind::ThoughtKind::Hot)
        && !a.activity.is_asleep()
        && !super::hazards::indoors(w, me)
    {
        let over = w.temp_at(me) - a.species_def().climate.comfort_c[1];
        if over > 4.0 {
            if let Some(to) = nearby_shade(w, a) {
                consider((1.0 + over / 8.0) * survive, Goal::Shade(to));
            }
        }
    }
    // Fire: whoever sees it decides what to do by what they know and what they believe.
    // Nobody is sent; taking it up is their own undertaking (design-organic.md section 3).
    let owns_something = w.designations.iter().any(|x| {
        // A pending change of clothes should not stand in the way of
        // putting out a fire or helping someone.
        if matches!(x.kind, DesignationKind::TakeUp(_)) {
            return false;
        }
        // A fire in sight (`alarm`) stops them: what they own no longer shuts them out of it,
        // except an open order to fight a fire, which still counts, so someone already on the
        // way to a fire keeps that order and takes no second one.
        if alarm && !matches!(x.kind, DesignationKind::Douse | DesignationKind::BeatOut) {
            return false;
        }
        !x.done && x.owner == Some(a.id) && !(w.policy.projects && crate::initiative::is_project(x))
    });
    {
        use crate::mind::beliefs::Topic;
        use crate::mind::Technique;
        let near_fire = w
            .fires
            .iter()
            .map(|f| f.pos)
            // A warning or an old sighting is not a view of a live flame.
            .filter(|&p| super::hazards::can_locate_flame(w, a, p))
            .min_by_key(|p| p.dist(me));
        if let Some(fp) = near_fire {
            let run = a.beliefs.weight(Topic::Fire, 1.0);
            let fight = a.beliefs.weight(Topic::Fire, -1.0);
            let knows_beat = a.techniques.knows(Technique::BeatFlames);
            let knows_water = a.techniques.knows(Technique::CarryWater);
            if fp.dist(me) <= super::hazards::FIRE_WARY {
                let (mut dx, mut dy) = ((me.x - fp.x).signum(), (me.y - fp.y).signum());
                if dx == 0 && dy == 0 {
                    dx = 1;
                    dy = 0;
                }
                if let Some(to) = flee_stand(w, nav, me, (dx, dy)) {
                    let fear = if knows_beat || knows_water { 0.8 } else { 1.3 };
                    consider(1.5 * run * fear, Goal::Flee(to));
                }
            }
            if !owns_something {
                let open_ground = w.grid.get(fp).shape != crate::world::Shape::Wall;
                if knows_water && crate::systems::settlement::water_source_near(w, fp, 25).is_some()
                {
                    consider(
                        (1.5 + 0.6 * a.techniques.skill(Technique::CarryWater)) * fight,
                        Goal::Respond(fp, Technique::CarryWater),
                    );
                }
                if open_ground {
                    if knows_beat {
                        consider(
                            (1.45 + 0.6 * a.techniques.skill(Technique::BeatFlames)) * fight,
                            Goal::Respond(fp, Technique::BeatFlames),
                        );
                    } else if !knows_water
                        && (a.traits.has(crate::mind::Trait::Curious)
                            || a.traits.has(crate::mind::Trait::Industrious))
                    {
                        // Never done it, but someone has to: they might try.
                        consider(0.9 * fight, Goal::Respond(fp, Technique::BeatFlames));
                    }
                }
            }
        }
    }
    // The hurt and the sick: someone who knows a poultice may choose to tend them, and anyone
    // well may nurse their own family without one (#418: on seed 3 three died of a fever in
    // 23 to 32 days and were never tended).
    let healer = (a.techniques.knows(crate::mind::Technique::Poultice)
        || a.duties.held.contains(&crate::society::Role::Healer))
        && w.items
            .iter()
            .any(|it| it.kind == crate::items::ItemKind::Poultice);
    let kin = |p: &crate::agents::Agent| {
        a.partner == Some(p.id)
            || p.mother == Some(a.id)
            || p.father == Some(a.id)
            || a.mother == Some(p.id)
            || a.father == Some(p.id)
    };
    if !owns_something && !a.body.needs_care() && !a.is_child(now) {
        // Medicine they carry or know where to fetch, for a wound nobody has treated: worth the
        // walk to someone lying hurt even just after another has nursed them (#198).
        let brings_medicine = |p: &crate::agents::Agent| {
            healer
                && p.body.wants_medicine()
                && crate::work::planner::has_or_knows_of(w, a.id, crate::items::ItemKind::Poultice)
        };
        let is_down = |p: &crate::agents::Agent| matches!(p.activity, Activity::Down { .. });
        // Someone lying hurt is worth going to however light the wound, once they are known to be
        // lying there (#198).
        let worth_going = |p: &crate::agents::Agent| {
            if is_down(p) {
                knows_down(w, i, p) && (down_visit_due(p, now) || brings_medicine(p))
            } else {
                // Bleeding on inside is still worth a visit after the wound has eased
                // under the care line (#1660).
                p.body.needs_tending() && p.tended_until < now
            }
        };
        let patients = w.agents.iter().filter(|p| {
            p.alive
                    && p.id != a.id
                    // One who regrets a quarrel with them goes to make amends (#568).
                    && (healer
                        || kin(p)
                        || a.conscience.help_toward(p.id, now) > AMENDS)
                    && p.community.is_some()
                    && p.community == a.community
                    && worth_going(p)
                    // Up or down a stair as well as across, where a way leads (#439: the sick
                    // below were never looked for from the ground, and a tending was chosen for
                    // the sick no way led to, 825 times on seed 4).
                    && (p.pos.x - me.x).abs().max((p.pos.y - me.y).abs()) <= 25
                    && nav.reach(me, p.pos)
                    && !w
                        .designations
                        .iter()
                        .any(|d| !d.done && d.kind == crate::work::DesignationKind::Tend(p.id))
        });
        let skill = a.techniques.skill(crate::mind::Technique::Poultice);
        let care = |p: &crate::agents::Agent| {
            let family = if kin(p) { w.policy.kinship } else { 0.0 };
            // Care starts at .4 illness. A rapidly worsening condition can
            // outweigh kinship, even when the other patient is nearer.
            let urgent = if w.policy.multiple_targets {
                (p.body.ill().max(p.body.worst_wound()) - 0.4).max(0.0)
            } else {
                0.0
            };
            // Someone lying hurt outweighs ordinary work, though not fleeing a fire (#198).
            // scaffold: forces the same lift however badly they are hurt and whoever else is with
            // them; to be weighed by how bad it looks, the way there and the danger (W1169).
            let down = match (is_down(p), kin(p)) {
                (true, true) => 1.5,
                (true, false) => 1.0,
                (false, _) => 0.0,
            };
            (1.1 + 0.5 * skill + family + urgent + down) * dist_discount(p.pos)
        };
        if w.policy.multiple_targets {
            let mut options = Shortlist::new(true);
            for p in patients {
                let g = Goal::Tend(p.id, p.pos);
                if !reachable(&g) {
                    continue;
                }
                // Seeing them now or a recent sighting in the same place
                // suffices. A moving patient cannot be tracked by id alone; one lying hurt
                // doesn't move, and is only here if they are known to lie there.
                if w.policy.learning && !is_down(p) && !located(w, i, p) {
                    continue;
                }
                let dependent =
                    kin(p) || (w.policy.ambitions && a.aims.holds(AimKind::CareFor(p.id)));
                options.offer(care(p), g, dependent, &mut consider);
            }
            options.submit(&mut consider);
        } else {
            // The nearest of those up and about, and whoever lying hurt matters most to them, so
            // that a neighbour's fever next door doesn't hide a partner down in the field (#198).
            let mut nearest: Option<(i32, &crate::agents::Agent)> = None;
            let mut lying: Option<(f32, &crate::agents::Agent)> = None;
            for p in patients {
                if is_down(p) {
                    let weight = care(p);
                    if lying.is_none_or(|(best, _)| weight > best) {
                        lying = Some((weight, p));
                    }
                } else {
                    let far = p.pos.dist(me);
                    if nearest.is_none_or(|(best, _)| far < best) {
                        nearest = Some((far, p));
                    }
                }
            }
            if let Some((_, p)) = nearest {
                consider(care(p), Goal::Tend(p.id, p.pos));
            }
            if let Some((weight, p)) = lying {
                consider(weight, Goal::Tend(p.id, p.pos));
            }
        }
    }
    // OST-379: one who has eaten takes food to kin or a friend going hungry nearby. Feeding
    // one's own is securing food (rule 7, D56), not leisure, so it is not gated.
    if !owns_something && !a.is_child(now) {
        if let Some((weight, g)) = give_food(w, i) {
            consider(weight, g);
        }
    }
    // OST-387: one whose treasure lies where they set it down goes back for it, by day. It is
    // their own, so it is not gated as leisure.
    if !night {
        if let Some((weight, g)) = fetch_treasure(w, i) {
            consider(weight, g);
        }
    }
    // Sleep: at night or when tired; prefer a known free bed.
    // Daytime sleep only when genuinely tired (about ten hours awake); at night, readily.
    // The sick lie down by day as well (#418): they spent a tenth of a fever in bed. Not
    // hungry, though: a meal comes first.
    let sick = a.body.ill() >= 0.4 && hunger_p < 0.5;
    // With night coming, no bed and no roof, the tired lie down where they have settled (#415)
    // rather than sit up waiting for the dark. Not in the cold: there they keep to the hearth
    // until night.
    let early = roofless && rest_p > 0.6 && w.temp_at(a.pos) >= 2.0;
    if rest_p > 0.92 || (night && rest_p > 0.15) || sick || early {
        // scaffold: a body near frostbite wakes and cannot be lulled: bed urgency fades linearly to nothing as warmth falls from 0.25 to 0 (FROZE-2).
        let cold_wakes = (a.needs.warmth / 0.25).clamp(0.0, 1.0);
        let urgency = (rest_p * 2.5
            + if sick {
                1.5
            } else if night {
                0.8
            } else {
                0.0
            })
            * cold_wakes;
        let sleeping_places = sleeping_places.get_or_insert_with(|| SleepingPlaces::build(w));
        // The beds of their own home are known to all of it, as its hearths are: a person
        // knows where the village's beds are without having seen each one finished. Before
        // this, beds entered a mind only when finished within 14 tiles or seen, and the house
        // walls hid them, so most rough nights were spent beside a free bed of home nobody
        // had in mind (#469, FIXLOG 2026-11-02).
        let home_beds: Vec<(StructureId, TilePos)> = a
            .community
            .and_then(|c| w.communities.iter().find(|x| x.id == c))
            .map(|c| sleeping_places.home_beds(c.id, c.home).to_vec())
            .unwrap_or_default();
        let home_bed_ids: Vec<StructureId> = home_beds.iter().map(|(id, _)| *id).collect();
        let mut beds = Shortlist::new(w.policy.multiple_targets);
        let mut bed_found = false;
        let mut consider_bed = |id, at| {
            if sleeping_places.is_taken(id, a.id)
                || (w.policy.multiple_targets && !reachable(&Goal::SleepBed(id, at)))
                // A bed this person has just found no way to (deep water between, #553, #112)
                // is no choice either, or it keeps `bed_found` set and they are never offered
                // the ground, and never lie down until they collapse.
                || a.work_cooldowns
                    .get(&no_way_key(at))
                    .is_some_and(|t| *t > w.meta.tick)
            {
                return false;
            }
            // A bed in a flood's way or on ground under water is no choice: `flee_step` turns
            // the tired back from it, and they never lie down until they collapse. With no
            // safe bed they sleep where they stand.
            if crate::systems::hazards::in_floods_way(w, at) || unsafe_ground(w, at) {
                return false;
            }
            let feel = a.place_multiplier(at, now);
            // The better room's bed, when the walk is the same (OST-319).
            let room = sleeping_places.room_factor(w, at);
            let own = sleeping_places.owners.get(&id) == Some(&a.id);
            if wants_cover && !rain_cover(w, at) && (dry_spot.is_some() || safe_cover(w, me)) {
                return false;
            }
            let score =
                urgency * 1.2 * dist_discount(at) * feel * room * if own { 1.3 } else { 1.0 };
            beds.offer(score, Goal::SleepBed(id, at), own, &mut consider);
            true
        };
        for (k, b) in a.knowledge.iter_kind(|k| matches!(k, Known::Structure(_))) {
            if let Known::Structure(id) = k {
                if tag_is_sleeping_place(b.tag) && nav.reach(me, b.pos) {
                    bed_found |= consider_bed(*id, b.pos);
                }
            }
        }
        for (id, at) in home_beds {
            if a.knowledge.get(Known::Structure(id)).is_none() && nav.reach(me, at) {
                bed_found |= consider_bed(id, at);
            }
        }
        // Completed beds in this tick's sight are choices too, beside the beds known and the
        // beds of home: an off-stripe look must not strand a sleeper beside an unknown bed, and
        // remote or unfinished structures are not choices (#469, FIXLOG 2026-10-31 c144
        // review). The look ran only when nothing else was offered, so a bed beyond the forty
        // tiles of home whose record had gone was never weighed while any bed of home stood,
        // however far (#2074). Beds already offered above are not offered again.
        {
            let sight = crate::systems::perceive::sight_radius(w, a, now);
            let mut local = Vec::new();
            for cell in SleepingPlaces::near(me, sight) {
                local.extend(
                    sleeping_places
                        .by_cell
                        .get(&cell)
                        .into_iter()
                        .flatten()
                        .copied()
                        .filter(|(_, id, _)| {
                            !home_bed_ids.contains(id)
                                && !a
                                    .knowledge
                                    .get(Known::Structure(*id))
                                    .is_some_and(|b| tag_is_sleeping_place(b.tag))
                        }),
                );
            }
            local.sort_by_key(|(order, _, _)| *order);
            for (_, id, at) in local {
                if (at.x - me.x).abs().max((at.y - me.y).abs()) <= sight
                    && crate::mind::perception::line_of_sight(&w.grid, me, at)
                    && nav.reach(me, at)
                {
                    bed_found |= consider_bed(id, at);
                }
            }
        }
        beds.submit(&mut consider);
        // The ground is only for one with no free reachable bed known or in sight (#469).
        if !bed_found {
            if let Some(p) = dry_spot {
                consider(
                    urgency * 1.2 * dist_discount(p).max(0.6),
                    Goal::SleepUnder(p),
                );
            }
            consider(urgency * 0.6, Goal::SleepHere);
        }
    }
    // Choose a destination from sight or recent memory. Check the route to
    // that destination, not the unseen person's current position.
    let social_memory = w.policy.cooperation && w.policy.version >= 3;
    let visit = |o: &crate::agents::Agent, range: i32| {
        if social_memory {
            let at = crate::cooperation::visit(w, i, o, 20 * TICKS_PER_MINUTE, range)?;
            return nav.reach(me, at).then_some(at);
        }
        // scaffold: forces BIRTH_VISIT_WINDOW = 2 days, BIRTH_VISIT_RANGE = 30 tiles, once per birth; kin/fondness cutoff itself is A4-SOC-91.
        let adj = TilePos::new(o.pos.x, o.pos.y + 1, o.pos.z);
        Some(if w.grid.walkable(adj) { adj } else { o.pos })
    };
    // Go see the new baby (#1736, FIXLOG 2026-11-15): kin and friends glad of a birth go to
    // the mother within two days, ahead of the ordinary Talk gate and its social_p>0.3 need
    // (a grandmother at leisure, not pining for company, still calls on a new grandchild).
    // Guards against: a parent's birthday going unmarked by anyone but the two parents, since
    // `choose` otherwise weighs a new mother the same as on any other day.
    const BIRTH_VISIT_WINDOW: u64 = 2 * TICKS_PER_DAY;
    const BIRTH_VISIT_RANGE: i32 = 30;
    for (k, b) in a.knowledge.iter_kind(|k| matches!(k, Known::Agent(_))) {
        if let Known::Agent(id) = k {
            if let Some(o) = known_person(w, *id) {
                if !o.alive
                    || o.species != crate::agents::Species::Person
                    || (!social_memory && o.activity.is_asleep())
                    || now.saturating_sub(o.last_birth) > BIRTH_VISIT_WINDOW
                    || (!social_memory && me.dist(o.pos) > BIRTH_VISIT_RANGE)
                    || !crate::cooperation::welcomes(w, i, o)
                    || (!social_memory && w.policy.learning && !located(w, i, o))
                    || (!social_memory && !nav.reach(me, o.pos))
                {
                    continue;
                }
                // Kin: a parent, a child, or a sibling (sharing a mother or father) of the
                // new mother or father. Friends: anyone else whose opinion of them runs warm.
                let kin = a.mother == Some(*id)
                    || a.father == Some(*id)
                    || a.children.contains(id)
                    || (a.mother.is_some() && a.mother == o.mother)
                    || (a.father.is_some() && a.father == o.father);
                let fondness = (1.0
                    + a.opinion_of(*id) * 0.8
                    + a.memories.attitude_for(*id, &w.policy) * 0.6
                    + a.relationships
                        .get(id)
                        .map(|r| r.familiarity)
                        .unwrap_or(0.0)
                        * 0.8)
                    .clamp(0.2, 1.8);
                let friend = a.opinion_of(*id) >= 0.6;
                if !kin && !friend {
                    continue;
                }
                if a.memories.aversion_of(*id) + aversion_flag(a, *id) > 0.45
                    || crate::feuds::across(w, a.id, *id)
                {
                    continue;
                }
                // Once talked to since this birth, not again (the acceptance's "a stranger
                // does not" is already kept out above; this keeps kin from circling back).
                let already = a.memories.short.iter().any(|r| {
                    r.tick >= o.last_birth
                        && r.kind == crate::mind::memory::MemKind::Company
                        && r.subject == crate::mind::memory::Subject::Person(*id)
                });
                if already {
                    continue;
                }
                let Some(target) = visit(o, BIRTH_VISIT_RANGE) else {
                    continue;
                };
                consider(
                    0.9 * fondness * leisure * dist_discount(b.pos),
                    Goal::Talk(*id, target),
                );
            }
        }
    }
    // Greet someone dear just home from the road, in sight now (OST-275): a one-off Talk,
    // ahead of the ordinary Talk gate, as the birth visit is. A return out of sight is greeted
    // when it comes into view, within the hour.
    if let Some((j, target)) = homecoming
        .then(|| back_in_sight(w, a))
        .flatten()
        .filter(|&j| crate::cooperation::welcomes(w, i, &w.agents[j]))
        .and_then(|j| visit(&w.agents[j], i32::MAX).map(|at| (j, at)))
    {
        let o = &w.agents[j];

        consider(
            GREET_BASE + a.opinion_of(o.id).max(0.0),
            Goal::Talk(o.id, target),
        );
    }
    // Bring the news (OST-228, D123): one who saw a death goes to find its kin among their own
    // people who have not heard, and tells them (accounts.rs `news_for`). Not leisure, so rule
    // 7's gate does not hold it back, and above an ordinary talk; but it gives way to food and
    // shelter not secured. While they have news to bring they seek out nobody else to talk to.
    let mut bringing_news = false;
    for k in crate::accounts::news_for(w, i) {
        let o = &w.agents[k];
        let Some(target) = visit(o, i32::MAX) else {
            continue;
        };
        bringing_news = true;
        let held = if unsecured { NEWS_UNSECURED } else { 1.0 };
        consider(
            NEWS_BASE * held * dist_discount(if social_memory { target } else { o.pos }),
            Goal::Tell(o.id, target),
        );
    }
    if let Some((who, at, weight)) = crate::cooperation::appointment(w, i) {
        if nav.reach(me, at) {
            consider(weight * dist_discount(at), Goal::Talk(who, at));
        }
    }
    // Talk: someone known nearby who is awake. A friendly approach can
    // happen before loneliness sets in, but can never force a response.
    let win = w.policy.ambitions
        && a.partner.is_none()
        && a.of_age(now)
        && a.aims
            .wants
            .iter()
            .any(|aim| matches!(aim.kind, crate::aims::AimKind::Win(_)));
    let asking = crate::experience::asking(w, i);
    let talk_ready = asking > 0.0
        || social_p > 0.3
        || (w.policy.soft_gates && social_p > 0.18 && !hungry && !thirsty);
    if (talk_ready || win) && !bringing_news {
        let mut company = Shortlist::new(w.policy.multiple_targets);
        // Company never outranks a real hunger.
        let urgency =
            (social_p * 1.4 * a.talk_weight() * if hunger_p > 0.5 { 0.4 } else { 1.0 }).max(asking);
        for (k, b) in a.knowledge.iter_kind(|k| matches!(k, Known::Agent(_))) {
            if let Known::Agent(id) = k {
                if let Some(o) = known_person(w, *id) {
                    // Not one walking off somewhere (#553, FIXLOG 2026-11-01): by the time
                    // they are reached they are gone, and the talk fails as "they left". One
                    // out for a stroll may be caught up with: a stroller stops to talk
                    // (act.rs), and a settled camp's talk is mostly with them.
                    let walking_off = !social_memory
                        && (o.is_moving() || !o.path.is_empty())
                        && !matches!(o.activity, Activity::Wandering { .. });
                    let sought =
                        win && a.aims.holds(crate::aims::AimKind::Win(*id)) && suitable(w, i, *id);
                    if (talk_ready || sought)
                        && o.alive
                        && o.species == crate::agents::Species::Person
                        && (social_memory || !o.activity.is_asleep())
                        && !walking_off
                        && (social_memory || me.dist(o.pos) <= 14)
                        && crate::cooperation::welcomes(w, i, o)
                        && (social_memory || !w.policy.learning || located(w, i, o))
                        && (social_memory || nav.reach(me, o.pos))
                    {
                        let Some(target) = visit(o, 14) else {
                            continue;
                        };
                        // People seek out those they know and like; strangers get a look too.
                        // Someone who hurt them recently is not company they will choose.
                        if a.memories.aversion_of(*id) + aversion_flag(a, *id) > 0.45 {
                            continue;
                        }
                        // Nor the other family in a feud (#404, 2026-10-27
                        // fix-404-feuds-in-play): kin keep away from those they are at odds with.
                        if crate::feuds::across(w, a.id, *id) {
                            continue;
                        }
                        let fam = a
                            .relationships
                            .get(id)
                            .map(|r| r.familiarity)
                            .unwrap_or(0.0);
                        let fondness = (1.0
                            + a.opinion_of(*id) * 0.8
                            + a.memories.attitude_for(*id, &w.policy) * 0.6
                            + fam * 0.8)
                            .clamp(0.2, 1.8);
                        let drive = if sought && !hungry && !thirsty {
                            urgency.max(0.2)
                        } else {
                            urgency
                        };
                        let confidence = if w.policy.learning {
                            crate::experience::confidence(w, *k, b)
                        } else {
                            1.0
                        };
                        company.offer(
                            drive
                                * dist_discount(b.pos)
                                * fondness
                                * confidence
                                * crate::cooperation::familiar_help(w, i, *id),
                            Goal::Talk(*id, target),
                            sought,
                            &mut consider,
                        );
                    }
                }
            }
        }
        company.submit(&mut consider);
    }
    // Evening: the hearth. A habit of gathering draws people more strongly, and so does having
    // learned to hold the living close; it never outranks a real hunger or tiredness.
    if crate::systems::culture::HEARTH_HOURS.contains(&Calendar::from_tick(w.meta.tick).hour)
        && hunger_p < 0.6
        && rest_p < 0.85
    {
        if let Some(h) = a
            .community
            .and_then(|c| crate::systems::culture::hearth_of(w, c).map(|h| (c, h)))
        {
            let (cid, h) = h;
            const SEATS: [(i32, i32); 8] = [
                (-1, 1),
                (1, 1),
                (0, 2),
                (-2, 0),
                (2, 0),
                (-1, -1),
                (1, -1),
                (0, -2),
            ];
            let k = a.id.0 as usize % SEATS.len();
            let seat = (0..SEATS.len())
                .map(|j| SEATS[(k + j) % SEATS.len()])
                .map(|(dx, dy)| h.offset(dx, dy, 0))
                .find(|p| w.grid.walkable(*p) && nav.reach(me, *p));
            if let Some(seat) = seat {
                let habit = if w.policy.version >= 5 {
                    crate::traditions::influence(w, a, &crate::culture::CustomKind::HearthNight)
                } else {
                    crate::systems::culture::hearth_habit(w, cid)
                };
                let close = a.beliefs.weight(crate::mind::beliefs::Topic::Death, 1.0);
                consider(
                    (0.35 + 0.5 * habit) * a.talk_weight() * close * dist_discount(seat),
                    Goal::Gather(seat),
                );
            }
        }
    }
    // The bereaved go and stand at the grave of someone they lost, once a day, when nothing
    // pressing is unsecured (OST-217; the leisure gate keeps it behind food and shelter).
    if hunger_p < 0.6 && rest_p < 0.85 && !a.bereaved.is_empty() {
        let weight = -crate::mind::bereavement::total(&a.bereaved, w.meta.tick);
        let mut unplaced = Vec::new();
        for b in &a.bereaved {
            let key = crate::mind::bereavement::visit_key(b.who);
            if a.work_cooldowns.get(&key).is_some_and(|u| *u > w.meta.tick) {
                continue;
            }
            // Only to a grave they know to be theirs: they dug it, saw it dug, read its marker or
            // were told. Knowing that someone has died is not knowing where they lie, and seeing
            // a marker is not knowing whose it is (#1819).
            if let Some(g) = crate::accounts::knows_grave_of(w, a, b.who) {
                consider(
                    0.6 * weight * dist_discount(g.at),
                    Goal::VisitGrave(g.at, b.who),
                );
            } else {
                unplaced.push(b.clone());
            }
        }
        // Those they lost and cannot place may lie in a grave they know of and have not read:
        // they may go and see, by the weight of those losses alone.
        if !unplaced.is_empty() {
            if let Some(at) = unread_grave(w, a, me, |p| reachable(&Goal::LookAtGrave(p))) {
                let weight = -crate::mind::bereavement::total(&unplaced, w.meta.tick);
                consider(0.6 * weight * dist_discount(at), Goal::LookAtGrave(at));
            }
        }
    }
    // By day, the curious, those it has shown an echo, and those already learning its ways go
    // and sit by the portal stone while the air there is thin and nobody has chosen what to do.
    if w.thin.woke.is_some()
        && !w.thin.quieted
        && w.thin.strength > 0.1
        && (8..18).contains(&Calendar::from_tick(w.meta.tick).hour)
        && hunger_p < 0.5
        && rest_p < 0.7
    {
        let touched = a.traits.has(crate::mind::Trait::Curious)
            // scaffold: forces all community work opens only when pressing<0.75 && hunger_p<0.55, pressing = max(hunger_p, rest_p, social_p·leisure).
            || a.techniques.knows(crate::mind::Technique::ThinLore)
            || w.thin.seen.iter().any(|(x, _)| *x == a.id);
        // OST-509: not a child under the older stage.
        let old_enough = a.old_enough_for(crate::agents::Childhood::Older, now);
        if let Some(s) = crate::thin::stone(w).filter(|_| touched && old_enough) {
            let seat = [(0, 1), (1, 0), (-1, 0), (0, -1), (1, 1), (-1, 1)]
                .iter()
                .map(|(dx, dy)| s.offset(*dx, *dy, 0))
                .find(|p| w.grid.walkable(*p) && nav.reach(me, *p));
            if let Some(seat) = seat {
                let settled = if w.thin.chosen.is_some() { 0.4 } else { 1.0 };
                consider(0.3 * settled * dist_discount(seat), Goal::StudyThin(seat));
            }
        }
    }
    // Company presses only once the next day is secured (#415).
    let pressing = hunger_p.max(rest_p).max(social_p * leisure);
    // Work: community designations, when nothing personal presses hard. Score by priority,
    // skill fit, trait, distance; materials must be known for build sites.
    let child = a.is_child(w.meta.tick);
    if child {
        if !night {
            if let Some(spot) = super::learn::observation_spot(w, i) {
                // scaffold: forces revisit / Study / Chore / Investigate each open only under fixed need ceilings (pressing<0.55/0.6, hunger_p<0.5, rest_p<0.7, !hungry && !thirsty).
                consider(0.45 * dist_discount(spot), Goal::Seek(spot));
            }
        }
        // Children keep close to a parent who is away; otherwise they play (wander) and talk.
        if let Some(p) = [a.mother, a.father, a.foster]
            .into_iter()
            .flatten()
            .find_map(|pid| w.agents.iter().find(|o| o.id == pid && o.alive))
        {
            if me.dist(p.pos) > 10 && nav.reach(me, p.pos) && hunger_p < 0.5 {
                consider(0.5, Goal::Seek(TilePos::new(p.pos.x, p.pos.y + 1, p.pos.z)));
            }
        }
    }
    // Go and look: only with word of someone, only when there is time to spare, and never
    // twice for the same person at once. Longing is not a stat; it is why they walk.
    if !night && !child && pressing < 0.55 && hunger_p < 0.5 {
        if w.policy.ambitions && !unsecured {
            for aim in &a.aims.wants {
                if let crate::aims::AimKind::Revisit(at) = aim.kind {
                    if aim.deadline > now
                        && me.dist(at) > 1
                        && me.dist(at) <= 40
                        && w.grid.walkable(at)
                    {
                        consider(0.35 * dist_discount(at), Goal::Revisit(at));
                    }
                }
            }
        }
        if let Some(c) = &w.meta.crossing {
            if let Some((score, who, at)) = c.offer(w, a) {
                consider(score * dist_discount(at), Goal::Search(who, at));
            }
        } else {
            for rm in &a.heard {
                let still_lost = w.survivor_pool.iter().any(|s| {
                    s.index == rm.who
                        && matches!(
                            s.state,
                            crate::opening::SurvivorState::Lost { found: false, .. }
                        )
                });
                if !still_lost {
                    continue;
                }
                let already = w.searches.iter().any(|s| s.who == rm.who);
                if already || !nav.reach(me, rm.at) {
                    continue;
                }
                let kin = a.memories.bias(
                    crate::mind::MemKind::Company,
                    crate::mind::Subject::Place(rm.at),
                );
                consider(
                    0.55 * dist_discount(rm.at) * (0.8 + a.needs.comfort.min(1.0) * 0.2) * kin,
                    Goal::Search(Some(rm.who), rm.at),
                );
            }
        }
    }
    // A beast that has hurt people more than once: those who hold that force settles things,
    // and the hardy, go after it (creatures.rs).
    if !child && !night && !a.body.needs_care() && hunger_p < 0.5 {
        let willing = a.beliefs.lean(crate::mind::beliefs::Topic::Violence) > 0.1
            || a.traits.has(crate::mind::Trait::Hearty);
        if willing {
            for (beast, hurt) in &w.creatures.wounds_by {
                if *hurt < 2 {
                    continue;
                }
                if !w
                    .agents
                    .iter()
                    .any(|x| x.id == *beast && x.alive && !x.denned)
                {
                    continue;
                }
                let hunted = w.designations.iter().any(|d| {
                    !d.done
                        && matches!(d.kind, crate::work::DesignationKind::Hunt(t) if t == *beast)
                });
                // Where this person themselves take the beast to be: in sight now, or where
                // they last saw it (`planner::sighting`, which the hunt follows it by). A beast
                // the global tally knows has hurt people, but this person has no sight or word
                // of, is not gone after, nor tracked by where it has moved to (#1818).
                let Some(at) = crate::work::planner::sighting(w, a, *beast) else {
                    continue;
                };
                if hunted || at.z != me.z || at.dist(me) > 50 || !nav.reach(me, at) {
                    continue;
                }
                consider(
                    0.9 * a.beliefs.weight(crate::mind::beliefs::Topic::Violence, 1.0)
                        * trip_effort(at),
                    Goal::Avenge(*beast, at),
                );
            }
        }
    }
    // Something from the old valley they know of that could teach them a craft (C13): the
    // curious go and sit over it when nothing presses.
    // Not everyone: the curious, and those whose hands already know a craft.
    let inclined = a.traits.has(crate::mind::Trait::Curious)
        || a.skills.level(crate::mind::Skill::Crafting) >= 5.0;
    use crate::aims::AimKind;
    let apprentice = w.policy.ambitions
        && a.aims.wants.iter().any(|aim| {
            matches!(
                aim.kind,
                AimKind::MakeFine(_) | AimKind::Master(_) | AimKind::Understand(_)
            )
        });
    if (inclined || apprentice) && !child && !night && hunger_p < 0.5 && pressing < 0.6 {
        let studying = w.designations.iter().any(|d| {
            !d.done
                && d.owner == Some(a.id)
                && matches!(d.kind, crate::work::DesignationKind::Study(_))
        });
        if !studying {
            let mut study = Shortlist::new(w.policy.multiple_targets);
            for (k, b) in a.knowledge.iter_kind(|k| matches!(k, Known::Item(_))) {
                let Known::Item(id) = k else { continue };
                let Some(it) = w.items.iter().find(|it| it.id == *id) else {
                    continue;
                };
                let ItemPlace::Ground(p) = it.place else {
                    continue;
                };
                if w.policy.learning && b.pos != p {
                    continue;
                }
                let Some(t) = it.story.as_ref().and_then(|s| s.teaches) else {
                    continue;
                };
                let resting = a
                    .work_cooldowns
                    .get(&(0x5700_0000 | (id.0 & 0x00FF_FFFF)))
                    .is_some_and(|until| *until > now);
                let appetite = crate::archives::appetite(w, a, *id);
                if appetite == 0.0 || a.techniques.knows(t) || resting || !nav.reach(me, p) {
                    continue;
                }
                let curious = if a.traits.has(crate::mind::Trait::Curious) {
                    1.6
                } else {
                    1.0
                };
                use crate::mind::{Skill, Technique};
                let craft = match t {
                    Technique::Roofing | Technique::Masonry | Technique::Carpentry => {
                        Some(Skill::Construction)
                    }
                    Technique::Hearthcraft | Technique::Brewing => Some(Skill::Cooking),
                    _ if crate::mind::techniques::CRAFTS.contains(&t) => Some(Skill::Crafting),
                    _ => None,
                };
                let wanted = apprentice
                    && (a.aims.holds(AimKind::Understand(*id))
                        || craft.is_some_and(|skill| {
                            a.aims.holds(AimKind::MakeFine(skill))
                                || a.aims.holds(AimKind::Master(skill))
                        }));
                if inclined || wanted {
                    study.offer(
                        w.policy.study * curious * dist_discount(p) * appetite,
                        Goal::Study(*id, p),
                        wanted,
                        &mut consider,
                    );
                }
            }
            study.submit(&mut consider);
        }
    }
    // A chore nobody posted (OST-308, #483; D29): a worn thing that they know of, near at hand
    // (what a bear broke in the stores, creatures.rs), mended of their own when nothing presses. Leisure-gated (rule 7) and scored under
    // any posted order (D56), so the industrious take it up and the easygoing rest instead.
    if !child && !night && hunger_p < 0.5 && pressing < 0.6 {
        // Worn things are few: look at those first, then at whether they know of one.
        let mut worn = w.structures.iter().filter(|s| {
            s.condition < MEND_BELOW
                && s.progress >= 1.0
                // A shrine is kept by observance, not by planks (shrines.rs `tended`).
                && s.kind != crate::structures::StructureKind::Shrine
                && me.dist(s.pos) <= 30
                && s.owner.is_none_or(|o| o == a.id)
                && a.knowledge.get(Known::Structure(s.id)).is_some()
                && a
                    .work_cooldowns
                    .get(&mend_key(s.id))
                    .is_none_or(|until| *until <= now)
        });
        let mut first = worn.next();
        if first.is_some()
            && w.designations.iter().any(|d| {
                !d.done
                    && d.owner == Some(a.id)
                    && matches!(d.kind, crate::work::DesignationKind::Mend(_))
            })
        {
            first = None;
        }
        let keen = w.policy.repair * a.chore_weight();
        if let Some(id) = a.tool.filter(|&id| crate::legend::can_mend(w, a, id)) {
            let already = w.designations.iter().any(|d| {
                !d.done && d.kind == DesignationKind::MendTool(id) && d.owner == Some(a.id)
            });
            if !already
                && w.reservations
                    .is_free_for(crate::work::ResKey::Item(id), a.id)
            {
                for s in w
                    .structures
                    .iter()
                    .filter(|s| s.kind == StructureKind::Workbench && me.dist(s.pos) <= 30)
                {
                    if a.work_cooldowns
                        .get(&mend_key(s.id))
                        .is_none_or(|t| *t <= now)
                        && crate::work::planner::repair_bench(w, a, s.pos) == Some(s.id)
                        && crate::work::planner::stand_tile(w, me, s.pos).is_some()
                    {
                        consider(
                            keen * dist_discount(s.pos),
                            Goal::Chore(ChoreKind::MendTool(id, s.id), s.pos),
                        );
                    }
                }
            }
        }
        while let Some(s) = first {
            if !w
                .designations
                .iter()
                .any(|d| !d.done && d.kind == crate::work::DesignationKind::Mend(s.id))
            {
                consider(
                    keen * dist_discount(s.pos),
                    Goal::Chore(ChoreKind::Mend(s.id), s.pos),
                );
            }
            first = worn.next();
        }
        // OST-820 (#279): a dirty floor (OST-318) in a house of their own community, swept of
        // their own; the orderly are the ones seen at it. Nobody keeps a house yet, so each
        // house of the community is theirs to keep. Dirt lies only where mud was walked in.
        let sweeping = || {
            w.designations.iter().any(|d| {
                !d.done
                    && d.owner == Some(a.id)
                    && matches!(d.kind, crate::work::DesignationKind::Sweep(_))
            })
        };
        let own = a
            .community
            .and_then(|cid| w.communities.iter().find(|c| c.id == cid));
        if own.is_some() {
            if let Some((id, at, to)) = super::midden::offer(w, a) {
                consider(
                    w.policy.sweeping * a.sweep_weight() * dist_discount(at),
                    Goal::Chore(ChoreKind::Discard(id, to), at),
                );
            }
        }
        if own.is_some() {
            if let Some((id, marker, to)) = super::bring::proposal(w, a) {
                consider(
                    super::bring::weight(w, a, id) * dist_discount(to),
                    Goal::Chore(ChoreKind::Bring(id, marker), to),
                );
            }
        }
        if let Some(c) = own.filter(|_| !w.floor_dirt.is_empty() && !sweeping()) {
            let keen = w.policy.sweeping * a.sweep_weight();
            let reach = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
            for h in &c.house_plans {
                let Some(heart) = crate::houses::heart(&h.floor) else {
                    continue;
                };
                if me.dist(heart) > 30 {
                    continue;
                }
                // Only the dirt they can see counts: a room they are not looking into has no
                // dirt to them, however much has been walked in, and what they can see is what
                // their own eyes reach just now (#1820, #1904).
                let dirt: f32 = h
                    .floor
                    .iter()
                    .filter_map(|p| {
                        w.floor_dirt
                            .get(p)
                            .filter(|_| sees_within(w, me, *p, reach))
                    })
                    .sum();
                if dirt <= SWEEP_ABOVE
                    || w.designations
                        .iter()
                        .any(|d| !d.done && d.kind == crate::work::DesignationKind::Sweep(heart))
                {
                    continue;
                    // scaffold: forces the starving weigh only Fish orders; every other designation is skipped.
                }
                // scaffold: forces work only in ordinary_hours (!night && !rest_day) unless extra_shift (rest_p<0.45, hunger_p<0.4, !thirsty, roofless/cold/short) and then only a fixed urgent-kind….
                consider(
                    keen * dist_discount(heart),
                    Goal::Chore(ChoreKind::Sweep(heart), heart),
                );
            }
        }
    }
    let rest_day = crate::systems::culture::rest_day_for(w, a);
    // An assigned job (#433): a designation is a placed order, not something to stumble on
    // by sight, so working it does not wait on knowing anything else. A lone arrival with
    // nothing yet to perceive (water aside, which does not teach a tool or a bite to eat)
    // could otherwise leave a chop order untouched forever, found when the stump test left
    // its person wandering four hours without once starting it.
    let at_work = pressing < 0.75 && hunger_p < 0.55;
    // The starving with nothing in the stores (`fears::starving`, rule 7) are past working,
    // all but the order that feeds them: a Fish order is still weighed, and on the ice their
    // fear of it does not hold them back (OST-351, D107).
    let starving = crate::fears::starving(a, days);
    let ordinary_hours = !night && !rest_day;
    let extra_shift = w.policy.soft_gates
        && rest_p < 0.45
        && hunger_p < 0.4
        && !thirsty
        && (roofless || a.needs.warmth < 0.5 || short);
    // Changing one's own clothes is also open to children and on rest days.
    // The order grants neither a claim on the set nor knowledge of a new location.
    // A lone person cannot get company. That can hold back a shift at
    // work, but should not keep them in rags after eating and drinking.
    if a.clothes_wear <= 0.25 && !night && !thirsty && rest_p < 0.75 && hunger_p < 0.55 {
        for d in &w.designations {
            let DesignationKind::TakeUp(id) = d.kind else {
                continue;
            };
            if d.done
                || d.owner != Some(a.id)
                || d.community != a.community
                || a.work_cooldowns.get(&d.id.0).is_some_and(|u| *u > now)
                || !w
                    .reservations
                    .is_free_for(crate::work::ResKey::Item(id), a.id)
                || !w
                    .reservations
                    .is_free_for(crate::work::ResKey::Designation(d.id), a.id)
                || unsafe_ground(w, d.pos)
            {
                continue;
            }
            job.set(Some(d));
            consider(
                (1.0 - a.clothes_wear) * dist_discount(d.pos),
                Goal::Work(d.id),
            );
            job.set(None);
        }
    }
    if !child && ((at_work && (ordinary_hours || extra_shift)) || (ordinary_hours && starving)) {
        for d in &w.designations {
            if matches!(d.kind, DesignationKind::TakeUp(_)) {
                continue;
            }
            if !at_work && !matches!(d.kind, crate::work::DesignationKind::Fish) {
                continue;
            }
            if d.done
                || d.failures > crate::work::SET_ASIDE_AFTER
                || !w
                    .reservations
                    .is_free_for(crate::work::ResKey::Designation(d.id), a.id)
            {
                continue;
            }
            if d.community.is_some() && d.community != a.community {
                continue;
            }
            if d.owner.is_some() && d.owner != Some(a.id) {
                continue;
            }
            // A break in ordinary hours is for an urgent, familiar need only.
            // Rest and daylight fatigue remain real costs even when willing.
            let rain_job = exposed
                && matches!(d.kind, DesignationKind::BuildStructure(k, _) if k.shelters_sleeper());
            let schedule = if ordinary_hours {
                1.0
            } else if rain_job
                || ((roofless || a.needs.warmth < 0.5)
                    && matches!(
                        d.kind,
                        DesignationKind::BuildRoof(_)
                            | DesignationKind::BuildWall(_)
                            | DesignationKind::BuildDoor
                    ))
                || (short && matches!(d.kind, DesignationKind::Cook | DesignationKind::Harvest))
            {
                (1.0 - rest_p) * 0.7
            } else {
                continue;
            };
            // Who holds that the deep is not to be dug will not dig into it (P10).
            if matches!(
                d.kind,
                crate::work::DesignationKind::Mine | crate::work::DesignationKind::DigStairs
            ) && a.beliefs.lean(crate::mind::beliefs::Topic::DeepDigging) < -0.3
                && crate::underground::in_the_deep(w, d.pos)
            {
                continue;
            }
            if a.work_cooldowns
                .get(&d.id.0)
                .map(|t| *t > w.meta.tick)
                .unwrap_or(false)
            {
                continue;
            }
            // A haul can lose its source or destination between sweeps.
            // Only the original v2/v3 replay presets keep the old choice.
            // From v4 a learning policy already checks the plan in ready().
            if d.kind == DesignationKind::Haul
                && !(w.policy.version >= 4 && w.policy.learning)
                && w.policy != crate::policy::DecisionPolicy::previous()
                && w.policy != crate::policy::DecisionPolicy::v3()
                && crate::work::planner::plan_for(w, a.id, d).is_none()
            {
                continue;
            }
            if w.policy.version >= 3 && w.policy.learning && !crate::work::planner::ready(w, a, d) {
                continue;
            }
            // A build site whose materials do not exist anywhere on the ground is not a job yet.
            if let Some((kind, need, want)) = d.missing_wants().next() {
                let on_ground: u32 = w
                    .items
                    .iter()
                    .filter(|it| {
                        it.kind == kind
                            && want.is_none_or(|m| it.material == m)
                            && matches!(it.place, ItemPlace::Ground(_))
                    })
                    .map(|it| it.count)
                    .sum();
                if on_ground < need.min(1) {
                    continue;
                }
            }
            // Some will not fell a living tree (CutLivingTree, P7).
            if matches!(d.kind, crate::work::DesignationKind::Chop) && refuses_living_tree(a) {
                continue;
            }
            // A bench's craft is worked by those who know it (C70, design rule 3), or, when
            // nobody of the community does, tried by its best hand.
            if let crate::work::DesignationKind::Craft(r) = d.kind {
                if let Some(t) = crate::work::recipes::craft_of(r) {
                    if !a.techniques.knows(t) && !crate::systems::crafts::may_try(w, a, t, d) {
                        continue;
                    }
                }
            }
            let fit = match d.kind {
                crate::work::DesignationKind::Mine => {
                    0.6 + a.skills.level(crate::mind::Skill::Mining) / 20.0
                }
                crate::work::DesignationKind::Cook | crate::work::DesignationKind::Craft(_) => {
                    0.6 + a.skills.level(super::work::skill_for(d.kind)) / 20.0
                }
                crate::work::DesignationKind::Sow | crate::work::DesignationKind::Harvest => {
                    0.6 + a.skills.level(crate::mind::Skill::Farming) / 20.0
                }
                crate::work::DesignationKind::Haul => {
                    0.5 + a.skills.level(crate::mind::Skill::Hauling) / 20.0 + a.haul_fit()
                }
                _ => 0.6 + a.skills.level(crate::mind::Skill::Construction) / 20.0,
            };
            // #454: keener on the work of their duties (duties.rs).
            let (fit, role_fit) = crate::initiative::work_fit(w, i, d, fit);
            let fit = fit * crate::vocation::fit(w, i, crate::vocation::trade(d.kind));
            let base = (0.5 + d.priority as f32 * w.policy.work_priority) * role_fit;
            // Shelter, warmth and food are the work that matters while the arrival is fresh,
            // shelter more as night comes with no bed known, food more with the stores under
            // two days (#415). A roof also matters once a hard cold is draining someone's
            // warmth, whether or not they personally have a bed: the same low-warmth
            // threshold `freezing` checks above, not only a homeless dusk (#859, FIXLOG
            // 2026-11-15; before this, ten roofs sat untaken for 207 days through a hard
            // cold because nothing but a homeless worker at dusk ever lifted BuildRoof).
            let cold = a.needs.warmth < 0.5;
            use crate::work::DesignationKind as K;
            let base = match d.kind {
                K::BuildRoof(_) => base * survive * if roofless || cold { 1.6 } else { 1.0 },
                K::BuildWall(_) => {
                    base * survive
                        * if roofless { 1.6 } else { 1.0 }
                        * crate::houses::wall_fit(w, i, d.pos)
                }
                // Exposed people value shelter work more as they get wetter.
                K::BuildStructure(..) if rain_job => base * survive * 1.6 * (1.0 + a.wet),
                K::BuildDoor
                | K::BuildStairs(_)
                | K::BuildFloor(_)
                | K::BuildStructure(..)
                | K::Chop => base * survive * if roofless { 1.6 } else { 1.0 },
                K::Sow | K::Harvest | K::Cook => base * survive * if short { 1.4 } else { 1.0 },
                K::Hunt(_) | K::Fish | K::Snare => base * survive * if short { 1.4 } else { 1.0 },
                // A cold person feeds the dead hearth sooner, the colder they are: nobody
                // freezes beside a fire they could have lit (FROZE-1; the weight grows to
                // four times as warmth falls from 0.5 to nothing).
                K::FuelHearth(_) => {
                    // scaffold: forces the cold person's pull to a dead hearth: nothing above warmth 0.5, rising to 4x at none.
                    base * survive * (1.0 + 6.0 * (0.5 - a.needs.warmth).max(0.0))
                }
                _ => base,
            };
            // Some go toward a fire and some away from it, by what they believe about fire.
            let belief = if matches!(d.kind, crate::work::DesignationKind::Douse) {
                a.beliefs.weight(crate::mind::beliefs::Topic::Fire, -1.0)
            } else {
                1.0
            };
            // Leave bench work, aid, emergencies and a person's own undertakings alone.
            // For ordinary orders use the same local distance as the walk back to camp below.
            let travel = match d.kind {
                K::Craft(_) | K::Tend(_) | K::Douse | K::BeatOut => 1.0,
                _ if d.owner == Some(a.id) => 1.0,
                K::Hunt(_) | K::Fish | K::Snare | K::Harvest if hungry => 1.0,
                K::Hunt(_) => trip_effort(d.pos),
                _ if moving < 1.0 && me.dist(d.pos) > 12 => trip_effort(d.pos),
                _ => 1.0,
            };
            // Work in a place they were hurt is work they will put off.
            let score = base
                * fit
                * dist_discount(d.pos)
                * a.place_multiplier(d.pos, now)
                * belief
                * crate::work::failure_weight(d.failures)
                * schedule
                * travel;
            job.set(Some(d));
            consider(score, Goal::Work(d.id));
            job.set(None);
        }
    }
    if w.policy.learning && !child && !night && !hungry && !thirsty && rest_p < 0.7 {
        if let Some((at, weight, reason)) = crate::experience::investigation(w, i) {
            consider(weight, Goal::Investigate(at, reason));
        }
    }
    // Wander: curiosity when nothing presses; searching when hungry and no food is known.
    let food_known = if w.policy.learning {
        available_food
    } else {
        knows_food(w, a)
    };
    let searching = hunger_p > 0.4 && !food_known;
    // One of the lost keeps to the ground around where they came through, unless hunger is
    // bad enough to drive them out into country they do not know.
    let camp = if hunger_p < 0.6 {
        w.survivor_pool.iter().find_map(|s| match s.state {
            crate::opening::SurvivorState::Lost {
                agent,
                found: false,
            } if agent == a.id => Some(w.lost_camp(s.index)),
            _ => None,
        })
    } else {
        None
    };
    let home = a
        .community
        .and_then(|c| w.communities.iter().find(|x| x.id == c))
        .map(|c| c.home);
    if searching {
        // Hungry with no food known: a search with a direction, not a stroll (#415). Back to
        // the camp first, where the stores and the others are; else out to where they ate
        // before; else round the camp, not wherever their feet last stopped.
        let urge = 0.4 + hunger_p * 2.0;
        let back = home
            .or(camp)
            .filter(|h| me.dist(*h) > 12 && w.grid.walkable(*h));
        let fed_here = || {
            let short = a.memories.short.iter().filter_map(|m| match m.subject {
                crate::mind::Subject::Place(p) if m.kind == MemKind::Meal && m.valence > 0.0 => {
                    Some(p)
                }
                _ => None,
            });
            let long = a.memories.long.iter().filter_map(|m| match m.subject {
                crate::mind::Subject::Place(p) if m.kind == MemKind::Meal && m.valence > 0.0 => {
                    Some(p)
                }
                _ => None,
            });
            short
                .chain(long)
                .filter(|p| p.dist(me) > 3 && w.grid.walkable(*p) && nav.reach(me, *p))
                .filter(|p| !found_empty_lately(a, *p, now))
                .min_by_key(|p| (p.dist(me), p.x, p.y, p.z))
        };
        let safe_search = |p: TilePos| {
            w.policy.version < 4
                || (p.dist(me) > 2
                    && !unsafe_ground(w, p)
                    && nav.reach(me, p)
                    && !crate::experience::avoiding(w, a, p)
                    && a.experience.freshness(p, now) > 0.22)
        };
        if let Some(p) = back
            .map(|h| edge_of_camp(w, h, me, 6))
            .filter(|&p| safe_search(p))
        {
            consider(urge, Goal::Seek(p));
        } else if let Some(p) = fed_here().filter(|&p| safe_search(p)) {
            consider(urge, Goal::Seek(p));
        } else {
            // Those who know to range far when food is short go well beyond the usual ground.
            let rad = if a.techniques.knows(crate::mind::Technique::ForageFar) {
                28
            } else {
                12
            };
            let c = camp.or(home).unwrap_or(me);
            if w.policy.version >= 4 {
                if let Some((p, weight)) = scout(w, i, c, rad) {
                    consider(urge * weight, Goal::Seek(p));
                }
            } else {
                for _ in 0..4 {
                    let cand = TilePos::new(
                        c.x + r.gen_range(-rad..=rad),
                        c.y + r.gen_range(-rad..=rad),
                        me.z,
                    );
                    if w.grid.in_bounds(cand) && w.grid.walkable(cand) && nav.reach(me, cand) {
                        consider(urge * r.gen_range(0.6..1.0), Goal::Seek(cand));
                        break;
                    }
                }
            }
        }
    } else if pressing < 0.6 && !night {
        // Curiosity when nothing presses: leisure, gated above.
        let wander = w.policy.wander * a.wander_weight();
        let (cx, cy, rad) = match camp {
            Some(c) => (c.x, c.y, 15),
            None => (me.x, me.y, 12),
        };
        if w.policy.version >= 4 {
            if let Some((p, weight)) = scout(w, i, TilePos::new(cx, cy, me.z), rad) {
                consider(wander * weight, Goal::Wander(p));
            }
        } else {
            for _ in 0..4 {
                let cand = TilePos::new(
                    cx + r.gen_range(-rad..=rad),
                    cy + r.gen_range(-rad..=rad),
                    me.z,
                );
                if w.grid.in_bounds(cand) && w.grid.walkable(cand) && nav.reach(me, cand) {
                    consider(wander * r.gen_range(0.6..1.0), Goal::Wander(cand));
                    break;
                }
            }
        }
    }
    consider(if night { 0.5 } else { w.policy.loiter }, Goal::Loiter);
    let _ = Need::Comfort;
    ranking.pick(w, i);
    let best = ranking.top[0]
        .as_ref()
        .map(|r| (r.offer.score, r.goal.clone()));
    let best_at = ranking.top[0].as_ref().map(|r| r.index);
    if let Some(c) = trace {
        if let Some(k) = best_at {
            c.options[k].chosen = true;
        }
        c.conditions = vec![
            crate::why::Condition {
                name: "hunger",
                value: hunger_p,
                ok: !hungry,
            },
            crate::why::Condition {
                name: "thirst",
                value: thirst_p,
                ok: !thirsty,
            },
            crate::why::Condition {
                name: "tiredness",
                value: rest_p,
                ok: rest_p <= 0.92,
            },
            crate::why::Condition {
                name: "days of food in store",
                value: days.unwrap_or(f32::NAN),
                ok: !short,
            },
            crate::why::Condition {
                name: if wet_weather && roofless {
                    "exposed to rain"
                } else {
                    "night near with no bed or roof"
                },
                value: if roofless { 1.0 } else { 0.0 },
                ok: !roofless,
            },
            crate::why::Condition {
                name: "arrival urge",
                value: survive,
                ok: survive <= 1.0,
            },
            crate::why::Condition {
                name: "leisure weight",
                value: leisure,
                ok: leisure >= 1.0,
            },
        ];
    }
    if let Some(t) = log {
        let chose = best
            .as_ref()
            .map_or("nothing".to_string(), |b| format!("{:?}", b.1));
        crate::debuglog::scored_decision(w, w.agents[i].id.0, &chose, t);
    }
    best.map(|b| b.1)
}

/// Stable, stack-resident preselection. Rank by individual value, preserving
/// exceptional targets even beyond seven better ordinary opportunities.
/// The original policy streams the options straight through in their old order.
struct Shortlist {
    entries: [Option<(bool, f32, Goal)>; 8],
    bounded: bool,
}

impl Shortlist {
    fn new(bounded: bool) -> Self {
        Self {
            entries: Default::default(),
            bounded,
        }
    }

    fn offer(
        &mut self,
        score: f32,
        goal: Goal,
        important: bool,
        consider: &mut impl FnMut(f32, Goal),
    ) {
        if !self.bounded {
            consider(score, goal);
            return;
        }
        let mut next = Some((important, score, goal));
        for slot in &mut self.entries {
            let Some((priority, value, _)) = &next else {
                break;
            };
            if slot
                .as_ref()
                .is_none_or(|(prior, v, _)| (priority, value) > (prior, v))
            {
                std::mem::swap(slot, &mut next);
            }
        }
    }

    fn submit(self, consider: &mut impl FnMut(f32, Goal)) {
        for (_, score, goal) in self.entries.into_iter().flatten() {
            consider(score, goal);
        }
    }
}

pub(crate) fn located(w: &World, i: usize, other: &crate::agents::Agent) -> bool {
    let me = &w.agents[i];
    me.knowledge.get(Known::Agent(other.id)).is_some_and(|b| {
        b.pos == other.pos && w.meta.tick.saturating_sub(b.seen_tick) <= 20 * TICKS_PER_MINUTE
    }) || in_sight(w, me, other)
}

/// Whether they can see `other` from where they stand.
fn in_sight(w: &World, me: &crate::agents::Agent, other: &crate::agents::Agent) -> bool {
    me.pos.z == other.pos.z
        && me.pos.dist(other.pos) <= crate::systems::perceive::sight_radius(w, me, w.meta.tick)
        && crate::mind::perception::line_of_sight(&w.grid, me.pos, other.pos)
}

/// Whether they know that `other` is lying hurt where they are (#198): they see it now, or saw it
/// or were told of it before. That someone they heard or smelt is there doesn't tell them.
fn knows_down(w: &World, i: usize, other: &crate::agents::Agent) -> bool {
    let me = &w.agents[i];
    me.knowledge.lies_hurt(other.id, other.pos) || in_sight(w, me, other)
}

/// Whether someone lying hurt is due a visit (#198). The first since they went down is, even if
/// they were nursed earlier that day. After it, another waits until the day's nursing has run
/// out, or until they are parched and some hours have passed.
fn down_visit_due(p: &crate::agents::Agent, now: u64) -> bool {
    let went_down = now.saturating_sub(u64::from(p.activity_ticks));
    let last = p
        .work_cooldowns
        .get(&down_comfort_key(p.id))
        .map(|until| until.saturating_sub(DOWN_COMFORT_TICKS))
        .filter(|at| *at >= went_down);
    last.is_none_or(|at| {
        p.tended_until < now
            || (p.needs.thirst < DOWN_COMFORT_THIRST && at + DOWN_COMFORT_TICKS <= now)
    })
}

/// Ids are ordinarily direct slots. Validate against the id so a compacted
/// or reordered population is still read correctly.
fn known_person(w: &World, id: AgentId) -> Option<&crate::agents::Agent> {
    w.agents
        .get(id.0 as usize)
        .filter(|o| o.id == id)
        .or_else(|| w.agents.iter().find(|o| o.id == id))
}

/// Recheck the actual pair before giving a friendly approach any special weight.
/// Ordinary friendship, family contact and nursing don't depend on this gate.
pub(crate) fn suitable(w: &World, i: usize, other: AgentId) -> bool {
    // scaffold: forces opinion floors .6 and 0, feud and welcome gates and four-hour company exclusion.
    // scaffold: forces special approach bars leaving, underage, partnered, grieving, other community, direct/foster/shared parents and children.
    let a = &w.agents[i];
    let Some(o) = known_person(w, other) else {
        return false;
    };
    let now = w.meta.tick;
    let available = |p: &crate::agents::Agent| {
        p.alive
            && p.species == crate::agents::Species::Person
            && !p.leaving
            && p.of_age(now)
            && p.partner.is_none()
            && !p.thoughts.has(crate::mind::ThoughtKind::LostSomeone)
            && !crate::mind::bereavement::forbids_pairing(p, now)
    };
    let parents = |p: &crate::agents::Agent| [p.mother, p.father, p.foster];
    a.id != o.id
        && available(a)
        && available(o)
        && a.community == o.community
        && !parents(a).contains(&Some(o.id))
        && !parents(o).contains(&Some(a.id))
        && !a.children.contains(&o.id)
        && !o.children.contains(&a.id)
        && !parents(a)
            .into_iter()
            .flatten()
            .any(|id| parents(o).contains(&Some(id)))
        && a.opinion_of(o.id) >= 0.6
        && o.opinion_of(a.id) >= 0.0
        && !crate::feuds::across(w, a.id, o.id)
        && crate::cooperation::welcomes(w, i, o)
        && !a.memories.short.iter().any(|m| {
            m.kind == MemKind::Company
                && m.subject == Subject::Person(other)
                && now.saturating_sub(m.tick) < 4 * TICKS_PER_HOUR
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// OST-1544: the leisure rule names every goal, with no wildcard. The exhaustive match in
    /// `is_leisure` is the compile-time guard; this pins the intended classification so a chore
    /// or a grave visit can never quietly lose its leisure weight, and nothing else gains it.
    /// Secured and unsecured choices both run through this gate in the digest runs.
    #[test]
    fn is_leisure_classifies_every_goal() {
        let at = TilePos::new(0, 0, 2);
        let leisure = [
            Goal::Talk(AgentId(1), at),
            Goal::Wander(at),
            Goal::Loiter,
            Goal::Gather(at),
            Goal::VisitGrave(at, AgentId(1)),
            Goal::LookAtGrave(at),
            Goal::StudyThin(at),
            Goal::Chore(ChoreKind::Mend(StructureId(1)), at),
            Goal::Study(crate::ids::ItemId(1), at),
        ];
        let work_or_need = [
            Goal::Search(None, at),
            Goal::EatItem(crate::ids::ItemId(1), at),
            Goal::Forage(at),
            Goal::SleepBed(StructureId(1), at),
            Goal::SleepHere,
            Goal::SleepUnder(at),
            Goal::Seek(at),
            Goal::Investigate(at, crate::experience::Response::Observe),
            Goal::Revisit(at),
            Goal::Stock(at),
            Goal::Work(crate::work::DesignationId(1)),
            Goal::Warm(at),
            Goal::Shade(at),
            Goal::Respond(at, crate::mind::Technique::BeatFlames),
            Goal::Flee(at),
            Goal::Tend(AgentId(1), at),
            Goal::Confront(AgentId(1), at),
            Goal::Welcome(1, at),
            Goal::Avenge(AgentId(1), at),
            Goal::Drink(at, crate::water::DrinkSource::Hearth(at)),
            Goal::Watch(at),
            Goal::Tell(AgentId(1), at),
            Goal::Answer(AgentId(1), at),
            Goal::GiveFood(AgentId(1), crate::ids::ItemId(1), at),
            Goal::Fetch(crate::ids::ItemId(1), at),
        ];
        for g in leisure {
            assert!(g.is_leisure(), "{g:?} counts as leisure");
        }
        for g in work_or_need {
            assert!(!g.is_leisure(), "{g:?} is not leisure");
        }
    }
}
