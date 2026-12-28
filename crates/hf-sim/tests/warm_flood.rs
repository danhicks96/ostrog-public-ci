//! W691-S3: a warm place by flood water is weighed, not barred. A comfortable person weighs the
//! flood heavily and stays off; one near freezing weighs it against dying of cold and goes, more
//! readily when the water is calmer. (On main a hearth within two tiles of dangerous flood water
//! was never a choice, and a freezing settler lay in bed.)
use hf_sim::{
    agents::Species,
    body::{Part, Tissue, Wound, WoundKind},
    ids::TilePos,
    items::ItemKind,
    mind::{knowledge::Known, perception::line_of_sight, Activity},
    structures::StructureKind,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::{gen::GenParams, Material, Tile},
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

/// Where the friend is, and what they are doing, while the cold person weighs the fire.
#[derive(Clone, Copy, PartialEq)]
enum Friend {
    /// Beside them, on the way to the same fire.
    GoesAlong,
    /// Beside them, and staying where they are.
    StaysBehind,
    /// By the fire already.
    AtTheFire,
    /// By the fire, too far off to make out in the dark.
    InTheDark,
    /// By the fire, with a wall between the two of them.
    AtTheFireUnseen,
    /// On the way to the same fire, with a wall between the two of them.
    GoesAlongUnseen,
    /// By the fire, and a tame beast.
    Beast,
    /// By the fire, hurt badly enough to need care.
    Hurt,
    /// By the fire, asleep.
    AsleepAtTheFire,
    /// Nowhere near either.
    FarOff,
}

/// W691-S6: how much they want the fire, with that friend, thought of that well.
fn with_friend(friend: Friend, opinion: f32, child: bool) -> f32 {
    use hf_sim::mind::Stay;
    let (mut w, i) = night(0.3, Some(1.3));
    let f = w
        .agents
        .iter()
        .position(|a| a.id != w.agents[i].id)
        .unwrap();
    let fid = w.agents[f].id;
    let warming = Activity::Staying {
        why: Stay::Warming,
        ticks_left: 600,
    };
    let (spot, doing) = match friend {
        Friend::GoesAlong => (
            ME.offset(1, 0, 0),
            Activity::Going {
                to: HEARTH.offset(-1, 0, 0),
                then: Box::new(warming),
            },
        ),
        Friend::GoesAlongUnseen => (
            ME.offset(3, 0, 0),
            Activity::Going {
                to: HEARTH.offset(-1, 0, 0),
                then: Box::new(warming),
            },
        ),
        Friend::StaysBehind => (
            ME.offset(1, 0, 0),
            Activity::Staying {
                why: Stay::CatchingBreath,
                ticks_left: 600,
            },
        ),
        Friend::AtTheFire | Friend::AtTheFireUnseen | Friend::Beast | Friend::Hurt => {
            (HEARTH.offset(-1, -4, 0), warming)
        }
        Friend::InTheDark => (HEARTH.offset(-1, 0, 0), warming),
        Friend::AsleepAtTheFire => (
            HEARTH.offset(-1, -4, 0),
            Activity::Sleeping {
                until: u64::MAX,
                bed: None,
            },
        ),
        Friend::FarOff => (ME.offset(40, 0, 0), warming),
    };
    let wall: &[(i32, i32)] = match friend {
        Friend::AtTheFireUnseen => &[(-2, 2), (-1, 2), (0, 2)],
        Friend::GoesAlongUnseen => &[(2, -1), (2, 0), (2, 1)],
        _ => &[],
    };
    for &(x, y) in wall {
        w.grid
            .set(ME.offset(x, y, 0), Tile::solid(Material::STONE_BLOCK));
    }
    assert_eq!(line_of_sight(&w.grid, ME, spot), wall.is_empty());
    let now = w.meta.tick;
    let a = &mut w.agents[f];
    a.pos = spot;
    a.from = spot;
    a.needs.warmth = 0.5;
    a.activity = doing;
    if friend == Friend::Beast {
        a.species = Species::Wolf;
    }
    if friend == Friend::Hurt {
        a.body.wounds.push(Wound {
            part: Part::LEG_L,
            kind: WoundKind::Break,
            severity: 0.6,
            bleeding: 0.0,
            infected: false,
            since: 0,
            by: None,
            tissue: Tissue::Bone,
            treated: None,
            in_anger: false,
        });
        assert!(a.body.needs_care());
    }
    if child {
        a.born = now as i64 - 5 * hf_sim::time::TICKS_PER_YEAR as i64;
        assert!(a.is_child(now));
    }
    w.agents[i].relationships.entry(fid).or_default().opinion = opinion;
    warm(&mut w, i).unwrap().0
}

#[test]
fn a_friend_who_goes_along_makes_the_flood_weigh_less() {
    let alone = with_friend(Friend::FarOff, 0.8, false);
    assert!(with_friend(Friend::GoesAlong, 0.8, false) > alone * 1.2);
    assert!(with_friend(Friend::AtTheFire, 0.8, false) > alone * 1.2);
}

#[test]
fn a_stranger_or_a_sleeper_does_not() {
    let alone = with_friend(Friend::FarOff, 0.8, false);
    assert!((with_friend(Friend::GoesAlong, 0.0, false) - alone).abs() < 1e-4);
    assert!((with_friend(Friend::AsleepAtTheFire, 0.8, false) - alone).abs() < 1e-4);
}

#[test]
fn a_friend_who_stays_behind_is_no_help_at_the_water() {
    let alone = with_friend(Friend::FarOff, 0.8, false);
    let left = with_friend(Friend::StaysBehind, 0.8, false);
    assert!((left - alone).abs() < 1e-4, "{left} against {alone} alone");
}

#[test]
fn a_friend_they_cannot_see_is_no_comfort() {
    let alone = with_friend(Friend::FarOff, 0.8, false);
    for friend in [
        Friend::AtTheFireUnseen,
        Friend::GoesAlongUnseen,
        Friend::InTheDark,
    ] {
        let unseen = with_friend(friend, 0.8, false);
        assert!((unseen - alone).abs() < 1e-4, "{unseen} against {alone}");
    }
}

#[test]
fn a_child_a_beast_or_someone_hurt_cannot_hold_them_up() {
    let alone = with_friend(Friend::FarOff, 0.8, true);
    let child = with_friend(Friend::GoesAlong, 0.8, true);
    assert!((child - alone).abs() < 1e-4, "{child} against {alone}");
    let alone = with_friend(Friend::FarOff, 0.8, false);
    for friend in [Friend::Beast, Friend::Hurt] {
        let no_help = with_friend(friend, 0.8, false);
        assert!((no_help - alone).abs() < 1e-4, "{no_help} against {alone}");
    }
}

/// How often they set out for the fire in half a day, with a friend who stays at camp.
fn times_they_set_out(warmth: f32, stage: f32, friend: bool) -> u32 {
    use hf_sim::{mind::Stay, systems};
    let (mut w, i) = night(warmth, Some(stage));
    flood_both_sides(&mut w, 2);
    let f = 1 - i;
    let fid = w.agents[f].id;
    w.agents[i].relationships.entry(fid).or_default().opinion = 0.8;
    let spot = ME.offset(if friend { 1 } else { 40 }, 0, 0);
    let (flooded, waters) = (w.flooded.clone(), w.waters.clone());
    let (mut trips, mut going) = (0, false);
    for _ in 0..12 * TICKS_PER_HOUR {
        w.meta.tick += 1;
        w.flooded.clone_from(&flooded);
        w.waters.clone_from(&waters);
        w.weather.temperature_c = -10.0;
        for a in &mut w.agents {
            (a.needs.hunger, a.needs.thirst, a.needs.rest) = (0.95, 0.95, 0.95);
        }
        let a = &mut w.agents[f];
        (a.pos, a.from, a.needs.warmth) = (spot, spot, 1.0);
        a.activity = Activity::Staying {
            why: Stay::CatchingBreath,
            ticks_left: 600,
        };
        w.ensure_nav();
        systems::movement::step(&mut w);
        systems::act::step(&mut w);
        systems::needs::step(&mut w);
        systems::hazards::step(&mut w);
        decide::step(&mut w);
        let to_fire = matches!(&w.agents[i].activity,
            Activity::Going { to, .. } if to.dist(HEARTH) <= 2);
        trips += u32::from(to_fire && !going);
        going = to_fire;
    }
    trips
}

#[test]
fn a_friend_left_at_camp_does_not_send_them_out_only_to_turn_back() {
    for (warmth, stage) in [(0.4, 1.5), (0.5, 1.3), (0.5, 1.1)] {
        let alone = times_they_set_out(warmth, stage, false);
        let friend = times_they_set_out(warmth, stage, true);
        assert!(
            friend <= alone,
            "at {warmth} by water at {stage}: {friend} times with a friend at camp, {alone} alone"
        );
    }
}

/// Someone warm at a fire, a spate two tiles off, with `n` friends awake beside them: whether they
/// set out for higher ground.
fn leaves_among_friends(n: usize, warmth: f32) -> bool {
    let (mut w, i) = night(warmth, Some(3.0));
    w.found_party(3);
    let me = w.agents[i].id;
    // Grown people: a beast or a child is no help at the water.
    let others: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.id != me && a.species == Species::Person && !a.is_child(w.meta.tick))
        .map(|a| a.id)
        .collect();
    assert!(others.len() >= n);
    let at = HEARTH.offset(0, 1, 0);
    w.agents[i].pos = at;
    w.agents[i].from = at;
    flood_both_sides(&mut w, 2);
    for (k, id) in others.iter().enumerate() {
        let j = w.agents.iter().position(|a| a.id == *id).unwrap();
        let spot = if k < n {
            at.offset(0, 1 + k as i32, 0)
        } else {
            ME.offset(-15, -15, 0)
        };
        w.agents[j].pos = spot;
        w.agents[j].from = spot;
        w.agents[j].activity = Activity::Idle;
        w.agents[i].relationships.entry(*id).or_default().opinion = 1.0;
    }
    // The flight step comes at 50 past each hundred ticks.
    w.meta.tick = w.meta.tick - w.meta.tick % 100 + 50;
    w.ensure_nav();
    hf_sim::systems::hazards::step(&mut w);
    matches!(&w.agents[i].activity, Activity::Going { then, .. }
        if matches!(then.as_ref(), Activity::Staying { why: hf_sim::mind::Stay::HigherGround, .. }))
}

#[test]
fn friends_at_a_fire_do_not_keep_someone_warm_beside_a_spate() {
    for n in 0..=3 {
        assert!(leaves_among_friends(n, 0.95), "stayed, with {n} friends");
    }
    // Cold, the same friends are worth facing the water with.
    assert!(leaves_among_friends(0, 0.5), "alone and chilled, stayed");
    assert!(
        !leaves_among_friends(2, 0.5),
        "chilled, among friends, left the fire"
    );
}
