//! OST-1527. Stage only the breakdown. Use the normal event flush and observer.
use hf_sim::{
    agents::Species,
    body::{Part, PartState},
    events::{EventKind, Severity},
    ids::{AgentId, TilePos},
    mind::{Activity, MemKind, SoundKind, Subject, ThoughtKind},
    systems::{flush, perceive, strain},
    time::TICKS_PER_HOUR,
    world::{gen::GenParams, Material, Tile},
    World,
};

const AT: TilePos = TilePos::new(30, 30, 2);

fn scene() -> (World, AgentId) {
    let mut w = World::generate(1527, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.tick = 12 * TICKS_PER_HOUR;
    // A clear day, on purpose: these tests are about the wall and the eight-tile
    // break limit, not the weather (#1741 made the sky part of the sight range,
    // and the unforced seed sky leaves the 6- and 8-tile witnesses short).
    let clear_day = hf_sim::systems::weather::Weather {
        sky: hf_sim::systems::weather::Sky::Clear,
        daylight: 1.0,
        ..Default::default()
    };
    w.force_weather = Some(clear_day);
    w.weather = clear_day;
    w.rebuild_caches();
    let actor = w.spawn_agent(Species::Person, AT);
    (w, actor)
}

fn observe(w: &mut World, actor: AgentId, observer: AgentId, thought: bool, saw: bool) {
    let tick = w.tick();
    let before = w
        .agents
        .iter()
        .find(|a| a.id == observer)
        .unwrap()
        .opinion_of(actor);
    let event = w.events.push(
        tick,
        Some(AT),
        Severity::Major,
        EventKind::Broke {
            agent: actor,
            kind: "a daze".into(),
            explanation: None,
        },
    );
    flush::step(w);
    perceive::hear(w);
    strain::observe(w);
    let a = w.agents.iter().find(|a| a.id == observer).unwrap();
    let thoughts = a
        .thoughts
        .list
        .iter()
        .filter(|t| t.kind == ThoughtKind::SawBreak && t.source == Some(event))
        .count();
    let memories = a
        .memories
        .short
        .iter()
        .filter(|m| {
            m.kind == MemKind::Company
                && m.subject == Subject::Person(actor)
                && m.event == Some(event)
        })
        .count();
    assert_eq!(
        (thoughts, memories, a.opinion_of(actor) < before),
        (usize::from(thought), usize::from(saw), saw)
    );
    assert_eq!(a.opinion_of(actor), if saw { before - 0.1 } else { before });
}

#[test]
fn a_wall_blocks_the_thought_memory_and_opinion_together() {
    let (mut w, actor) = scene();
    let other = w.spawn_agent(Species::Person, AT.offset(6, 0, 0));
    let between = AT.offset(3, 0, 0);
    w.grid.set(between, Tile::solid(Material::SOIL));
    observe(&mut w, actor, other, false, false);
    w.grid.set(between, Tile::AIR);
    w.meta.tick += 1;
    observe(&mut w, actor, other, true, true);
}

#[test]
fn a_break_has_an_eight_tile_limit_and_a_recent_break_only_spares_the_thought() {
    let (mut w, actor) = scene();
    let other = w.spawn_agent(Species::Person, AT.offset(9, 0, 0));
    observe(&mut w, actor, other, false, false);
    let i = w.agents.iter().position(|a| a.id == other).unwrap();
    w.agents[i].pos = AT.offset(1, 0, 1);
    observe(&mut w, actor, other, false, false);
    w.agents[i].pos = AT.offset(8, 0, 0);
    w.agents[i].last_break = w.tick() - 1;
    observe(&mut w, actor, other, false, true);
    w.agents[i].last_break = 0;
    observe(&mut w, actor, other, true, true);
    observe(&mut w, actor, actor, false, false);
}

#[test]
fn waking_to_a_scream_does_not_make_an_eyewitness_of_a_sleeper() {
    let (mut w, actor) = scene();
    let other = w.spawn_agent(Species::Person, AT.offset(1, 0, 0));
    let i = w.agents.iter().position(|a| a.id == other).unwrap();
    w.agents[i].activity = Activity::Sleeping {
        bed: None,
        until: w.tick() + TICKS_PER_HOUR,
    };
    observe(&mut w, actor, other, false, false);
    w.sounds.push(perceive::Sound {
        at: AT,
        loudness: SoundKind::Scream.loudness(),
        kind: SoundKind::Scream,
        source: None,
        event: None,
    });
    observe(&mut w, actor, other, false, false);
    assert!(!w.agents[i].activity.is_asleep());
    w.meta.tick += 1;
    observe(&mut w, actor, other, true, true);
}

#[test]
fn the_witness_needs_working_sight_even_at_the_same_tile() {
    let (mut w, actor) = scene();
    let other = w.spawn_agent(Species::Person, AT);
    let a = w.agents.iter_mut().find(|a| a.id == other).unwrap();
    for eye in [Part::EYE_L, Part::EYE_R] {
        a.body.parts.insert(eye, PartState::Lost);
    }
    observe(&mut w, actor, other, false, false);
}
