//! #1670: a crawler or blind cave bear roving between dark places takes no route across firelight.
//! #1665: a cave slime does not go back into the light for its nest, food or shore.
use hf_sim::agents::Species;
use hf_sim::ids::TilePos;
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::world::gen::caverns::Cavern;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const CENTRE: TilePos = TilePos::new(30, 30, -6);

fn valley() -> World {
    let mut w = World::generate(1670, GenParams::small());
    let c = Cavern {
        name: "the hall".into(),
        centre: CENTRE,
        rx: 8,
        ry: 8,
        pool: false,
        deep: true,
        opened: false,
        underworld: false,
        breach: None,
        sealed: false,
        gate_of: None,
        keeper: None,
    };
    w.grid.caverns = vec![c.clone()];
    for y in c.centre.y - c.ry..=c.centre.y + c.ry {
        for x in c.centre.x - c.rx..=c.centre.x + c.rx {
            let p = TilePos::new(x, y, c.centre.z);
            if c.contains(p) {
                w.grid
                    .set(p.offset(0, 0, -1), Tile::solid(Material::GRANITE));
                w.grid.set(p, Tile::AIR);
            }
        }
    }
    w.place_structure(StructureKind::Lamp, CENTRE, Material::STONE_BLOCK, true);
    hf_sim::underground::rebuild_lights(&mut w);
    w.ensure_nav();
    w
}

fn lit(w: &World, p: TilePos) -> bool {
    hf_sim::underground::firelight_at(w, p) > 0.1
}

/// Many decisions from the west edge of the hall; returns how many set the beast walking, and
/// panics at any that gave it a route across the light.
fn decisions(w: &mut World, i: usize, tries: u64) -> usize {
    let home = TilePos::new(CENTRE.x - 7, CENTRE.y, CENTRE.z);
    assert!(!lit(w, home), "the start must be dark");
    let stripe = (i % hf_sim::systems::animals::STRIPE as usize) as u64;
    let mut walked = 0;
    for k in 0..tries {
        w.meta.tick = stripe + hf_sim::systems::animals::STRIPE * (1000 + k);
        let a = &mut w.agents[i];
        a.pos = home;
        a.path.clear();
        a.activity = Activity::Idle;
        a.activity_ticks = 0;
        hf_sim::systems::animals::step(w);
        if !w.agents[i].path.is_empty() {
            walked += 1;
            for q in w.agents[i].path.iter() {
                assert!(!lit(w, *q), "decision {k} routed across light at {q:?}");
            }
        }
    }
    walked
}

#[test]
fn a_crawler_roving_takes_no_route_across_the_light() {
    let mut w = valley();
    hf_sim::systems::animals::populate(&mut w);
    let i = w
        .agents
        .iter()
        .position(|a| a.alive && a.species == Species::Crawler)
        .expect("a crawler");
    let walked = decisions(&mut w, i, 120);
    assert!(walked > 0, "the crawler never roved in the dark");
}

#[test]
fn a_slime_does_not_go_back_into_the_light_for_its_nest() {
    let mut w = valley();
    let id = w.spawn_agent(
        Species::Slime,
        TilePos::new(CENTRE.x - 7, CENTRE.y, CENTRE.z),
    );
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.creatures.nests.push((id, CENTRE));
    w.agents[i].needs.hunger = 1.0;
    decisions(&mut w, i, 80);
}
