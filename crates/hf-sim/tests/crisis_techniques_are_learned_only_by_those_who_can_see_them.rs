//! The crisis techniques (beating out flames, carrying water to a fire, laying a poultice) are
//! picked up by watching (`systems/learn.rs` `observe`). It gave them to every awake person on
//! the same level within eight tiles of the act and never asked whether that person could see
//! it (#2022): someone sealed in stone learned them as readily as one standing in the open, the
//! way a craft watched at the bench, an ice-fall lesson and (since #2006) a quarrel already ask
//! for sight. And the learning left no record: the `from` of what they came to know stayed empty
//! and no `LearnedByWatching` event named the doer, so neither person's page held it.
//!
//! Each case stages four founders on a flat meadow with their techniques and memories cleared,
//! so nothing is known from the start, puts the doer at (30, 30) and feeds sixty of the act
//! through `observe` at once: a witness who may learn it does so as good as for certain, and one
//! who may not never does.

use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::techniques::{Learned, Technique};
use hf_sim::mind::Activity;
use hf_sim::systems::learn;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const ALL: [Technique; 3] = [
    Technique::BeatFlames,
    Technique::CarryWater,
    Technique::Poultice,
];

fn wall() -> Tile {
    Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    }
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// Stone two tiles thick round `at`, on its level, so that nothing can be seen out of it.
fn seal(w: &mut World, at: TilePos) {
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            if dx.abs().max(dy.abs()) >= 2 {
                w.grid.set(at.offset(dx, dy, 0), wall());
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

/// Four founders on a flat meadow, nothing known and nothing remembered, all idle. The doer is
/// at (30, 30) and the second person `reach` tiles east of them; the other two are far off.
fn world(reach: i32) -> (World, Vec<AgentId>) {
    let mut w = World::generate(2022, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    for (k, id) in ids.iter().enumerate() {
        let i = idx(&w, *id);
        let x = match k {
            0 => 30,
            1 => 30 + reach,
            _ => 50 + k as i32,
        };
        w.agents[i].pos = w.grid.surface(x, 30);
        w.agents[i].activity = Activity::Idle;
        w.agents[i].techniques.list.clear();
        w.agents[i].memories.short.clear();
    }
    w.ensure_nav();
    w.events.pending.clear();
    (w, ids)
}

/// Sixty of the act, as `act` builds it, put through the learning observer.
fn watched(w: &mut World, doer: AgentId, patient: AgentId, act: Technique) {
    let at = w.agents[idx(w, doer)].pos;
    let tick = w.meta.tick;
    let mut events: Vec<Event> = Vec::new();
    for _ in 0..60 {
        let kind = match act {
            Technique::BeatFlames => EventKind::BeatOut { agent: doer, at },
            Technique::CarryWater => EventKind::Doused { agent: doer, at },
            _ => EventKind::Tended {
                healer: doer,
                patient,
            },
        };
        let id = w.events.push(tick, Some(at), Severity::Notable, kind);
        events.push(
            w.events
                .pending
                .iter()
                .find(|e| e.id == id)
                .unwrap()
                .clone(),
        );
    }
    w.last_events = events;
    learn::observe(w);
}

fn knows(w: &World, who: AgentId, t: Technique) -> bool {
    w.agents[idx(w, who)].techniques.knows(t)
}

fn from_of(w: &World, who: AgentId, t: Technique) -> String {
    w.agents[idx(w, who)]
        .techniques
        .list
        .iter()
        .find(|k| k.technique == t)
        .map(|k| k.from.clone())
        .unwrap_or_default()
}

fn learned_events(w: &World) -> Vec<Event> {
    w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::LearnedByWatching { .. }))
        .cloned()
        .collect()
}

// ---------------------------------------------------------------------------------------------
// Sight.

#[test]
fn someone_in_the_open_who_sees_it_learns_each_crisis_technique() {
    for t in ALL {
        let (mut w, ids) = world(3);
        watched(&mut w, ids[0], ids[1], t);
        assert!(knows(&w, ids[1], t), "{t:?}: three tiles off, in the open");
    }
}

#[test]
fn someone_sealed_in_stone_who_cannot_see_it_learns_none_of_them() {
    for t in ALL {
        let (mut w, ids) = world(6);
        let p = w.agents[idx(&w, ids[1])].pos;
        seal(&mut w, p);
        watched(&mut w, ids[0], ids[1], t);
        assert!(
            !knows(&w, ids[1], t),
            "{t:?}: six tiles off inside a ring of stone, nothing of it in sight"
        );
        assert!(learned_events(&w).is_empty(), "{t:?}: and nothing recorded");
    }
}

#[test]
fn someone_beyond_the_reach_learns_nothing_even_in_the_open() {
    for t in ALL {
        let (mut w, ids) = world(15);
        watched(&mut w, ids[0], ids[1], t);
        assert!(!knows(&w, ids[1], t), "{t:?}: fifteen tiles off");
    }
}

#[test]
fn someone_on_another_level_learns_nothing() {
    let (mut w, ids) = world(3);
    let i = idx(&w, ids[1]);
    w.agents[i].pos = w.agents[i].pos.offset(0, 0, 1);
    watched(&mut w, ids[0], ids[1], Technique::BeatFlames);
    assert!(!knows(&w, ids[1], Technique::BeatFlames));
}

#[test]
fn someone_asleep_in_the_open_learns_nothing() {
    let (mut w, ids) = world(3);
    let i = idx(&w, ids[1]);
    w.agents[i].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + 100,
    };
    watched(&mut w, ids[0], ids[1], Technique::BeatFlames);
    assert!(!knows(&w, ids[1], Technique::BeatFlames));
}

#[test]
fn the_doer_learns_nothing_from_themselves_and_one_who_knows_it_has_nothing_recorded() {
    let (mut w, ids) = world(3);
    let i = idx(&w, ids[1]);
    let tick = w.meta.tick;
    w.agents[i]
        .techniques
        .learn(Technique::BeatFlames, Learned::Tried, 0.5, tick);
    watched(&mut w, ids[0], ids[1], Technique::BeatFlames);
    assert!(
        learned_events(&w).is_empty(),
        "nothing to learn, nothing recorded"
    );
    assert!(
        !knows(&w, ids[0], Technique::BeatFlames),
        "the doer learns nothing from themselves"
    );
}

// ---------------------------------------------------------------------------------------------
// The record.

#[test]
fn the_learner_is_told_from_whom_they_learned_it() {
    for t in ALL {
        let (mut w, ids) = world(3);
        watched(&mut w, ids[0], ids[1], t);
        let name = w.agents[idx(&w, ids[0])].name.clone();
        assert_eq!(
            from_of(&w, ids[1], t),
            format!("from watching {name}"),
            "{t:?}"
        );
    }
}

#[test]
fn the_learning_is_one_event_naming_both_and_the_technique() {
    for t in ALL {
        let (mut w, ids) = world(3);
        watched(&mut w, ids[0], ids[1], t);
        let seen = learned_events(&w);
        assert_eq!(seen.len(), 1, "{t:?}: one learner, one learning");
        match &seen[0].kind {
            EventKind::LearnedByWatching {
                agent,
                from,
                technique,
            } => {
                assert_eq!((*agent, *from), (ids[1], ids[0]), "{t:?}");
                assert_eq!(technique, t.name(), "{t:?}");
            }
            other => panic!("{other:?}"),
        }
        let mut both = seen[0].participants();
        both.sort();
        let mut want = vec![ids[1], ids[0]];
        want.sort();
        assert_eq!(both, want, "{t:?}: the chronicle indexes it under both");
    }
}

#[test]
fn the_event_is_set_where_the_act_was_and_is_notable() {
    let (mut w, ids) = world(3);
    let at = w.agents[idx(&w, ids[0])].pos;
    watched(&mut w, ids[0], ids[1], Technique::CarryWater);
    let seen = learned_events(&w);
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].at, Some(at));
    assert_eq!(seen[0].severity, Severity::Notable);
}

#[test]
fn two_who_see_it_each_get_their_own_learning() {
    let (mut w, ids) = world(3);
    let j = idx(&w, ids[2]);
    w.agents[j].pos = w.grid.surface(32, 31);
    watched(&mut w, ids[0], ids[1], Technique::CarryWater);
    let who: Vec<AgentId> = learned_events(&w)
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::LearnedByWatching { agent, .. } => Some(*agent),
            _ => None,
        })
        .collect();
    assert!(who.contains(&ids[1]) && who.contains(&ids[2]), "{who:?}");
    assert_eq!(who.len(), 2);
}

#[test]
fn of_two_nearby_only_the_one_who_sees_it_learns_and_is_recorded() {
    let (mut w, ids) = world(3);
    let (i, j) = (idx(&w, ids[1]), idx(&w, ids[2]));
    w.agents[i].pos = w.grid.surface(30, 33);
    w.agents[j].pos = w.grid.surface(36, 30);
    let p = w.agents[j].pos;
    seal(&mut w, p);
    watched(&mut w, ids[0], ids[1], Technique::BeatFlames);
    assert!(knows(&w, ids[1], Technique::BeatFlames));
    assert!(!knows(&w, ids[2], Technique::BeatFlames), "the sealed one");
    let who: Vec<AgentId> = learned_events(&w)
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::LearnedByWatching { agent, .. } => Some(*agent),
            _ => None,
        })
        .collect();
    assert_eq!(who, vec![ids[1]]);
}
