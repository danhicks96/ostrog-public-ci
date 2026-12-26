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
    let ids = w.found_party(1);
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
