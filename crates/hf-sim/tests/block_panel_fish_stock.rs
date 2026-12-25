//! #1925: the block panel's fish note read the stored fishing record as it stood when it was
//! last written, so water nobody had fished showed no fish at all (a missing record read as
//! none) and a stretch fished down and left for days still read as empty. It now asks for the
//! fish in the water now, as fishing does: the stored stock plus what has come back, and the
//! full stock where nothing was ever taken. Looking is read-only.

use hf_sim::ids::TilePos;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::view::block;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::{save, save::snapshot::Snapshot, World};

const POND: TilePos = TilePos::new(40, 30, 2);
/// The sixteen-tile square the pond lies in, as the fishing record keys it.
const SQUARE: (i32, i32) = (2, 1);

fn pond(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.tick = 20 * TICKS_PER_DAY + 9 * 3600;
    w.weather.temperature_c = 15.0;
    w.grid.set(
        POND,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
    w.rebuild_caches();
    w
}

fn water(w: &World, at: TilePos) -> String {
    block::inspect(w, at).water
}

fn holds_fish(text: &str) -> bool {
    text.contains("; holds fish")
}

fn a_few(text: &str) -> bool {
    text.contains("; a few fish")
}

fn none(text: &str) -> bool {
    !text.contains("fish")
}

/// Fish stored for the pond's square as `stock`, last written `days` days ago.
fn record(w: &mut World, stock: f32, days: u64) {
    let since = w.meta.tick - days * TICKS_PER_DAY;
    w.fish.insert(SQUARE, (stock, since));
}

/// Water nobody has ever fished holds its full stock.
#[test]
fn water_never_fished_holds_fish() {
    let w = pond(1925);
    assert!(w.fish.is_empty());
    let text = water(&w, POND);
    assert!(holds_fish(&text), "{text}");
}

/// Controls: a recorded stock still reads as it did: few at one, plenty at four, nothing at
/// none written just now.
#[test]
fn a_fresh_record_reads_as_it_did() {
    for (stock, check) in [
        (1.0f32, a_few as fn(&str) -> bool),
        (4.0, holds_fish),
        (0.0, none),
    ] {
        let mut w = pond(1925);
        record(&mut w, stock, 0);
        let text = water(&w, POND);
        assert!(check(&text), "stock {stock}: {text}");
    }
}

/// The fault: a stretch fished empty and left comes back at six tenths of a fish a day, and
/// the panel says so.
#[test]
fn a_stock_fished_to_none_reads_as_it_regrows() {
    let mut w = pond(1925);
    record(&mut w, 0.0, 1);
    let text = water(&w, POND);
    assert!(a_few(&text), "one day, 0.6 fish: {text}");
    record(&mut w, 0.0, 6);
    let text = water(&w, POND);
    assert!(holds_fish(&text), "six days, 3.6 fish: {text}");
    // Not yet enough to name: half a day is 0.3.
    let mut w = pond(1925);
    w.fish
        .insert(SQUARE, (0.0, w.meta.tick - TICKS_PER_DAY / 2));
    let text = water(&w, POND);
    assert!(none(&text), "half a day, 0.3 fish: {text}");
}

/// The note agrees with the fishing stock at every point, by construction.
#[test]
fn the_note_follows_the_stock_fishing_reads() {
    for (stock, days) in [
        (0.0f32, 0u64),
        (0.0, 1),
        (0.0, 3),
        (2.0, 2),
        (10.0, 5),
        (23.0, 9),
    ] {
        let mut w = pond(1925);
        record(&mut w, stock, days);
        let now = hf_sim::fish::stock(&w, POND);
        let text = water(&w, POND);
        assert_eq!(
            holds_fish(&text),
            now >= 3.0,
            "{stock} {days}: {now} {text}"
        );
        assert_eq!(
            a_few(&text),
            now > 0.5 && now < 3.0,
            "{stock} {days}: {now} {text}"
        );
    }
}

/// Looking records nothing and changes nothing.
#[test]
fn looking_at_the_water_materialises_no_record() {
    let w = pond(1925);
    let before = hf_sim::digest::digest(&w);
    water(&w, POND);
    water(&w, POND.offset(0, 0, 1));
    assert!(w.fish.is_empty(), "no record made by looking");
    assert_eq!(hf_sim::digest::digest(&w), before);
}

/// Water seen from above is the same water: the tile over the pond reads as the pond does.
#[test]
fn the_water_seen_from_the_tile_above_reads_the_same() {
    let mut w = pond(1925);
    record(&mut w, 0.0, 6);
    let below = water(&w, POND);
    let above = water(&w, POND.offset(0, 0, 1));
    assert!(holds_fish(&below), "{below}");
    assert!(holds_fish(&above), "{above}");
}

/// Control: dry ground names no water and no fish.
#[test]
fn dry_ground_names_no_fish() {
    let w = pond(1925);
    let text = water(&w, TilePos::new(20, 20, 2));
    assert!(none(&text), "{text}");
    assert!(text.starts_with("Dry"), "{text}");
}

/// A saved world panels the same as the live one, regrowth included.
#[test]
fn the_panel_reads_the_same_after_a_save_and_load() {
    let mut w = pond(1925);
    record(&mut w, 0.0, 2);
    let live = water(&w, POND);
    assert!(a_few(&live), "{live}");
    let loaded = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
        .unwrap()
        .restore();
    assert_eq!(loaded.fish, w.fish);
    assert_eq!(water(&loaded, POND), live);
}
