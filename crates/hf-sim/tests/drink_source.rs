use hf_sim::floods::{self, TAG_WATER_FOUL, TAG_WATER_FRESH};
use hf_sim::ids::{StructureId, TilePos};
use hf_sim::mind::{knowledge::Known, Activity};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::systems::{act, decide, movement};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const START: TilePos = TilePos::new(20, 24, 2);
const STAND: TilePos = TilePos::new(24, 24, 2);
const CHOSEN: TilePos = TilePos::new(24, 23, 2);
const OTHER: TilePos = TilePos::new(24, 25, 2);
const BEFORE: u64 = 9 * TICKS_PER_HOUR + 299;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER),
    }
}

fn two_sources() -> (World, usize) {
    let mut w = World::generate(4543, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = START.offset(2, 0, 0);
    w.meta.tick = BEFORE + 1;
    w.meta.autoplan = false;
    for tile in [CHOSEN, OTHER] {
        w.grid.set(tile, water_tile());
    }
    w.rebuild_caches();
    floods::survey(&mut w);
    let id = w.found_party(1)[0];
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    w.weather.temperature_c = 15.0;
    w.waters.foul.insert(OTHER, 12);
    w.ensure_nav();

    let a = &mut w.agents[i];
    assert_eq!(a.pos, START);
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    a.needs.thirst = 0.31;
    a.needs.hunger = 1.0;
    a.needs.rest = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.knowledge
        .note(Known::Water(CHOSEN), CHOSEN, BEFORE, TAG_WATER_FRESH);
    a.knowledge
        .note(Known::Water(OTHER), OTHER, BEFORE, TAG_WATER_FOUL);
    (w, i)
}

fn commit_drink(w: &mut World, i: usize) {
    let a = &w.agents[i];
    let parched = 1.0 - a.needs.thirst > 0.7;
    let choice = hf_sim::water::nearest_knowing(w, i, a.pos, 60, &a.knowledge, parched).unwrap();
    assert_eq!((choice.stand, choice.source), (STAND, CHOSEN));
    decide::step(w);
    assert!(
        matches!(
            &w.agents[i].activity,
            Activity::Going { to, then } if *to == STAND && matches!(**then, Activity::Drinking { .. })
        ),
        "{:?}",
        w.agents[i].activity
    );
    assert!(!w.agents[i].path.is_empty());
    assert_eq!(w.agents[i].pos, START);
}

fn walk_tick(w: &mut World) {
    w.meta.tick += 1;
    movement::step(w);
    act::step(w);
}

fn walk_and_drink(w: &mut World, i: usize) {
    // Run the actual movement and activity stages, without unrelated perception refreshing
    // the two beliefs. Do not teleport the drinker or replace the committed activity.
    for _ in 0..TICKS_PER_HOUR {
        walk_tick(w);
        if w.agents[i].needs.thirst == 1.0 {
            assert_eq!(w.agents[i].pos, STAND);
            return;
        }
    }
    panic!("the drink never completed: {:?}", w.agents[i].activity);
}

fn seen(w: &World, i: usize, p: TilePos) -> u64 {
    w.agents[i]
        .knowledge
        .get(Known::Water(p))
        .unwrap()
        .seen_tick
}

fn assert_selected_drink(w: &World, i: usize) {
    assert_eq!(
        [seen(w, i, CHOSEN), seen(w, i, OTHER)],
        [w.meta.tick, BEFORE],
        "only the selected source should be tasted"
    );
}

#[test]
fn a_drink_uses_the_chosen_water_even_when_another_source_shares_the_stand() {
    let (mut w, i) = two_sources();
    commit_drink(&mut w, i);
    walk_and_drink(&mut w, i);
    assert_selected_drink(&w, i);
}

#[test]
fn a_source_that_drains_does_not_turn_into_a_different_drink() {
    let (mut w, i) = two_sources();
    commit_drink(&mut w, i);
    w.grid.set(CHOSEN, Tile::AIR);
    for _ in 0..TICKS_PER_HOUR {
        walk_tick(&mut w);
        if matches!(w.agents[i].activity, Activity::Idle) {
            break;
        }
    }
    assert_eq!(w.agents[i].pos, STAND);
    assert_eq!(w.agents[i].needs.thirst, 0.31);
    assert_eq!([seen(&w, i, CHOSEN), seen(&w, i, OTHER)], [BEFORE; 2]);
    assert!(matches!(w.agents[i].activity, Activity::Idle));
    assert!(!w.agents[i]
        .work_cooldowns
        .contains_key(&hf_sim::water::dry_key(STAND)));
}

#[test]
fn a_selected_drink_survives_saving_during_the_walk() {
    let (mut w, i) = two_sources();
    commit_drink(&mut w, i);
    walk_tick(&mut w);
    assert!(w.agents[i].is_moving());
    let dir = tempfile::tempdir().unwrap();
    let slot = dir.path().join("water.hfsave");
    let mut chronicle = hf_sim::chronicle::Chronicle::working().unwrap();
    hf_sim::save::write(&w, &mut chronicle, &slot).unwrap();
    let (mut restored, _) = hf_sim::save::read(&slot).unwrap();
    assert_eq!(
        hf_sim::digest::digest(&w),
        hf_sim::digest::digest(&restored)
    );
    walk_and_drink(&mut w, i);
    walk_and_drink(&mut restored, i);
    assert_selected_drink(&w, i);
    assert_selected_drink(&restored, i);
    assert_eq!(
        hf_sim::digest::digest(&w),
        hf_sim::digest::digest(&restored)
    );
}

#[test]
fn a_legacy_drink_without_a_saved_source_replans_without_guessing() {
    #[derive(serde::Serialize)]
    enum OldActivity {
        Going {
            to: TilePos,
            then: Box<OldActivity>,
        },
        Drinking {
            ticks_left: u32,
            back: Option<TilePos>,
        },
    }
    let (mut w, i) = two_sources();
    commit_drink(&mut w, i);
    let bytes = rmp_serde::to_vec_named(&OldActivity::Going {
        to: STAND,
        then: Box::new(OldActivity::Drinking {
            ticks_left: 40,
            back: None,
        }),
    })
    .unwrap();
    let activity: Activity = rmp_serde::from_slice(&bytes).unwrap();
    assert_eq!(rmp_serde::to_vec_named(&activity).unwrap(), bytes);
    w.agents[i].activity = activity;
    for _ in 0..TICKS_PER_HOUR {
        walk_tick(&mut w);
        if matches!(w.agents[i].activity, Activity::Idle) {
            break;
        }
    }
    assert_eq!(w.agents[i].pos, STAND);
    assert_eq!(w.agents[i].needs.thirst, 0.31);
    assert_eq!([seen(&w, i, CHOSEN), seen(&w, i, OTHER)], [BEFORE; 2]);
    assert!(matches!(w.agents[i].activity, Activity::Idle));
    decide::step(&mut w);
    walk_and_drink(&mut w, i);
    assert_selected_drink(&w, i);
}

#[test]
fn someone_parched_can_still_choose_and_drink_known_foul_water() {
    let (mut w, i) = two_sources();
    w.waters.foul.insert(CHOSEN, 12);
    w.agents[i]
        .knowledge
        .note(Known::Water(CHOSEN), CHOSEN, BEFORE, TAG_WATER_FOUL);
    w.agents[i].needs.thirst = 0.1;
    commit_drink(&mut w, i);
    walk_and_drink(&mut w, i);
    assert_selected_drink(&w, i);
}

fn structure_at_source(w: &mut World, kind: StructureKind) {
    w.grid.set(CHOSEN, Tile::AIR);
    w.structures.push(Structure {
        id: StructureId(1),
        kind,
        pos: CHOSEN,
        material: Material::AIR,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
}

#[test]
fn a_selected_well_does_not_drink_an_adjacent_foul_tile() {
    let (mut w, i) = two_sources();
    structure_at_source(&mut w, StructureKind::Well);
    commit_drink(&mut w, i);
    walk_and_drink(&mut w, i);
    assert_eq!([seen(&w, i, CHOSEN), seen(&w, i, OTHER)], [BEFORE; 2]);
}

#[test]
fn a_selected_barrel_uses_its_store_even_if_open_water_appears() {
    let (mut w, i) = two_sources();
    structure_at_source(&mut w, StructureKind::Barrel);
    w.grid.set(OTHER, Tile::AIR);
    w.communities[0].water = 2;
    commit_drink(&mut w, i);
    w.grid.set(OTHER, water_tile());
    walk_and_drink(&mut w, i);
    assert_eq!(w.communities[0].water, 1);
    assert_eq!([seen(&w, i, CHOSEN), seen(&w, i, OTHER)], [BEFORE; 2]);
}
