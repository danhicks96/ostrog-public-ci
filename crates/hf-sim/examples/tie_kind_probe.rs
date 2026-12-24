use hf_sim::mind::memory::TieKind;
use hf_sim::World;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let seed: u64 = a[1].parse().unwrap();
    let days: u64 = a[2].parse().unwrap();
    let mut w = World::opening_world(seed);
    let mut flips = 0u64;
    let mut prev: std::collections::BTreeMap<(u32, u32), u16> = Default::default();
    for day in 0..days {
        for _ in 0..hf_sim::time::TICKS_PER_DAY {
            w.step();
        }
        if day % 10 == 9 || day + 1 == days {
            let mut cnt = [0usize; 8];
            let mut adults = 0;
            for ag in w.agents.iter().filter(|x| x.alive) {
                adults += 1;
                for (o, r) in &ag.relationships {
                    for k in TieKind::ALL {
                        if r.has(k) {
                            cnt[k as usize] += 1;
                        }
                    }
                    let key = (ag.id.0, o.0);
                    if let Some(p) = prev.insert(key, r.kinds) {
                        flips += u64::from(p != r.kinds);
                    }
                }
            }
            println!("day {} living {} friend {} close {} rival {} enemy {} label changes since last report {}", day + 1, adults, cnt[0], cnt[1], cnt[2], cnt[3], flips);
            flips = 0;
        }
    }
}
