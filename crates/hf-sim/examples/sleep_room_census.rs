//! OST-317: a census of the rooms people sleep in. Read-only: it only looks at the world. For
//! every night of six hours or more in a bed (the `Slept` events the room thoughts are given
//! at), it prints the room the sleeper woke in, scored as `houses::room_at` scores it, and the
//! room thoughts that night gives (`strain::CRAMPED_SPACE`, `strain::FINE_ROOM`). A bed in no house prints `none`.
//!
//! Run: cargo run --release -p hf-sim --example sleep_room_census [seed [days]]
//! (default seed 1, 200 days). Rows: `night <day> <agent> <space> <furnish> <light> <beauty>
//! <clutter> <dirt> <impressiveness> <thoughts>`, or `night <day> <agent> none`; then a
//! `summary` line: bed nights, the share in a house, cramped, fine, and either.
use hf_sim::events::EventKind;
use hf_sim::systems::strain::{CRAMPED_SPACE, FINE_ROOM};
use hf_sim::World;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let seed: u64 = a.first().and_then(|s| s.parse().ok()).unwrap_or(1);
    let days: u64 = a.get(1).and_then(|s| s.parse().ok()).unwrap_or(200);
    let mut w = World::from_setup(&hf_sim::setup::WorldSetup::new(seed));
    println!("SLEEP ROOMS seed {seed} days {days}");
    let (mut nights, mut housed, mut cramped, mut fine, mut either) = (0u32, 0u32, 0, 0, 0);
    for _ in 0..days * hf_sim::time::TICKS_PER_DAY {
        w.step();
        let day = w.meta.tick / hf_sim::time::TICKS_PER_DAY;
        for e in &w.last_events {
            let EventKind::Slept {
                agent,
                hours,
                in_bed,
            } = &e.kind
            else {
                continue;
            };
            if *hours < 6.0 || !in_bed {
                continue;
            }
            let Some(sleeper) = w.agents.iter().find(|a| a.id == *agent) else {
                continue;
            };
            nights += 1;
            let Some(r) = hf_sim::houses::room_at(&w, sleeper.pos) else {
                println!("night {day} {} none", agent.0);
                continue;
            };
            housed += 1;
            let c = r.space < CRAMPED_SPACE;
            let f = r.impressiveness() > FINE_ROOM;
            cramped += c as u32;
            fine += f as u32;
            either += (c || f) as u32;
            println!(
                "night {day} {} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {:.3} {}{}",
                agent.0,
                r.space,
                r.furnish,
                r.light,
                r.beauty,
                r.clutter,
                r.dirt,
                r.impressiveness(),
                if c { "cramped " } else { "" },
                if f { "fine" } else { "" },
            );
        }
    }
    let pct = |n: u32| 100.0 * n as f32 / nights.max(1) as f32;
    println!(
        "summary bed_nights {nights} in_house {:.1}% cramped {:.1}% fine {:.1}% either {:.1}%",
        pct(housed),
        pct(cramped),
        pct(fine),
        pct(either)
    );
}
