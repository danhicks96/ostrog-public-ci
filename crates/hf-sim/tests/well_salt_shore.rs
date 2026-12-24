//! #1623: a community with only salt water within a short walk still wants a well, and the salt
//! does not stand in for the fresh water beyond it; fresh water near still suppresses one, and
//! brackish water counts as water as it did.

use hf_sim::floods::WaterQuality;
use hf_sim::ids::TilePos;
use hf_sim::project::ProjectKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// Flat dry ground at level 1 (people stand at 2), no water anywhere, six people.
fn dry_territory(seed: u64) -> (World, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 7;
    for y in 0..64 {
        for x in 0..64 {
            for z in -8..6 {
                let p = TilePos::new(x, y, z);
                if w.grid.get(p).is_water() {
                    w.grid.set(p, Tile::solid(Material::SOIL));
                }
            }
        }
    }
    w.rebuild_caches();
    let ids = w.found_party(6);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    w.meta.autoplan = true;
    w.ensure_nav();
    (w, home)
}

/// A one-tile pond `d` tiles east of home.
fn pond(w: &mut World, home: TilePos, d: i32) -> TilePos {
    let at = home.offset(d, 0, 0);
    w.grid.set(
        at,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
    at
}

/// Whether a well is proposed within three mornings, with the ponds as surveyed and each one's
/// quality as given.
fn proposed(mut w: World, ponds: &[(TilePos, WaterQuality)]) -> bool {
    hf_sim::floods::survey(&mut w);
    for (at, q) in ponds {
        let b = w
            .waters
            .bodies
            .iter_mut()
            .find(|b| b.tiles.contains(at))
            .expect("the pond was surveyed");
        b.quality = *q;
    }
    w.rebuild_caches();
    w.ensure_nav();
    for _ in 0..3 {
        let day = w.meta.tick / TICKS_PER_DAY + 1;
        w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
        hf_sim::systems::projects::step(&mut w);
        if w.projects.iter().any(|p| p.kind == ProjectKind::Well) {
            return true;
        }
    }
    false
}

const SEED: u64 = 4334;

#[test]
fn with_no_water_a_well_is_proposed() {
    let (w, _) = dry_territory(SEED);
    assert!(proposed(w, &[]));
}

#[test]
fn fresh_water_a_short_walk_off_suppresses_it() {
    let (mut w, home) = dry_territory(SEED);
    let a = pond(&mut w, home, 6);
    assert!(!proposed(w, &[(a, WaterQuality::Fresh)]));
}

#[test]
fn salt_water_a_short_walk_off_does_not() {
    let (mut w, home) = dry_territory(SEED);
    let a = pond(&mut w, home, 6);
    assert!(proposed(w, &[(a, WaterQuality::Salt)]));
}

#[test]
fn distant_fresh_water_alone_still_gets_a_well() {
    let (mut w, home) = dry_territory(SEED);
    let far = pond(&mut w, home, -20);
    assert!(proposed(w, &[(far, WaterQuality::Fresh)]));
}

#[test]
fn nearby_salt_does_not_stand_in_for_distant_fresh_water() {
    let (mut w, home) = dry_territory(SEED);
    let far = pond(&mut w, home, -20);
    let salt = pond(&mut w, home, 6);
    assert!(proposed(
        w,
        &[(far, WaterQuality::Fresh), (salt, WaterQuality::Salt)]
    ));
}

#[test]
fn nearby_salt_beside_nearby_fresh_water_is_still_suppressed_by_the_fresh() {
    let (mut w, home) = dry_territory(SEED);
    let salt = pond(&mut w, home, 6);
    let fresh = pond(&mut w, home, -5);
    assert!(!proposed(
        w,
        &[(salt, WaterQuality::Salt), (fresh, WaterQuality::Fresh)]
    ));
}

#[test]
fn brackish_water_a_short_walk_off_counts_as_water_as_it_did() {
    let (mut w, home) = dry_territory(SEED);
    let a = pond(&mut w, home, 6);
    assert!(!proposed(w, &[(a, WaterQuality::Brackish)]));
}
