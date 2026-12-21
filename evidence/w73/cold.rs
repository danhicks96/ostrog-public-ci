use hf_sim::{
    agents::Species,
    body::WoundKind,
    ids::TilePos,
    structures::StructureKind,
    systems::{hazards, health, weather::Sky},
    time::TICKS_PER_HOUR,
    world::{gen::GenParams, Material},
    World,
};
fn main() {
    for (hold, coat) in [(0, false), (6, false), (30, false), (6, true)] {
        let mut w = World::generate(3461, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.plants.clear();
        let outside = TilePos::new(20, 20, 2);
        let fire = outside.offset(9, 0, 0);
        w.spawn_agent(Species::Person, outside);
        w.place_structure(StructureKind::Hearth, fire, Material::STONE_BLOCK, true);
        w.heat_until
            .insert(w.structures.last().unwrap().id, 100 * TICKS_PER_HOUR);
        w.rebuild_caches();
        w.ensure_nav();
        w.weather.temperature_c = -13.5;
        w.weather.sky = Sky::Clear;
        w.agents[0].needs.warmth = 1.0;
        w.agents[0].clothes_wear = 0.0;
        let mut first = None;
        let mut zeros = 0;
        for hour in 1..=100 {
            w.meta.tick = (hour - 1) * TICKS_PER_HOUR + 300;
            let inside = first.is_some_and(|f| hour <= f + hold);
            let a = &mut w.agents[0];
            a.pos = if inside {
                fire.offset(0, 1, 0)
            } else {
                outside
            };
            if coat && first.is_some() {
                a.clothes_wear = 1.0;
            }
            hazards::cold_step(&mut w);
            let a = &w.agents[0];
            let injury = a
                .body
                .wounds
                .iter()
                .find(|d| d.kind == WoundKind::Frostbite);
            if first.is_none() && injury.is_some() {
                first = Some(hour);
                println!("{hold} coat {coat} first frostbite h{hour}");
            }
            if inside && first.is_some_and(|f| hour == f + hold) {
                assert_eq!(a.needs.warmth, 1.0);
                println!("fully warm h{hour}");
            }
            if a.needs.warmth == 0.0 {
                zeros += 1;
            } else {
                zeros = 0;
            }
            if zeros == 1 || !a.alive {
                println!(
                    "h{hour} zero #{zeros} severity {:?} alive {} cause {:?}",
                    injury.map(|d| d.severity),
                    a.alive,
                    a.death
                );
            }
            if !a.alive {
                break;
            }
            w.meta.tick += 300;
            health::step(&mut w);
        }
    }
}
