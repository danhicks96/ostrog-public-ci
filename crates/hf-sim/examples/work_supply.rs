//! The census behind OST-497: why do the industrious work no more than the idle? Either the
//! planner posts too little (no open order while an industrious person stands about), or the
//! decision weighs work too lightly (orders are there, and they stand about anyway). Read-only:
//! it looks at the world each hour and changes nothing (not a sim change).
//!
//! Run: cargo run --release -p hf-sim --example work_supply -- [days=120] [seeds=5,8]
//!
//! Each game-hour, for every living grown person of a community, outside their rest time
//! (`Calendar::rest_time`, the night the work loop skips) and not on a rest day:
//! - their industry (the disposition's base `industry`; a person with none is not counted),
//! - whether they are standing about (`Idle` or `Loitering`, as the alive report's
//!   `standing_share` counts it) or working,
//! - the orders open to them: not done, given up on 12 times or fewer, not reserved by anyone
//!   else, their community's or nobody's, nobody else's own undertaking, and not on their own
//!   cooldown (the first filters of the work loop in `systems/decide.rs`),
//! - and of those, the ones in reach: the order's tile or one beside it on the same level is in
//!   the same walkable region as they are (`Nav::reach`).
//!
//! Industrious is industry >= 0.7, not industrious <= 0.3. For each, the report gives the
//! daytime hours sampled, the share working, the share standing about, and of the standing
//! hours the share during which at least one open order (and one open order in reach) existed,
//! with the mean count of open orders in those hours.
use hf_sim::agents::Species;
use hf_sim::mind::Activity;
use hf_sim::time::{Calendar, TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::ResKey;
use hf_sim::World;

#[derive(Default)]
struct Group {
    hours: u64,
    working: u64,
    standing: u64,
    standing_open: u64,
    standing_reach: u64,
    open_sum: u64,
    people: std::collections::BTreeSet<hf_sim::ids::AgentId>,
}

fn open_orders(w: &World, i: usize) -> (u32, u32) {
    let a = &w.agents[i];
    let now = w.meta.tick;
    let (mut open, mut reach) = (0, 0);
    for d in &w.designations {
        if d.done
            || d.failures > 12
            || !w.reservations.is_free_for(ResKey::Designation(d.id), a.id)
            || (d.community.is_some() && d.community != a.community)
            || (d.owner.is_some() && d.owner != Some(a.id))
            || a.work_cooldowns.get(&d.id.0).is_some_and(|t| *t > now)
        {
            continue;
        }
        open += 1;
        let near = w.nav.as_ref().is_some_and(|nav| {
            (-1..=1).any(|dx| {
                (-1..=1).any(|dy| {
                    let p = hf_sim::ids::TilePos::new(d.pos.x + dx, d.pos.y + dy, d.pos.z);
                    nav.reach(a.pos, p)
                })
            })
        });
        reach += u32::from(near);
    }
    (open, reach)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let days: u64 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(120);
    let seeds: Vec<u64> = args
        .get(2)
        .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect())
        .unwrap_or_else(|| vec![5, 8]);
    for seed in seeds {
        let mut w = World::from_setup(&hf_sim::setup::WorldSetup::new(seed));
        let (mut hi, mut lo) = (Group::default(), Group::default());
        for _ in 0..days * TICKS_PER_DAY {
            w.step();
            let tick = w.meta.tick;
            if !tick.is_multiple_of(TICKS_PER_HOUR) {
                continue;
            }
            for i in 0..w.agents.len() {
                let a = &w.agents[i];
                if !a.alive || a.species != Species::Person || a.community.is_none() {
                    continue;
                }
                if a.is_child(tick)
                    || Calendar::rest_time(tick, a.species_def().nocturnal())
                    || hf_sim::systems::culture::rest_day_for(&w, a)
                {
                    continue;
                }
                let Some(industry) = a.dispositions.map(|d| d.industry) else {
                    continue;
                };
                let g = if industry >= 0.7 {
                    &mut hi
                } else if industry <= 0.3 {
                    &mut lo
                } else {
                    continue;
                };
                g.hours += 1;
                g.people.insert(a.id);
                match a.activity {
                    Activity::Working { .. } => g.working += 1,
                    Activity::Idle | Activity::Loitering { .. } => {
                        g.standing += 1;
                        let (open, reach) = open_orders(&w, i);
                        g.open_sum += u64::from(open);
                        g.standing_open += u64::from(open > 0);
                        g.standing_reach += u64::from(reach > 0);
                    }
                    _ => {}
                }
            }
        }
        let pct = |n: u64, d: u64| 100.0 * n as f64 / d.max(1) as f64;
        for (name, g) in [("industrious", &hi), ("not industrious", &lo)] {
            println!(
                "seed {seed} days {days} {name}: people {} daytime hours {} working {:.1}% standing {:.1}% | of standing hours: an open order {:.1}%, one in reach {:.1}%, mean open orders {:.2}",
                g.people.len(),
                g.hours,
                pct(g.working, g.hours),
                pct(g.standing, g.hours),
                pct(g.standing_open, g.standing),
                pct(g.standing_reach, g.standing),
                g.open_sum as f64 / g.standing.max(1) as f64
            );
        }
        println!("seed {seed} digest {}", hf_sim::digest::digest(&w));
    }
}
