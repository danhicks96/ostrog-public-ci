use hf_sim::{items::ItemPlace, mind::Known, setup::WorldSetup, time::TICKS_PER_DAY, World};
fn main() {
    let mut s = WorldSetup::new(81001);
    s.premise = hf_sim::crossing::Premise::MissingSeven;
    s.lifepaths = true;
    s.ancient_years = 5000;
    s.history_years = 150;
    s.realm_years = 500;
    s.engine = hf_sim::engine::Engine::Steady;
    let mut w = World::from_setup(&s);
    println!(
        "width {} chosen {:?} start {}",
        w.grid.width, s.chosen, w.meta.tick
    );
    let mut last = std::collections::BTreeMap::new();
    for t in 1..=42 * TICKS_PER_DAY {
        w.step();
        if t % TICKS_PER_DAY == 0 {
            println!("day {}", t / TICKS_PER_DAY);
        }
        if t % 100 != 0 && !w.bands.iter().any(|b| b.formed == w.meta.tick) {
            continue;
        }
        for b in &w.bands {
            let m: Vec<_> = w
                .agents
                .iter()
                .filter(|a| b.members.contains(&a.id))
                .collect();
            let starving = m.iter().filter(|a| a.alive && a.needs.starving()).count();
            let dead = m
                .iter()
                .filter(|a| !a.alive)
                .map(|a| a.death.clone())
                .collect::<Vec<_>>();
            let carried: u32 = w
                .items
                .iter()
                .filter(|it| {
                    it.kind.is_food()
                        && matches!(it.place,ItemPlace::Carried(id) if b.members.contains(&id))
                })
                .map(|it| it.count)
                .sum();
            let plants = w
                .plants
                .iter()
                .filter(|p| {
                    p.alive
                        && p.fruit > 0.0
                        && p.pos.dist(b.camp) <= 25
                        && m.iter()
                            .any(|a| a.knowledge.get(Known::FoodPlant(p.pos)).is_some())
                })
                .count();
            let state=format!("{:?} starve {starving}/{} dead {dead:?} lost {} taken {}/{} carried {carried} fruit {plants}",b.state,m.len(),b.lost,b.taken,b.want);
            if last.get(&b.id) != Some(&state) {
                let site = w.overworld.sites.iter().find(|x| x.id == b.site).unwrap();
                println!(
                    "{:.4} band {} host {} site {} food {:.2} hungry {} temp {:.2} {state}",
                    t as f64 / TICKS_PER_DAY as f64,
                    b.id,
                    b.host,
                    b.site,
                    site.food,
                    site.hungry_days,
                    w.temp_at(b.camp)
                );
                last.insert(b.id, state);
            }
        }
    }
}
