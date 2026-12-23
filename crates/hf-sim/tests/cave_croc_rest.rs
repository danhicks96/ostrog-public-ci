//! #1602: a cave crocodile that has struck lies up for its rest like every other beast, and rock
//! between it and a person is no reach. It took a turn of its own that read neither: a person
//! held still beside the water was struck on every decision stripe, two game minutes apart, and
//! through a wall of granite. Each arm is the real animal step with its control.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::activity::Activity;
use hf_sim::systems::animals::{self, STRIPE, STRUCK_KEY};
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile, TileFlags};
use hf_sim::World;

const CROC: TilePos = TilePos::new(30, 30, 2);
/// Two tiles east of the crocodile, with water to its south.
const SPOT: TilePos = TilePos::new(32, 30, 2);

struct Pool {
    w: World,
    croc: AgentId,
    seen: Vec<AgentId>,
}

fn flag_water(w: &mut World, at: TilePos) {
    let mut t = w.grid.get(at);
    t.flags.0 |= TileFlags::WATER;
    w.grid.set(at, t);
}

/// A flat floor with a crocodile at `CROC` and a person at `at`; `water` is a pool tile beside
/// `SPOT`, `wall` a block of granite between the crocodile and `SPOT`.
fn pool(at: TilePos, water: bool, wall: bool) -> Pool {
    let mut w = World::generate(2985, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    if water {
        flag_water(&mut w, SPOT.offset(0, 1, 0));
    }
    if wall {
        w.grid
            .set(CROC.offset(1, 0, 0), Tile::solid(Material::GRANITE));
    }
    let croc = w.spawn_agent(Species::CaveCroc, CROC);
    w.rebuild_caches();
    w.ensure_nav();
    let who = w.spawn_agent(Species::Person, at);
    w.events.drain();
    Pool {
        w,
        croc,
        seen: vec![who],
    }
}

impl Pool {
    fn index(&self, id: AgentId) -> usize {
        self.w.agents.iter().position(|a| a.id == id).unwrap()
    }

    /// The crocodile's next decision stripe: held still, as whoever is there is.
    fn visit(&mut self, to: TilePos) -> usize {
        let ci = self.index(self.croc);
        while self.w.meta.tick % STRIPE != ci as u64 % STRIPE {
            self.w.meta.tick += 1;
        }
        // The crocodile too stays where it lies (a struck beast would otherwise walk off).
        let croc = &mut self.w.agents[ci];
        croc.pos = CROC;
        croc.path.clear();
        croc.activity = Activity::Idle;
        for id in self.seen.clone() {
            let i = self.index(id);
            if self.w.agents[i].alive {
                self.w.agents[i].pos = to;
                self.w.agents[i].path.clear();
            }
        }
        animals::step(&mut self.w);
        let croc = self.croc;
        let hits = self
            .w
            .events
            .drain()
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Attacked { animal, .. } if animal == croc))
            .count();
        self.w.meta.tick += 1;
        hits
    }

    /// `n` successive stripes, forty ticks apart; the strikes of each.
    fn visits(&mut self, n: usize, to: TilePos) -> Vec<usize> {
        (0..n).map(|_| self.visit(to)).collect()
    }
}

#[test]
fn one_beside_the_water_is_struck_on_the_first_visit() {
    let mut p = pool(SPOT, true, false);
    assert_eq!(p.visit(SPOT), 1, "the open control still strikes");
}

#[test]
fn it_does_not_strike_again_within_its_rest() {
    let mut p = pool(SPOT, true, false);
    let hits = p.visits(6, SPOT);
    assert_eq!(
        hits.iter().sum::<usize>(),
        1,
        "six stripes two game minutes apart, one strike: {hits:?}"
    );
    assert_eq!(hits[0], 1, "and it is the first");
}

#[test]
fn it_strikes_again_once_its_rest_is_over() {
    let mut p = pool(SPOT, true, false);
    assert_eq!(p.visit(SPOT), 1);
    let rest = p.w.agents[p.index(p.croc)].work_cooldowns[&STRUCK_KEY];
    assert!(
        rest > p.w.meta.tick + TICKS_PER_DAY,
        "a rest of days: {rest}"
    );
    // Someone else at the water's edge, after the rest.
    p.w.meta.tick = rest + 1;
    let other = p.w.spawn_agent(Species::Person, SPOT);
    p.seen.push(other);
    let again = p.visit(SPOT);
    assert!(again >= 1, "after the rest it strikes");
}

#[test]
fn a_rest_already_set_suppresses_the_first_strike() {
    let mut p = pool(SPOT, true, false);
    let ci = p.index(p.croc);
    let until = p.w.meta.tick + 4 * TICKS_PER_DAY;
    p.w.agents[ci].work_cooldowns.insert(STRUCK_KEY, until);
    let hits = p.visits(4, SPOT);
    assert_eq!(
        hits.iter().sum::<usize>(),
        0,
        "no strike in its rest: {hits:?}"
    );
    p.w.meta.tick = until + 1;
    assert!(
        p.visit(SPOT) >= 1,
        "and the person is still there to be struck after it"
    );
}

#[test]
fn a_wall_of_granite_between_them_blocks_the_strike() {
    let mut p = pool(SPOT, true, true);
    let hits = p.visits(6, SPOT);
    assert_eq!(hits.iter().sum::<usize>(), 0, "through rock: {hits:?}");
    // The same wall, taken away: the crocodile strikes at once (so it was the wall).
    p.w.grid
        .set(CROC.offset(1, 0, 0), p.w.grid.get(CROC.offset(-1, 0, 0)));
    assert_eq!(p.visit(SPOT), 1, "the open control strikes");
}

#[test]
fn the_existing_range_and_water_rules_hold() {
    // Three tiles off: out of reach.
    let far = SPOT.offset(1, 0, 0);
    let mut p = pool(far, true, false);
    flag_water(&mut p.w, far.offset(0, 1, 0));
    assert_eq!(p.visits(4, far).iter().sum::<usize>(), 0, "at three tiles");
    // Two tiles off with no water beside them: not seized.
    let mut dry = pool(SPOT, false, false);
    assert_eq!(
        dry.visits(4, SPOT).iter().sum::<usize>(),
        0,
        "with no water"
    );
}
