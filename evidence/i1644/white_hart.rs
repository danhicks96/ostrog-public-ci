//! #1644. One witness. Hourly creature checks with a ten-day boundary probe.
use hf_sim::{
    agents::Species,
    body::{Part, PartState},
    creatures,
    events::EventKind,
    ids::TilePos,
    mind::{perception::can_see, Activity, MemKind, Subject},
    systems::perceive::sight_radius,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2985, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    let p = TilePos::new(25, 30, 2);
    let q = p.offset(10, 0, 0);
    let cid = base.found_community(p);
    let id = base.spawn_agent(Species::Person, p);
    base.agents[0].community = Some(cid);
    base.spawn_agent(Species::Hart, q);
    let t = 12 * H;
    let mut bad = 0;
    for arm in [
        "open",
        "sealed",
        "blind",
        "blind-deaf",
        "sleep",
        "range",
        "level",
    ] {
        let mut w = base.clone();
        if arm == "sealed" {
            for x in -1..=1 {
                for y in -1..=1 {
                    if x != 0 || y != 0 {
                        w.grid
                            .set(p.offset(x, y, 0), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
        if arm.starts_with("blind") {
            for part in [Part::EYE_L, Part::EYE_R] {
                w.agents[0].body.parts.insert(part, PartState::Lost);
            }
        }
        if arm == "blind-deaf" {
            for part in [Part::EAR_L, Part::EAR_R] {
                w.agents[0].body.parts.insert(part, PartState::Lost);
            }
        }
        if arm == "sleep" {
            w.agents[0].activity = Activity::Sleeping {
                bed: None,
                until: t + 2 * H,
            };
        }
        if arm == "range" {
            w.agents[0].pos = p.offset(-3, 0, 0);
        }
        if arm == "level" {
            w.agents[0].pos = p.offset(0, 0, 1);
        }
        w.rebuild_caches();
        w.ensure_nav();
        let los = can_see(&w.grid, w.agents[0].pos, q);
        let radius = sight_radius(&w, &w.agents[0], t);
        let mut result = vec![];
        for dt in [0, H, 9 * D, 10 * D, 10 * D + H] {
            if dt == H && arm == "sealed" {
                w.grid = base.grid.clone();
                w.rebuild_caches();
                w.ensure_nav();
                assert!(can_see(&w.grid, p, q));
            }
            w.meta.tick = t + dt;
            w.events.drain();
            let before = w.agents[0]
                .memories
                .short
                .iter()
                .filter(|m| m.kind == MemKind::Discovery && m.subject == Subject::Place(q))
                .count();
            creatures::step(&mut w);
            let event = w
                .events
                .pending
                .iter()
                .any(|e| matches!(e.kind,EventKind::HartSighted{agent} if agent==id));
            let memory = w.agents[0]
                .memories
                .short
                .iter()
                .filter(|m| m.kind == MemKind::Discovery && m.subject == Subject::Place(q))
                .count()
                > before;
            assert_eq!(event, memory);
            assert_eq!(event, w.creatures.hart_seen.contains(&(id, t + dt)));
            if event {
                result.push(dt / H);
            }
            if !matches!(arm, "open" | "sealed") {
                break;
            }
        }
        println!("{arm} los={los} radius={radius} hours={result:?}");
        match arm {
            "open" => {
                assert!(los && radius >= 10);
                assert_eq!(result, [0, 240]);
            }
            "sealed" => {
                assert!(!los);
                bad += usize::from(result != [1, 241]);
            }
            "blind" | "blind-deaf" => {
                assert_eq!(radius, 0);
                bad += usize::from(!result.is_empty());
            }
            _ => assert!(result.is_empty()),
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0, "false discovery or cooldown");
    }
}
