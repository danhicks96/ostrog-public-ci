//! #1668: flammable supplies delivered to an unfinished site burn with its tile. The order needs
//! them again, and nothing is refunded for them; a site elsewhere keeps what it was given.

use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::structures::StructureKind;
use hf_sim::systems::weather::Sky;
use hf_sim::systems::{hazards, settlement};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const AT: TilePos = TilePos::new(30, 30, 2);
const ELSEWHERE: TilePos = TilePos::new(40, 40, 2);

fn site(w: &mut World, at: TilePos) {
    let mut d = settlement::make(w, DesignationKind::BuildWall(Material::WOOD), at, 5);
    let r = &mut d.requirements[0];
    assert_eq!(r.kind, ItemKind::Plank);
    r.delivered = 2;
    r.quality = 0.8;
    r.material = Material::OAK;
    w.designations.push(d);
}

fn delivered(w: &World, at: TilePos) -> u32 {
    w.designations
        .iter()
        .find(|d| d.pos == at)
        .map_or(0, |d| d.requirements[0].delivered)
}

#[test]
fn a_fire_burns_the_planks_delivered_to_a_site_on_its_tile() {
    let mut w = World::generate(2851, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.place_structure(StructureKind::Workbench, AT, Material::WOOD, false);
    site(&mut w, AT);
    site(&mut w, ELSEWHERE);
    w.rebuild_caches();
    w.weather.temperature_c = 10.0;
    w.weather.sky = Sky::Clear;
    assert!(w.ignite(AT, "test"));
    for k in 1..400u64 {
        w.meta.tick = k * hazards::FIRE_STEP;
        hazards::step(&mut w);
        if w.fires.is_empty() {
            break;
        }
    }
    assert!(w.fires.is_empty(), "the fire burnt out");
    assert_eq!(delivered(&w, AT), 0, "the burnt planks are owed again");
    assert_eq!(delivered(&w, ELSEWHERE), 2, "another site keeps its planks");
}
