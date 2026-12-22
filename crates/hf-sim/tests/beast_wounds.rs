//! #1732: a beast's wounds close of themselves, so an old resolved injury is not charged as
//! fresh open damage by the next blow or by `battered`.
use hf_sim::agents::Species;
use hf_sim::body::{Part, WoundKind};
use hf_sim::ids::TilePos;
use hf_sim::rng::{purpose, stream};
use hf_sim::systems::{combat, health};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat meadow with a settler party, nobody planning, and a beast of `species` apart from
/// them. Returns the world, the beast's index and a person's index.
fn meadow(seed: u64, species: Species) -> (World, usize, usize) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    let b = w.spawn_agent(species, TilePos::new(44, 30, 2));
    w.ensure_nav();
    let person = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let beast = w.agents.iter().position(|a| a.id == b).unwrap();
    (w, beast, person)
}

/// Hours of the health step alone, everyone fed.
fn hours(w: &mut World, n: u64) {
    for _ in 0..n {
        for a in w.agents.iter_mut() {
            a.needs.hunger = 1.0;
        }
        let t = w.meta.tick;
        w.meta.tick = (t / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR + 600;
        health::step(w);
    }
}

fn cut(w: &mut World, i: usize, part: Part, sev: f32) {
    health::wound(w, i, part, WoundKind::Cut, sev, 0.0, "a test", None);
}

fn open(w: &World, i: usize) -> f32 {
    w.agents[i].body.wounds.iter().map(|x| x.severity).sum()
}

#[test]
fn a_beasts_graze_mends_as_a_persons_does() {
    let (mut w, deer, person) = meadow(4207, Species::Deer);
    assert!(w.agents[deer].body.form.is_none());
    cut(&mut w, deer, Part::LEG_L, 0.25);
    cut(&mut w, person, Part::LEG_L, 0.25);
    let fresh = open(&w, deer);
    assert!(fresh > 0.2);
    hours(&mut w, 12);
    let (d, p) = (open(&w, deer), open(&w, person));
    assert!(d < fresh - 0.1, "the deer's cut should be mending: {d}");
    assert!(
        (d - p).abs() < 1e-4,
        "a beast mends at a person's pace with no bed or healer: deer {d}, person {p}"
    );
    hours(&mut w, 36);
    assert!(w.agents[deer].body.wounds.is_empty());
    assert!(w.agents[person].body.wounds.is_empty());
    assert_eq!(combat::battered(&w, deer), 0.0);
}

#[test]
fn a_bears_old_cuts_are_no_longer_open_damage() {
    let (mut w, bear, _) = meadow(4207, Species::Bear);
    cut(&mut w, bear, Part::TORSO, 0.45);
    cut(&mut w, bear, Part::ARM_L, 0.45);
    let hurt = combat::battered(&w, bear);
    assert!(hurt > 0.8, "two cuts open: {hurt}");
    hours(&mut w, 24);
    let a_day = combat::battered(&w, bear);
    assert!(
        a_day < hurt && a_day > 0.0,
        "partly mended after a day: {a_day}"
    );
    hours(&mut w, 24 * 9);
    assert!(w.agents[bear].body.wounds.is_empty());
    assert_eq!(combat::battered(&w, bear), 0.0);
}

/// Blows from a wolf at the deer, from one stream, until one lands. Returns what it left open.
fn first_blow(w: &mut World, deer: usize) -> f32 {
    let wolf = w.spawn_agent(Species::Wolf, TilePos::new(45, 30, 2));
    let wolf = w.agents.iter().position(|a| a.id == wolf).unwrap();
    let mut r = stream(w.meta.seed, &[purpose::AGENT_WORK, 0x1732]);
    for _ in 0..40 {
        if combat::blow(w, wolf, deer, &mut r, "a test") {
            return open(w, deer);
        }
    }
    panic!("no blow landed");
}

/// Wounds on every part a blow can fall on.
fn old_wounds(w: &mut World, i: usize) {
    for part in [
        Part::HEAD,
        Part::TORSO,
        Part::ARM_L,
        Part::ARM_R,
        Part::LEG_L,
    ] {
        cut(w, i, part, 0.2);
    }
}

#[test]
fn a_blow_on_a_healed_beast_is_no_deeper_than_on_a_whole_one() {
    let (mut whole, deer, _) = meadow(4207, Species::Deer);
    let (mut healed, deer2, _) = meadow(4207, Species::Deer);
    assert_eq!(deer, deer2);
    old_wounds(&mut healed, deer2);
    hours(&mut healed, 24 * 30);
    assert!(healed.agents[deer2].body.wounds.is_empty());
    // Same ground, same stream: the second blow has the same worth in both.
    let (a, b) = (first_blow(&mut whole, deer), first_blow(&mut healed, deer2));
    assert!(a > 0.0);
    assert!(
        (a - b).abs() < 1e-5,
        "an old injury counted in a new blow: whole {a}, healed {b}"
    );
}

#[test]
fn a_wound_still_open_still_deepens_the_next_blow() {
    let (mut whole, deer, _) = meadow(4207, Species::Deer);
    let (mut hurt, deer2, _) = meadow(4207, Species::Deer);
    old_wounds(&mut hurt, deer2);
    hours(&mut hurt, 1);
    assert!(!hurt.agents[deer2].body.wounds.is_empty());
    let (a, b) = (first_blow(&mut whole, deer), first_blow(&mut hurt, deer2));
    assert!(
        b > a + 0.5,
        "a fresh wound should count: whole {a}, hurt {b}"
    );
}

#[test]
fn a_dead_beasts_wounds_are_left_as_they_were() {
    let (mut w, deer, _) = meadow(4207, Species::Deer);
    cut(&mut w, deer, Part::LEG_L, 0.25);
    let before = open(&w, deer);
    w.agents[deer].alive = false;
    hours(&mut w, 48);
    assert_eq!(open(&w, deer), before);
}

#[test]
fn a_formed_body_keeps_its_own_recovery() {
    let (mut w, rats, _) = meadow(4207, Species::Rats);
    assert!(w.agents[rats].body.form.is_some());
    let before = combat::battered(&w, rats);
    cut(&mut w, rats, Part::TORSO, 0.4);
    // Harm to a body with a form is in its units, not in a wound list.
    assert!(w.agents[rats].body.wounds.is_empty());
    let after = combat::battered(&w, rats);
    assert!(after >= before);
    hours(&mut w, 24 * 5);
    assert!(w.agents[rats].body.wounds.is_empty());
    assert!(combat::battered(&w, rats) <= after);
}

#[test]
fn the_same_beasts_mend_the_same_way_every_time() {
    let run = || {
        let (mut w, bear, _) = meadow(4207, Species::Bear);
        cut(&mut w, bear, Part::TORSO, 0.45);
        cut(&mut w, bear, Part::ARM_L, 0.45);
        hours(&mut w, 30);
        (open(&w, bear), hf_sim::digest::digest(&w))
    };
    assert_eq!(run(), run());
}
