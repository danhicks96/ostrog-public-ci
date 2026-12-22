//! #49. Audit retained status on each death. No writes to the world except setup and normal steps.
use hf_sim::{
    agents::Species,
    digest::digest,
    engine::Engine,
    events::EventKind as E,
    ids::TilePos,
    setup::WorldSetup,
    systems::society,
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material, Tile},
    World,
};
use std::collections::BTreeSet;
fn relevant(s: &str) -> bool {
    matches!(s, "thirst" | "hunger" | "starvation" | "exhaustion")
}
fn summary(w: &World) {
    let mut deaths = 0;
    let mut missed = 0;
    let mut flagged = 0;
    let mut left = 0;
    for a in w
        .agents
        .iter()
        .chain(w.overworld.away.iter())
        .filter(|a| a.species == Species::Person && !a.alive)
    {
        if let Some(s) = &a.death {
            deaths += 1;
            if relevant(s) {
                flagged += 1;
                if a.leaving {
                    missed += 1;
                    println!("retained {} {s}", a.id.0);
                }
            }
        } else if a.leaving {
            left += 1;
        }
    }
    println!("seed {} tick {} retained deaths {deaths} relevant {flagged} leaving failures {missed} inactive leaving without cause {left} digest {}",w.meta.seed,w.tick(),digest(w));
}
fn audit(mut w: World, n: u64, trace: bool) -> usize {
    let mut drank = BTreeSet::new();
    let mut window = BTreeSet::new();
    let mut all_relevant = std::collections::BTreeMap::new();
    let mut seen = BTreeSet::new();
    let mut exits = BTreeSet::new();
    let (mut other, mut fail, mut unknown, mut collapse, mut stalls) = (0, 0, 0, 0, 0);
    let start = w.tick();
    let clock = std::time::Instant::now();
    println!("start {start}");
    for dt in 1..=n {
        w.step();
        for e in &w.last_events {
            match &e.kind {
                E::Died { agent, cause } if relevant(cause) => {
                    *all_relevant.entry(cause.clone()).or_insert(0usize) += 1;
                    let actor = w
                        .agents
                        .iter()
                        .chain(w.overworld.away.iter())
                        .find(|a| a.id == *agent);
                    match actor {
                        Some(a) if a.death.as_ref() == Some(cause) => {
                            if a.leaving {
                                fail += 1;
                                println!("FAIL {} {} {cause} {:?}", w.tick(), agent.0, a.pos);
                            } else {
                                other += 1;
                            }
                        }
                        _ => {
                            unknown += 1;
                            println!("unmatched {} {} {cause}", w.tick(), agent.0);
                        }
                    }
                }
                E::Left { agent } => {
                    exits.insert(*agent);
                }
                E::Exhausted { agent } if w.agents.iter().any(|a| a.id == *agent && a.leaving) => {
                    collapse += 1;
                }
                _ => {}
            }
        }
        for a in w
            .agents
            .iter()
            .filter(|a| a.alive && a.leaving && a.species == Species::Person)
        {
            seen.insert(a.id);
            if dt >= 100 * D && dt < 103 * D {
                window.insert(a.id);
            }
            if !trace && a.needs.thirst > 0.9 {
                drank.insert(a.id);
            }
            if trace
                && dt >= 100 * D
                && dt < 103 * D
                && w.tick() % 200 == 0
                && a.community.is_none()
                && a.path.is_empty()
                && !a.is_moving()
            {
                let goal = society::leaver_target(&w, a.pos);
                let reach = w.nav.as_ref().map(|nav| nav.reach(a.pos, goal));
                let cached = w.astar.as_ref().map(|s| s.failed_path(a.pos, goal));
                stalls += 1;
                if stalls <= 20 {
                    println!("poll {} {} {:?} goal {goal:?} walk {} reach {reach:?} failed {cached:?} attempts {}",w.tick(),a.id.0,a.pos,w.grid.walkable(goal),a.stuck_leaving);
                }
            }
        }
        if dt % D == 0 {
            eprintln!(
                "day {} {:.1}s seen {} left {} other {other} failures {fail} unknown {unknown}",
                dt / D,
                clock.elapsed().as_secs_f64(),
                seen.len(),
                exits.len()
            );
        }
    }
    assert_eq!(w.tick(), start + n);
    println!("flagged alive {} Left {} both {} exhausted {collapse} other relevant {other} failures {fail} unknown {unknown} sampled stalls {stalls}",seen.len(),exits.len(),seen.intersection(&exits).count());
    println!(
        "relevant causes {all_relevant:?} window unique {}",
        window.len()
    );
    if !trace {
        println!("restored thirst {}", drank.len());
    }
    summary(&w);
    fail + unknown
}
fn control(leaving: bool, wet: bool) -> World {
    let mut w = World::generate(6, GenParams::small());
    w.flatten(0, 0, 64, 64, 1);
    w.plants.clear();
    w.meta.autoplan = false;
    let p = TilePos::new(32, 32, 2);
    w.meta.founding_site = p;
    w.meta.tick = 8 * H;
    for x in -4i32..=4 {
        for y in -4i32..=4 {
            if x.abs().max(y.abs()) == 4 {
                w.grid
                    .set(p.offset(x, y, 0), Tile::solid(Material::GRANITE));
            }
        }
    }
    if wet {
        w.place_structure(
            hf_sim::structures::StructureKind::Well,
            p.offset(2, 0, 0),
            Material::STONE_BLOCK,
            true,
        );
    }
    for _ in 0..6 {
        w.spawn_agent(Species::Person, p);
        let a = w.agents.last_mut().unwrap();
        a.leaving = leaving;
        a.needs.thirst = 0.;
        a.needs.parched_ticks = (D as f32 * hf_sim::mind::needs::PARCHED_DAYS) as u32 - 600;
        a.needs.hunger = 1.;
        a.needs.rest = 1.;
    }
    w.rebuild_caches();
    w.ensure_nav();
    w
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args.len() == 1 {
        for (leaving, wet, want) in [(true, false, 6), (false, false, 0), (true, true, 0)] {
            println!("leaving {leaving} well {wet}");
            assert_eq!(audit(control(leaving, wet), 800, false), want);
        }
        return;
    }
    if args[1] == "saved" {
        let w = hf_sim::save::decode(&std::fs::read(&args[2]).unwrap())
            .unwrap()
            .restore();
        summary(&w);
        return;
    }
    let seed = args[1].parse().unwrap();
    let days: u64 = args[2].parse().unwrap();
    let mut setup = WorldSetup::new(seed);
    setup.engine = match args[3].as_str() {
        "relentless" => Engine::Relentless,
        "steady" => Engine::Steady,
        "whimsical" => Engine::Whimsical,
        _ => panic!("unknown engine"),
    };
    let w = World::from_setup(&setup);
    assert_eq!(audit(w, days * D, true), 0);
}
