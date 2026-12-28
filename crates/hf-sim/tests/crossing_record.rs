//! W691-S10: a person keeps how the water looked by a hearth they know, and when (records only:
//! nothing weighs it). Old saves, which have no such entry, load as they were.
use hf_sim::{
    ids::TilePos,
    items::ItemKind,
    mind::{
        knowledge::{Known, CROSSING_CALM, CROSSING_DANGEROUS, CROSSING_RISING},
        Activity,
    },
    structures::StructureKind,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::{gen::GenParams, Material, Tile},
    World,
};

const ME: TilePos = TilePos::new(20, 20, 2);
const HEARTH: TilePos = TilePos::new(20, 26, 2);

fn scene(stage: f32, at: TilePos, asleep: bool) -> (World, usize) {
    let mut w = World::generate(691, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = ME;
    // Just before the hour's step at 300.
    w.meta.tick = 30 * TICKS_PER_DAY + 2 * TICKS_PER_HOUR + 299;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.drop_item(ItemKind::Meal, 60, TilePos::new(22, 18, 2));
    w.place_structure(StructureKind::Hearth, HEARTH, Material::STONE_BLOCK, true);
    let id = w.structures.iter().find(|s| s.pos == HEARTH).unwrap().id;
    let wet = HEARTH.offset(2, 0, 0);
    w.flooded.insert(wet);
    w.waters.surveyed = true;
    w.waters.bodies.push(hf_sim::floods::Body {
        tiles: vec![wet],
        stage,
        ..Default::default()
    });
    w.waters.flood_of.insert(wet, 0);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let tick = w.meta.tick;
    let a = &mut w.agents[i];
    a.pos = at;
    a.from = at;
    a.activity = if asleep {
        Activity::Sleeping {
            bed: None,
            until: u64::MAX,
        }
    } else {
        Activity::Idle
    };
    a.knowledge.note(
        Known::Structure(id),
        HEARTH,
        tick,
        StructureKind::Hearth as u16,
    );
    (w, i)
}

fn run_hour_step(w: &mut World) {
    w.ensure_nav();
    hf_sim::systems::hazards::step(w);
    w.meta.tick += 1;
    hf_sim::systems::hazards::step(w);
}

#[test]
fn someone_awake_within_sight_keeps_how_the_water_looked() {
    let (mut w, i) = scene(1.5, ME.offset(0, 2, 0), false);
    run_hour_step(&mut w);
    let b = w.agents[i].knowledge.get(Known::Crossing(HEARTH)).unwrap();
    assert_eq!(b.tag, CROSSING_DANGEROUS);
    assert_eq!(b.seen_tick, w.meta.tick);
    let (mut calm, j) = scene(0.5, ME.offset(0, 2, 0), false);
    run_hour_step(&mut calm);
    assert_eq!(
        calm.agents[j]
            .knowledge
            .get(Known::Crossing(HEARTH))
            .unwrap()
            .tag,
        CROSSING_CALM
    );
}

#[test]
fn a_sleeper_or_someone_far_off_keeps_nothing() {
    let (mut w, i) = scene(1.5, ME.offset(0, 2, 0), true);
    run_hour_step(&mut w);
    assert!(w.agents[i].knowledge.get(Known::Crossing(HEARTH)).is_none());
    let (mut far, j) = scene(1.5, TilePos::new(50, 50, 2), false);
    run_hour_step(&mut far);
    assert!(far.agents[j]
        .knowledge
        .get(Known::Crossing(HEARTH))
        .is_none());
}

#[test]
fn someone_with_a_wall_in_the_way_keeps_nothing() {
    let at = ME.offset(0, 2, 0);
    let (mut w, i) = scene(1.5, at, false);
    for x in -3..=3 {
        w.grid
            .set(at.offset(x, 2, 0), Tile::solid(Material::STONE_BLOCK));
    }
    run_hour_step(&mut w);
    assert!(w.agents[i].knowledge.get(Known::Crossing(HEARTH)).is_none());
}

#[test]
fn the_dark_hides_the_water_from_someone_eight_tiles_off() {
    let at = HEARTH.offset(0, -8, 0);
    let seen = |hour: u64| {
        let (mut w, i) = scene(1.5, at, false);
        w.meta.tick = 30 * TICKS_PER_DAY + hour * TICKS_PER_HOUR + 299;
        w.agents[i].activity = Activity::Idle;
        run_hour_step(&mut w);
        w.agents[i].knowledge.get(Known::Crossing(HEARTH)).is_some()
    };
    assert!(seen(12), "by day");
    assert!(!seen(2), "in the dark");
}

#[test]
fn a_river_in_its_banks_leaves_no_record() {
    let (mut w, i) = scene(0.0, ME.offset(0, 2, 0), false);
    w.flooded.clear();
    run_hour_step(&mut w);
    assert!(w.agents[i].knowledge.get(Known::Crossing(HEARTH)).is_none());
}

#[test]
fn water_short_of_a_full_spate_looks_to_be_rising() {
    // From where people get out of its way, up to a full spate.
    for stage in [1.0, 1.25, 1.45] {
        let (mut w, i) = scene(stage, ME.offset(0, 2, 0), false);
        run_hour_step(&mut w);
        let b = w.agents[i].knowledge.get(Known::Crossing(HEARTH)).unwrap();
        assert_eq!(b.tag, CROSSING_RISING, "at {stage}");
    }
}

#[test]
fn a_save_without_the_kind_still_loads() {
    // What a person kept before: the old kinds keep their encoding, the new one is appended.
    let old = Known::Water(TilePos::new(1, 2, 3));
    let bytes = bincode::serialize(&old).unwrap();
    let back: Known = bincode::deserialize(&bytes).unwrap();
    assert_eq!(back, old);
    assert_eq!(
        &bytes[..4],
        &[4, 0, 0, 0],
        "Water keeps its place in the list"
    );
}
