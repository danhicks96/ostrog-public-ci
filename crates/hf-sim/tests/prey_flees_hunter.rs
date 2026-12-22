//! #1695: a deer or a hare that sees the beast which takes it close by sometimes bolts away,
//! over the ground it can walk; one that does not see it, that has nowhere to go, or whose
//! hunter is no hunter of its kind does not. A person close by still sends every grazer off.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const TRIES: u64 = 200;

fn meadow() -> World {
    let mut w = World::generate(1695, hf_sim::world::gen::GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.clear();
    w.rebuild_caches();
    w
}

fn at(w: &World, x: i32, y: i32) -> TilePos {
    w.grid.surface(x, y)
}

fn index(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// Many decisions of the one animal from the same spot, each from standing idle with its belly
/// full: where it chose to go.
fn goals(w: &mut World, id: AgentId) -> Vec<TilePos> {
    w.ensure_nav();
    let i = index(w, id);
    let home = w.agents[i].pos;
    let stripe = (i % hf_sim::systems::animals::STRIPE as usize) as u64;
    let mut out = Vec::new();
    for k in 0..TRIES {
        w.meta.tick = stripe + hf_sim::systems::animals::STRIPE * (1000 + k);
        let a = &mut w.agents[i];
        a.pos = home;
        a.path.clear();
        a.activity = Activity::Idle;
        a.activity_ticks = 0;
        a.needs.hunger = 1.0;
        hf_sim::systems::animals::step(w);
        if let Activity::Wandering { to } = w.agents[i].activity {
            out.push(to);
        }
    }
    out
}

/// A goal that is a bolt: eight to thirteen tiles off, on the side away from `from`, as the
/// flight goes (and rarely as a far forage walk lands there too, which the controls count).
fn bolts(me: TilePos, from: TilePos, goals: &[TilePos]) -> usize {
    let (sx, sy) = ((me.x - from.x).signum(), (me.y - from.y).signum());
    goals
        .iter()
        .filter(|g| {
            let (dx, dy) = ((g.x - me.x) * sx, (g.y - me.y) * sy);
            (8..=13).contains(&dx) && (8..=13).contains(&dy)
        })
        .count()
}

/// `prey` at the middle of the meadow, `other` a few tiles diagonally off, if any: the
/// number of decisions out of `TRIES` that were a bolt away from it.
fn run(prey: Species, other: Option<(Species, i32)>) -> usize {
    let mut w = meadow();
    let me = at(&w, 30, 30);
    let id = w.spawn_agent(prey, me);
    let from = match other {
        Some((s, d)) => {
            let p = at(&w, 30 - d, 30 - d);
            w.spawn_agent(s, p);
            p
        }
        None => at(&w, 27, 27),
    };
    let g = goals(&mut w, id);
    bolts(me, from, &g)
}

#[test]
fn a_deer_that_sees_a_wolf_close_by_sometimes_bolts_from_it() {
    let n = run(Species::Deer, Some((Species::Wolf, 3)));
    assert!(n > TRIES as usize / 5, "it never ran: {n} of {TRIES}");
    assert!(
        n < TRIES as usize * 4 / 5,
        "it ran every time: {n} of {TRIES}"
    );
}

#[test]
fn a_hare_bolts_from_a_wolf_and_from_a_fox() {
    for hunter in [Species::Wolf, Species::Fox] {
        let n = run(Species::Hare, Some((hunter, 3)));
        assert!(
            n > TRIES as usize / 5,
            "a hare never ran from a {hunter:?}: {n}"
        );
        assert!(
            n < TRIES as usize * 4 / 5,
            "it ran every time from a {hunter:?}: {n}"
        );
    }
}

#[test]
fn nothing_close_by_is_the_control() {
    for prey in [Species::Deer, Species::Hare] {
        let n = run(prey, None);
        assert!(n <= TRIES as usize / 10, "{prey:?} bolted at nothing: {n}");
    }
}

#[test]
fn a_hunter_too_far_to_matter_does_not_start_it() {
    for (prey, hunter) in [
        (Species::Deer, Species::Wolf),
        (Species::Hare, Species::Fox),
    ] {
        let n = run(prey, Some((hunter, 8)));
        assert!(
            n <= TRIES as usize / 10,
            "{prey:?} bolted from a far {hunter:?}: {n}"
        );
    }
}

#[test]
fn only_the_beast_that_hunts_it_is_a_threat() {
    // A fox does not take a deer; a wolf does not take a boar or a duck; its own kind is no threat.
    for (prey, other) in [
        (Species::Deer, Species::Fox),
        (Species::Deer, Species::Deer),
        (Species::Deer, Species::Boar),
        (Species::Boar, Species::Wolf),
        (Species::Duck, Species::Wolf),
        (Species::Hare, Species::Deer),
    ] {
        let n = run(prey, Some((other, 3)));
        assert!(
            n <= TRIES as usize / 10,
            "{prey:?} bolted from a {other:?}: {n}"
        );
    }
}

#[test]
fn a_hunter_it_cannot_see_does_not_start_it() {
    let mut w = meadow();
    let me = at(&w, 30, 30);
    let id = w.spawn_agent(Species::Deer, me);
    let from = at(&w, 27, 27);
    w.spawn_agent(Species::Wolf, from);
    // A bank of rock across the line between them, a tile off the deer, and past each end of it.
    for k in -1..=1 {
        let p = at(&w, 29 + k, 29 - k);
        for z in 0..3 {
            w.grid
                .set(p.offset(0, 0, z), Tile::solid(Material::GRANITE));
        }
    }
    assert!(
        !hf_sim::mind::perception::can_see(&w.grid, me, from),
        "the staging leaves it in view"
    );
    let g = goals(&mut w, id);
    assert!(
        bolts(me, from, &g) <= TRIES as usize / 10,
        "it bolted from what it could not see"
    );
}

#[test]
fn with_nowhere_to_run_it_does_not_bolt() {
    let mut w = meadow();
    let me = at(&w, 30, 30);
    let id = w.spawn_agent(Species::Deer, me);
    let from = at(&w, 27, 27);
    w.spawn_agent(Species::Wolf, from);
    // A sealed pen about the two of them, wide enough for both to stand in and see each other.
    for x in 25..=33 {
        for y in 25..=33 {
            if x == 25 || x == 33 || y == 25 || y == 33 {
                let p = at(&w, x, y);
                for z in 0..3 {
                    w.grid
                        .set(p.offset(0, 0, z), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    assert!(
        hf_sim::mind::perception::can_see(&w.grid, me, from),
        "the staging puts the wolf out of sight"
    );
    let g = goals(&mut w, id);
    assert_eq!(
        bolts(me, from, &g),
        0,
        "it set off for ground it cannot reach"
    );
}

#[test]
fn a_person_close_by_still_sends_a_grazer_off_every_time() {
    for prey in [Species::Deer, Species::Hare, Species::Boar] {
        let n = run(prey, Some((Species::Person, 3)));
        assert_eq!(
            n, TRIES as usize,
            "{prey:?} did not always run from a person: {n}"
        );
    }
}
