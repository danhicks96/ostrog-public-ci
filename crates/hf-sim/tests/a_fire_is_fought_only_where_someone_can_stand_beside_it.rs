//! #2062: someone who sees a fire goes to fight it only where a place to stand beside it can be
//! reached. The offer for a fire on a tile ringed by deep water was made, taken up, failed in
//! the planner and made again, for as long as the fire burned (D363).
//!
//! Every test runs the live session step for one traced person and reads what they weighed:
//! whether the fight was ever the choice, and the reason when it was not a choice at all.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::{techniques::Learned, Technique};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const NO_WAY: &str = "no way there they know of";

fn home() -> TilePos {
    TilePos::new(30, 30, 2)
}

/// Where the fire is kept alight: ten tiles east of the person, in plain view.
fn fire_at() -> TilePos {
    home().offset(10, 0, 0)
}

fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = home();
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w
}

/// One person at home who knows exactly `knows`, in a world with nothing else to do.
fn staged(seed: u64, knows: Technique) -> (World, AgentId, usize) {
    let mut w = meadow(seed);
    w.meta.tick -= 1;
    let id = w.spawn_agent(hf_sim::agents::Species::Person, home());
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    w.meta.autoplan = false;
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    w.policy.exploration = false;
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    let tick = w.meta.tick;
    // What people know from their lives is random: leave them knowing this alone.
    w.agents[i].techniques.list.clear();
    w.agents[i]
        .techniques
        .learn(knows, Learned::Taught, 0.5, tick);
    assert!(w.agents[i].techniques.knows(knows));
    (w, id, i)
}

fn set_flags(w: &mut World, p: TilePos, add: u8) {
    let mut t = w.grid.get(p);
    t.flags = TileFlags(t.flags.0 | add);
    w.grid.set(p, t);
}

/// Deep water on every tile around the fire's, except those named in `open`.
fn ring_with_gaps(w: &mut World, open: &[(i32, i32)]) {
    let f = fire_at();
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) && !open.contains(&(dx, dy)) {
                set_flags(w, f.offset(dx, dy, 0), TileFlags::WATER | TileFlags::DEEP);
            }
        }
    }
}

fn light(w: &mut World) {
    let f = fire_at();
    w.grid.set(
        f,
        Tile {
            material: Material::WOOD,
            shape: Shape::Floor,
            flags: TileFlags::NONE,
        },
    );
    assert!(w.ignite(f, "test"));
}

/// The staging for every island test: the flame is in view and no way leads to its side.
fn finish_staging(w: &mut World, i: usize, id: AgentId, reachable_side: bool) {
    light(w);
    w.rebuild_caches();
    w.ensure_nav();
    let f = fire_at();
    let me = w.agents[i].pos;
    assert!(hf_sim::mind::perception::line_of_sight(&w.grid, me, f));
    let nav = w.nav.as_ref().expect("nav");
    let side = [(-1, 0), (1, 0), (0, -1), (0, 1)]
        .iter()
        .any(|&(dx, dy)| nav.reach(me, f.offset(dx, dy, 0)));
    assert_eq!(side, reachable_side, "ground truth of the staging");
    w.trace_why(Some(id));
}

#[derive(Default, Debug)]
struct Seen {
    /// Cycles in which the fight was the option taken.
    fought: usize,
    /// Why the fight was not a choice at all, each time it was offered and refused.
    refused: Vec<&'static str>,
    /// "went to fight the fire" lines in the record.
    said: usize,
}

/// Step for `steps` ticks, keeping the fire alight, and note what the traced person weighed.
fn watch(w: &mut World, steps: u32) -> Seen {
    let mut seen = Seen::default();
    let mut last = None;
    for _ in 0..steps {
        if w.fires.is_empty() {
            light(w);
        }
        w.step();
        seen.said += w
            .last_events
            .iter()
            .filter(|e| {
                matches!(&e.kind, EventKind::Chose { what, .. } if what.starts_with("went to fight the fire"))
            })
            .count();
        let Some(c) = w.why.as_ref().and_then(|t| t.latest()) else {
            continue;
        };
        if last == Some(c.tick) {
            continue;
        }
        last = Some(c.tick);
        for o in c.options.iter().filter(|o| o.cycle == "fight_fire") {
            seen.fought += usize::from(o.chosen);
            if let Some(r) = o.rejected {
                seen.refused.push(r);
            }
        }
    }
    seen
}

const STEPS: u32 = 600;

#[test]
fn a_fire_in_the_open_is_fought_by_beating() {
    let (mut w, id, i) = staged(2062, Technique::BeatFlames);
    finish_staging(&mut w, i, id, true);
    let seen = watch(&mut w, STEPS);
    assert!(seen.fought > 0 && seen.said > 0, "{seen:?}");
}

#[test]
fn a_fire_in_the_open_is_fought_with_water() {
    let (mut w, id, i) = staged(2063, Technique::CarryWater);
    // A pond the person can walk to, a few tiles from the flame.
    for y in 28..33 {
        for x in 36..38 {
            set_flags(&mut w, TilePos::new(x, y, 2), TileFlags::WATER);
        }
    }
    finish_staging(&mut w, i, id, true);
    let seen = watch(&mut w, STEPS);
    assert!(seen.fought > 0 && seen.said > 0, "{seen:?}");
}

#[test]
fn a_fire_on_an_island_is_not_fought_by_beating() {
    let (mut w, id, i) = staged(2064, Technique::BeatFlames);
    ring_with_gaps(&mut w, &[]);
    finish_staging(&mut w, i, id, false);
    let seen = watch(&mut w, STEPS);
    assert_eq!(seen.fought, 0, "{seen:?}");
    assert_eq!(seen.said, 0, "{seen:?}");
    assert!(
        !seen.refused.is_empty() && seen.refused.iter().all(|r| *r == NO_WAY),
        "{seen:?}"
    );
}

#[test]
fn a_fire_on_an_island_is_not_fought_with_water() {
    let (mut w, id, i) = staged(2065, Technique::CarryWater);
    ring_with_gaps(&mut w, &[]);
    finish_staging(&mut w, i, id, false);
    let seen = watch(&mut w, STEPS);
    assert_eq!(seen.fought, 0, "{seen:?}");
    assert_eq!(seen.said, 0, "{seen:?}");
    assert!(
        !seen.refused.is_empty() && seen.refused.iter().all(|r| *r == NO_WAY),
        "{seen:?}"
    );
}

#[test]
fn an_island_with_a_way_to_its_side_is_fought_by_beating() {
    let (mut w, id, i) = staged(2066, Technique::BeatFlames);
    ring_with_gaps(&mut w, &[(-1, 0)]);
    finish_staging(&mut w, i, id, true);
    let seen = watch(&mut w, STEPS);
    assert!(seen.fought > 0 && seen.said > 0, "{seen:?}");
}

#[test]
fn an_island_with_a_way_to_its_side_is_fought_with_water() {
    let (mut w, id, i) = staged(2067, Technique::CarryWater);
    ring_with_gaps(&mut w, &[(-1, 0)]);
    finish_staging(&mut w, i, id, true);
    let seen = watch(&mut w, STEPS);
    assert!(seen.fought > 0 && seen.said > 0, "{seen:?}");
}

/// The only water there is: one pond tile on a patch of ground inside a ring of granite, six
/// tiles from the flame. The flame itself stands in the open with a side the person can reach,
/// so the fight is cut off only by the way to the water. With `causeway` the ring has a gap on
/// the person's side.
fn water_in_a_walled_yard(w: &mut World, causeway: bool) {
    let c = TilePos::new(36, 36, 2);
    for dy in -2..=2i32 {
        for dx in -2..=2i32 {
            let edge = dx.abs() == 2 || dy.abs() == 2;
            if edge && !(causeway && (dx, dy) == (-2, 0)) {
                for z in 0..2 {
                    w.grid.set(
                        c.offset(dx, dy, z),
                        Tile {
                            material: Material::GRANITE,
                            shape: Shape::Wall,
                            flags: TileFlags::NONE,
                        },
                    );
                }
            }
        }
    }
    set_flags(w, c, TileFlags::WATER);
}

#[test]
fn a_fire_is_not_fought_with_water_when_the_only_water_is_cut_off() {
    let (mut w, id, i) = staged(2068, Technique::CarryWater);
    water_in_a_walled_yard(&mut w, false);
    finish_staging(&mut w, i, id, true);
    let seen = watch(&mut w, STEPS);
    assert_eq!(seen.fought, 0, "{seen:?}");
    assert_eq!(seen.said, 0, "{seen:?}");
    assert!(
        !seen.refused.is_empty() && seen.refused.iter().all(|r| *r == NO_WAY),
        "{seen:?}"
    );
}

#[test]
fn a_fire_is_fought_with_water_when_the_water_has_a_way_to_it() {
    let (mut w, id, i) = staged(2069, Technique::CarryWater);
    water_in_a_walled_yard(&mut w, true);
    finish_staging(&mut w, i, id, true);
    let seen = watch(&mut w, STEPS);
    assert!(seen.fought > 0 && seen.said > 0, "{seen:?}");
}
