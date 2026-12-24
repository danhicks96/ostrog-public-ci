//! #1632: a wall of an abandoned camp that falls with the weather is recorded as that, not as a
//! fire. The daily decay in `left_sites` used to push `EventKind::Burned` for it, so the record,
//! the narrator ("The a wall of the old camp, fallen with the weather burned."), the fold of
//! repeated news and the lesson settlers take from a burning all read a ruin's weathering as a
//! fire. A real burning keeps all of that.

use hf_sim::agents::Species;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::mind::beliefs::Topic;
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape};
use hf_sim::World;

const SEED: u64 = 1632;

fn big_valley(seed: u64) -> (World, CommunityId) {
    let mut w = World::generate(seed, GenParams::default());
    w.flatten(2, 2, 120, 120, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(60, 60, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.meta.autoplan = true;
    w.ensure_nav();
    (w, cid)
}

/// A standing house at the old home, and the hard times that move them away from it.
fn ready_to_move(w: &mut World, cid: CommunityId) {
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    let o = home.offset(-10, -8, 0);
    w.build_house(o.x, o.y, 7, 6, 1, Material::WOOD, Material::SOIL);
    let tick = w.meta.tick;
    {
        let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        c.house_sites.push(o);
        c.house_stage.push(3);
        for (k, what) in [
            "Ana died of starvation",
            "strangers took from the store",
            "the rock came down",
            "Bren died of the cold",
        ]
        .iter()
        .enumerate()
        {
            c.hardships.push((
                tick - (4 - k as u64) * TICKS_PER_DAY,
                what.to_string(),
                hf_sim::ids::EventId(k as u32 + 1),
            ));
        }
    }
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.community == Some(cid))
        .map(|a| a.id)
        .collect();
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        for o in &ids {
            if *o != a.id {
                a.relationships.entry(*o).or_default().opinion = 0.6;
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

/// The valley after a community left its old camp standing: the left site's walls, and the
/// world still holding the events of the move itself (drained, so only decay's are counted).
fn ruin(seed: u64) -> (World, Vec<TilePos>) {
    let (mut w, cid) = big_valley(seed);
    ready_to_move(&mut w, cid);
    hf_sim::systems::moving::consider(&mut w, cid);
    assert_eq!(w.left_sites.len(), 1, "they left a camp behind");
    let walls = w.left_sites[0].walls.clone();
    assert!(walls.len() >= 20, "{} walls", walls.len());
    w.events.drain();
    (w, walls)
}

/// Decay day by day until a wall has fallen; the events of the day it did.
fn first_fall(w: &mut World) -> Vec<Event> {
    for _ in 0..3000 {
        w.meta.tick += TICKS_PER_DAY;
        hf_sim::left_sites::decay(w);
        let today = w.events.drain();
        if !today.is_empty() {
            return today;
        }
    }
    panic!("no wall of the old camp fell in eight years");
}

fn fell(events: &[Event]) -> Vec<&Event> {
    events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::FellToWeather { .. }))
        .collect()
}

fn burned(events: &[Event]) -> Vec<&Event> {
    events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Burned { .. }))
        .collect()
}

#[test]
fn a_wall_that_falls_with_the_weather_is_recorded_as_weathering_not_a_fire() {
    let (mut w, walls) = ruin(SEED);
    let today = first_fall(&mut w);
    assert!(
        burned(&today).is_empty(),
        "no fire is recorded for a wall that weathered away: {today:?}"
    );
    let fallen = fell(&today);
    assert!(!fallen.is_empty(), "the fall is recorded as its own kind");
    for e in fallen {
        let EventKind::FellToWeather { at, .. } = &e.kind else {
            unreachable!()
        };
        assert!(walls.contains(at), "it names a wall of the old camp");
        assert_ne!(
            w.grid.get(*at).shape,
            Shape::Wall,
            "and that wall has fallen"
        );
        assert_eq!(e.at, Some(*at));
        assert_eq!(e.kind_name(), "fell_to_weather");
        assert!(e.severity < Severity::Major, "a ruin's weathering is minor");
    }
}

#[test]
fn the_narrator_says_a_wall_fell_not_that_it_burned() {
    let (mut w, _) = ruin(SEED);
    let today = first_fall(&mut w);
    let line = hf_sim::view::narrate::line(&w, fell(&today)[0]);
    assert!(line.contains("fell with the weather"), "{line}");
    assert!(!line.contains("burn"), "{line}");
    assert!(
        line.starts_with("The wall of the old camp"),
        "a clean sentence, no stray article: {line}"
    );
}

#[test]
fn a_real_burning_is_still_told_as_one() {
    let (w, walls) = ruin(SEED);
    let e = Event {
        id: hf_sim::ids::EventId(900_001),
        tick: w.meta.tick,
        at: Some(walls[0]),
        severity: Severity::Major,
        kind: EventKind::Burned {
            at: walls[0],
            what: "house".into(),
        },
    };
    assert_eq!(hf_sim::view::narrate::line(&w, &e), "The house burned.");
    assert_eq!(e.kind_name(), "burned");
}

#[test]
fn a_fallen_wall_is_not_folded_with_a_burning() {
    let (mut w, walls) = ruin(SEED);
    let today = first_fall(&mut w);
    let weathered = hf_sim::view::fold::key(fell(&today)[0]).expect("repeats fold together");
    assert!(
        !weathered.starts_with("burned"),
        "a fall is not keyed as a fire: {weathered}"
    );
    let fire = Event {
        id: hf_sim::ids::EventId(900_002),
        tick: w.meta.tick,
        at: Some(walls[0]),
        severity: Severity::Major,
        kind: EventKind::Burned {
            at: walls[0],
            what: "wall of the old camp".into(),
        },
    };
    assert_ne!(
        hf_sim::view::fold::key(&fire),
        Some(weathered),
        "a burning of the same words is still another piece of news"
    );
}

/// The `nth` adult of the valley, put at `at`, awake or asleep, who knows nothing of fire yet.
fn watcher_at(w: &mut World, nth: usize, at: TilePos, asleep: bool) -> usize {
    let k = (0..w.agents.len())
        .filter(|&i| {
            let a = &w.agents[i];
            a.alive && a.species == Species::Person
        })
        .nth(nth)
        .expect("people in the valley");
    let a = &mut w.agents[k];
    a.beliefs = Default::default();
    a.born = -30 * TICKS_PER_YEAR as i64;
    a.activity = if asleep {
        Activity::Sleeping {
            bed: None,
            until: u64::MAX / 2,
        }
    } else {
        Activity::Idle
    };
    a.pos = at;
    k
}

/// The fire lean, after the tick's events have been flushed and read, of one awake and one
/// sleeping person standing where a wall of the old camp fell (or a house burned) and of one
/// awake person 23 tiles away.
fn fire_lean_after(weathered: bool) -> (f32, f32, f32) {
    let (mut w, _) = ruin(SEED);
    let today = first_fall(&mut w);
    // Where the first wall fell, whatever the fall is recorded as.
    let at = today[0].at.expect("a fall has a place");
    let tick = w.meta.tick;
    if weathered {
        // The very rows the decay pushed, as the pipeline would hand them on.
        for e in &today {
            w.events.push(tick, e.at, e.severity, e.kind.clone());
        }
    } else {
        w.events.push(
            tick,
            Some(at),
            Severity::Major,
            EventKind::Burned {
                at,
                what: "house".into(),
            },
        );
    }
    let awake = watcher_at(&mut w, 0, at, false);
    let asleep = watcher_at(&mut w, 1, at, true);
    let far = watcher_at(&mut w, 2, TilePos::new(at.x + 23, at.y, at.z), false);
    w.last_events = w.events.drain();
    hf_sim::systems::beliefs::observe(&mut w);
    (
        w.agents[awake].beliefs.lean(Topic::Fire),
        w.agents[asleep].beliefs.lean(Topic::Fire),
        w.agents[far].beliefs.lean(Topic::Fire),
    )
}

#[test]
fn watching_a_wall_weather_away_teaches_no_fear_of_fire() {
    let (awake, asleep, far) = fire_lean_after(true);
    assert_eq!(awake, 0.0, "a wall that weathered is no fire: {awake}");
    assert_eq!((asleep, far), (0.0, 0.0), "and nobody else learned it");
}

#[test]
fn watching_a_house_burn_still_teaches_the_awake_to_fear_fire() {
    let (awake, asleep, far) = fire_lean_after(false);
    assert!(
        awake > 0.0,
        "control: the same place, the same watcher, a real burning: {awake}"
    );
    assert_eq!(asleep, 0.0, "control: a sleeper saw nothing: {asleep}");
    assert_eq!(far, 0.0, "control: 23 tiles off saw nothing: {far}");
}
