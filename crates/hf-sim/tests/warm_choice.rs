//! #1627: a cold settler goes to a hearth that can warm them: one they know of, that is lit, and
//! that has a side they can stand at and walk to. A near hearth that is unlit, or boxed in, no
//! longer displaces a farther one that would do.
use hf_sim::{
    ids::TilePos,
    items::ItemKind,
    mind::{knowledge::Known, Activity},
    structures::StructureKind,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::{gen::GenParams, Material, Tile},
    World,
};

const ME: TilePos = TilePos::new(20, 20, 2);
const NEAR: TilePos = TilePos::new(20, 24, 2);
const FAR: TilePos = TilePos::new(40, 20, 2);

/// A cold small hours, one hungerless, rested person at (20, 20) whose warmth has dropped, and
/// the two hearths `NEAR` and `FAR`, both lit, both known to them. Nothing else to do but warm up.
fn night() -> (World, usize) {
    let mut w = World::generate(1627, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = ME;
    w.meta.tick = 30 * TICKS_PER_DAY + 2 * TICKS_PER_HOUR;
    w.rebuild_caches();
    w.policy.intentions = true;
    let ids = w.found_party(1);
    w.drop_item(ItemKind::Meal, 60, TilePos::new(22, 18, 2));
    w.weather = hf_sim::systems::weather::current(&w);
    w.weather.temperature_c = -10.0;
    for at in [NEAR, FAR] {
        w.place_structure(StructureKind::Hearth, at, Material::STONE_BLOCK, true);
    }
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let tick = w.meta.tick;
    let known: Vec<_> = w.structures.iter().map(|s| (s.id, s.pos)).collect();
    let a = &mut w.agents[i];
    a.rhythm = None;
    a.pos = ME;
    a.from = ME;
    a.needs.hunger = 0.95;
    a.needs.thirst = 0.95;
    a.needs.social = 0.95;
    a.needs.rest = 0.95;
    a.needs.warmth = 0.21;
    a.activity = Activity::Idle;
    a.idle_ticks = 0;
    for (id, at) in known {
        a.knowledge
            .note(Known::Structure(id), at, tick, StructureKind::Hearth as u16);
    }
    w.ensure_nav();
    (w, i)
}

fn wall(w: &mut World, at: TilePos) {
    w.grid.set(at, Tile::solid(Material::STONE_BLOCK));
}

fn side(at: TilePos, dx: i32, dy: i32) -> TilePos {
    at.offset(dx, dy, 0)
}

/// Where the settler sets off for, once they decide.
fn heads_for(w: &mut World, i: usize) -> Option<TilePos> {
    w.ensure_nav();
    w.meta.tick += 1;
    decide::step(w);
    match &w.agents[i].activity {
        Activity::Going { to, .. } => Some(*to),
        _ => None,
    }
}

fn beside(p: TilePos, hearth: TilePos) -> bool {
    p.z == hearth.z && (p.x - hearth.x).abs() + (p.y - hearth.y).abs() == 1
}

#[test]
fn with_two_clear_hearths_they_go_to_the_south_side_of_the_nearer() {
    let (mut w, i) = night();
    assert_eq!(heads_for(&mut w, i), Some(side(NEAR, 0, 1)));
}

#[test]
fn a_hearth_with_its_south_side_walled_is_warmed_at_by_another_side() {
    let (mut w, i) = night();
    wall(&mut w, side(NEAR, 0, 1));
    let to = heads_for(&mut w, i).expect("they go somewhere to warm up");
    assert!(beside(to, NEAR), "went to {to}, not a side of the hearth");
    assert_ne!(to, side(NEAR, 0, 1));
}

#[test]
fn a_hearth_walled_in_on_every_side_gives_way_to_a_farther_clear_one() {
    let (mut w, i) = night();
    for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
        wall(&mut w, side(NEAR, dx, dy));
    }
    let to = heads_for(&mut w, i).expect("they go somewhere to warm up");
    assert!(beside(to, FAR), "went to {to}, not to the farther hearth");
}

#[test]
fn an_unlit_near_hearth_gives_way_to_a_farther_lit_one() {
    let (mut w, i) = night();
    let near = w.structures.iter_mut().find(|s| s.pos == NEAR).unwrap();
    near.active = false;
    let to = heads_for(&mut w, i).expect("they go somewhere to warm up");
    assert!(beside(to, FAR), "went to {to}, not to the lit hearth");
}

#[test]
fn a_hearth_they_do_not_know_of_is_not_chosen_over_a_known_one() {
    let (mut w, i) = night();
    let near = w.structures.iter().find(|s| s.pos == NEAR).unwrap().id;
    w.agents[i].knowledge.forget(Known::Structure(near));
    let to = heads_for(&mut w, i).expect("they go somewhere to warm up");
    assert!(beside(to, FAR));
}

#[test]
fn with_no_lit_hearth_they_do_not_walk_to_a_cold_one() {
    let (mut w, i) = night();
    for s in w.structures.iter_mut() {
        s.active = false;
    }
    let to = heads_for(&mut w, i);
    assert!(
        !to.is_some_and(|p| beside(p, NEAR) || beside(p, FAR)),
        "set off for a cold hearth: {to:?}"
    );
}

#[test]
fn the_choice_is_the_same_each_time() {
    let go = || {
        let (mut w, i) = night();
        wall(&mut w, side(NEAR, 0, 1));
        heads_for(&mut w, i)
    };
    assert_eq!(go(), go());
}
