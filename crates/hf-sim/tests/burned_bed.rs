//! #1650: a bed that has burned away (or been taken down) gives no more bed rest. The sleep step
//! checked only that the sleeper's bed id was not shared, never that the structure still stood,
//! so someone who lay down in a bed that burned half an hour later went on sleeping "in bed" for
//! the rest of the night: the bed's comfort and its doubled healing kept coming, and the wake
//! record said `in_bed` as it did for the intact control. Four cases are staged on a meadow at
//! 21:00 with an injured sleeper: the bed intact, no bed at all, the bed removed before they
//! arrive, and the bed destroyed 720 ticks into the night.

use hf_sim::agents::Species;
use hf_sim::body::{Part, WoundKind};
use hf_sim::events::EventKind;
use hf_sim::ids::{StructureId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{act, hazards, health, needs};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const BED: TilePos = TilePos::new(30, 30, 2);
/// The night is read four hours in: the intact sleeper, rested, wakes a little after seven.
const READ_AT: u64 = 4 * TICKS_PER_HOUR;

/// A flat meadow at 21:00 on day 1, with a bed at `BED` if asked, and one injured person there.
/// Returns the world, the person's index and the bed's id.
fn staged(seed: u64, with_bed: bool) -> (World, usize, Option<StructureId>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = TICKS_PER_DAY + 21 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let bed = with_bed.then(|| {
        w.place_structure(StructureKind::Bed, BED, Material::WOOD, false);
        w.structures.iter().find(|s| s.pos == BED).unwrap().id
    });
    let id = w.spawn_agent(Species::Person, BED);
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    {
        let a = &mut w.agents[i];
        a.needs.rest = 0.3;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.warmth = 1.0;
        a.needs.social = 1.0;
        a.needs.comfort = 0.5;
    }
    health::wound(
        &mut w,
        i,
        Part::ARM_L,
        WoundKind::Bruise,
        0.5,
        0.0,
        "in a test",
        None,
    );
    (w, i, bed)
}

/// The person is put to sleep, in the bed if there is one, for the night.
fn lie_down(w: &mut World, i: usize, bed: Option<StructureId>) {
    let tick = w.meta.tick;
    w.agents[i].activity = Activity::Sleeping {
        bed,
        until: tick + 12 * TICKS_PER_HOUR,
    };
    w.agents[i].activity_ticks = 0;
}

/// One tick of the steps that touch a sleeper, in pipeline order.
fn tick(w: &mut World) {
    w.meta.tick += 1;
    hazards::step(w);
    needs::step(w);
    act::step(w);
    health::step(w);
}

/// What the night came to: how the sleeper was at four hours, and the `in_bed` of the `Slept`
/// record when they woke, if they had by sixteen hours.
struct Night {
    comfort: f32,
    wound: f32,
    still_in_bed_at_read: bool,
    in_bed_recorded: Option<bool>,
}

/// Run the night, taking the bed down `bed_goes_at` ticks in if given.
fn night(w: &mut World, i: usize, bed: Option<StructureId>, bed_goes_at: Option<u64>) -> Night {
    let start = w.meta.tick;
    let mut read: Option<(f32, f32, bool)> = None;
    let mut recorded = None;
    for t in 1..=16 * TICKS_PER_HOUR {
        if Some(t) == bed_goes_at {
            let gone = bed.expect("a bed to take down");
            w.structures.retain(|s| s.id != gone);
        }
        tick(w);
        for e in std::mem::take(&mut w.events.pending) {
            if let EventKind::Slept { in_bed, .. } = e.kind {
                recorded.get_or_insert(in_bed);
            }
        }
        if t == READ_AT {
            let a = &w.agents[i];
            let sev: f32 = a.body.wounds.iter().map(|x| x.severity).sum();
            read = Some((
                a.needs.comfort,
                sev,
                matches!(a.activity, Activity::Sleeping { bed: Some(_), .. }),
            ));
        }
        if recorded.is_some() && read.is_some() {
            break;
        }
    }
    assert!(w.meta.tick - start >= READ_AT);
    let (comfort, wound, still_in_bed_at_read) = read.expect("four hours run");
    Night {
        comfort,
        wound,
        still_in_bed_at_read,
        in_bed_recorded: recorded,
    }
}

#[test]
fn an_intact_bed_is_slept_in_all_night() {
    let (mut w, i, bed) = staged(16501, true);
    lie_down(&mut w, i, bed);
    let n = night(&mut w, i, bed, None);
    assert!(n.still_in_bed_at_read);
    assert_eq!(n.in_bed_recorded, Some(true), "recorded as a night in bed");
}

#[test]
fn ground_sleep_is_recorded_as_ground_sleep_and_heals_less() {
    let (mut w, i, bed) = staged(16501, true);
    lie_down(&mut w, i, bed);
    let intact = night(&mut w, i, bed, None);

    let (mut w, i, _) = staged(16501, false);
    lie_down(&mut w, i, None);
    let ground = night(&mut w, i, None, None);
    assert!(!ground.still_in_bed_at_read);
    assert_eq!(ground.in_bed_recorded, Some(false));
    assert!(
        ground.wound > intact.wound,
        "bed rest heals faster: ground {} vs bed {}",
        ground.wound,
        intact.wound
    );
    assert!(
        ground.comfort < intact.comfort,
        "a bed is more comfortable: ground {} vs bed {}",
        ground.comfort,
        intact.comfort
    );
}

#[test]
fn a_bed_destroyed_mid_sleep_stops_giving_bed_rest() {
    for seed in [16501, 16502, 16503] {
        let (mut w, i, bed) = staged(seed, true);
        lie_down(&mut w, i, bed);
        let intact = night(&mut w, i, bed, None);

        let (mut w, i, bed) = staged(seed, true);
        lie_down(&mut w, i, bed);
        let burned = night(&mut w, i, bed, Some(720));

        let (mut w, i, _) = staged(seed, false);
        lie_down(&mut w, i, None);
        let ground = night(&mut w, i, None, None);

        assert!(
            !burned.still_in_bed_at_read,
            "seed {seed}: no longer in a bed that is gone"
        );
        assert_eq!(
            burned.in_bed_recorded,
            Some(false),
            "seed {seed}: the night is not recorded as a night in bed"
        );
        assert!(
            burned.comfort < intact.comfort,
            "seed {seed}: comfort {} should fall short of the intact bed's {}",
            burned.comfort,
            intact.comfort
        );
        assert!(
            burned.wound > intact.wound,
            "seed {seed}: the wound mends slower than in the intact bed: {} vs {}",
            burned.wound,
            intact.wound
        );
        // What they had of the bed stays theirs: the hour they spent in it (the first hourly
        // healing falls at half past nine) took more off the wound than ground sleep did.
        assert!(
            burned.wound < ground.wound,
            "seed {seed}: credit for the time in the bed: {} vs ground {}",
            burned.wound,
            ground.wound
        );
    }
}

#[test]
fn a_bed_removed_before_the_sleeper_arrives_cannot_be_slept_in() {
    for seed in [16501, 16502, 16503] {
        let (mut w, i, bed) = staged(seed, true);
        let id = bed.unwrap();
        let tick = w.meta.tick;
        // They have walked to the bed and stand at it; the bed was taken down on the way.
        w.agents[i].path.clear();
        w.agents[i].activity = Activity::Going {
            to: BED,
            then: Box::new(Activity::Sleeping {
                bed: Some(id),
                until: tick + 12 * TICKS_PER_HOUR,
            }),
        };
        w.structures.retain(|s| s.id != id);
        w.events.pending.clear();
        act::step(&mut w);
        assert!(
            !matches!(w.agents[i].activity, Activity::Sleeping { .. }),
            "seed {seed}: not asleep in a bed that is gone, {:?}",
            w.agents[i].activity
        );
        assert!(
            w.events.pending.iter().any(|e| matches!(
                &e.kind,
                EventKind::PlanFailed { reason, .. } if reason == "the bed was gone"
            )),
            "seed {seed}: the plan failed for the bed"
        );
    }
}

#[test]
fn a_bed_that_is_there_on_arrival_is_slept_in() {
    for seed in [16501, 16502, 16503] {
        let (mut w, i, bed) = staged(seed, true);
        let tick = w.meta.tick;
        w.agents[i].path.clear();
        w.agents[i].activity = Activity::Going {
            to: BED,
            then: Box::new(Activity::Sleeping {
                bed,
                until: tick + 12 * TICKS_PER_HOUR,
            }),
        };
        act::step(&mut w);
        assert!(
            matches!(
                w.agents[i].activity,
                Activity::Sleeping { bed: Some(b), .. } if Some(b) == bed
            ),
            "seed {seed}: {:?}",
            w.agents[i].activity
        );
    }
}

#[test]
fn a_bed_that_really_burns_is_not_slept_in_afterwards() {
    for seed in [16501, 16502] {
        let (mut w, i, bed) = staged(seed, true);
        lie_down(&mut w, i, bed);
        assert!(
            w.ignite(BED, "a test"),
            "seed {seed}: the bed's tile takes fire"
        );
        let mut gone_at = None;
        for t in 1..=4 * TICKS_PER_HOUR {
            tick(&mut w);
            let standing = w.structures.iter().any(|s| Some(s.id) == bed);
            if !standing && gone_at.is_none() {
                gone_at = Some(t);
            }
            if gone_at.is_some() && t > gone_at.unwrap() + 5 {
                break;
            }
        }
        let gone = gone_at.unwrap_or_else(|| panic!("seed {seed}: the bed burned away"));
        // Whoever is still asleep is asleep on the ground; the burning may also have woken them.
        assert!(
            !matches!(
                w.agents[i].activity,
                Activity::Sleeping { bed: Some(_), .. }
            ),
            "seed {seed}: bed gone at {gone}, still 'in bed': {:?}",
            w.agents[i].activity
        );
    }
}
