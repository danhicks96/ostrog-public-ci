//! W691-S3: a warm place by flood water is weighed, not barred. A comfortable person weighs the
//! flood heavily and stays off; one near freezing weighs it against dying of cold and goes, more
//! readily when the water is calmer. (On main a hearth within two tiles of dangerous flood water
//! was never a choice, and a freezing settler lay in bed.)
use hf_sim::{
    ids::TilePos,
    items::ItemKind,
    mind::{knowledge::Known, Activity},
    structures::StructureKind,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::{gen::GenParams, Material},
    World,
};

const ME: TilePos = TilePos::new(20, 20, 2);
const HEARTH: TilePos = TilePos::new(20, 28, 2);

fn night(warmth: f32, stage: Option<f32>) -> (World, usize) {
    let mut w = World::generate(691, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = ME;
    w.meta.tick = 30 * TICKS_PER_DAY + 2 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.drop_item(ItemKind::Meal, 60, TilePos::new(22, 18, 2));
    w.weather = hf_sim::systems::weather::current(&w);
    w.weather.temperature_c = -10.0;
    w.place_structure(StructureKind::Hearth, HEARTH, Material::STONE_BLOCK, true);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let tick = w.meta.tick;
    let id = w.structures.iter().find(|s| s.pos == HEARTH).unwrap().id;
    let a = &mut w.agents[i];
    a.rhythm = None;
    a.pos = ME;
    a.from = ME;
    a.needs.hunger = 0.95;
    a.needs.thirst = 0.95;
    a.needs.social = 0.95;
    a.needs.rest = 0.95;
    a.needs.warmth = warmth;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.knowledge.note(
        Known::Structure(id),
        HEARTH,
        tick,
        StructureKind::Hearth as u16,
    );
    if let Some(stage) = stage {
        // A river in spate with its water two tiles from the hearth.
        let wet = HEARTH.offset(2, 0, 0);
        w.flooded.insert(wet);
        w.waters.surveyed = true;
        w.waters.bodies.push(hf_sim::floods::Body {
            tiles: vec![wet],
            stage,
            ..Default::default()
        });
        w.waters.flood_of.insert(wet, 0);
    }
    w.ensure_nav();
    (w, i)
}

/// The score of the Warm option, and whether it was a choice.
fn warm(w: &mut World, i: usize) -> Option<(f32, bool)> {
    let id = w.agents[i].id;
    w.trace_why(Some(id));
    w.ensure_nav();
    w.meta.tick += 1;
    decide::step(w);
    w.why
        .as_ref()?
        .latest()?
        .options
        .iter()
        .find(|o| o.what.contains("warm"))
        .map(|o| (o.score, o.rejected.is_none()))
}

fn heads_for_hearth(w: &mut World, i: usize) -> bool {
    w.ensure_nav();
    w.meta.tick += 1;
    decide::step(w);
    matches!(&w.agents[i].activity, Activity::Going { to, .. } if to.dist(HEARTH) <= 2)
}

#[test]
fn a_person_near_freezing_goes_to_the_hearth_by_dangerous_flood_water() {
    let (mut w, i) = night(0.1, Some(1.3));
    assert!(
        heads_for_hearth(&mut w, i),
        "froze in bed rather than weigh the flood"
    );
}

#[test]
fn the_flood_weighs_less_the_nearer_they_are_to_freezing() {
    let ratio = |warmth| {
        let (mut dry, i) = night(warmth, None);
        let (mut wet, j) = night(warmth, Some(1.3));
        let d = warm(&mut dry, i).unwrap().0;
        let f = warm(&mut wet, j).unwrap().0;
        assert!(
            f < d,
            "the flood must weigh something at {warmth}: {f} vs {d}"
        );
        f / d
    };
    let (comfortable, frozen) = (ratio(0.55), ratio(0.1));
    assert!(
        frozen > comfortable + 0.2,
        "comfortable keeps {comfortable} of its weight, near-frozen {frozen}"
    );
}

#[test]
fn calmer_water_weighs_less_than_a_rising_spate() {
    let (mut calm, i) = night(0.3, Some(1.05));
    let (mut spate, j) = night(0.3, Some(1.5));
    let c = warm(&mut calm, i).unwrap().0;
    let s = warm(&mut spate, j).unwrap().0;
    assert!(c > s, "calm {c} spate {s}");
}

#[test]
fn no_flood_means_no_change() {
    let (mut w, i) = night(0.3, None);
    assert!(heads_for_hearth(&mut w, i));
}

#[test]
fn someone_not_cold_does_not_go_to_flood_ground_for_warmth() {
    // Warm enough that the cold has not opened the goal: they have no reason to go near it.
    let (mut w, i) = night(0.8, Some(1.3));
    assert!(!heads_for_hearth(&mut w, i));
}

/// Runs the scene on, with the flood and the cold held as they are, and counts what they do:
/// ticks at the fire's side, times they set out to get clear of the water, and their last warmth.
fn follow(w: &mut World, i: usize, hours: u64) -> (u64, u32, f32) {
    use hf_sim::{mind::Stay, systems};
    let (mut beside, mut fled, mut was) = (0, 0, false);
    let (flooded, waters) = (w.flooded.clone(), w.waters.clone());
    for _ in 0..hours * TICKS_PER_HOUR {
        w.meta.tick += 1;
        w.flooded.clone_from(&flooded);
        w.waters.clone_from(&waters);
        w.weather.temperature_c = -10.0;
        w.ensure_nav();
        systems::movement::step(w);
        systems::act::step(w);
        systems::needs::step(w);
        systems::hazards::step(w);
        decide::step(w);
        let a = &w.agents[i];
        let runs = matches!(&a.activity, Activity::Going { then, .. }
            if matches!(then.as_ref(), Activity::Staying { why: Stay::HigherGround, .. }));
        fled += u32::from(runs && !was);
        was = runs;
        beside += u64::from(a.pos.dist(HEARTH) <= 1);
    }
    (beside, fled, w.agents[i].needs.warmth)
}

/// The flood along both sides of the hearth, `off` tiles from it.
fn flood_both_sides(w: &mut World, off: i32) {
    for dy in -12..=12 {
        for dx in [-off, off] {
            let wet = HEARTH.offset(dx, dy, 0);
            w.flooded.insert(wet);
            w.waters.flood_of.insert(wet, 0);
            w.waters.bodies[0].tiles.push(wet);
        }
    }
}

#[test]
fn someone_near_freezing_warms_at_the_fire_instead_of_running_from_it() {
    for warmth in [0.1, 0.3] {
        let (mut w, i) = night(warmth, Some(1.3));
        flood_both_sides(&mut w, 2);
        let (beside, fled, last) = follow(&mut w, i, 24);
        assert!(w.agents[i].alive);
        assert!(beside >= TICKS_PER_HOUR, "{beside} ticks at the fire");
        assert!(fled <= 8, "ran from the fire {fled} times in a day");
        assert!(last > warmth, "ends the day at {last}, from {warmth}");
    }
}

/// Someone standing at the fire, `off` tiles from water in spate, as they are an hour on.
fn an_hour_at_the_fire(warmth: f32, off: i32) -> (u64, u32) {
    let (mut w, i) = night(warmth, Some(1.3));
    w.agents[i].pos = HEARTH.offset(0, 1, 0);
    w.agents[i].from = w.agents[i].pos;
    flood_both_sides(&mut w, off);
    let (beside, fled, _) = follow(&mut w, i, 1);
    (beside, fled)
}

#[test]
fn water_at_their_side_moves_even_someone_freezing() {
    let (_, fled) = an_hour_at_the_fire(0.05, 2);
    assert_eq!(fled, 0, "left the fire for water two tiles off");
    let (_, fled) = an_hour_at_the_fire(0.05, 1);
    assert!(fled > 0, "stayed as the water came to their side");
}

#[test]
fn someone_warm_leaves_a_fire_the_flood_is_near() {
    let (_, fled) = an_hour_at_the_fire(0.8, 2);
    assert!(fled > 0, "warm, and stayed by water in spate");
}

#[test]
fn a_roof_without_a_fire_is_not_worth_the_flood() {
    // The hearth is out, and the only shelter from the cold is a house. It has no heat to weigh
    // against the water, so with the flood beside it nobody goes, however cold.
    let choice = |flood: bool| {
        let (mut w, i) = night(0.1, None);
        for s in &mut w.structures {
            s.active = false;
        }
        let o = TilePos::new(28, 24, 2);
        w.build_house(o.x, o.y, 7, 6, 1, Material::WOOD, Material::SOIL);
        w.communities[0].house_sites.push(o);
        w.communities[0].house_stage.push(3);
        w.rebuild_caches();
        w.ensure_nav();
        let floor = hf_sim::houses::plan(&w, o).floor;
        let heart = hf_sim::houses::heart(&floor).unwrap();
        if flood {
            let wet = heart.offset(0, 2, 0);
            w.flooded.insert(wet);
            w.waters.surveyed = true;
            w.waters.bodies.push(hf_sim::floods::Body {
                tiles: vec![wet],
                stage: 1.3,
                ..Default::default()
            });
            w.waters.flood_of.insert(wet, 0);
        }
        warm(&mut w, i).is_some_and(|(_, a_choice)| a_choice)
    };
    assert!(choice(false), "the house is a choice with no flood");
    assert!(!choice(true), "a cold house in the flood's way is a choice");
}

/// W691-S6: a friend who is awake and near makes the same flood weigh less; a stranger or a
/// friend asleep or far off does not.
fn with_friend(near: bool, asleep: bool, opinion: f32) -> f32 {
    let (mut w, i) = night(0.3, Some(1.3));
    let friend = w
        .agents
        .iter()
        .position(|a| a.id != w.agents[i].id)
        .unwrap();
    let (me, fid) = (w.agents[i].id, w.agents[friend].id);
    let spot = if near {
        ME.offset(2, 0, 0)
    } else {
        ME.offset(40, 0, 0)
    };
    let f = &mut w.agents[friend];
    f.pos = spot;
    f.from = spot;
    f.activity = if asleep {
        Activity::Sleeping {
            until: u64::MAX,
            bed: None,
        }
    } else {
        Activity::Idle
    };
    w.agents[i].relationships.entry(fid).or_default().opinion = opinion;
    let _ = me;
    warm(&mut w, i).unwrap().0
}

#[test]
fn a_friend_who_goes_along_makes_the_flood_weigh_less() {
    assert!(with_friend(true, false, 0.8) > with_friend(false, false, 0.8) * 1.2);
}

#[test]
fn a_stranger_or_a_sleeper_does_not() {
    let alone = with_friend(false, false, 0.8);
    assert!((with_friend(true, false, 0.0) - alone).abs() < 1e-4);
    assert!((with_friend(true, true, 0.8) - alone).abs() < 1e-4);
}

/// W691-S8: the same friend, awake and near, says more when they stand where they can see the
/// water than when they stand where they cannot, and only when the water is not at its worst.
fn friend_at(spot: TilePos, stage: f32) -> f32 {
    let (mut w, i) = night(0.5, Some(stage));
    let friend = w
        .agents
        .iter()
        .position(|a| a.id != w.agents[i].id)
        .unwrap();
    let fid = w.agents[friend].id;
    let f = &mut w.agents[friend];
    f.pos = spot;
    f.from = spot;
    f.activity = Activity::Idle;
    w.agents[i].relationships.entry(fid).or_default().opinion = 0.8;
    warm(&mut w, i).unwrap().0
}

#[test]
fn a_friend_who_has_seen_the_water_calms_the_cold_person_more() {
    let saw = friend_at(TilePos::new(20, 24, 2), 1.25);
    let did_not = friend_at(TilePos::new(14, 20, 2), 1.25);
    assert!(saw > did_not * 1.01, "saw {saw} did not {did_not}");
}

#[test]
fn nobody_calls_a_roaring_river_calm() {
    let saw = friend_at(TilePos::new(20, 24, 2), 3.0);
    let did_not = friend_at(TilePos::new(14, 20, 2), 3.0);
    assert!((saw - did_not).abs() < 1e-3, "saw {saw} did not {did_not}");
}
