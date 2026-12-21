use hf_sim::{
    items::ItemPlace,
    setup::WorldSetup,
    threat::{self, BandState},
    time::{Season, TICKS_PER_DAY, TICKS_PER_HOUR},
    World,
};
fn main() {
    let mut s = WorldSetup::new(81001);
    s.premise = hf_sim::crossing::Premise::MissingSeven;
    s.lifepaths = true;
    s.ancient_years = 5000;
    s.history_years = 150;
    s.realm_years = 500;
    s.engine = hf_sim::engine::Engine::Steady;
    let mut base = World::from_setup(&s);
    base.run(TICKS_PER_HOUR * 2);
    let site = 2;
    for day in 15..=99 {
        base.meta.tick =
            (base.meta.epoch / TICKS_PER_DAY + day) * TICKS_PER_DAY + 5 * TICKS_PER_HOUR + 17;
        if base.calendar().season != Season::Winter {
            continue;
        }
        let mut trials = Vec::new();
        for (days, grudge) in [(20., 5), (20., 0), (-4., 5)] {
            let mut w = base.clone();
            let town = w.overworld.sites.iter_mut().find(|x| x.id == site).unwrap();
            town.food = town.people as f32 * days;
            town.hungry_days = 0;
            town.grudge = grudge;
            threat::step(&mut w);
            trials.push(w);
        }
        let Some(k) = trials[0]
            .bands
            .iter()
            .position(|b| b.host && b.site == site)
        else {
            continue;
        };
        println!("winter day {day}");
        for w in &trials {
            let town = w.overworld.sites.iter().find(|x| x.id == site).unwrap();
            let b = w.bands.iter().find(|b| b.host && b.site == site);
            let carried:u32=w.items.iter().filter(|it|it.kind.is_food() && matches!(it.place,ItemPlace::Carried(id) if b.is_some_and(|b|b.members.contains(&id)))).map(|it|it.count).sum();
            println!(
                "food {} people {} hungry {} host {:?} carried {carried}",
                town.food,
                town.people,
                town.hungry_days,
                b.map(|b| b.size)
            );
        }
        let mut w = trials.remove(0);
        let camp = w.bands[k].camp;
        let ids = w.bands[k].members.clone();
        w.bands[k].state = BandState::Camped(w.meta.tick);
        w.plants.clear();
        w.items.clear();
        for a in w.agents.iter_mut().filter(|a| ids.contains(&a.id)) {
            a.pos = camp;
            a.needs.hunger = 0.;
        }
        w.meta.tick = w.meta.tick / threat::BAND_STEP * threat::BAND_STEP + threat::BAND_STEP + 13;
        for lost in [0, w.bands[k].size.div_ceil(2)] {
            let mut control = w.clone();
            control.bands[k].lost = lost;
            threat::step(&mut control);
            let b = &control.bands[k];
            let starving = control
                .agents
                .iter()
                .filter(|a| ids.contains(&a.id) && a.needs.starving())
                .count();
            println!("lost {lost}, starving {starving} state {:?}", b.state);
        }
        return;
    }
    panic!("no matched winter host");
}
