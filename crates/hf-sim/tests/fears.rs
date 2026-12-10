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
/// a wall; a neighbour awake beside them comes to fear it. The drowning one's scream may wake
/// the sleeper (OST-463), but only once the fall is over: they wake to it, they did not see it.
#[test]
fn a_sleeper_in_the_house_does_not_see_it() {
    let mut p = frozen_pond(2);
    let (awake, asleep) = (p.others[0], p.others[1]);
    sleep(&mut p.w, asleep);
    through_the_ice(&mut p);
    let w = &p.w;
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

/// OST-352 (#123): grown people of the opening, settled down with middling dispositions,
/// loitering side by side, for the passing of fears.
fn settled(n: usize) -> (World, Vec<usize>) {
    let mut w = World::opening_world(3);
    let tick = w.meta.tick;
    let people: Vec<usize> = (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive && a.species == Species::Person && !a.is_child(tick)
        })
        .take(n)
        .collect();
    assert_eq!(people.len(), n, "the opening has {n} grown people");
    let at = w.agents[people[0]].pos;
    for &k in &people {
        let a = &mut w.agents[k];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Loitering { ticks_left: 10_000 };
        a.dispositions = Some(Dispositions::default());
        a.relationships.clear();
        a.repute.clear();
    }
    (w, people)
}

#[test]
fn a_trusted_teller_passes_a_fear_and_a_stranger_does_not() {
    let (mut w, p) = settled(4);
    let (teller, friend, stranger, feuding) = (p[0], p[1], p[2], p[3]);
    let tick = w.meta.tick;
    let fell = EventId(9_352);
    let ids: Vec<AgentId> = p.iter().map(|&k| w.agents[k].id).collect();
    let tid = ids[0];
    // The teller fears the ice as one who saw a drowning, and is warm: willing to tell anyone,
    // even across a feud.
    w.agents[teller].fears.form(FearOf::Ice, 0.55, tick, fell);
    w.agents[teller].dispositions.as_mut().unwrap().warmth = 0.8;
    // The friend thinks well of the teller and knows them; so does the one at feud with them.
    for k in [friend, feuding] {
        let r = w.agents[k].relationships.entry(tid).or_default();
        r.opinion = 0.6;
        r.familiarity = 0.6;
    }
    // The stranger has never met the teller, and is as communal as anyone can be.
    w.agents[stranger]
        .dispositions
        .as_mut()
        .unwrap()
        .independence = 0.0;
    w.feuds.push(hf_sim::feuds::Feud {
        heads: [tid, ids[3]],
        sides: [vec![tid], vec![ids[3]]],
        began: tick,
        last: tick,
        amends: [false, false],
    });
    let trust = hf_sim::mind::telling::trust(&w.agents[friend], tid);
    for &b in &ids[1..] {
        w.events.push(
            tick,
            Some(w.agents[teller].pos),
            Severity::Minor,
            EventKind::Talked {
                a: tid,
                b,
                warmth: 0.5,
            },
        );
    }
    w.step();
    let fear = w.agents[friend]
        .fears
        .get(FearOf::Ice)
        .copied()
        .unwrap_or_else(|| panic!("the friend was told and fears nothing (trust {trust})"));
    // Told: the teller's 0.55 x 0.45 x trust (about 0.94), well under the teller's own.
    assert!(
        close(fear.strength, 0.55 * 0.45 * trust.min(1.0)),
        "strength {} at trust {trust}",
        fear.strength
    );
    assert!(fear.strength < w.agents[teller].fears.strength(FearOf::Ice));
    assert_eq!(fear.from, Some(tid), "the fear names its teller");
    assert_eq!(fear.cause, fell, "and points at the harm the teller feared");
    assert_eq!(fear.faced, 0);
    assert_eq!(came_to_fear(&w, ids[1]), 1, "said once, as a minor line");
    assert!(
        w.agents[stranger].fears.is_empty(),
        "a stranger's dread is not taken up: {:?}",
        w.agents[stranger].fears
    );
    assert!(
        w.agents[feuding].fears.is_empty(),
        "nor one told across a feud: {:?}",
        w.agents[feuding].fears
    );
    // A fear that was told is too weak to be told on: the friend passes nothing to another.
    let r = w.agents[stranger].relationships.entry(ids[1]).or_default();
    r.opinion = 0.9;
    r.familiarity = 0.9;
    let now = w.meta.tick;
    w.events.push(
        now,
        None,
        Severity::Minor,
        EventKind::Talked {
            a: ids[1],
            b: ids[2],
            warmth: 0.5,
        },
    );
    w.step();
    assert!(w.agents[stranger].fears.is_empty(), "told on a second time");
}

#[test]
fn a_child_takes_up_a_parents_fear_of_the_ice() {
    use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_YEAR};
    let (mut w, p) = settled(3);
    let (parent, child, other) = (p[0], p[1], p[2]);
    let tick = w.meta.tick;
    let fell = EventId(9_353);
    let pid = w.agents[parent].id;
    w.agents[parent].fears.form(FearOf::Ice, 0.55, tick, fell);
    // Two eight-year-olds beside the parent: their child, and a neighbour's.
    for k in [child, other] {
        w.agents[k].born = tick as i64 - (8 * TICKS_PER_YEAR) as i64;
        w.agents[k].mother = None;
        w.agents[k].father = None;
    }
    w.agents[child].mother = Some(pid);
    let cid = w.agents[child].id;
    let at = w.agents[parent].pos;
    let mut by_day = Vec::new();
    for day in 1..=10u64 {
        w.meta.tick = (tick / TICKS_PER_DAY + day) * TICKS_PER_DAY + hf_sim::fears::CHILD_AT - 1;
        for &k in &p {
            let a = &mut w.agents[k];
            a.pos = at;
            a.from = at;
            a.path.clear();
            a.activity = Activity::Loitering { ticks_left: 10_000 };
        }
        w.step();
        assert!(w.agents[child].is_child(w.meta.tick));
        by_day.push(w.agents[child].fears.strength(FearOf::Ice));
    }
    // An evening at a time: 0.05 more each, up to 0.6 x the parent's 0.55.
    assert!(close(by_day[0], 0.05), "after one evening {}", by_day[0]);
    assert!(close(by_day[2], 0.15), "after three {}", by_day[2]);
    assert!(close(by_day[9], 0.55 * 0.6), "after ten {}", by_day[9]);
    assert!(by_day.windows(2).all(|d| d[1] >= d[0]));
    let fear = *w.agents[child].fears.get(FearOf::Ice).unwrap();
    assert!(fear.strength < w.agents[parent].fears.strength(FearOf::Ice));
    assert_eq!(fear.from, Some(pid), "taken from the parent");
    assert_eq!(fear.cause, fell);
    assert!(
        w.agents[other].fears.is_empty(),
        "a neighbour's child takes up nothing: {:?}",
        w.agents[other].fears
    );
    // Apart, it grows no more.
    w.agents[parent]
        .fears
        .form(FearOf::Ice, 1.0, w.meta.tick, fell);
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + hf_sim::fears::CHILD_AT - 1;
    w.agents[child].pos = at.offset(hf_sim::fears::CHILD_NEAR + 4, 0, 0);
    w.step();
    assert!(close(
        w.agents[child].fears.strength(FearOf::Ice),
        0.55 * 0.6
    ));
    let _ = cid;
}
