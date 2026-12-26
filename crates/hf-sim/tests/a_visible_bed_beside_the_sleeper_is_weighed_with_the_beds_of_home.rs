//! #2074: a sleeper whose own finished bed stands beyond forty tiles of the community's home,
//! and whose record of it has gone, was never offered that bed, though they stood beside it in
//! plain sight. The offer drew its beds from the sleeper's records, then from the beds of home
//! (those within forty of the home), and looked at the beds in sight only when neither had
//! offered anything, so any bed of home, however far, shut the look out and the person walked
//! the length of the valley past their own bed. The beds in sight are now weighed with the
//! others, on score. Beds already offered are not offered twice.

use hf_sim::ids::{StructureId, TilePos};
use hf_sim::mind::{Activity, Known};
use hf_sim::policy::DecisionPolicy;
use hf_sim::structures::StructureKind;
use hf_sim::systems::decide;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(10, 40, 2);
const DAY: u64 = 40;

/// A wide flat meadow in mild daylight with one founded household at `HOME`, run on the
/// enhanced policy as the command line runs it. Nobody knows any bed yet.
fn meadow(seed: u64) -> World {
    let mut w = World::generate(
        seed,
        GenParams {
            width: 128,
            height: 80,
            ..GenParams::small()
        },
    );
    w.flatten(2, 2, 120, 76, 1);
    w.plants.clear();
    w.meta.founding_site = HOME;
    w.meta.tick = DAY * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.autoplan = false;
    w.rebuild_caches();
    w.found_party(2);
    w.policy = DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    w
}

fn bed(w: &mut World, at: TilePos) -> StructureId {
    w.place_structure(StructureKind::Bed, at, Material::WOOD, false);
    w.structures.iter().find(|s| s.pos == at).unwrap().id
}

/// Out on their feet, everything else met, beside `at`. The founder is the first person.
fn exhausted_beside(w: &mut World, at: TilePos) -> usize {
    let i = 0;
    let a = &mut w.agents[i];
    a.pos = at;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.needs.rest = 0.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.warmth = 1.0;
    a.needs.social = 1.0;
    i
}

/// The bed the sleeper's first decision names, whether they are on their way or already down.
fn chosen(w: &World, i: usize) -> Option<StructureId> {
    match &w.agents[i].activity {
        Activity::Sleeping { bed, .. } => *bed,
        Activity::Going { then, .. } => match &**then {
            Activity::Sleeping { bed, .. } => *bed,
            _ => None,
        },
        _ => None,
    }
}

/// One decision pass, with nothing else running first (the perception pass would note a bed
/// beside the sleeper and so put its record back).
fn decide_once(w: &mut World) {
    w.rebuild_caches();
    w.ensure_nav();
    decide::step(w);
}

struct Staged {
    w: World,
    sleeper: usize,
    far: StructureId,
    home_bed: Option<StructureId>,
}

/// The sleeper's own bed stands `far` tiles east of home and the sleeper one tile from it. A
/// bed of home stands two tiles from home when `home_bed`. Whether the sleeper's record of the
/// far bed is present is `known`.
fn stage(seed: u64, far: i32, home_bed: bool, known: bool) -> Staged {
    let mut w = meadow(seed);
    let far_at = HOME.offset(far, 0, 0);
    let far_id = bed(&mut w, far_at);
    let home_id = home_bed.then(|| bed(&mut w, HOME.offset(2, 1, 0)));
    let i = exhausted_beside(&mut w, far_at.offset(0, 1, 0));
    let me = w.agents[i].id;
    w.structures
        .iter_mut()
        .find(|s| s.id == far_id)
        .unwrap()
        .owner = Some(me);
    if known {
        let now = w.meta.tick;
        w.agents[i].knowledge.note(
            Known::Structure(far_id),
            far_at,
            now,
            StructureKind::Bed as u16,
        );
    }
    // Staging sanity: what the sleeper knows is what the arm says, and no record names a bed of
    // home (they are offered as beds of home, not remembered).
    assert_eq!(
        w.agents[i]
            .knowledge
            .get(Known::Structure(far_id))
            .is_some(),
        known
    );
    if let Some(h) = home_id {
        assert!(w.agents[i].knowledge.get(Known::Structure(h)).is_none());
    }
    assert!(
        far_at.dist(HOME) > 40,
        "the far bed is outside forty of home"
    );
    Staged {
        w,
        sleeper: i,
        far: far_id,
        home_bed: home_id,
    }
}

#[test]
fn a_far_bed_with_its_record_present_is_chosen() {
    // Control: the record is there, so the beds known are weighed whole.
    let mut s = stage(2074, 45, true, true);
    decide_once(&mut s.w);
    assert_eq!(chosen(&s.w, s.sleeper), Some(s.far));
}

#[test]
fn a_far_bed_beside_the_sleeper_is_chosen_over_a_bed_of_home_when_its_record_is_gone() {
    let mut s = stage(2074, 45, true, false);
    decide_once(&mut s.w);
    let got = chosen(&s.w, s.sleeper);
    assert_eq!(
        got,
        Some(s.far),
        "chose {got:?} (the bed of home is {:?}, the sleeper's own bed {:?}): {:?}",
        s.home_bed,
        s.far,
        s.w.agents[s.sleeper].activity
    );
}

#[test]
fn it_holds_for_a_bed_well_past_the_forty_line() {
    for far in [42, 55, 70] {
        let mut s = stage(2075, far, true, false);
        decide_once(&mut s.w);
        let got = chosen(&s.w, s.sleeper);
        assert_eq!(
            got,
            Some(s.far),
            "a bed {far} tiles out: chose {got:?}, the bed of home is {:?}",
            s.home_bed
        );
    }
}

#[test]
fn with_no_bed_of_home_the_far_bed_is_still_found() {
    // Control: the look ran when nothing else was on offer, and still does.
    let mut s = stage(2076, 45, false, false);
    decide_once(&mut s.w);
    assert_eq!(chosen(&s.w, s.sleeper), Some(s.far));
}

#[test]
fn a_bed_behind_a_wall_is_not_in_sight_and_the_bed_of_home_is_chosen() {
    // Control: the look still needs a clear line. A wall stands between the sleeper and a bed
    // they can walk round to; the bed of home is what is on offer.
    let mut s = stage(2077, 45, true, false);
    // Move the sleeper off the far bed's tile column so a wall can stand between them.
    let far_at = s.w.structures.iter().find(|x| x.id == s.far).unwrap().pos;
    let spot = far_at.offset(-4, 0, 0);
    s.w.agents[s.sleeper].pos = spot;
    for dy in -6..=6 {
        let p = spot.offset(2, dy, 0);
        s.w.grid.set(p, Tile::solid(Material::GRANITE));
        s.w.grid
            .set(p.offset(0, 0, 1), Tile::solid(Material::GRANITE));
    }
    decide_once(&mut s.w);
    let got = chosen(&s.w, s.sleeper);
    assert_eq!(
        got, s.home_bed,
        "a bed out of sight was weighed: chose {got:?} (far bed {:?})",
        s.far
    );
}

#[test]
fn a_far_bed_out_of_sight_range_is_not_weighed_either() {
    // Control: only the beds in sight are looked at. Thirty tiles from the sleeper is beyond
    // any sight radius, so the bed of home is what is on offer.
    let mut s = stage(2078, 70, true, false);
    let far_at = s.w.structures.iter().find(|x| x.id == s.far).unwrap().pos;
    s.w.agents[s.sleeper].pos = far_at.offset(-30, 0, 0);
    decide_once(&mut s.w);
    let got = chosen(&s.w, s.sleeper);
    assert_eq!(got, s.home_bed, "chose {got:?}");
}
