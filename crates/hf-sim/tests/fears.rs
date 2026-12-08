//! OST-350 (#104): fear of the ice, formed from what was seen or lived through. A fisher goes
//! through a frozen pond by the real path (`fish::caught` with a roll that hits) and the world
//! steps once, so the fall is flushed and read by the fears stage of the pipeline.

use hf_sim::agents::Species;
use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::mind::fears::FearOf;
use hf_sim::mind::perception::line_of_sight;
use hf_sim::mind::{Activity, Dispositions};
use hf_sim::World;

struct Pond {
    w: World,
    spot: TilePos,
    faller: usize,
    others: Vec<usize>,
}

fn kin(w: &World, a: usize, b: usize) -> bool {
    let (x, y) = (&w.agents[a], &w.agents[b]);
    x.partner == Some(y.id)
        || y.partner == Some(x.id)
        || x.mother == Some(y.id)
        || x.father == Some(y.id)
        || y.mother == Some(x.id)
        || y.father == Some(x.id)
        || (x.mother.is_some() && x.mother == y.mother)
        || (x.father.is_some() && x.father == y.father)
}

/// A valley with a pond near its people frozen over, a grown fisher on its bank, and `n` grown
/// neighbours, none of them kin to the fisher or caring for them, standing in plain sight of the
/// ice within six tiles of it. Every one of them has middling caution and cheer, so the strength
/// of a fear is the issue's base number times 1.1.
fn frozen_pond(n: usize) -> Pond {
    for seed in 0..20u64 {
        let mut w = World::opening_world(seed);
        let home = w.communities[0].home;
        let Some(spot) = hf_sim::fish::spot(&w, home) else {
            continue;
        };
        w.weather.temperature_c = -8.0;
        if w.temp_at(spot) >= -2.0 {
            continue;
        }
        let tick = w.meta.tick;
        let people: Vec<usize> = (0..w.agents.len())
            .filter(|&k| {
                let a = &w.agents[k];
                a.alive
                    && a.species == Species::Person
                    && a.community.is_some()
                    && !a.is_child(tick)
            })
            .collect();
        let Some(&faller) = people.first() else {
            continue;
        };
        let dry = |p: TilePos| w.grid.walkable(p) && !w.grid.get(p).is_water();
        let Some(bank) = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .map(|(a, b)| spot.offset(*a, *b, 0))
            .find(|p| dry(*p))
        else {
            continue;
        };
        let mut sights = Vec::new();
        for dy in -6..=6 {
            for dx in -6..=6 {
                let p = spot.offset(dx, dy, 0);
                if p != bank && dry(p) && line_of_sight(&w.grid, p, spot) {
                    sights.push(p);
                }
            }
        }
        let others: Vec<usize> = people[1..]
            .iter()
            .copied()
            .filter(|&k| !kin(&w, faller, k))
            .take(n)
            .collect();
        if others.len() < n || sights.len() < n {
            continue;
        }
        let fid = w.agents[faller].id;
        for (k, p) in std::iter::once((faller, bank)).chain(others.iter().copied().zip(sights)) {
            let a = &mut w.agents[k];
            a.pos = p;
            a.from = p;
            a.path.clear();
            a.activity = Activity::Loitering { ticks_left: 10_000 };
            a.dispositions = Some(Dispositions::default());
            a.relationships.remove(&fid);
        }
        return Pond {
            w,
            spot,
            faller,
            others,
        };
    }
    panic!("no frozen pond with a bank and neighbours in sight in twenty seeds");
}

/// Asleep for days yet (no `u64::MAX`: the waking check adds hours to `until`).
fn sleep(w: &mut World, k: usize) {
    let until = w.meta.tick + 10 * hf_sim::time::TICKS_PER_DAY;
    w.agents[k].activity = Activity::Sleeping { bed: None, until };
}

/// Morning after morning on the ice (a new tick, a new roll) until it gives way under the
/// fisher; then one step of the world. The id of the fall's row.
fn through_the_ice(p: &mut Pond) -> EventId {
    let i = p.faller;
    let mut mornings = 0;
    while p.w.agents[i].alive {
        mornings += 1;
        assert!(mornings < 5_000, "the ice never gave way");
        p.w.meta.tick += 1;
        hf_sim::fish::caught(&mut p.w, i, p.spot);
    }
    p.w.step();
    let who = p.w.agents[i].id;
    p.w.last_events
        .iter()
        .find(|e| matches!(e.kind, EventKind::WentThroughIce { agent, .. } if agent == who))
        .map(|e| e.id)
        .expect("the fall was flushed this step")
}

fn came_to_fear(w: &World, who: AgentId) -> usize {
    w.events
        .pending
        .iter()
        .filter(|e| {
            e.severity == Severity::Minor
                && matches!(e.kind, EventKind::CameToFear { agent, of: FearOf::Ice } if agent == who)
        })
        .count()
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn seeing_a_neighbour_drown_through_the_ice_leaves_a_fear_of_ice() {
    let mut p = frozen_pond(1);
    let seer = p.others[0];
    let fell = through_the_ice(&mut p);
    let w = &p.w;
    let a = &w.agents[seer];
    let fear = a.fears.get(FearOf::Ice).unwrap_or_else(|| {
        panic!(
            "{} saw the ice take a neighbour from {} tiles and fears nothing: {:?}",
            a.name,
            a.pos.dist(p.spot),
            a.fears
        )
    });
    // A drowning seen: 0.5, times (0.6 + caution 0.5).
    assert!(close(fear.strength, 0.55), "strength {}", fear.strength);
    assert_eq!(fear.cause, fell, "the fear points at the fall's row");
    assert_eq!(fear.faced, 0);
    assert_eq!(came_to_fear(w, a.id), 1, "said once, as a minor line");
    let line = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::CameToFear { agent, .. } if agent == a.id))
        .unwrap();
    assert_eq!(line.kind_name(), "came_to_fear");
    assert!(hf_sim::view::history::RecordGroup::Troubles.keeps(line.kind_name()));
    assert_eq!(
        hf_sim::view::narrate::line(w, line),
        format!("{} has come to fear the ice.", a.name)
    );
    let dead = &w.agents[p.faller];
    assert!(!dead.alive);
    assert!(dead.fears.is_empty(), "the drowned fear nothing now");
}

/// The sleeper lies within sight of the ice, so it is sleep that keeps them from seeing it, not
/// a wall; a neighbour awake beside them comes to fear it.
#[test]
fn a_sleeper_in_the_house_does_not_see_it() {
    let mut p = frozen_pond(2);
    let (awake, asleep) = (p.others[0], p.others[1]);
    sleep(&mut p.w, asleep);
    through_the_ice(&mut p);
    let w = &p.w;
    assert!(w.agents[asleep].activity.is_asleep(), "still asleep");
    assert!(
        w.agents[asleep].fears.is_empty(),
        "the sleeper saw nothing: {:?}",
        w.agents[asleep].fears
    );
    assert_eq!(came_to_fear(w, w.agents[asleep].id), 0);
    assert!(
        w.agents[awake].fears.strength(FearOf::Ice) > 0.0,
        "the one awake beside them saw it"
    );
}

/// A fall lived through (none can be yet; OST-349 adds them, so the row is pushed by hand):
/// the one who climbed out fears the ice most, a friend who saw it more than a stranger who did.
#[test]
fn one_who_climbs_out_of_the_ice_fears_it_more_than_those_who_saw() {
    let mut p = frozen_pond(2);
    let (friend, stranger) = (p.others[0], p.others[1]);
    let fid = p.w.agents[p.faller].id;
    p.w.agents[friend]
        .relationships
        .entry(fid)
        .or_default()
        .opinion = 0.8;
    let tick = p.w.meta.tick;
    let fell = p.w.events.push(
        tick,
        Some(p.spot),
        Severity::Notable,
        EventKind::WentThroughIce {
            agent: fid,
            at: p.spot,
            survived: true,
        },
    );
    p.w.step();
    let w = &p.w;
    let ice = |k: usize| w.agents[k].fears.strength(FearOf::Ice);
    // Climbed out: 0.7; a friend who saw: 0.3 + 0.2; a stranger who saw: 0.3. Each times 1.1.
    assert!(close(ice(p.faller), 0.77), "faller {}", ice(p.faller));
    assert!(close(ice(friend), 0.55), "friend {}", ice(friend));
    assert!(close(ice(stranger), 0.33), "stranger {}", ice(stranger));
    assert_eq!(
        w.agents[p.faller].fears.get(FearOf::Ice).map(|f| f.cause),
        Some(fell)
    );
}
