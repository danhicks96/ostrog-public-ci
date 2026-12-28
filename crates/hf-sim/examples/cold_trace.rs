//! FROZE-1: follow the first person whose warmth falls under 0.1 and print, every game
//! half-hour, what they are doing and what their last decision scored (and how long ago it was
//! taken), to see why a freezing person does not go to the fire.
//!
//! Run: cargo run --release -p hf-sim --example cold_trace -- <seed> <days> [--engine whimsical]
use hf_sim::engine::Engine;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(5);
    let days: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(62);
    let mut setup = hf_sim::setup::WorldSetup::new(seed);
    if args.iter().any(|a| a == "whimsical") {
        setup.engine = Engine::Whimsical;
    }
    let mut w = World::from_setup(&setup);
    let mut target = None;
    let mut cold_since: Option<u64> = None;
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        let tick = w.meta.tick;
        if target.is_none() {
            let found = w
                .agents
                .iter()
                .find(|a| {
                    a.alive
                        && a.species == hf_sim::agents::Species::Person
                        && a.frozen_ticks as u64 > 4 * TICKS_PER_HOUR
                        && a.community.is_some()
                })
                .map(|a| a.id);
            if let Some(id) = found {
                w.trace_why(Some(id));
                target = Some(id);
                cold_since = Some(tick);
                println!("tracing {id:?} from d{}", tick / TICKS_PER_DAY);
            }
            continue;
        }
        let id = target.unwrap();
        let Some(a) = w.agents.iter().find(|a| a.id == id) else {
            break;
        };
        if !a.alive {
            println!(
                "d{} h{:02} DIED {:?}",
                tick / TICKS_PER_DAY,
                (tick % TICKS_PER_DAY) / TICKS_PER_HOUR,
                a.death
            );
            break;
        }
        if tick.is_multiple_of(TICKS_PER_HOUR / 2) {
            let cyc = w.why.as_ref().and_then(|t| t.latest()).cloned();
            let hearths: Vec<String> = w
                .structures
                .iter()
                .filter(|b| b.kind == hf_sim::structures::StructureKind::Hearth)
                .map(|b| {
                    format!(
                        "{} lit {} d{}",
                        (b.pos.x, b.pos.y, b.pos.z).0,
                        b.active,
                        b.pos.dist(a.pos)
                    )
                })
                .collect();
            println!(
                "d{} h{:02}:{:02} warmth {:.2} cold_for {}h at {:?} act {} thirst {:.2} hunger {:.2} rest {:.2} hearths {:?}",
                tick / TICKS_PER_DAY,
                (tick % TICKS_PER_DAY) / TICKS_PER_HOUR,
                (tick % TICKS_PER_HOUR) / 20,
                a.needs.warmth,
                (tick - cold_since.unwrap()) / TICKS_PER_HOUR,
                (a.pos.x, a.pos.y, a.pos.z),
                a.activity.name(),
                a.needs.thirst,
                a.needs.hunger,
                a.needs.rest,
                hearths
            );
            if let Some(cm) = a
                .community
                .and_then(|c| w.communities.iter().find(|x| x.id == c))
            {
                println!(
                    "    camp_flood in_way {} under {} | me in_way {}",
                    hf_sim::systems::hazards::in_floods_way(&w, cm.home),
                    hf_sim::systems::hazards::under_water(&w, cm.home),
                    hf_sim::systems::hazards::in_floods_way(&w, a.pos)
                );
                println!(
                    "    reach_home {:?} home {:?} walkable {} indoors_me {} temp_here {:.1}",
                    w.nav.as_ref().map(|n| n.reach(a.pos, cm.home)),
                    (cm.home.x, cm.home.y, cm.home.z),
                    w.grid.walkable(cm.home),
                    hf_sim::systems::hazards::indoors(&w, a.pos),
                    w.temp_at(a.pos)
                );
            }
            if let Some(c) = cyc {
                let mut o = c.options.clone();
                o.sort_by(|x, y| y.score.total_cmp(&x.score));
                let top: Vec<String> = o
                    .iter()
                    .filter(|x| x.cycle != "go_for_meals")
                    .take(9)
                    .map(|x| format!("{} [{}] {:.2}", x.cycle, x.what, x.score))
                    .collect();
                println!(
                    "    last decision {} ticks ago chose '{}'; top: {}",
                    tick - c.tick,
                    c.chosen,
                    top.join(" | ")
                );
                for x in c.options.iter().filter(|x| x.cycle == "keep_warm") {
                    println!("    keep_warm rejected: {:?}", x.rejected);
                }
                for x in &c.options {
                    println!(
                        "      opt {} [{}] {:.2} rej {:?}",
                        x.cycle, x.what, x.score, x.rejected
                    );
                }
                println!(
                    "    mode {:?} n_options {} seeks {:?}",
                    c.mode,
                    c.options.len(),
                    c.options
                        .iter()
                        .filter(|x| x.cycle == "keep_together")
                        .map(|x| (x.score, x.rejected))
                        .collect::<Vec<_>>()
                );
                println!("    because {:?}; put_off {:?}", c.because, c.put_off);
            }
        }
    }
}
