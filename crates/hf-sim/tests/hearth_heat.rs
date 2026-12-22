//! #1680: a hearth under water warms no room and no passer-by, the same as the cook and the
//! fuel pass already hold; a lit dry hearth still does, and an unlit one never did.
use hf_sim::ids::TilePos;
use hf_sim::structures::StructureKind;
use hf_sim::systems::hazards::warmth_bucket;
use hf_sim::world::{gen::GenParams, Material, TileFlags};
use hf_sim::World;

/// A winter meadow with one person, a roofed stone house round a hearth at (30, 30, 2), and a
/// cold snap: -23 C at head height.
fn house() -> (World, usize, TilePos, TilePos) {
    let mut w = World::generate(5604, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.structures.clear();
    w.roofs.clear();
    w.fires.clear();
    w.bands.clear();
    for a in &mut w.agents {
        a.pos = TilePos::new(52, 52, 2);
        a.from = a.pos;
        a.clothes_wear = 1.0;
    }
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.temperature_c = -10.0;
    wx.sky = hf_sim::systems::weather::Sky::Clear;
    w.weather = wx;
    w.weather.temperature_c += -8.0 - w.temp_at(TilePos::new(30, 30, 2));
    w.weather.temperature_c -= 15.0;
    w.build_house(24, 26, 13, 9, 1, Material::STONE_BLOCK, Material::WOOD);
    let fire = TilePos::new(32, 30, 2);
    let inside = TilePos::new(26, 30, 2);
    w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
    (w, i, fire, inside)
}

fn flood(w: &mut World, p: TilePos) {
    let mut t = w.grid.get(p);
    t.flags.0 |= TileFlags::WATER | TileFlags::FULL;
    w.grid.set(p, t);
    assert!(w.grid.over_head(p));
}

fn dry(w: &mut World, p: TilePos) {
    let mut t = w.grid.get(p);
    t.flags.0 &= !(TileFlags::WATER | TileFlags::FULL);
    w.grid.set(p, t);
    assert!(!w.grid.over_head(p));
}

fn warmth_lost(w: &World, i: usize, p: TilePos) -> f32 {
    let mut trial = w.clone();
    let a = &mut trial.agents[i];
    a.pos = p;
    a.from = p;
    a.needs.warmth = 1.0;
    hf_sim::systems::hazards::cold_step(&mut trial);
    1.0 - trial.agents[i].needs.warmth
}

#[test]
fn a_lit_dry_hearth_warms_the_roofed_room() {
    let (w, i, _, inside) = house();
    assert_eq!(warmth_bucket(&w, inside), "hearth");
    assert_eq!(warmth_lost(&w, i, inside), 0.0);
}

#[test]
fn a_hearth_under_water_warms_no_room() {
    let (mut w, i, fire, inside) = house();
    flood(&mut w, fire);
    assert!(w.structures[0].active, "the stored flag is untouched");
    assert_eq!(warmth_bucket(&w, inside), "roofed, no hearth");
    assert!(warmth_lost(&w, i, inside) > 0.0);
}

#[test]
fn the_same_hearth_warms_again_when_the_water_goes() {
    // The stored flag was never rewritten (#1340's scope): no new lighting is asked for.
    let (mut w, i, fire, inside) = house();
    flood(&mut w, fire);
    assert_eq!(warmth_bucket(&w, inside), "roofed, no hearth");
    dry(&mut w, fire);
    assert_eq!(warmth_bucket(&w, inside), "hearth");
    assert_eq!(warmth_lost(&w, i, inside), 0.0);
}

#[test]
fn an_unlit_hearth_and_an_unfinished_one_warm_no_room() {
    let (mut w, i, _, inside) = house();
    w.structures[0].active = false;
    assert_eq!(warmth_bucket(&w, inside), "roofed, no hearth");
    assert!(warmth_lost(&w, i, inside) > 0.0);
    w.structures[0].active = true;
    w.structures[0].progress = 0.5;
    assert_eq!(warmth_bucket(&w, inside), "roofed, no hearth");
    assert!(warmth_lost(&w, i, inside) > 0.0);
}

/// A person standing in the open two tiles from a hearth with nothing between.
fn in_the_open() -> (World, usize, TilePos, TilePos) {
    let (mut w, i, _, _) = house();
    w.structures.clear();
    w.roofs.clear();
    let fire = TilePos::new(48, 48, 2);
    let near = fire.offset(2, 0, 0);
    w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
    (w, i, fire, near)
}

#[test]
fn a_hearth_in_the_open_warms_a_passer_by_unless_it_is_under_water() {
    let (mut w, i, fire, near) = in_the_open();
    assert_eq!(warmth_lost(&w, i, near), 0.0);
    flood(&mut w, fire);
    assert!(warmth_lost(&w, i, near) > 0.0);
    dry(&mut w, fire);
    assert_eq!(warmth_lost(&w, i, near), 0.0);
    w.structures[0].active = false;
    assert!(warmth_lost(&w, i, near) > 0.0);
}
