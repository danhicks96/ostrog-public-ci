//! OST-833/OST-108: how fast people pair, and what courting does to it. For each seed, run the
//! opening world for `days` days and report the days from the start to each pairing (first,
//! median, last) and the number of pairings, plus (once courting exists) the courtings
//! announced, ended and the rebuffs. Read the same way before and after a change to pairing.
//! usage: courtship_census [first_seed last_seed days]   (default: 1 8 150)
use hf_sim::events::EventKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::Session;

/// Courtings announced and ended (the baseline build, before the courting layer, has none).
fn count_courting(k: &EventKind, courting: &mut u32, ended: &mut u32) {
    match k {
        EventKind::Courting { .. } => *courting += 1,
        EventKind::CourtshipEnded { .. } => *ended += 1,
        _ => {}
    }
}

fn main() -> anyhow::Result<()> {
    let a: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|x| x.parse().ok())
        .collect();
    let (first, last, days) = match a.as_slice() {
        [f, l, d] => (*f, *l, *d),
        _ => (1, 8, 150),
    };
    let (mut all_pairs, mut all_courting, mut all_ended) = (0u32, 0u32, 0u32);
    for seed in first..=last {
        let setup = hf_sim::setup::WorldSetup::new(seed);
        let world = hf_sim::world_state::World::from_setup(&setup);
        let mut s = Session::new(world, hf_sim::chronicle::Chronicle::working()?);
        let start = s.world.meta.tick;
        let mut pair_days: Vec<u64> = Vec::new();
        let (mut courting, mut ended) = (0u32, 0u32);
        for _ in 0..days * TICKS_PER_DAY {
            s.step()?;
            for e in s.world.last_events.iter() {
                match &e.kind {
                    EventKind::Paired { .. } => pair_days.push((e.tick - start) / TICKS_PER_DAY),
                    other => count_courting(other, &mut courting, &mut ended),
                }
            }
        }
        pair_days.sort();
        let med = pair_days.get(pair_days.len() / 2).copied();
        println!(
            "seed {seed}: pairings {} (first day {:?}, median {:?}, last {:?}), courtings {courting}, ended {ended}",
            pair_days.len(),
            pair_days.first(),
            med,
            pair_days.last()
        );
        all_pairs += pair_days.len() as u32;
        all_courting += courting;
        all_ended += ended;
        courting = 0;
        ended = 0;
        let _ = (courting, ended);
    }
    println!("total: pairings {all_pairs}, courtings {all_courting}, ended {all_ended}");
    Ok(())
}
