//! A food source known only behind rock does not count as food known (#1950): a hungry person
//! under the baseline policy still searches instead of resting beside a bush they cannot reach.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    mind::{Activity, Known},
    plants::{Plant, PlantKind},
    policy::DecisionPolicy,
    systems::decide,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    world::{gen::GenParams, Material, Tile},
    World,
};

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn hungry_with_a_bush(sealed: bool, known: bool) -> World {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = 22.0;
    let bush = at(45);
    let mut plant = Plant::new(bush, PlantKind::BerryBush, 1.0, 1);
    plant.fruit = 1.0;
    w.plants.push(plant);
    if sealed {
        for dy in -1..=1 {
            for dx in -1..=1 {
                if (dx, dy) != (0, 0) {
                    for dz in 0..=2 {
                        w.grid
                            .set(bush.offset(dx, dy, dz), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    w.spawn_agent(Species::Person, at(30));
    let tick = w.meta.tick;
    let a = &mut w.agents[0];
    a.needs.hunger = 0.1;
    a.needs.rest = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    if known {
        a.knowledge.note(
            Known::FoodPlant(bush),
            bush,
            tick,
            PlantKind::BerryBush as u16,
        );
    }
    w
}

fn loiters(mut w: World) -> bool {
    decide::step(&mut w);
    matches!(w.agents[0].activity, Activity::Loitering { .. })
}

#[test]
fn a_bush_behind_rock_does_not_stop_the_search() {
    assert!(
        !loiters(hungry_with_a_bush(true, true)),
        "sealed bush: they search rather than rest"
    );
    assert!(
        !loiters(hungry_with_a_bush(true, false)),
        "control: nothing known, they search"
    );
}

#[test]
fn a_reachable_known_bush_is_still_gone_to() {
    let mut w = hungry_with_a_bush(false, true);
    decide::step(&mut w);
    assert!(!matches!(w.agents[0].activity, Activity::Loitering { .. }));
}
