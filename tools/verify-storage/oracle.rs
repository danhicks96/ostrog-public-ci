// Enumerate normal forms, independently of the two model implementations.
fn main() {
    for (take, refused) in [(3, false), (5, false), (6, false), (5, true)] {
        let view = |phase: u8, restored: bool| {
            let (source, hand, ground, site) = match phase {
                0 => (6, 0, 0, 0),
                1 => (6 - take, take, 0, 0),
                _ if refused => (1, 0, 5, 0),
                _ if take == 3 => (3, 0, 0, 3),
                _ => (6 - take, 0, take - 4, 4),
            };
            let selected = if phase == 0 || take == 6 { 1 } else { 2 };
            let hauled = u8::from(site > 0);
            format!("{take}:{refused}:{phase}:{restored}:{source}:{hand}:{ground}:{site}:{site}:{hauled}:{selected}:1")
        };
        for p in 0..3 {
            for r in [false, true] {
                let from = view(p, r);
                println!("LOT {from} pick {}", view(p.max(1), r));
                println!("LOT {from} drop {}", view(if p == 1 { 2 } else { p }, r));
                println!("LOT {from} reload {}", view(p, true));
            }
        }
    }
    println!("GRAPH lot 24 72");

    // 0 cold, 1 idle after failure, 2 prepared, 3 staged, 4 rotated, 5 installed, 6 cleaned.
    let view = |i: usize, read: bool| {
        let [phase, primary, old, tmp, journal, copies] = [
            [0, 1, 0, 0, 0, 0],
            [0, 1, 0, 0, 1, 0],
            [1, 1, 0, 0, 1, 0],
            [2, 1, 0, 2, 1, 1],
            [3, 0, 1, 2, 1, 1],
            [4, 2, 1, 0, 1, 1],
            [5, 2, 0, 0, 1, 1],
        ][i];
        let loaded = match (read, i >= 5) {
            (false, _) => "0:0",
            (true, false) => "1:0",
            (true, true) => "2:1",
        };
        format!("{phase}:{primary}:{old}:{tmp}:{journal}:{copies}:{loaded}")
    };
    for (i, next) in [
        &[("prepare", 2)][..],
        &[("prepare", 2)],
        &[("prepare", 2), ("fail", 1), ("stage", 3)],
        &[("rotate", 4)],
        &[("publish", 5)],
        &[("clean", 6)],
        &[],
    ]
    .iter()
    .enumerate()
    {
        for read in [false, true] {
            let from = view(i, read);
            println!("SAVE {from} read {}", view(i, true));
            for &(action, j) in *next {
                println!("SAVE {from} {action} {}", view(j, false));
            }
        }
    }
    println!("GRAPH save 14 30");
}
