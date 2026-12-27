//! Carcasses and pack feeding are accounted for where they happen (#1691, #1692, #1694).
use hf_sim::{
    agents::Species,
    events::{Event, EventKind, Severity},
    ids::TilePos,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    world::gen::GenParams,
    World,
};

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

fn bare() -> World {
    let mut w = World::generate(1692, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.clear();
    w.creatures.carrion.clear();
    w.meta.tick = 40 * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
    w.rebuild_caches();
    w.ensure_nav();
    w
}

fn event(w: &World, kind: EventKind) -> Event {
    Event {
        id: hf_sim::ids::EventId(1),
        tick: w.meta.tick,
        at: Some(at(20, 20)),
        severity: Severity::Notable,
        kind,
    }
}

#[test]
fn a_harvested_kill_leaves_scraps_not_a_whole_carcass() {
    let mut w = bare();
    let who = w.spawn_agent(Species::Person, at(21, 20));
    w.last_events = vec![event(
        &w,
        EventKind::Hunted {
            agent: who,
            prey: "deer".into(),
        },
    )];
    hf_sim::creatures::step(&mut w);
    let tick = w.meta.tick;
    assert_eq!(
        w.creatures.carrion.len(),
        1,
        "the hunt is still recorded as remains"
    );
    assert!(
        w.creatures.carrion[0].1 <= tick + 6 * TICKS_PER_HOUR,
        "scraps last hours, not a day"
    );
    let deer = w.spawn_agent(Species::Deer, at(30, 30));
    w.last_events = vec![event(
        &w,
        EventKind::Died {
            agent: deer,
            cause: "starved".into(),
        },
    )];
    w.creatures.carrion.clear();
    hf_sim::creatures::step(&mut w);
    assert_eq!(
        w.creatures.carrion[0].1,
        tick + TICKS_PER_DAY,
        "a death leaves a whole one"
    );
}

#[test]
fn an_old_age_death_leaves_remains() {
    let mut w = bare();
    let deer = w.spawn_agent(Species::Deer, at(20, 20));
    let i = w.agents.iter().position(|a| a.id == deer).unwrap();
    w.agents[i].born = -(60 * TICKS_PER_YEAR as i64);
    let mut died = false;
    for d in 0..200u64 {
        w.meta.tick = (40 + d) * TICKS_PER_DAY + 4 * TICKS_PER_HOUR;
        w.agents[i].fed = w.meta.tick;
        hf_sim::systems::animals::step(&mut w);
        if !w.agents[i].alive {
            died = true;
            break;
        }
    }
    assert!(died, "it died of old age");
    assert_eq!(w.agents[i].death.as_deref(), Some("old age"));
    let pos = w.agents[i].pos;
    assert_eq!(
        w.creatures.carrion.iter().filter(|c| c.0 == pos).count(),
        1,
        "one set of remains, with no feed event"
    );
}

#[test]
fn only_the_wolves_at_a_kill_are_fed() {
    let mut w = bare();
    let deer = w.spawn_agent(Species::Deer, at(20, 20));
    let near: Vec<_> = [(21, 20), (19, 20), (20, 21)]
        .iter()
        .map(|&(x, y)| w.spawn_agent(Species::Wolf, at(x, y)))
        .collect();
    let far = w.spawn_agent(Species::Wolf, at(55, 55));
    let d = w.agents.iter().position(|a| a.id == deer).unwrap();
    for t in 0..400u64 {
        w.meta.tick = 40 * TICKS_PER_DAY + 4 * TICKS_PER_HOUR + t;
        w.agents[d].fed = w.meta.tick;
        hf_sim::systems::animals::step(&mut w);
        if !w.agents[d].alive {
            break;
        }
    }
    assert_eq!(w.agents[d].death.as_deref(), Some("brought down by wolves"));
    let fed = |id| w.agents.iter().find(|a| a.id == id).unwrap().fed;
    assert!(
        near.iter().any(|&id| fed(id) > 0),
        "the pack at the kill ate"
    );
    assert_eq!(fed(far), 0, "a wolf 60 tiles off ate nothing");
}
