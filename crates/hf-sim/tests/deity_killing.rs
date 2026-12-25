//! #1634: the deity's notice of a killing is read from who struck the blow, not from the words
//! of the death's cause. A person who bled out of another's blow is a killing, as a beast
//! felled in a fight is (#405); a death with no blow behind it is not, whatever the words say.

use hf_sim::agents::Species;
use hf_sim::body::{Part, Tissue, Wound, WoundKind};
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{AgentId, EventId};
use hf_sim::systems::animals;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn blow(by: Option<AgentId>) -> Wound {
    Wound {
        part: Part::TORSO,
        kind: WoundKind::Cut,
        severity: 0.9,
        bleeding: 0.0,
        infected: false,
        since: 0,
        by,
        tissue: Tissue::Muscle,
        treated: None,
        in_anger: true,
    }
}

/// Mark `dead` dead with `cause`, struck by `by`, and let the deity notice it.
fn noticed(w: &mut World, dead: AgentId, by: Option<AgentId>, cause: &str) -> bool {
    let tick = 100;
    w.meta.tick = tick;
    w.deity_watch.last_killing = 0;
    let a = w.agents.iter_mut().find(|a| a.id == dead).unwrap();
    a.alive = false;
    a.body.wounds.push(blow(by));
    w.last_events = vec![Event {
        id: EventId(1),
        tick,
        at: None,
        severity: Severity::Trace,
        kind: EventKind::Died {
            agent: dead,
            cause: cause.into(),
        },
    }];
    hf_sim::deity::step(w);
    w.deity_watch.last_killing == tick
}

fn world() -> (World, AgentId, AgentId, AgentId) {
    let mut w = World::generate(7312, GenParams::small());
    w.found_party(3);
    let people: Vec<AgentId> = w
        .agents
        .iter()
        .filter(|a| a.species == Species::Person)
        .map(|a| a.id)
        .collect();
    let home = w.meta.founding_site;
    let wolf = w.spawn_agent(Species::Wolf, home);
    let _ = animals::wild_cap(Species::Wolf);
    (w, people[0], people[1], wolf)
}

#[test]
fn a_beast_felled_by_a_blow_is_still_a_killing() {
    let (mut w, defender, _, wolf) = world();
    assert!(noticed(&mut w, wolf, Some(defender), "killed by a settler"));
}

#[test]
fn a_person_who_bled_out_of_a_blow_is_a_killing() {
    let (mut w, killer, victim, _) = world();
    assert!(noticed(&mut w, victim, Some(killer), "bled out"));
}

#[test]
fn the_words_of_the_cause_do_not_decide_it() {
    let (mut w, _, victim, _) = world();
    // No one struck this person: "fight" in the words alone is no killing.
    assert!(!noticed(&mut w, victim, None, "died in a fight"));
}

#[test]
fn dying_with_an_old_wound_is_not_a_killing() {
    for cause in [
        "starvation",
        "thirst",
        "froze",
        "old age",
        "drowned through the ice",
    ] {
        let (mut w, killer, victim, _) = world();
        assert!(
            !noticed(&mut w, victim, Some(killer), cause),
            "{cause}: the wound is not what they died of"
        );
    }
}
