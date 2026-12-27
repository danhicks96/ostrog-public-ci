//! #2030, #2031, #2032: three beasts that chose their goal by distance alone, with no thought of
//! whether a way led to it.
//!
//! - The fox took the nearest hare within sixteen tiles; a hare sealed in stone held it off every
//!   hare it could have caught (#2030), and the wolf leader's choice of a deer, then a hare, had
//!   the same shape.
//! - The White Hart picked a tree among the green trees within twenty tiles; one cut off from it
//!   spent the visit, and with eight such trees the step towards the middle the branch keeps for
//!   the no-tree case could never come (#2031).
//! - The cave slime crept to the nearest mushroom or fungus tree within fourteen, and stood
//!   hungry beside one it could reach for as long as a sealed one stood nearer (#2032).
//!
//! Each now chooses among what it can walk to, nearest first (as the grazer's forage does, #2021).
//! Every test drives the live `animals::step` through many fresh decision visits: the beast starts
//! each one idle where it stands, as the rule sees it, and the goal it set is read back.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::structures::StructureKind;
use hf_sim::systems::animals::STRIPE;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

/// A flat empty meadow, no people, no animals, no plants, at dawn on day 0.
fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 5;
    w.rebuild_caches();
    w
}

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

/// Closes the tile `p` in granite on every side and above: a ring three high round it and a
/// stone ceiling over it, so no walk leads in or out.
fn seal(w: &mut World, p: TilePos) {
    for z in p.z..=p.z + 2 {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx, dy) != (0, 0) || z > p.z {
                    w.grid.set(
                        TilePos::new(p.x + dx, p.y + dy, z),
                        Tile::solid(Material::GRANITE),
                    );
                }
            }
        }
    }
}

/// Makes the new walls count: the world's caches and its walking map.
fn settle(w: &mut World) {
    w.rebuild_caches();
    w.ensure_nav();
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A grown animal of `species` at `p`. Spawned before anything else it is agent 0, and so
/// visited on the tick whose stripe is 0.
fn beast(w: &mut World, species: Species, p: TilePos) -> AgentId {
    let id = w.spawn_agent(species, p);
    let i = idx(w, id);
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 3) as i64;
    id
}

fn tree(w: &mut World, p: TilePos) {
    w.plants
        .push(Plant::new(p, PlantKind::Tree, 1.0, (p.x * 7 + p.y) as u32));
}

fn mushroom(w: &mut World, p: TilePos) {
    w.plants.push(Plant::new(
        p,
        PlantKind::Mushroom,
        1.0,
        (p.x * 7 + p.y) as u32,
    ));
}

/// `n` fresh decision visits of the beast `id`: each starts it idle where it began, with no walk
/// in hand, and notes the tile it set out for, `None` if it set no course.
fn visits(w: &mut World, id: AgentId, n: u64) -> Vec<Option<TilePos>> {
    let i = idx(w, id);
    let home = w.agents[i].pos;
    let stripe = (i % STRIPE as usize) as u64;
    (0..n)
        .map(|k| {
            // Clear of the daily tick (breeding and ageing), which would move other beasts.
            w.meta.tick = stripe + STRIPE * (3001 + k);
            let a = &mut w.agents[i];
            a.pos = home;
            a.path.clear();
            a.activity = Activity::Idle;
            a.activity_ticks = 0;
            hf_sim::systems::animals::step(w);
            match w.agents[idx(w, id)].activity {
                Activity::Wandering { to } => Some(to),
                _ => None,
            }
        })
        .collect()
}

#[test]
fn the_sealed_cell_is_cut_off_from_the_ground_round_it() {
    // The fixture: a tile sealed in granite cannot be walked to, one in the open can.
    let mut w = meadow(2030);
    seal(&mut w, at(35, 30));
    settle(&mut w);
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(at(30, 30), at(35, 30)), "sealed");
    assert!(nav.reach(at(30, 30), at(30, 42)), "open");
}

// ---- #2030: the fox ----

#[test]
fn a_fox_goes_for_the_hare_it_can_reach_not_the_nearer_one_sealed_away() {
    // The issue's case: a hare sealed in stone five tiles off and a second in the open twelve.
    let mut w = meadow(2030);
    let fox = beast(&mut w, Species::Fox, at(30, 30));
    beast(&mut w, Species::Hare, at(35, 30));
    beast(&mut w, Species::Hare, at(30, 42));
    seal(&mut w, at(35, 30));
    settle(&mut w);
    let goals = visits(&mut w, fox, 60);
    assert!(
        goals.iter().all(|g| *g == Some(at(30, 42))),
        "every visit sets out for the hare in the open: {goals:?}"
    );
}

#[test]
fn a_fox_with_only_a_sealed_hare_does_not_set_its_course_for_it() {
    let mut w = meadow(2030);
    let fox = beast(&mut w, Species::Fox, at(30, 30));
    beast(&mut w, Species::Hare, at(35, 30));
    seal(&mut w, at(35, 30));
    settle(&mut w);
    let goals = visits(&mut w, fox, 60);
    assert!(
        goals.iter().all(|g| *g != Some(at(35, 30))),
        "never for the sealed hare: {goals:?}"
    );
}

#[test]
fn a_fox_still_goes_for_the_nearest_of_two_hares_it_can_reach() {
    // The control: nothing is sealed, so the choice is the one it always was, the nearest.
    let mut w = meadow(2030);
    let fox = beast(&mut w, Species::Fox, at(30, 30));
    beast(&mut w, Species::Hare, at(35, 30));
    beast(&mut w, Species::Hare, at(30, 42));
    settle(&mut w);
    let goals = visits(&mut w, fox, 60);
    assert!(
        goals.iter().all(|g| *g == Some(at(35, 30))),
        "every visit sets out for the nearer hare: {goals:?}"
    );
}

#[test]
fn a_hare_behind_a_wall_it_can_walk_round_is_still_hunted() {
    // A wall the fox cannot see through but can walk round the end of: reachable, so as before.
    let mut w = meadow(2030);
    let fox = beast(&mut w, Species::Fox, at(30, 30));
    beast(&mut w, Species::Hare, at(38, 30));
    for y in 24..=36 {
        for z in 2..=4 {
            w.grid
                .set(TilePos::new(34, y, z), Tile::solid(Material::GRANITE));
        }
    }
    settle(&mut w);
    assert!(w.nav.as_ref().unwrap().reach(at(30, 30), at(38, 30)));
    let goals = visits(&mut w, fox, 60);
    assert!(
        goals.iter().all(|g| *g == Some(at(38, 30))),
        "every visit sets out for the hare round the wall: {goals:?}"
    );
}

// ---- #2030: the wolf leader ----

#[test]
fn a_wolf_leader_goes_for_the_hare_it_can_reach_not_a_deer_sealed_away() {
    // A deer sealed in stone ten tiles off, a hare in the open fifteen: the deer's roll (three
    // times in ten) no longer spends the turn on the deer.
    let mut w = meadow(2030);
    let wolf = beast(&mut w, Species::Wolf, at(30, 30));
    beast(&mut w, Species::Deer, at(40, 30));
    beast(&mut w, Species::Hare, at(30, 45));
    seal(&mut w, at(40, 30));
    settle(&mut w);
    let goals = visits(&mut w, wolf, 100);
    assert!(
        goals.iter().all(|g| *g == Some(at(30, 45))),
        "every visit sets out for the hare in the open: {goals:?}"
    );
}

#[test]
fn a_wolf_leader_goes_for_the_hare_it_can_reach_not_a_nearer_one_sealed_away() {
    // No deer: the hares alone, one sealed in stone six tiles off, the other in the open twelve.
    let mut w = meadow(2030);
    let wolf = beast(&mut w, Species::Wolf, at(30, 30));
    beast(&mut w, Species::Hare, at(36, 30));
    beast(&mut w, Species::Hare, at(30, 42));
    seal(&mut w, at(36, 30));
    settle(&mut w);
    let goals = visits(&mut w, wolf, 60);
    assert!(
        goals.iter().all(|g| *g == Some(at(30, 42))),
        "every visit sets out for the hare in the open: {goals:?}"
    );
}

#[test]
fn a_wolf_leader_still_goes_for_a_deer_it_can_reach() {
    // The control: the same deer in the open is still gone after on some visits, and no visit
    // is spent.
    let mut w = meadow(2030);
    let wolf = beast(&mut w, Species::Wolf, at(30, 30));
    beast(&mut w, Species::Deer, at(40, 30));
    beast(&mut w, Species::Hare, at(30, 45));
    settle(&mut w);
    let goals = visits(&mut w, wolf, 100);
    let deer = goals.iter().filter(|g| **g == Some(at(40, 30))).count();
    let hare = goals.iter().filter(|g| **g == Some(at(30, 45))).count();
    assert!(deer >= 10, "it goes after the deer on some visits: {deer}");
    assert_eq!(deer + hare, 100, "and every visit has one of the two");
}

// ---- #2031: the White Hart ----

/// Eight trees in two rows north of a Hart at (30, 30), each far enough from the next to be
/// sealed alone, and clear of the ground its step towards the middle lands on (x 30 to 38, y 30
/// to 38).
fn eight_trees() -> Vec<TilePos> {
    [20, 25]
        .iter()
        .flat_map(|&y| [22, 26, 30, 34].iter().map(move |&x| at(x, y)))
        .collect()
}

#[test]
fn a_hart_picks_no_tree_cut_off_from_it_and_takes_its_step_instead() {
    // One tree, sealed: the pick used to fall on it one visit in eight and spend the visit.
    let mut w = meadow(2031);
    let hart = beast(&mut w, Species::Hart, at(30, 30));
    tree(&mut w, at(44, 30));
    seal(&mut w, at(44, 30));
    settle(&mut w);
    let goals = visits(&mut w, hart, 96);
    assert!(
        goals.iter().all(|g| g.is_some()),
        "no visit is left without a goal: {} of 96 were",
        goals.iter().filter(|g| g.is_none()).count()
    );
    assert!(
        goals.iter().all(|g| *g != Some(at(44, 30))),
        "and none is the sealed tree"
    );
}

#[test]
fn a_hart_whose_every_tree_is_cut_off_still_takes_its_step_to_the_middle() {
    // Eight trees, each sealed: the pick could never come up empty, so the step towards the
    // middle never came, on any visit.
    let mut w = meadow(2031);
    let hart = beast(&mut w, Species::Hart, at(30, 30));
    let trees = eight_trees();
    for &t in &trees {
        tree(&mut w, t);
        seal(&mut w, t);
    }
    settle(&mut w);
    let goals = visits(&mut w, hart, 48);
    assert!(
        goals.iter().all(|g| g.is_some()),
        "every visit has a goal: {} of 48 had none",
        goals.iter().filter(|g| g.is_none()).count()
    );
    assert!(
        goals.iter().flatten().all(|g| !trees.contains(g)),
        "and none is a sealed tree"
    );
}

#[test]
fn a_hart_still_picks_among_the_trees_it_can_reach() {
    // The control: eight trees in the open are all candidates, so every visit picks one.
    let mut w = meadow(2031);
    let hart = beast(&mut w, Species::Hart, at(30, 30));
    let trees = eight_trees();
    for &t in &trees {
        tree(&mut w, t);
    }
    settle(&mut w);
    let goals = visits(&mut w, hart, 48);
    assert!(
        goals.iter().flatten().all(|g| trees.contains(g)) && goals.iter().all(|g| g.is_some()),
        "every visit picks one of the open trees: {goals:?}"
    );
}

#[test]
fn a_hart_with_four_trees_open_and_four_sealed_picks_only_the_open_ones() {
    let mut w = meadow(2031);
    let hart = beast(&mut w, Species::Hart, at(30, 30));
    let open: Vec<TilePos> = [22, 26, 30, 34].iter().map(|&x| at(x, 20)).collect();
    let shut: Vec<TilePos> = [22, 26, 30, 34].iter().map(|&x| at(x, 25)).collect();
    for &t in &open {
        tree(&mut w, t);
    }
    for &t in &shut {
        tree(&mut w, t);
        seal(&mut w, t);
    }
    settle(&mut w);
    let goals = visits(&mut w, hart, 96);
    assert!(
        goals.iter().flatten().all(|g| !shut.contains(g)),
        "never a sealed tree"
    );
    assert!(
        goals.iter().flatten().any(|g| open.contains(g)),
        "and an open one on some visits"
    );
    assert!(goals.iter().all(|g| g.is_some()), "with no visit spent");
}

// ---- #2032: the cave slime ----

/// A tile of the dark hall the slime lives in.
fn below(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, -6)
}

/// A flat hall in the rock with no lamp in it. A slime does not set out for lit ground (#1665),
/// and all ground under the sky counts as lit, so its forage is staged here, not in the meadow.
fn dark_hall(seed: u64) -> World {
    let mut w = meadow(seed);
    for x in 22..=44 {
        for y in 22..=48 {
            let p = below(x, y);
            w.grid
                .set(p.offset(0, 0, -1), Tile::solid(Material::GRANITE));
            w.grid.set(p, Tile::AIR);
            w.grid
                .set(p.offset(0, 0, 1), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    hf_sim::underground::rebuild_lights(&mut w);
    assert!(
        hf_sim::underground::firelight_at(&w, below(30, 30)) <= 0.1,
        "the hall is dark"
    );
    w
}

/// A slime hungry (0.2 against the coded 0.6) at `p`.
fn hungry_slime(w: &mut World, p: TilePos) -> AgentId {
    let id = beast(w, Species::Slime, p);
    let i = idx(w, id);
    w.agents[i].needs.hunger = 0.2;
    id
}

#[test]
fn a_hungry_slime_creeps_to_the_mushroom_it_can_reach_not_the_nearer_one_sealed_away() {
    // The issue's case: a mushroom sealed in stone five tiles off, the other in the open twelve.
    // It moves one turn in two, so about half the visits set out; none used to.
    let mut w = dark_hall(2032);
    let slime = hungry_slime(&mut w, below(30, 30));
    mushroom(&mut w, below(35, 30));
    mushroom(&mut w, below(30, 42));
    seal(&mut w, below(35, 30));
    settle(&mut w);
    let goals = visits(&mut w, slime, 100);
    let went = goals.iter().filter(|g| **g == Some(below(30, 42))).count();
    assert!(
        went >= 25,
        "it set out for the reachable one on {went} of 100"
    );
    assert!(
        goals.iter().all(|g| *g != Some(below(35, 30))),
        "and never for the sealed one"
    );
}

#[test]
fn a_hungry_slime_with_only_a_sealed_mushroom_does_not_set_its_course_for_it() {
    let mut w = dark_hall(2032);
    let slime = hungry_slime(&mut w, below(30, 30));
    mushroom(&mut w, below(35, 30));
    seal(&mut w, below(35, 30));
    settle(&mut w);
    let goals = visits(&mut w, slime, 100);
    assert!(
        goals.iter().all(|g| g.is_none()),
        "nothing to creep to: {goals:?}"
    );
}

#[test]
fn a_hungry_slime_still_creeps_to_the_nearest_of_two_mushrooms_it_can_reach() {
    // The control: nothing is sealed, so the choice is the nearest, as it always was.
    let mut w = dark_hall(2032);
    let slime = hungry_slime(&mut w, below(30, 30));
    mushroom(&mut w, below(35, 30));
    mushroom(&mut w, below(30, 42));
    settle(&mut w);
    let goals = visits(&mut w, slime, 100);
    let near = goals.iter().filter(|g| **g == Some(below(35, 30))).count();
    assert!(near >= 25, "it set out for the near one on {near} of 100");
    assert!(
        goals.iter().all(|g| *g != Some(below(30, 42))),
        "and never for the far one while the near one stands"
    );
}

#[test]
fn a_hungry_slime_passes_over_a_lit_mushroom_for_a_dark_one_further_off() {
    // A slime does not set out for lit ground (#1665). The nearest mushroom was chosen first and
    // its light looked at after, so a lamp beside it left the slime hungry with food in the dark.
    let mut w = dark_hall(2032);
    let slime = hungry_slime(&mut w, below(30, 30));
    mushroom(&mut w, below(34, 30));
    mushroom(&mut w, below(30, 37));
    w.place_structure(
        StructureKind::Lamp,
        below(37, 30),
        Material::STONE_BLOCK,
        true,
    );
    settle(&mut w);
    hf_sim::underground::rebuild_lights(&mut w);
    let light = |p| hf_sim::underground::firelight_at(&w, p);
    assert!(light(below(34, 30)) > 0.1, "the near one is lit");
    assert!(light(below(30, 37)) <= 0.1, "the far one is in the dark");
    assert!(light(below(30, 30)) <= 0.1, "and so is the slime");
    let goals = visits(&mut w, slime, 100);
    let went = goals.iter().filter(|g| **g == Some(below(30, 37))).count();
    assert!(went >= 25, "it set out for the dark one on {went} of 100");
    assert!(
        goals.iter().all(|g| *g != Some(below(34, 30))),
        "and never for the lit one"
    );
}
