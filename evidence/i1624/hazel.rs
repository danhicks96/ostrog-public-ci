//! #1624. Startup census, dormancy at the production boundary and a staged final forage step.
use hf_sim::{
    agents::Species,
    ids::TilePos,
    items::ItemKind,
    mind::Activity,
    plants::{Plant, PlantKind as K},
    systems::act,
    time::{Season as S, TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::gen::GenParams,
    World,
};
fn main() {
    let mut w = World::generate(28601, GenParams::small());
    let season = w.calendar().season;
    let seasonal: Vec<_> = w
        .plants
        .iter()
        .filter(|p| {
            p.alive
                && p.kind.bears_fruit()
                && [S::Spring, S::Summer, S::Autumn, S::Winter]
                    .iter()
                    .any(|s| !p.kind.bears_in(*s))
        })
        .collect();
    let young: Vec<_> = seasonal
        .iter()
        .filter(|p| p.growth < 0.6 && p.fruit > 0.3 && !p.kind.bears_in(season))
        .map(|p| (p.kind, p.growth, p.fruit))
        .collect();
    println!(
        "season={season:?} seasonal={} out_of_season_young={young:?}",
        seasonal.len()
    );
    let at = TilePos::new(30, 30, 2);
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.spawn_agent(Species::Person, at);
    w.agents[0].needs.hunger = 1.;
    w.meta.tick = 20 * D - 1;
    assert_eq!(w.calendar().season, S::Winter);
    let mut bad = 0;
    for g in [0.3, 0.4, 0.413529, 0.5, 0.5999, 0.6, 1.] {
        let mut p = Plant::new(at, K::Hazel, g, 0);
        let start = p.fruit;
        let mut trace = vec![];
        for hour in 1..=120 {
            p.grow(H, 0., S::Winter);
            if [6, 24, 120].contains(&hour) {
                trace.push(p.fruit);
            }
        }
        assert_eq!(g, p.growth);
        let mut trial = w.clone();
        trial.plants.push(p.clone());
        trial.rebuild_caches();
        trial.ensure_nav();
        trial.agents[0].activity = Activity::Foraging {
            plant: at,
            ticks_left: 1,
        };
        act::step(&mut trial);
        let nuts: u32 = trial
            .items
            .iter()
            .filter(|i| i.kind == ItemKind::Root)
            .map(|i| i.count)
            .sum();
        println!("g={g} start={start} h6/24/120={trace:.6?} stored={nuts}");
        if p.fruit > 0.3 || nuts > 0 {
            bad += 1;
        }
        if g >= 0.6 {
            assert!(trace[0] > 0. && trace[0] < start && trace[2] == 0.);
        }
    }
    let mut a = Plant::new(at, K::Hazel, 1., 0);
    a.fruit = 0.;
    let mut b = Plant::new(at, K::BerryBush, 1., 0);
    assert!(K::BerryBush.bears_in(S::Winter));
    for _ in 0..72 {
        a.grow(H, 0.5, S::Autumn);
        b.grow(H, 0., S::Winter);
    }
    println!("autumn hazel={} winter berry={}", a.fruit, b.fruit);
    assert!(a.fruit > 0.3 && b.fruit == 1.);
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "dormant harvestable hazels");
    }
}
