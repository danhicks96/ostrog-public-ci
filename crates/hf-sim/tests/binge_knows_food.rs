//! A breaking person binges only on food they see or remember, not food behind a wall they
//! never looked past (W1122).
use hf_sim::items::ItemKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::{ids::TilePos, World};

fn berries_left(walled: bool, remembered: bool) -> u32 {
    let mut w = World::generate(3322, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    w.found_party(6);
    w.meta.autoplan = false;
    let here = w.agents.iter().find(|a| a.alive).unwrap().pos;
    let food = TilePos::new(here.x + 4, here.y, here.z);
    if walled {
        for dy in -4..=4 {
            let p = TilePos::new(here.x + 2, here.y + dy, here.z);
            w.grid.set(
                p,
                Tile {
                    material: Material::SOIL,
                    shape: Shape::Wall,
                    flags: TileFlags::NONE,
                },
            );
        }
    }
    w.items.clear();
    w.drop_item(ItemKind::Berries, 10, food);
    for a in w.agents.iter_mut() {
        a.traits.list = vec![hf_sim::mind::Trait::Gourmet];
        a.pos = here;
    }
    if remembered {
        let id = w
            .items
            .iter()
            .find(|i| i.kind == ItemKind::Berries)
            .unwrap()
            .id;
        let tick = w.meta.tick;
        for a in w.agents.iter_mut() {
            a.knowledge
                .note(hf_sim::mind::Known::Item(id), food, tick, 0);
        }
    }
    for d in 0..10u64 {
        for a in w.agents.iter_mut() {
            a.stress = 1.0;
            a.last_break = 0;
        }
        w.meta.tick = (d + 1) * 3 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR + 900;
        hf_sim::systems::strain::step(&mut w);
    }
    w.items
        .iter()
        .filter(|i| i.kind == ItemKind::Berries)
        .map(|i| i.count)
        .sum()
}

#[test]
fn a_binge_eats_what_is_in_plain_sight_but_not_what_is_behind_a_wall_they_never_saw_past() {
    assert!(
        berries_left(false, false) < 10,
        "in plain sight it is eaten"
    );
    assert_eq!(
        berries_left(true, false),
        10,
        "behind a wall they never looked past, untouched"
    );
}

#[test]
fn a_meal_they_remember_behind_the_wall_still_counts() {
    assert!(berries_left(true, true) < 10);
}
