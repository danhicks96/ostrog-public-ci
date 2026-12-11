//! What one person can see another doing: a small, stable set of acts derived from the
//! activity and the world as they stand. `act_of` is a pure function of existing state.
//! Append-only.
//!
//! `act_of` does not decide whether an onlooker could see the act and is not the camera tally
//! of visible activity. The look (`systems::perceive`, OST-457) works it out once a tick for
//! each person in a cell someone looks into, and notes the nearest acts in sight in the
//! looker's `Agent::seen_acts` with `note_seen`. Nothing reads that ring yet.

use serde::{Deserialize, Serialize};

use crate::agents::Agent;
use crate::ids::AgentId;
use crate::mind::activity::Activity;
use crate::mind::feelings::FeelingKind;
use crate::structures::StructureKind;
use crate::work::DesignationId;
use crate::work::DesignationKind;
use crate::world_state::World;

/// Variants are appended only: saves store them by position.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ActKind {
    /// Asleep with no bed.
    SleepingRough,
    /// Eating with no table or stool within a tile.
    EatingOnGround,
    /// Standing about while the community's needs are not secured.
    IdleInNeed,
    /// Hauling to a stockpile.
    CarryingForStore,
    /// Working on a build order.
    Building,
    /// Looking after someone hurt or sick.
    Tending,
    /// Awake near the grave of someone they held dear.
    Mourning,
    /// Awake and in strong grief.
    Weeping,
}

/// How near a grave counts as mourning at it, in tiles.
const MOURN_RANGE: i32 = 2;
/// How well they must have held the dead.
const HELD: f32 = 0.3;
/// How strong a grief shows as weeping.
const WEEP: f32 = 0.5;

/// How many seen acts one person keeps (OST-457): the oldest goes first.
pub const SEEN_ACTS: usize = 16;
/// The same act by the same person seen again within this long is habituated (OST-457).
pub const ACT_HABIT: u64 = crate::time::TICKS_PER_DAY;

/// One act seen: who did it, what it was, and when it was seen (OST-457).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct SeenAct {
    pub who: AgentId,
    pub act: ActKind,
    pub tick: u64,
}

/// Keep `who` seen doing `act` at `tick` in the ring, unless the same act by them is already
/// there from within `ACT_HABIT`. Whether it was kept.
pub fn note_seen(ring: &mut Vec<SeenAct>, who: AgentId, act: ActKind, tick: u64) -> bool {
    let habituated = ring
        .iter()
        .any(|s| s.who == who && s.act == act && tick.saturating_sub(s.tick) < ACT_HABIT);
    if habituated {
        return false;
    }
    if ring.len() >= SEEN_ACTS {
        ring.remove(0);
    }
    ring.push(SeenAct { who, act, tick });
    true
}

/// Whether `a` is standing about, the only state `secured` is asked for (OST-457).
pub fn standing_about(a: &Agent) -> bool {
    matches!(a.activity, Activity::Idle | Activity::Loitering { .. })
}

/// A cheap necessary condition for `act_of` to name an act, without the lookups it makes
/// into designations or `secured` (OST-457): false for most walkers and anyone asleep in a bed.
pub fn may_act(w: &World, a: &Agent) -> bool {
    match &a.activity {
        Activity::Sleeping { bed: None, .. }
        | Activity::Eating { .. }
        | Activity::Working { .. } => true,
        Activity::Sleeping { .. } => false,
        _ => {
            standing_about(a)
                || a.feelings.of(FeelingKind::Grief) > WEEP
                || w.graves
                    .iter()
                    .any(|g| g.pos.z == a.pos.z && g.pos.dist(a.pos) <= MOURN_RANGE)
        }
    }
}

/// What `a` is seen doing, if it is one of the acts; None for walking and most work.
/// `secured`: whether everything `decide::secured` asks is secured for their community.
pub fn act_of(w: &World, a: &Agent, secured: bool) -> Option<ActKind> {
    act_of_by(w, a, || secured)
}

/// `act_of`, asking `secured` only when the answer turns on it: for one standing about with
/// nothing else to show (OST-457), as it is the costliest of the questions.
pub fn act_of_by(w: &World, a: &Agent, secured: impl FnOnce() -> bool) -> Option<ActKind> {
    act_core(
        w,
        a,
        secured,
        |id| work_act(w.designations.iter().find(|d| d.id == id).map(|d| &d.kind)),
        || {
            w.structures.iter().any(|s| {
                matches!(s.kind, StructureKind::Table | StructureKind::Stool)
                    && s.pos.z == a.pos.z
                    && s.pos.dist(a.pos) <= 1
            })
        },
    )
}

/// What the world's seats say, gathered in one pass the first time it is asked, for a caller
/// working out the acts of many people against one world (OST-457). Gives what `act_of_by` does.
#[derive(Default)]
pub struct Lookups {
    seats: std::sync::OnceLock<std::collections::BTreeSet<(i32, i32, i32)>>,
}

impl Lookups {
    pub fn act_of_by(
        &self,
        w: &World,
        a: &Agent,
        secured: impl FnOnce() -> bool,
    ) -> Option<ActKind> {
        act_core(
            w,
            a,
            secured,
            |id| {
                // Ids are given out rising and pushed at the end, so the roster is sorted
                // by them; if it ever were not, the scan finds it.
                let ds = &w.designations;
                let at = ds
                    .binary_search_by_key(&id, |d| d.id)
                    .ok()
                    .or_else(|| ds.iter().position(|d| d.id == id));
                work_act(at.map(|i| &ds[i].kind))
            },
            || {
                let seats = self.seats.get_or_init(|| {
                    w.structures
                        .iter()
                        .filter(|s| matches!(s.kind, StructureKind::Table | StructureKind::Stool))
                        .map(|s| (s.pos.x, s.pos.y, s.pos.z))
                        .collect()
                });
                (-1..=1).any(|dx| {
                    (-1..=1).any(|dy| seats.contains(&(a.pos.x + dx, a.pos.y + dy, a.pos.z)))
                })
            },
        )
    }
}

/// The act of working on a designation of this kind.
fn work_act(kind: Option<&DesignationKind>) -> Option<ActKind> {
    match kind {
        Some(DesignationKind::Haul) => Some(ActKind::CarryingForStore),
        Some(DesignationKind::Tend(_)) => Some(ActKind::Tending),
        Some(
            DesignationKind::BuildWall(_)
            | DesignationKind::BuildDoor
            | DesignationKind::BuildFloor(_)
            | DesignationKind::BuildRoof(_)
            | DesignationKind::BuildStructure(..),
        ) => Some(ActKind::Building),
        _ => None,
    }
}

fn act_core(
    w: &World,
    a: &Agent,
    secured: impl FnOnce() -> bool,
    work: impl FnOnce(DesignationId) -> Option<ActKind>,
    seated: impl FnOnce() -> bool,
) -> Option<ActKind> {
    match &a.activity {
        Activity::Sleeping { bed: None, .. } => return Some(ActKind::SleepingRough),
        Activity::Sleeping { .. } => return None,
        Activity::Eating { .. } => return (!seated()).then_some(ActKind::EatingOnGround),
        Activity::Working { plan } => return work(plan.designation),
        _ => {}
    }
    if a.feelings.of(FeelingKind::Grief) > WEEP {
        return Some(ActKind::Weeping);
    }
    let at_grave = w.graves.iter().any(|g| {
        g.pos.z == a.pos.z
            && g.pos.dist(a.pos) <= MOURN_RANGE
            && a.relationships
                .get(&g.dead)
                .is_some_and(|r| r.opinion > HELD)
    });
    if at_grave {
        return Some(ActKind::Mourning);
    }
    if standing_about(a) && !secured() {
        return Some(ActKind::IdleInNeed);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::Species;
    use crate::ids::{ItemId, TilePos};
    use crate::world::gen::GenParams;
    use crate::world::Material;

    fn one() -> (World, usize) {
        let mut w = World::generate(7, GenParams::small());
        w.spawn_agent(Species::Person, TilePos::new(30, 30, 2));
        let i = w.agents.len() - 1;
        (w, i)
    }

    #[test]
    fn sleeping_on_the_ground_is_sleeping_rough() {
        let (mut w, i) = one();
        w.agents[i].activity = Activity::Sleeping {
            bed: None,
            until: 9,
        };
        assert_eq!(act_of(&w, &w.agents[i], true), Some(ActKind::SleepingRough));
        w.agents[i].activity = Activity::Sleeping {
            bed: Some(crate::ids::StructureId(1)),
            until: 9,
        };
        assert_eq!(act_of(&w, &w.agents[i], true), None);
    }

    #[test]
    fn eating_beside_a_table_is_not_on_the_ground() {
        let (mut w, i) = one();
        w.agents[i].activity = Activity::Eating {
            item: ItemId(1),
            ticks_left: 5,
        };
        assert_eq!(
            act_of(&w, &w.agents[i], true),
            Some(ActKind::EatingOnGround)
        );
        w.place_structure(
            StructureKind::Table,
            TilePos::new(31, 30, 2),
            Material::WOOD,
            false,
        );
        assert_eq!(act_of(&w, &w.agents[i], true), None);
    }

    #[test]
    fn standing_about_in_a_hunger_is_idle_in_need() {
        let (mut w, i) = one();
        w.agents[i].activity = Activity::Idle;
        assert_eq!(act_of(&w, &w.agents[i], false), Some(ActKind::IdleInNeed));
        assert_eq!(act_of(&w, &w.agents[i], true), None);
        w.agents[i].activity = Activity::Loitering { ticks_left: 3 };
        assert_eq!(act_of(&w, &w.agents[i], false), Some(ActKind::IdleInNeed));
    }

    #[test]
    fn strong_grief_is_weeping_and_mild_grief_is_not() {
        let (mut w, i) = one();
        w.agents[i].activity = Activity::Idle;
        w.agents[i]
            .feelings
            .feel(FeelingKind::Grief, None, 0.3, 0, None);
        assert_eq!(act_of(&w, &w.agents[i], true), None);
        w.agents[i]
            .feelings
            .feel(FeelingKind::Grief, None, 0.8, 1, None);
        assert_eq!(act_of(&w, &w.agents[i], true), Some(ActKind::Weeping));
        // Asleep, grief shows nothing: the sleeping arms return before it is read.
        w.agents[i].activity = Activity::Sleeping {
            bed: Some(crate::ids::StructureId(1)),
            until: 9,
        };
        assert_eq!(act_of(&w, &w.agents[i], true), None);
    }

    /// The lazy forms the look uses give the answers `secured` and `food_days` do.
    #[test]
    fn the_lazy_secured_asks_what_secured_asks() {
        use crate::systems::{decide, settlement};
        let mut w = World::generate(7, GenParams::small());
        w.meta.founding_site = TilePos::new(30, 30, 2);
        let ids = w.found_party(5);
        let cid = w.agents.iter().find(|a| a.id == ids[0]).unwrap().community;
        let home = TilePos::new(30, 30, 2);
        for load in [0u32, 1, 3, 9, 40] {
            w.items.clear();
            if load > 0 {
                w.drop_item(crate::items::ItemKind::Berries, load, home);
            }
            let cid = cid.expect("a community");
            let days = settlement::food_days(&w, cid);
            assert_eq!(
                settlement::food_days_below(&w, cid, decide::SECURE_DAYS),
                days < decide::SECURE_DAYS
            );
            for hour in [3u64, 12, 17, 22] {
                w.meta.tick = hour * crate::time::TICKS_PER_HOUR;
                for need in [0.2f32, 0.9] {
                    for i in 0..w.agents.len() {
                        w.agents[i].needs.hunger = need;
                        w.agents[i].needs.thirst = 0.9;
                        let a = &w.agents[i];
                        assert_eq!(
                            decide::all_secured(&w, a, || settlement::food_days_below(
                                &w,
                                cid,
                                decide::SECURE_DAYS
                            )),
                            decide::secured(&w, a, Some(days)).all()
                        );
                    }
                }
            }
        }
    }
}
