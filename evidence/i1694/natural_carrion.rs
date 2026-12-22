//! #1694. Wild goat mortality at the same daily check, varying age and last feed.
use hf_sim::{
    agents::Species as S,
    creatures, ecology,
    events::EventKind as E,
    ids::TilePos,
    plants::{Plant, PlantKind},
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H, TICKS_PER_YEAR as Y},
    world::gen::GenParams,
    World,
};
fn main() {
    let p = TilePos::new(30, 30, 2);
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    base.meta.founding_site = p;
    let id = base.spawn_agent(S::Goat, p);
    base.rebuild_caches();
    base.ensure_nav();
    let day = 52;
    let t = day * D + 4 * H;
    assert!(ecology::starves_today(2851, &base.agents[0], t));
    let mut counts = vec![];
    for (case, age, fed) in [
        ("old", 20, t - 1),
        ("old hungry", 20, 1),
        ("hungry", 2, 1),
        ("healthy", 2, t - 1),
    ] {
        let mut w = base.clone();
        w.meta.tick = t - 1;
        let a = &mut w.agents[0];
        a.born = t as i64 - age * Y as i64;
        a.fed = fed;
        a.needs.hunger = if fed == 1 { 0. } else { 1. };
        w.step();
        let death = w.agents[0].death.clone();
        assert_eq!(
            death.as_deref(),
            match case {
                "healthy" => None,
                "hungry" => Some("starved, the grazing gone"),
                _ => Some("old age"),
            }
        );
        let rows = w
            .last_events
            .iter()
            .filter(|e| matches!(e.kind,E::Died{agent,..} if agent==id))
            .count();
        let at = w.creatures.carrion.len();
        w.step();
        let next = w.creatures.carrion.len();
        w.step();
        assert_eq!(next, w.creatures.carrion.len());
        let found = creatures::carrion_near(&w, p, 1);
        let expiry = w.creatures.carrion.first().map(|x| x.1);
        println!("day {day} tick {t} {case} {death:?} Died {rows} at {at} next {next} near {found:?} expiry {expiry:?}");
        counts.push(next);
        assert_eq!(at, 0);
        assert!(next <= 1);
        let mut c = w.clone();
        for _ in 0..2 {
            c.spawn_agent(S::Crow, p);
            c.agents.last_mut().unwrap().fed = 1;
        }
        c.meta.tick = t + H - 1;
        c.step();
        let fed = c
            .agents
            .iter()
            .filter(|a| a.species == S::Crow && a.fed == t + H)
            .count();
        let gathered = c
            .last_events
            .iter()
            .filter(|e| matches!(e.kind, E::CrowsGathered { .. }))
            .count();
        for dx in [1, 8] {
            w.plants
                .push(Plant::new(p.offset(dx, 0, 0), PlantKind::Shrub, 0.2, 1));
        }
        w.meta.tick = t + D + 1;
        assert!(creatures::carrion_near(&w, p, 1).is_none());
        w.meta.tick = t + D + H;
        creatures::step(&mut w);
        println!(
            "fed {fed} gatherings {gathered} after decay {} shrub {} distant {}",
            w.creatures.carrion.len(),
            w.plants[0].growth,
            w.plants[1].growth
        );
        assert!(w.creatures.carrion.is_empty());
        assert_eq!(fed, 2 * next);
        assert_eq!(gathered, next);
        assert!(
            (w.plants[0].growth - 0.2 - next as f32 * ecology::CARCASS_GREENING).abs() < 0.00001
        );
        assert_eq!(w.plants[1].growth, 0.2);
    }
    assert_eq!(counts, [0, 0, 1, 0]);
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(counts[0], 1);
    }
}
