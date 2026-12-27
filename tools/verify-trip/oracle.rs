// Independent normal form: impossible to put the person in two places.
// Project phase and custody into the same slots as the model at output only.
use std::collections::{BTreeSet, VecDeque};
#[derive(Copy, Clone, Eq, Ord, PartialEq, PartialOrd, Debug)]
struct State {
    tool: bool,
    mode: u8,
    phase: u8,
}
impl State {
    fn describe(self) -> String {
        let handle = ["L", "S", "R"][self.mode as usize];
        let (local, away) = if self.phase == 1 { (0, 7) } else { (7, 0) };
        let (held, carried, ground) = match (self.tool, self.phase) {
            (true, _) => (41, 0, 0),
            (false, 0) => (0, 41, 0),
            _ => (0, 0, 41),
        };
        format!(
            "{handle}:{}:{local}:{away}:{held}:{carried}:{ground}:{}",
            self.phase,
            (self.phase == 2) as u8
        )
    }
    fn step(self, a: usize) -> Option<(Self, usize)> {
        let mut n = self;
        // 0 ok, 1 refused, 2 replay, 3 invalid
        let r = match (self.mode, self.phase, a) {
            (1, _, 5) => {
                n.mode = 2;
                0
            }
            (1, _, _) | (_, _, 5) => return None,
            (_, _, 4) => {
                n.mode = 1;
                0
            }
            (_, 0, 0) => {
                n.mode = 0;
                n.phase = 1;
                0
            }
            (_, 1, 1) => 1,
            (_, 1, 2 | 3) => {
                n.mode = 0;
                n.phase = a as u8;
                0
            }
            (_, _, 0) | (_, 2, 2) | (_, 3, 3) => 2,
            _ => 3,
        };
        if r != 0 {
            assert_eq!(self, n)
        }
        Some((n, r))
    }
}
fn main() {
    let mut q = VecDeque::new();
    for tool in [true, false] {
        q.push_back((
            State {
                tool,
                mode: 0,
                phase: 0,
            },
            0,
        ));
    }
    let mut seen = BTreeSet::new();
    let mut depth = 0;
    let mut counts = [0; 4];
    let mut edges = 0;
    while let Some((s, d)) = q.pop_front() {
        if !seen.insert(s) {
            continue;
        }
        depth = depth.max(d);
        for (a, name) in ["out", "closed", "in", "abort", "save", "resume"]
            .iter()
            .enumerate()
        {
            if let Some((n, r)) = s.step(a) {
                q.push_back((n, d + 1));
                edges += 1;
                counts[r] += 1;
                println!(
                    "EDGE {} {} {} {}",
                    s.describe(),
                    name,
                    ["ok", "denied", "replay", "invalid"][r],
                    n.describe()
                );
            }
        }
    }
    println!("GRAPH {} {}", seen.len(), edges);
    eprintln!("depth={depth} result counts={counts:?}");
    assert_eq!(counts, [36, 4, 20, 28]);
    assert_eq!((seen.len(), edges, depth), (24, 88, 4));
}
