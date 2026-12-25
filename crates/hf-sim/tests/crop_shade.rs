//! #1786: a crop needs light. Grain beside a mature green tree, or under a roof, grows more
//! slowly than the same grain in the open.

use hf_sim::building::Roof;
use hf_sim::ids::TilePos;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// One grain plant at a fixed tile, made shady by `shade`, and its growth after 20,000 ticks. The
/// open control is the same tile in an otherwise identical world.
fn growth(shade: impl Fn(&mut World, TilePos)) -> f32 {
    let mut w = World::generate(4601, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for c in w.communities.iter_mut() {
        c.field_tiles.clear();
    }
    w.rebuild_caches();
    let at = w.grid.surface(20, 20);
    w.plants.push(Plant::new(at, PlantKind::Grain, 0.1, 0));
    shade(&mut w, at);
    w.rebuild_caches();
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.growth_factor = 0.8;
    w.force_weather = Some(wx);
    for t in 0..20_000u64 {
        w.meta.tick = t;
        w.weather = wx;
        hf_sim::systems::plants::step(&mut w);
    }
    w.plants
        .iter()
        .find(|x| x.pos == at && x.kind == PlantKind::Grain)
        .unwrap()
        .growth
}

#[test]
fn grain_beside_a_mature_tree_grows_slower_than_in_the_open() {
    let (shady, open) = (
        growth(|w, at| {
            let tree = w.grid.surface(at.x + 1, at.y);
            w.plants.push(Plant::new(tree, PlantKind::Tree, 1.0, 0));
        }),
        growth(|_, _| {}),
    );
    assert!(shady < open, "shaded {shady} against open {open}");
}

#[test]
fn grain_under_a_roof_grows_slower_than_in_the_open() {
    let (shady, open) = (
        growth(|w, at| {
            w.roofs.insert(
                at,
                Roof {
                    material: Material::WOOD,
                    quality: 0.6,
                    built: 0,
                    snow: 0.0,
                },
            );
        }),
        growth(|_, _| {}),
    );
    assert!(shady < open, "roofed {shady} against open {open}");
}
