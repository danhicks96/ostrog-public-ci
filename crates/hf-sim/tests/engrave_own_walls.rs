//! #1774: a settlement carves its history into its own house walls, not into a wall of another
//! living settlement that happens to stand nearer. A wall of a settlement that has been left empty
//! (a ruin) is still on the table; carving there, or by agreement, is not what this changes.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::mind::techniques::{Learned, Technique};
use hf_sim::mind::Skill;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material as M;
use hf_sim::World;

/// Two settlements on flat ground. The first has its home at (30, 30) and, if `own` is a wall
/// material, a house at x 36..43 of that; the second, a neighbour whose stone-block house is nearer
/// the first's home, at x 22..29, with two people. Returns the world and both community ids.
fn two(seed: u64, own: Option<M>) -> (World, CommunityId, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    if let Some(wall) = own {
        w.build_house(36, 24, 7, 6, 1, wall, M::STONE_BLOCK);
    }
    w.build_house(22, 31, 7, 6, 1, M::STONE_BLOCK, M::STONE_BLOCK);
    w.rebuild_caches();
    let ids = w.found_party(4);
    let a = w
        .agents
        .iter()
        .find(|x| x.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    for x in w.agents.iter_mut() {
        x.techniques
            .list
            .retain(|k| !hf_sim::mind::techniques::CRAFTS.contains(&k.technique));
    }
    w.meta.autoplan = true;
    if own.is_some() {
        w.communities[0].house_sites.push(TilePos::new(36, 24, 2));
    }
    w.place_structure(
        StructureKind::Smelter,
        TilePos::new(33, 30, 2),
        M::STONE_BLOCK,
        true,
    );
    let b = w.found_community(TilePos::new(25, 40, 2));
    w.arrive_party(2, TilePos::new(25, 40, 2), Some(b));
    let k = w.communities.iter().position(|c| c.id == b).unwrap();
    w.communities[k].house_sites.push(TilePos::new(22, 31, 2));
    w.ensure_nav();
    (w, a, b)
}

fn home(w: &World, c: CommunityId) -> TilePos {
    w.communities.iter().find(|x| x.id == c).unwrap().home
}

/// Agent `i` is a seasoned, old smelter: the craft would die with them.
fn make_old_smelter(w: &mut World, i: usize) {
    let now = w.meta.tick;
    w.agents[i]
        .techniques
        .learn(Technique::Smelting, Learned::Past, 0.6, now);
    w.agents[i].born = -((60 * TICKS_PER_YEAR) as i64);
    for _ in 0..400 {
        w.agents[i].skills.practise(Skill::Construction, 1.0);
    }
}

#[test]
fn with_no_wall_of_their_own_a_settlement_does_not_borrow_a_neighbours() {
    // Their one house is of sod, which takes no carving; the neighbour's is block.
    let (w, a, _) = two(61218, Some(M::SOIL));
    assert_eq!(hf_sim::engrave::wall_to_carve(&w, a, home(&w, a), 40), None);
}

#[test]
fn a_nearer_neighbours_wall_does_not_win_over_their_own() {
    let (w, a, b) = two(61219, Some(M::STONE_BLOCK));
    let own = hf_sim::engrave::wall_to_carve(&w, a, home(&w, a), 40).expect("their own wall");
    assert!(own.x >= 36, "a wall of their own house, at {own:?}");
    let theirs = hf_sim::engrave::wall_to_carve(&w, b, home(&w, a), 40).expect("the neighbour's");
    assert!(
        theirs.x <= 28,
        "the neighbour's wall is the nearer, at {theirs:?}"
    );
}

#[test]
fn the_neighbour_carves_its_own_wall_all_the_same() {
    let (w, _, b) = two(61220, Some(M::SOIL));
    let wall = hf_sim::engrave::wall_to_carve(&w, b, home(&w, b), 40).expect("its own wall");
    assert!(wall.x <= 28, "{wall:?}");
}

#[test]
fn nobody_has_a_wall_to_carve_when_none_stands() {
    let (mut w, a, b) = two(61221, Some(M::SOIL));
    // The neighbour's house goes the same way: sod.
    for y in 31..37 {
        for x in 22..29 {
            let p = TilePos::new(x, y, 2);
            if w.grid.get(p).shape == hf_sim::world::Shape::Wall {
                w.grid.set(p, hf_sim::world::Tile::solid(M::SOIL));
            }
        }
    }
    w.rebuild_caches();
    assert_eq!(hf_sim::engrave::wall_to_carve(&w, a, home(&w, a), 40), None);
    assert_eq!(hf_sim::engrave::wall_to_carve(&w, b, home(&w, b), 40), None);
}

#[test]
fn a_ruin_is_still_a_wall_to_carve() {
    let (mut w, a, b) = two(61222, Some(M::SOIL));
    let k = w.communities.iter().position(|c| c.id == b).unwrap();
    w.communities[k].dissolved = true;
    let wall = hf_sim::engrave::wall_to_carve(&w, a, home(&w, a), 40).expect("the ruin's wall");
    assert!(wall.x <= 28, "{wall:?}");
}

#[test]
fn a_carving_is_not_proposed_on_the_strength_of_a_neighbours_wall() {
    let (mut w, _, _) = two(61223, Some(M::SOIL));
    make_old_smelter(&mut w, 0);
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(&mut w);
    assert!(
        !w.projects
            .iter()
            .any(|p| p.kind == hf_sim::project::ProjectKind::Carve),
        "no wall of theirs to carve, so no carving proposed"
    );
}

#[test]
fn a_carving_is_proposed_when_their_own_wall_stands() {
    let (mut w, _, _) = two(61224, Some(M::STONE_BLOCK));
    make_old_smelter(&mut w, 0);
    let day = w.meta.tick / TICKS_PER_DAY + 1;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(&mut w);
    assert!(w
        .projects
        .iter()
        .any(|p| p.kind == hf_sim::project::ProjectKind::Carve));
}
