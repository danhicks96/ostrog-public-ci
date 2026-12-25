//! Beliefs with sources (design-organic.md section 2): they weight choices within a cap, they
//! come from somewhere, they spread by talk, and outcomes confirm or shake them.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::EventId;
use hf_sim::mind::beliefs::{Beliefs, Source, Topic, CAP};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

#[test]
fn belief_has_sources() {
    let mut held = 0;
    for seed in 0..12 {
        let w = World::opening_world(seed);
        let pending: Vec<_> = w.events.pending.clone();
        for a in w.agents.iter().filter(|a| a.species == Species::Person) {
            for b in &a.beliefs.list {
                held += 1;
                assert!(
                    !b.sources.is_empty(),
                    "{} believes {:?} from nowhere",
                    a.name,
                    b.topic
                );
                for s in &b.sources {
                    if let Source::Event(id) = s {
                        let e = pending
                            .iter()
                            .find(|e| e.id == *id)
                            .expect("a recorded event");
                        assert!(
                            matches!(e.kind, EventKind::Lived { .. }),
                            "a belief from their past points at their past"
                        );
                    }
                }
            }
        }
    }
    assert!(held > 30, "survivors arrive believing things: {held}");
}

#[test]
fn weight_stays_within_the_cap() {
    let mut b = Beliefs::default();
    for (k, s) in [-1.0f32, -0.3, 0.0, 0.4, 1.0].iter().enumerate() {
        b.hold(Topic::Fire, *s, 1.0, Source::Event(EventId(k as u32)), 0);
        for dir in [-1.0, 1.0] {
            let x = b.weight(Topic::Fire, dir);
            assert!((1.0 - CAP..=1.0 + CAP).contains(&x), "{x}");
        }
    }
    assert_eq!(
        Beliefs::default().weight(Topic::Hunger, 1.0),
        1.0,
        "no belief, no weight"
    );
}

#[test]
fn beliefs_spread_by_talk() {
    let mut w = World::generate(4, GenParams::small());
    let p = w.meta.founding_site;
    let a = w.spawn_agent(Species::Person, p);
    let b = w.spawn_agent(Species::Person, p);
    let (ia, ib) = (
        w.agents.iter().position(|x| x.id == a).unwrap(),
        w.agents.iter().position(|x| x.id == b).unwrap(),
    );
    w.agents[ia]
        .beliefs
        .hold(Topic::Fire, -0.9, 0.9, Source::Event(EventId(1)), 0);
    w.agents[ib].relate(a, 0.4, 0.6, 0);
    for t in 0..12 {
        hf_sim::systems::beliefs::share(&mut w, ia, ib, t);
    }
    let got = w.agents[ib]
        .beliefs
        .get(Topic::Fire)
        .expect("told often enough, they hold it");
    assert!(got.stance < 0.0, "toward the teller: {}", got.stance);
    assert!(
        got.sources.contains(&Source::Person(a)),
        "and they know who told them"
    );
    // A stranger they think ill of is not believed.
    let c = w.spawn_agent(Species::Person, p);
    let ic = w.agents.iter().position(|x| x.id == c).unwrap();
    w.agents[ic].relate(a, -0.9, 0.5, 0);
    hf_sim::systems::beliefs::share(&mut w, ia, ic, 20);
    assert!(w.agents[ic].beliefs.get(Topic::Fire).is_none());
}

#[test]
fn outcomes_confirm_and_shake() {
    let mut b = Beliefs::default();
    b.hold(Topic::Fire, -0.6, 0.5, Source::Event(EventId(1)), 0);
    b.experience(Topic::Fire, -1.0, 0.3, Source::Event(EventId(2)), 1);
    let sure = b.get(Topic::Fire).unwrap().confidence;
    assert!(sure > 0.5, "seeing it work makes them surer: {sure}");
    for k in 0..12 {
        b.experience(Topic::Fire, 1.0, 0.3, Source::Event(EventId(10 + k)), 2);
    }
    let f = b.get(Topic::Fire).unwrap();
    assert!(
        f.stance > 0.0,
        "enough burned houses turn them: {}",
        f.stance
    );
    assert!(f.sources.len() <= hf_sim::mind::beliefs::MAX_SOURCES);
}

#[test]
fn children_start_with_their_parents_lightly() {
    let mut w = World::generate(9, GenParams::small());
    let p = w.meta.founding_site;
    let m = w.spawn_agent(Species::Person, p);
    let f = w.spawn_agent(Species::Person, p);
    for (id, s) in [(m, -0.8f32), (f, -0.6)] {
        let a = w.agents.iter_mut().find(|x| x.id == id).unwrap();
        a.beliefs
            .hold(Topic::Strangers, s, 0.9, Source::Event(EventId(3)), 0);
    }
    let kid = w.give_birth(m, f).expect("a child");
    let k = w.agents.iter().find(|x| x.id == kid).unwrap();
    let b = k.beliefs.get(Topic::Strangers).expect("raised with it");
    assert!(b.stance < 0.0);
    assert!(b.confidence <= 0.35, "held lightly: {}", b.confidence);
    assert!(b
        .sources
        .iter()
        .any(|s| matches!(s, Source::Person(x) if *x == m || *x == f)));
}

#[test]
fn ideology_is_beliefs_not_rules() {
    let mut w = World::opening_world(3);
    let choice = EventId(999_999);
    w.seed_ideology(&[(Topic::Strangers, -0.8)], choice);
    let humans: Vec<usize> = w
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| a.species == Species::Person && a.community.is_some())
        .map(|(k, _)| k)
        .collect();
    for &k in &humans {
        let b = w.agents[k].beliefs.get(Topic::Strangers).unwrap();
        assert!(b.sources.contains(&Source::Ideology(choice)));
        assert!(b.stance < 0.2, "the group's view is in them: {}", b.stance);
    }
    // And it can be lost: a run of bad experiences turns the most persuadable.
    let k = humans[0];
    for e in 0..15 {
        w.agents[k]
            .beliefs
            .experience(Topic::Strangers, 1.0, 0.3, Source::Event(EventId(e)), 10);
    }
    assert!(w.agents[k].beliefs.get(Topic::Strangers).unwrap().stance > 0.0);
}

/// #1677: a starvation death teaches the hunger lesson to the community members who saw it,
/// not to every member wherever they are and whatever they know.
fn hunger_after(cause: &str, other_community: bool) -> (f32, f32, f32, f32) {
    use hf_sim::ids::TilePos;
    use hf_sim::mind::Activity;
    use hf_sim::time::TICKS_PER_YEAR;
    let mut w = World::opening_world(7);
    let cid = w.communities[0].id;
    let members: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && w.agents[i].species == Species::Person)
        .take(5)
        .collect();
    assert_eq!(members.len(), 5, "five people for the staging");
    for &k in &members {
        w.agents[k].community = Some(cid);
        w.agents[k].band = None;
    }
    let (dead, seer, sleeper, remote, stranger) =
        (members[0], members[1], members[2], members[3], members[4]);
    let at = w.agents[dead].pos;
    for &k in &[seer, sleeper, remote, stranger] {
        let a = &mut w.agents[k];
        a.beliefs = Default::default();
        a.accounts.clear();
        a.born = -30 * TICKS_PER_YEAR as i64;
        a.activity = Activity::Idle;
    }
    w.agents[seer].pos = TilePos::new(at.x + 2, at.y, at.z);
    w.agents[sleeper].pos = TilePos::new(at.x, at.y + 2, at.z);
    w.agents[sleeper].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + 1000,
    };
    w.agents[remote].pos = TilePos::new(at.x + 30, at.y + 30, at.z);
    w.agents[stranger].pos = TilePos::new(at.x - 2, at.y, at.z);
    if other_community {
        w.agents[stranger].community = None;
    }
    let id = w.agents[dead].id;
    hf_sim::systems::life::die(&mut w, id, cause.to_string());
    w.last_events = w.events.drain();
    hf_sim::systems::beliefs::observe(&mut w);
    let lean = |k: usize| w.agents[k].beliefs.lean(Topic::Hunger);
    (lean(seer), lean(sleeper), lean(remote), lean(stranger))
}

#[test]
fn only_those_who_saw_a_starvation_learn_hunger_from_it() {
    let (seer, sleeper, remote, member) = hunger_after("starvation", false);
    assert!(seer > 0.0, "the one who saw it learns: {seer}");
    assert_eq!(sleeper, 0.0, "a sleeper did not see it");
    assert_eq!(remote, 0.0, "someone thirty tiles off did not see it");
    // The fourth, awake and two tiles off with the same eyes as the first, saw it too.
    assert!(member > 0.0, "a member standing by saw it: {member}");
}

#[test]
fn a_starvation_taught_nothing_to_someone_outside_the_community_or_by_another_cause() {
    let (seer, _, _, stranger) = hunger_after("starvation", true);
    assert!(seer > 0.0, "control: the member who saw it learns");
    assert_eq!(stranger, 0.0, "not of their community: no lesson");
    let (seer, sleeper, remote, member) = hunger_after("fever", false);
    assert_eq!(
        (seer, sleeper, remote, member),
        (0.0, 0.0, 0.0, 0.0),
        "a fever death teaches no hunger"
    );
}

/// #1754: a fire burned or put out teaches the awake who could see it, not whoever is near with
/// stone between. Fire leans of: the one who threw the water (if any), one in the open six
/// tiles off, one sealed in stone six tiles off, a sleeper, one thirty tiles off, and one on
/// another level.
fn fire_lessons(doused: bool) -> [f32; 6] {
    use hf_sim::ids::TilePos;
    use hf_sim::mind::Activity;
    use hf_sim::time::TICKS_PER_YEAR;
    use hf_sim::world::{Material, Tile};
    let mut w = World::opening_world(7);
    let who: Vec<usize> = (0..w.agents.len())
        .filter(|&i| w.agents[i].alive && w.agents[i].species == Species::Person)
        .take(6)
        .collect();
    assert_eq!(who.len(), 6, "six people for the staging");
    let at = w.agents[who[0]].pos;
    for &k in &who {
        let a = &mut w.agents[k];
        a.beliefs = Default::default();
        a.band = None;
        a.born = -30 * TICKS_PER_YEAR as i64;
        a.activity = Activity::Idle;
    }
    let [actor, open, sealed, sleeper, remote, upstairs] =
        [who[0], who[1], who[2], who[3], who[4], who[5]];
    w.agents[actor].pos = at;
    w.agents[open].pos = TilePos::new(at.x + 6, at.y, at.z);
    w.agents[sealed].pos = TilePos::new(at.x, at.y + 6, at.z);
    w.agents[sleeper].pos = TilePos::new(at.x - 6, at.y, at.z);
    w.agents[sleeper].activity = Activity::Sleeping {
        bed: None,
        until: w.meta.tick + 1000,
    };
    w.agents[remote].pos = TilePos::new(at.x + 30, at.y + 30, at.z);
    w.agents[upstairs].pos = TilePos::new(at.x, at.y - 6, at.z + 1);
    // A wall of stone across the way to the sealed one, three tiles from them and three from the fire.
    for dx in -1..=1 {
        w.grid.set(
            TilePos::new(at.x + dx, at.y + 3, at.z),
            Tile::solid(Material::GRANITE),
        );
    }
    w.rebuild_caches();
    let tick = w.meta.tick;
    let kind = if doused {
        EventKind::Doused {
            agent: w.agents[actor].id,
            at,
        }
    } else {
        EventKind::Burned {
            at,
            what: "a house".into(),
        }
    };
    w.events
        .push(tick, Some(at), hf_sim::events::Severity::Major, kind);
    w.last_events = w.events.drain();
    hf_sim::systems::beliefs::observe(&mut w);
    let lean = |k: usize| w.agents[k].beliefs.lean(Topic::Fire);
    [
        lean(actor),
        lean(open),
        lean(sealed),
        lean(sleeper),
        lean(remote),
        lean(upstairs),
    ]
}

#[test]
fn a_fire_put_out_teaches_the_one_who_threw_the_water_and_those_who_can_see() {
    let [actor, open, sealed, sleeper, remote, upstairs] = fire_lessons(true);
    assert!(
        actor < 0.0,
        "the one who threw the water learns most: {actor}"
    );
    assert!(
        open < 0.0 && open > actor,
        "one in the open learns some: {open}"
    );
    assert_eq!(sealed, 0.0, "sealed in stone, they saw nothing");
    assert_eq!(sleeper, 0.0, "a sleeper saw nothing");
    assert_eq!(remote, 0.0, "thirty tiles off saw nothing");
    assert_eq!(upstairs, 0.0, "another level saw nothing");
}

#[test]
fn a_fire_that_burned_a_house_teaches_only_those_who_can_see_it() {
    let [actor, open, sealed, sleeper, remote, upstairs] = fire_lessons(false);
    assert!(
        actor > 0.0,
        "one at the fire learns to run from it: {actor}"
    );
    assert!(open > 0.0, "one in the open learns it: {open}");
    assert_eq!(sealed, 0.0, "sealed in stone, they saw nothing");
    assert_eq!(sleeper, 0.0, "a sleeper saw nothing");
    assert_eq!(remote, 0.0, "thirty tiles off saw nothing");
    assert_eq!(upstairs, 0.0, "another level saw nothing");
}

/// #1941: one trusted voice repeating itself cannot raise a belief to certainty, and certainty
/// never shuts out credible contrary testimony.
#[test]
fn an_echo_from_one_teller_does_not_make_a_belief_certain() {
    use hf_sim::ids::AgentId;
    let mut b = Beliefs::default();
    let teller = AgentId(1);
    for k in 0..60 {
        b.hear(Topic::CutLivingTree, -0.9, teller, 1.0, k);
    }
    let conf = b.get(Topic::CutLivingTree).unwrap().confidence;
    assert!(
        conf < 0.5,
        "one teller repeating cannot make them sure: {conf}"
    );
    // Different tellers each count: independent testimony still builds certainty.
    let mut c = Beliefs::default();
    for k in 0..30u32 {
        c.hear(
            Topic::CutLivingTree,
            -0.9,
            AgentId(100 + k),
            1.0,
            u64::from(k),
        );
    }
    assert!(c.get(Topic::CutLivingTree).unwrap().confidence > conf + 0.3);
    // Even a certain belief moves under trusted contrary speech.
    let mut s = Beliefs::default();
    s.hold(Topic::CutLivingTree, -0.9, 1.0, Source::Culture(0), 0);
    let before = s.lean(Topic::CutLivingTree);
    s.hear(Topic::CutLivingTree, 0.9, AgentId(7), 1.0, 5);
    assert!(
        s.lean(Topic::CutLivingTree) > before,
        "contrary testimony moves a certain belief"
    );
}
