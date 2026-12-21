//! #454: a role is the work someone has been doing (duties.rs), not one of each handed to the
//! best hand by skill (docs/design-institutions.md).

use hf_sim::duties::{self, DUTY_MINUTES, KINDS};
use hf_sim::events::EventKind;
use hf_sim::mind::Skill;
use hf_sim::society::Role;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
use hf_sim::work::DesignationKind;
use hf_sim::World;

fn party(seed: u64) -> World {
    let mut w = World::opening_world(seed);
    for a in w.agents.iter_mut() {
        a.duties = Default::default();
        a.role = None;
    }
    w
}

fn people(w: &World) -> Vec<usize> {
    (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && w.agents[i].community.is_some())
        .collect()
}

fn work(w: &mut World, i: usize, kind: DesignationKind, minutes: u32) {
    for _ in 0..minutes {
        duties::worked(w, i, kind);
    }
}

#[test]
fn the_one_who_has_been_cooking_is_the_cook_not_the_best_cook_who_never_did() {
    let mut w = party(4541);
    let p = people(&w);
    let (cook, skilled) = (p[0], p[1]);
    w.agents[skilled].skills.practise(Skill::Cooking, 50.0);
    work(&mut w, cook, DesignationKind::Cook, 300);
    duties::daily(&mut w);
    assert_eq!(w.agents[cook].role, Some(Role::Cook));
    assert_ne!(
        w.agents[skilled].role,
        Some(Role::Cook),
        "skill alone gives no role"
    );
    assert!(
        p.iter().skip(2).all(|&i| w.agents[i].role.is_none()),
        "nobody who has done no work holds a role"
    );
    assert!(w.events.pending.iter().any(
        |e| matches!(&e.kind, EventKind::RoleTaken { agent, role } if *agent == w.agents[cook].id && role == "cook")
    ));
}

#[test]
fn a_role_can_be_shared_and_one_person_can_hold_two_duties() {
    let mut w = party(4542);
    let p = people(&w);
    work(&mut w, p[0], DesignationKind::Mine, 400);
    work(&mut w, p[1], DesignationKind::Mine, 300);
    work(&mut w, p[1], DesignationKind::Haul, 200);
    duties::daily(&mut w);
    assert_eq!(w.agents[p[0]].role, Some(Role::Miner));
    assert_eq!(w.agents[p[1]].role, Some(Role::Miner), "two miners");
    assert_eq!(
        w.agents[p[1]].duties.held,
        vec![Role::Miner, Role::Hauler],
        "and one of them hauls too"
    );
    // Their duties weigh their choice of work, as the role did.
    let held = &w.agents[p[1]].duties.held;
    assert!(duties::fit(held, DesignationKind::Haul) > 1.0);
    assert!(duties::fit(held, DesignationKind::Mine) > 1.0);
    assert!(duties::fit(held, DesignationKind::Cook) < 1.0);
    assert_eq!(duties::fit(&[], DesignationKind::Cook), 1.0);
}

#[test]
fn a_duty_nobody_keeps_doing_fades_and_passes_to_whoever_takes_it_up() {
    let mut w = party(4543);
    let p = people(&w);
    let (cook, other) = (p[0], p[1]);
    work(&mut w, cook, DesignationKind::Cook, 600);
    duties::daily(&mut w);
    assert_eq!(w.agents[cook].role, Some(Role::Cook));
    // The cook stops; someone else cooks a couple of hours a day.
    let mut days = 0;
    while w.agents[cook].role.is_some() {
        w.meta.tick += TICKS_PER_DAY;
        work(&mut w, other, DesignationKind::Cook, 120);
        duties::daily(&mut w);
        days += 1;
        assert!(days < 60, "the duty never faded");
    }
    assert_eq!(
        w.agents[other].role,
        Some(Role::Cook),
        "the one who took it up"
    );
    assert!(w.events.pending.iter().any(
        |e| matches!(&e.kind, EventKind::RoleLeft { agent, .. } if *agent == w.agents[cook].id)
    ));
}

#[test]
fn in_an_opening_roles_come_only_from_work_done() {
    let mut w = party(4544);
    for _ in 0..(3 * TICKS_PER_DAY) {
        w.step();
    }
    let p = people(&w);
    assert!(
        p.iter()
            .any(|&i| w.agents[i].duties.minutes.iter().any(|&m| m > 0)),
        "work at orders is counted"
    );
    for &i in &p {
        let a = &w.agents[i];
        if let Some(r) = a.role {
            let k = KINDS.iter().position(|x| *x == r).unwrap();
            assert!(
                a.duties.minutes[k] >= DUTY_MINUTES,
                "{} holds {r:?} with {} minutes of it",
                a.name,
                a.duties.minutes[k]
            );
        }
    }
}

/// #602: in an opening people gather food from the first day, and those who gather most are
/// known for it; the hurt are tended, and whoever tends them comes to hold it as a duty.
#[test]
fn those_who_gather_and_tend_hold_those_duties() {
    let mut w = party(4545);
    // Supply one dressing per planned injury. Without medicine, family may share
    // the care so evenly that nobody gets a second turn. Leave the choice to them.
    w.drop_item(hf_sim::items::ItemKind::Poultice, 4, w.meta.founding_site);
    let p = people(&w);
    let mut tends: std::collections::BTreeMap<hf_sim::ids::AgentId, u32> = Default::default();
    for day in 0..4u64 {
        // Each morning someone is hurt and needs nursing.
        let k = p[(day as usize) % 2];
        hf_sim::systems::health::wound(
            &mut w,
            k,
            hf_sim::body::Part::ARM_L,
            hf_sim::body::WoundKind::Cut,
            0.6,
            0.4,
            "in a test",
            None,
        );
        for _ in 0..TICKS_PER_DAY {
            w.step();
            for e in &w.last_events {
                if let EventKind::Tended { healer, .. } = e.kind {
                    *tends.entry(healer).or_default() += 1;
                }
            }
        }
    }
    assert!(
        p.iter()
            .any(|&i| w.agents[i].duties.held.contains(&Role::Forager)),
        "someone gathers enough to be known for it"
    );
    let (healer, n) = tends
        .iter()
        .max_by_key(|(id, n)| (**n, std::cmp::Reverse(id.0)))
        .map(|(id, n)| (*id, *n))
        .expect("the hurt were tended");
    let i = w.agents.iter().position(|a| a.id == healer).unwrap();
    assert!(n >= 2, "tended {n} times");
    assert!(
        w.agents[i].duties.held.contains(&Role::Healer),
        "{} tended {n} times and holds {:?}",
        w.agents[i].name,
        w.agents[i].duties.held
    );
}

/// A role is identity; one day ahead does not retitle someone, but three mornings
/// running does.
#[test]
fn a_role_does_not_flip_on_one_day() {
    let mut w = party(1325);
    let p = people(&w);
    let i = p[0];
    duties::credit(&mut w, i, Role::Forager, 1000);
    duties::daily(&mut w);
    assert_eq!(w.agents[i].role, Some(Role::Forager));

    // A single day's hauling puts haul minutes well over the forage ones, but the role does
    // not flip on the first day the margin is crossed.
    duties::credit(&mut w, i, Role::Hauler, 2000);
    duties::daily(&mut w);
    assert_eq!(
        w.agents[i].role,
        Some(Role::Forager),
        "one day over the margin does not retitle them"
    );

    // A second morning still running: still forager.
    duties::daily(&mut w);
    assert_eq!(w.agents[i].role, Some(Role::Forager));

    // A third consecutive morning over the margin: the role switches, once.
    duties::daily(&mut w);
    assert_eq!(w.agents[i].role, Some(Role::Hauler));
    let taken: Vec<_> = w
        .events
        .pending
        .iter()
        .filter(|e| {
            matches!(&e.kind, EventKind::RoleTaken { agent, role } if *agent == w.agents[i].id && role == "hauler")
        })
        .collect();
    assert_eq!(taken.len(), 1, "exactly one RoleTaken for the switch");
}

#[test]
fn tending_and_gathering_fade_when_they_stop() {
    let mut w = party(4546);
    let p = people(&w);
    duties::credit(&mut w, p[0], Role::Healer, duties::TEND_CREDIT * 3);
    duties::credit(&mut w, p[0], Role::Hauler, 3000);
    duties::credit(&mut w, p[1], Role::Forager, duties::FORAGE_CREDIT * 12);
    duties::daily(&mut w);
    assert!(
        w.agents[p[0]].duties.held.contains(&Role::Healer),
        "a healer though they haul far more"
    );
    assert!(w.agents[p[1]].duties.held.contains(&Role::Forager));
    // Gathering takes nobody off other work; a healer is keener to tend.
    let held = w.agents[p[1]].duties.held.clone();
    assert_eq!(held, vec![Role::Forager]);
    assert_eq!(duties::fit(&held, DesignationKind::Cook), 1.0);
    assert!(duties::fit(&[Role::Healer], DesignationKind::Tend(w.agents[p[2]].id)) > 1.0);
    for _ in 0..10 {
        duties::daily(&mut w);
    }
    assert!(!w.agents[p[0]].duties.held.contains(&Role::Healer));
    assert!(!w.agents[p[1]].duties.held.contains(&Role::Forager));
}

#[test]
fn a_child_who_forages_holds_no_duty_until_of_age() {
    let mut w = party(1582);
    w.meta.tick = 30 * TICKS_PER_YEAR;
    let i = people(&w)[0];
    w.agents[i].age_scale = 1.0;
    w.agents[i].born = (w.meta.tick - 6 * TICKS_PER_YEAR) as i64;
    let k = KINDS.iter().position(|r| *r == Role::Forager).unwrap();
    w.agents[i].duties.minutes = vec![0; KINDS.len()];
    w.agents[i].duties.minutes[k] = DUTY_MINUTES * 3;
    duties::daily(&mut w);
    assert_eq!(w.agents[i].role, None, "a 6-year-old holds no role");
    assert!(w.agents[i].duties.held.is_empty());
    assert!(!w.events.pending.iter().any(
        |e| matches!(&e.kind, EventKind::RoleTaken { agent, .. } if *agent == w.agents[i].id)
    ));
    assert!(!w
        .events
        .pending
        .iter()
        .any(|e| matches!(&e.kind, EventKind::RoleLeft { agent, .. } if *agent == w.agents[i].id)));
    // Sixteen: the minutes kept counting, so the role comes the next morning.
    w.agents[i].born = (w.meta.tick - 16 * TICKS_PER_YEAR) as i64;
    w.agents[i].duties.minutes.iter_mut().for_each(|m| *m *= 2);
    duties::daily(&mut w);
    assert_eq!(w.agents[i].role, Some(Role::Forager));
}

/// Saves are named-field MessagePack, so a save written before the role-switch counter existed
/// (no `challenger` key) loads with the counter empty.
#[test]
fn an_older_save_without_the_challenger_counter_loads() {
    #[derive(serde::Serialize)]
    struct Before {
        minutes: Vec<u32>,
        held: Vec<Role>,
    }
    let old = Before {
        minutes: vec![300, 0, 0, 0, 0, 0, 0],
        held: vec![Role::Forager],
    };
    let mut bytes = Vec::new();
    let mut ser = rmp_serde::Serializer::new(&mut bytes).with_struct_map();
    serde::Serialize::serialize(&old, &mut ser).unwrap();
    let d: duties::Duties = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(d.minutes, old.minutes);
    assert_eq!(d.held, old.held);
    assert_eq!(d.challenger, None);
}

// ---- #1776: a duty's own chores are scored as its own work ----

mod own_chores {
    use super::*;
    use hf_sim::ids::{AgentId, StructureId};
    use hf_sim::structures::StructureKind;
    use hf_sim::world::Material;

    /// Every kind of work the tally credits to a duty (`duties::kind_of`), with the duty it
    /// makes. A kind added to the tally without a matching keenness in `fit` shows up here.
    fn credited() -> Vec<(DesignationKind, Role)> {
        use DesignationKind as K;
        let (m, s, a) = (Material::STONE_BLOCK, StructureId(0), AgentId(0));
        vec![
            (K::BuildWall(m), Role::Builder),
            (K::BuildDoor, Role::Builder),
            (K::BuildFloor(m), Role::Builder),
            (K::BuildRoof(m), Role::Builder),
            (K::BuildStructure(StructureKind::Bed, m), Role::Builder),
            (K::BuildStairs(m), Role::Builder),
            (K::ClearRoof, Role::Builder),
            (K::Chop, Role::Builder),
            (K::Sow, Role::Farmer),
            (K::Harvest, Role::Farmer),
            (K::Cook, Role::Cook),
            (K::Mine, Role::Miner),
            (K::DigStairs, Role::Miner),
            (K::DigEarth, Role::Miner),
            (K::DigChannel, Role::Miner),
            (K::Haul, Role::Hauler),
            (K::FuelHearth(s), Role::Hauler),
            (K::FuelLamp(s), Role::Hauler),
            (K::FetchWater, Role::Hauler),
            (K::Tend(a), Role::Healer),
            (K::TakeLimb(a), Role::Healer),
        ]
    }

    #[test]
    fn every_kind_of_work_that_earns_a_duty_is_keener_work_for_one_who_holds_it() {
        for (kind, role) in credited() {
            assert_eq!(duties::kind_of(kind), Some(role), "{kind:?} earns {role:?}");
            assert!(
                duties::fit(&[role], kind) > 1.0,
                "{kind:?} is not scored as {role:?}'s own work: {}",
                duties::fit(&[role], kind)
            );
        }
    }

    #[test]
    fn the_six_chores_that_were_scored_as_strangers_work_are_now_their_specialists_own() {
        use DesignationKind as K;
        let s = StructureId(0);
        for (kind, role) in [
            (K::ClearRoof, Role::Builder),
            (K::DigEarth, Role::Miner),
            (K::DigChannel, Role::Miner),
            (K::FuelHearth(s), Role::Hauler),
            (K::FuelLamp(s), Role::Hauler),
            (K::FetchWater, Role::Hauler),
        ] {
            assert_eq!(duties::fit(&[role], kind), 1.5, "{kind:?}");
        }
    }

    #[test]
    fn a_duty_earned_by_a_channel_water_or_a_roof_scores_that_work_as_its_own() {
        let mut w = party(4541);
        let p = people(&w);
        work(&mut w, p[0], DesignationKind::DigChannel, 400);
        work(&mut w, p[1], DesignationKind::FetchWater, 400);
        work(&mut w, p[2], DesignationKind::ClearRoof, 400);
        duties::daily(&mut w);
        for (i, kind, role) in [
            (p[0], DesignationKind::DigChannel, Role::Miner),
            (p[1], DesignationKind::FetchWater, Role::Hauler),
            (p[2], DesignationKind::ClearRoof, Role::Builder),
        ] {
            let held = &w.agents[i].duties.held;
            assert!(held.contains(&role), "{role:?} earned: {held:?}");
            assert!(duties::fit(held, kind) > 1.0, "{kind:?} for {held:?}");
        }
    }

    #[test]
    fn unrelated_work_keeps_its_penalty_and_the_untrained_are_unchanged() {
        use DesignationKind as K;
        // Another duty's chore, or an unlisted one, is still a stranger's work to a specialist.
        assert_eq!(duties::fit(&[Role::Miner], K::Cook), 0.8);
        assert_eq!(duties::fit(&[Role::Miner], K::FetchWater), 0.8);
        assert_eq!(duties::fit(&[Role::Hauler], K::DigChannel), 0.8);
        assert_eq!(duties::fit(&[Role::Builder], K::DigEarth), 0.8);
        // Nobody who holds nothing is keener or less keen on anything.
        for kind in [
            K::ClearRoof,
            K::DigEarth,
            K::DigChannel,
            K::FetchWater,
            K::Cook,
        ] {
            assert_eq!(duties::fit(&[], kind), 1.0, "{kind:?}");
        }
    }
}
