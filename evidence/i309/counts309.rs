//! #309. Same setup as justice_census. Match furniture by actor, retaining walks across ticks.
//! Run one seed per process. Optional second argument is the number of days.
use hf_sim::{
    events::{BreakExplanation, EventKind as E},
    mind::Activity,
    setup::WorldSetup,
    time::TICKS_PER_DAY,
    World,
};
use std::collections::BTreeMap;
#[derive(Default)]
struct Row {
    start: u64,
    angry: bool,
    hit: Option<u64>,
    near: bool,
    walking: bool,
}
fn main() {
    if std::env::args().len() == 1 {
        contrast();
        return;
    }
    let seed: u64 = std::env::args().nth(1).unwrap().parse().unwrap();
    let days: u64 = std::env::args()
        .nth(2)
        .map(|s| s.parse().unwrap())
        .unwrap_or(100);
    let mut w = World::from_setup(&WorldSetup::new(seed));
    let mut rows: Vec<Row> = vec![];
    let mut latest = BTreeMap::new();
    let (mut total, mut accused, mut judged) = (0, 0, 0);
    for t in 1..=days * TICKS_PER_DAY {
        w.step();
        for e in &w.last_events {
            match &e.kind {
                E::Broke {
                    agent,
                    kind,
                    explanation,
                } if kind == "a tantrum" => {
                    let angry = matches!(
                        explanation, Some(BreakExplanation::Known { about: Some(_), cause }) if cause == "angry"
                    );
                    let p = e.at.unwrap();
                    let near = w.structures.iter().any(|s| {
                        s.pos.z == p.z
                            && s.pos.dist(p) <= 6
                            && s.progress >= 1.
                            && s.kind.breakable_in_anger()
                    });
                    let walking = w.agents.iter().any(|a| a.id == *agent && matches!(
                         &a.activity, Activity::Going { then, .. } if matches!(**then, Activity::Smashing { .. })
                     ));
                    latest.insert(*agent, rows.len());
                    rows.push(Row {
                        start: e.tick,
                        angry,
                        hit: None,
                        near,
                        walking,
                    });
                }
                E::FurnitureBroken { agent, .. } => {
                    total += 1;
                    let r = &mut rows[latest[agent]];
                    assert!(r.hit.replace(e.tick - r.start).is_none());
                }
                E::Accused { .. } => accused += 1,
                E::Judged { .. } => judged += 1,
                _ => {}
            }
        }
        if t % (20 * TICKS_PER_DAY) == 0 {
            eprintln!(
                "seed {seed} day {} tantrums {} smashed {total}",
                t / TICKS_PER_DAY,
                rows.len()
            );
        }
    }
    assert_eq!(total, rows.iter().filter(|r| r.hit.is_some()).count());
    for (group, cond) in [
        ("all", None),
        ("anger_at_someone", Some(true)),
        ("other", Some(false)),
    ] {
        let these: Vec<_> = rows
            .iter()
            .filter(|r| cond.is_none_or(|a| a == r.angry))
            .collect();
        let misses: Vec<_> = these.iter().filter(|r| r.hit.is_none()).collect();
        println!(
            "seed={seed} group={group} total={} hit_now={} hit_later={} misses={} misses_no_local_piece_end_of_tick={} walking={} longest_delay={}",
            these.len(),
            these.iter().filter(|r|r.hit==Some(0)).count(),
            these.iter().filter(|r|r.hit.is_some_and(|d|d>0)).count(),
            misses.len(),
            misses.iter().filter(|r|!r.near).count(),
            these.iter().filter(|r|r.walking).count(),
            these.iter().filter_map(|r|r.hit).max().unwrap_or(0)
        );
    }
    let unfinished = w.agents.iter().filter(|a| matches!(
        &a.activity, Activity::Going { then, .. } if matches!(**then, Activity::Smashing { .. })
    ) || matches!(a.activity, Activity::Smashing { .. })).count();
    println!("seed={seed} days={days} furniture={total} pending_walk={unfinished} all_accusations={accused} all_judgements={judged}");
}

// Replay the first natural seed-1 tantrum. Only the stool position or progress changes.
fn contrast() {
    use hf_sim::{structures::StructureKind, world::Material};
    let mut first = World::from_setup(&WorldSetup::new(1));
    let mut n = 0;
    let (actor, at, tick, why) = loop {
        n += 1;
        assert!(n <= TICKS_PER_DAY);
        first.step();
        if let Some(v) = first.last_events.iter().find_map(|e| match &e.kind {
            E::Broke {
                agent,
                kind,
                explanation,
            } if kind == "a tantrum" => Some((*agent, e.at.unwrap(), e.tick, explanation.clone())),
            _ => None,
        }) {
            break v;
        }
    };
    println!("day 1 step={n} tick={tick} location={at:?} cause={why:?}");
    let mut before = World::from_setup(&WorldSetup::new(1));
    before.run(n - 1);
    let clear = |q| before.grid.walkable(q) && !before.structures.iter().any(|s| s.pos == q);
    let (x, y) = [(1, 0), (-1, 0), (0, 1), (0, -1)]
        .into_iter()
        .find(|(x, y)| clear(at.offset(x * 6, y * 6, 0)) && clear(at.offset(x * 7, y * 7, 0)))
        .unwrap();
    for (away, finished) in [(0, true), (6, true), (7, true), (6, false)] {
        let mut w = before.clone();
        let q = at.offset(x * away, y * away, 0);
        if away > 0 {
            w.place_structure(StructureKind::Stool, q, Material::WOOD, false);
            if !finished {
                w.structures.last_mut().unwrap().progress = 0.99;
            }
        }
        w.step();
        assert!(w.last_events.iter().any(|e| e.at == Some(at)
            && e.tick == tick
            && matches!(
                &e.kind, E::Broke { agent, kind, explanation }
                    if *agent == actor && kind == "a tantrum" && *explanation == why
            )));
        let broken = w
            .last_events
            .iter()
            .filter_map(|e| match &e.kind {
                E::FurnitureBroken { agent, .. } if *agent == actor => e.at,
                _ => None,
            })
            .collect::<Vec<_>>();
        println!("away={away} finished={finished} broken={broken:?}");
        let expected = if away == 6 && finished {
            vec![q]
        } else {
            vec![]
        };
        assert_eq!(broken, expected);
    }
}
