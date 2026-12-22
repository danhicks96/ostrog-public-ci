//! #1607: a beast on a burning tile is burned as a person is. The fire pass skipped every agent
//! that was not a person, so a goat, a deer, a bear, a duck or a newborn hare stood in flame and
//! took nothing, while a person on the same tile took the burn. A tile with no fire hurts
//! no one, and a person is still burned once a fire step, not twice.

use hf_sim::agents::Species;
use hf_sim::body::WoundKind;
use hf_sim::ids::TilePos;
use hf_sim::systems::hazards;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const BEASTS: [Species; 5] = [
    Species::Goat,
    Species::Deer,
    Species::Bear,
    Species::Duck,
    Species::Hare,
];

/// A bare soil meadow with one tile of grass at (30, 30), on a dry summer noon.
fn meadow() -> World {
    let mut w = World::generate(2851, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    for y in 2..62 {
        for x in 2..62 {
            let material = if (x, y) == (30, 30) {
                Material::GRASS
            } else {
                Material::SOIL
            };
            w.grid.set(
                TilePos::new(x, y, 1),
                Tile {
                    material,
                    shape: Shape::Wall,
                    flags: TileFlags::NONE,
                },
            );
        }
    }
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 40 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    w.rebuild_caches();
    let mut dry = w.weather;
    dry.sky = hf_sim::systems::weather::Sky::Clear;
    dry.temperature_c = 24.0;
    w.weather = dry;
    w.force_weather = Some(dry);
    w
}

fn fire_tile() -> TilePos {
    TilePos::new(30, 30, 2)
}

fn unlit_tile() -> TilePos {
    TilePos::new(36, 30, 2)
}

/// Lights the grass, puts `stand` on the burning tile and runs the fire pass alone, so nobody
/// walks off, until the fire is out. Lighting a tile sets whoever stands on it aside, as it does
/// in play; what is staged is a beast that walks onto the flame, or one that cannot be set
/// aside. Returns how many fire steps the fire stood through.
fn burn(w: &mut World, stand: &[usize]) -> u32 {
    assert!(w.ignite(fire_tile(), "in a test"), "it takes fire");
    for &i in stand {
        w.agents[i].pos = fire_tile();
    }
    let mut steps = 0;
    for _ in 0..TICKS_PER_HOUR * 3 {
        if w.meta.tick.is_multiple_of(hazards::FIRE_STEP) && !w.fires.is_empty() {
            steps += 1;
        }
        hazards::step(w);
        w.meta.tick += 1;
        if w.fires.is_empty() {
            return steps;
        }
    }
    panic!("the fire never went out");
}

fn burns(w: &World, i: usize) -> usize {
    w.agents[i]
        .body
        .wounds
        .iter()
        .filter(|wd| wd.kind == WoundKind::Burn)
        .count()
}

/// The five beasts at `at`; returns their kinds and indices.
fn beasts_at(w: &mut World, at: TilePos) -> Vec<(Species, usize)> {
    BEASTS
        .iter()
        .map(|&sp| {
            let id = w.spawn_agent(sp, at);
            let i = w.agents.iter().position(|a| a.id == id).unwrap();
            w.agents[i].pos = at;
            (sp, i)
        })
        .collect()
}

#[test]
fn beasts_standing_in_fire_are_burned() {
    let mut w = meadow();
    let beasts = beasts_at(&mut w, unlit_tile());
    let stand: Vec<usize> = beasts.iter().map(|b| b.1).collect();
    let steps = burn(&mut w, &stand);
    assert!(steps >= 1);
    for (sp, i) in beasts {
        assert!(
            burns(&w, i) >= 1 || !w.agents[i].alive,
            "{sp:?} stood in the fire and took nothing"
        );
        assert!(
            burns(&w, i) <= steps as usize,
            "{sp:?} took {} burns in {steps} fire steps",
            burns(&w, i)
        );
    }
}

#[test]
fn the_same_beasts_on_a_tile_with_no_fire_take_nothing() {
    let mut w = meadow();
    let beasts = beasts_at(&mut w, unlit_tile());
    burn(&mut w, &[]);
    for (sp, i) in beasts {
        assert_eq!(burns(&w, i), 0, "{sp:?} was burned away from the fire");
        assert!(w.agents[i].alive);
    }
}

#[test]
fn a_person_is_still_burned_once_and_the_beasts_with_them_are_burned_too() {
    let mut w = meadow();
    let id = w.spawn_agent(Species::Person, unlit_tile());
    let who = w.agents.iter().position(|a| a.id == id).unwrap();
    w.agents[who].pos = unlit_tile();
    let beasts = beasts_at(&mut w, unlit_tile());
    let mut stand: Vec<usize> = beasts.iter().map(|b| b.1).collect();
    stand.push(who);
    burn(&mut w, &stand);
    // The person is burned and pushed off, as before: one burn, not two.
    assert_eq!(burns(&w, who), 1, "the person's burns");
    assert_ne!(
        w.agents[who].pos,
        fire_tile(),
        "the person was not pushed off"
    );
    for (sp, i) in beasts {
        assert!(
            burns(&w, i) >= 1,
            "{sp:?} stood in the fire with a person and took nothing"
        );
    }
}

#[test]
fn a_dead_beast_in_the_fire_is_not_wounded_again() {
    let mut w = meadow();
    let beasts = beasts_at(&mut w, unlit_tile());
    let (_, i) = beasts[0];
    w.agents[i].alive = false;
    burn(&mut w, &[i]);
    assert_eq!(burns(&w, i), 0);
}
