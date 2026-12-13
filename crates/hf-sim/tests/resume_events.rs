//! The first step after reloading must finish the same outstanding work.
use hf_sim::{
    digest::digest,
    engrave::Engraving,
    events::EventKind,
    ids::{AgentId, EventId, TilePos},
    items::{ItemKind, ItemPlace},
    save::{decode, encode, snapshot::Snapshot},
    systems::{hazards, nav},
    world::{gen::GenParams, Material, Tile},
    World,
};

fn scene() -> World {
    let mut w = World::generate(1703, GenParams::small());
    w.flatten(2, 2, 40, 40, 1);
    w.plants.clear();
    w.rebuild_caches();
    w
}
fn reload(w: &World) -> World {
    decode(&encode(&Snapshot::capture(w)).unwrap())
        .unwrap()
        .restore()
}

#[test]
fn the_last_burning_tile_remembers_the_whole_fire() {
    let mut w = scene();
    let pos = TilePos::new(14, 14, 2);
    w.meta.tick = hazards::FIRE_STEP;
    w.fires.push(hazards::Fire {
        pos,
        left: 1,
        since: 0,
    });
    let original = digest(&w);
    w.fire_tiles = 23;
    let mut loaded = reload(&w);
    assert_eq!(digest(&loaded), digest(&w));
    assert_ne!(original, digest(&w));
    for game in [&mut w, &mut loaded] {
        hazards::step(game);
        let totals: Vec<_> = game
            .events
            .pending
            .iter()
            .filter_map(|e| match e.kind {
                EventKind::FireOut { burned, .. } => Some(burned),
                _ => None,
            })
            .collect();
        assert_eq!(totals, [24]);
        assert_eq!(game.fire_tiles, 0);
    }
    assert_eq!(digest(&loaded), digest(&w));
}

#[test]
fn a_zero_count_stays_absent_and_old_snapshots_default_to_zero() {
    let w = scene();
    let bytes = encode(&Snapshot::capture(&w)).unwrap();
    assert!(!bytes
        .windows(b"fire_tiles".len())
        .any(|k| k == b"fire_tiles"));
    assert_eq!(decode(&bytes).unwrap().restore().fire_tiles, 0);
}

#[test]
fn removing_a_floor_before_saving_still_drops_goods_and_erases_the_carving() {
    let mut w = scene();
    let floor = TilePos::new(14, 14, 2);
    let above = floor.offset(0, 0, 1);
    w.grid.set(floor, Tile::solid(Material::STONE_BLOCK));
    w.grid.set(above, Tile::AIR);
    assert!(w.grid.walkable(above));
    let pile = w.create_item(ItemKind::Log, 2, ItemPlace::Ground(above), 0.5, "test");
    w.engravings.insert(
        floor,
        Engraving {
            event: EventId(1),
            tick: 0,
            line: "a flood".into(),
            carver: AgentId(1),
            carver_name: "A".into(),
            carved: 0,
            quality: 0.5,
            craft: None,
        },
    );
    nav::step(&mut w);
    assert!(w.engravings.contains_key(&floor));
    w.grid.set(floor, Tile::AIR);
    assert!(w.grid.walkable(floor));
    let mut cold = reload(&w);
    let mut warm = reload(&cold);
    warm.ensure_nav();
    for game in [&mut w, &mut cold, &mut warm] {
        nav::step(game);
        assert_eq!(
            game.items.iter().find(|v| v.id == pile).unwrap().place,
            ItemPlace::Ground(floor)
        );
        assert!(!game.engravings.contains_key(&floor));
    }
    assert_eq!(digest(&cold), digest(&w));
    assert_eq!(digest(&warm), digest(&w));
}
