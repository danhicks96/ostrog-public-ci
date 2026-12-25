//! The pose a person-shaped body is drawn in for what they are doing (OST-457). One map for the
//! bridge and the alive report, so a measured share of idle hours cannot drift from the screen.
//! Movement, fights, fresh wounds and the dead are chosen by the bridge before this is asked.

use crate::mind::{Activity, Stay};
use crate::work::Step;

pub const POSE_IDLE: i32 = 0;
pub const POSE_WALK: i32 = 1;
pub const POSE_WORK: i32 = 2;
pub const POSE_CARRY: i32 = 3;
pub const POSE_SLEEP: i32 = 4;
pub const POSE_TALK: i32 = 10;
pub const POSE_EAT: i32 = 11;
pub const POSE_DRINK: i32 = 12;
pub const POSE_SIT: i32 = 13;
pub const POSE_LOOK: i32 = 14;
pub const POSE_DAZED: i32 = 15;
pub const POSE_WARM: i32 = 16;

/// The pose of a person standing where they are for `activity`; `carrying` is whether they hold
/// something other than food. An activity that is a walk (Going, Wandering, Giving to someone
/// away, Fetching) is drawn walking.
pub fn pose_of(activity: &Activity, carrying: bool) -> i32 {
    match activity {
        Activity::Going { .. } | Activity::Wandering { .. } => POSE_WALK,
        Activity::Sleeping { .. } => POSE_SLEEP,
        Activity::Foraging { .. } => POSE_WORK,
        Activity::Eating { .. } => POSE_EAT,
        Activity::Talking { .. } => POSE_TALK,
        Activity::Drinking { .. } => POSE_DRINK,
        Activity::Staying { why, .. } => match why {
            Stay::AtHearth
            | Stay::Withdrawn
            | Stay::Praying
            | Stay::StudyingThin
            | Stay::CatchingBreath
            | Stay::AtObservance => POSE_SIT,
            Stay::Searching | Stay::LookingAbout => POSE_LOOK,
            Stay::Dazed | Stay::Sulking => POSE_DAZED,
            Stay::Warming => POSE_WARM,
            Stay::Parleying => POSE_TALK,
            _ => POSE_IDLE,
        },
        Activity::Working { plan } => match plan.current() {
            Some(Step::Work { .. }) => POSE_WORK,
            _ if carrying => POSE_CARRY,
            _ => POSE_IDLE,
        },
        _ => POSE_IDLE,
    }
}
