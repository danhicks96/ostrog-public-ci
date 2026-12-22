//! #1857: the planner asks whether the settlement's people can reach the work, not whether the
//! one tile that marks the settlement can. A wall on that coordinate takes it out of the
//! navigation map, yet the members standing beside it can still walk to the timber, the shore,
//! the herd and the building ground. Each entry point has its control (a walkable marker), the
//! case from the issue (marker blocked, a member beside it) and the case that must stay refused
//! (marker blocked, every member shut in, a stranger from another community outside).

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, CommunityId, TilePos};
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

/// A flat meadow with a settled party of five and no plants.
fn meadow(seed: u64) -> (World, CommunityId, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w.found_party(5);
    w.meta.autoplan = false;
    w.ensure_nav();
    let cid = w.communities[0].id;
    let home = w.communities[0].home;
    (w, cid, home)
}

fn members(w: &World, cid: CommunityId) -> Vec<AgentId> {
    w.communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .members
        .clone()
}

fn put(w: &mut World, id: AgentId, at: TilePos) {
    w.agents.iter_mut().find(|a| a.id == id).unwrap().pos = at;
}

/// The marker tile made solid, the members left standing on open ground beside it: "making only
/// that coordinate solid removes its navigation component".
fn block_marker(w: &mut World, cid: CommunityId, home: TilePos) {
    for (k, m) in members(w, cid).into_iter().enumerate() {
        let at = w.grid.surface(home.x + 2, home.y + k as i32 - 2);
        put(w, m, at);
    }
    w.grid.set(home, Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    assert!(
        nav.component_of(home).is_none(),
        "the marker is out of the map"
    );
    for m in members(w, cid) {
        let at = w.agents.iter().find(|a| a.id == m).unwrap().pos;
        assert!(
            nav.component_of(at).is_some(),
            "a member stands on open ground"
        );
    }
}

/// The marker blocked and every member walled into a cell of their own, with a stranger (of no
/// community) standing out on the open meadow where the work is.
fn shut_in(w: &mut World, cid: CommunityId, home: TilePos) {
    let cell = w.grid.surface(home.x - 12, home.y - 12);
    for dy in -1..=1 {
        for dx in -1..=1 {
            if (dx, dy) != (0, 0) {
                for dz in 0..=1 {
                    w.grid
                        .set(cell.offset(dx, dy, dz), Tile::solid(Material::GRANITE));
                }
            }
        }
    }
    for m in members(w, cid) {
        put(w, m, cell);
    }
    let out = w.grid.surface(home.x + 4, home.y);
    w.spawn_agent(Species::Person, out);
    w.grid.set(home, Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    w.ensure_nav();
    let nav = w.nav.as_ref().unwrap();
    assert!(
        !nav.reach(cell, out),
        "the members cannot get out to the meadow"
    );
    assert!(
        nav.reach(out, home.offset(6, 0, 0)),
        "a stranger can walk it"
    );
}

// ---- timber (`settlement::chop_candidates`) ---------------------------------------------------

fn with_a_tree(seed: u64) -> (World, CommunityId, TilePos, TilePos) {
    let (mut w, cid, home) = meadow(seed);
    let tree = w.grid.surface(home.x + 9, home.y + 3);
    w.plants.push(Plant::new(tree, PlantKind::Tree, 1.0, 7));
    (w, cid, home, tree)
}

#[test]
fn timber_is_a_candidate_with_a_walkable_marker() {
    let (w, _, home, tree) = with_a_tree(18571);
    assert_eq!(
        hf_sim::systems::settlement::chop_candidates(&w, home),
        vec![tree]
    );
}

#[test]
fn timber_is_a_candidate_with_the_marker_blocked_and_a_member_beside_it() {
    let (mut w, cid, home, tree) = with_a_tree(18571);
    block_marker(&mut w, cid, home);
    assert_eq!(
        hf_sim::systems::settlement::chop_candidates(&w, home),
        vec![tree]
    );
}

#[test]
fn timber_only_a_stranger_can_reach_is_no_candidate() {
    let (mut w, cid, home, _) = with_a_tree(18571);
    shut_in(&mut w, cid, home);
    assert!(hf_sim::systems::settlement::chop_candidates(&w, home).is_empty());
}

// ---- the herd (`livestock::plan`) -------------------------------------------------------------

fn with_a_herd(seed: u64) -> (World, CommunityId, TilePos, Vec<AgentId>) {
    let (mut w, cid, home) = meadow(seed);
    let goats: Vec<AgentId> = (0..3)
        .map(|k| {
            w.spawn_agent(
                Species::Goat,
                w.grid.surface(home.x + 5 + 3 * k, home.y + 6),
            )
        })
        .collect();
    for g in &goats {
        w.agents.iter_mut().find(|a| a.id == *g).unwrap().kept = Some(cid);
    }
    (w, cid, home, goats)
}

fn culls(w: &World, goats: &[AgentId]) -> Vec<AgentId> {
    w.designations
        .iter()
        .filter_map(|d| match d.kind {
            DesignationKind::Hunt(id) if goats.contains(&id) => Some(id),
            _ => None,
        })
        .collect()
}

#[test]
fn a_hungry_settlement_culls_a_kept_goat_with_a_walkable_marker() {
    let (mut w, _, home, goats) = with_a_herd(18572);
    hf_sim::livestock::plan(&mut w, home, true);
    assert_eq!(culls(&w, &goats), vec![goats[0]]);
}

#[test]
fn a_hungry_settlement_culls_a_kept_goat_with_the_marker_blocked_and_a_member_beside_it() {
    let (mut w, cid, home, goats) = with_a_herd(18572);
    block_marker(&mut w, cid, home);
    hf_sim::livestock::plan(&mut w, home, true);
    assert_eq!(culls(&w, &goats), vec![goats[0]]);
}

#[test]
fn no_cull_is_ordered_for_goats_only_a_stranger_can_reach() {
    let (mut w, cid, home, goats) = with_a_herd(18572);
    shut_in(&mut w, cid, home);
    hf_sim::livestock::plan(&mut w, home, true);
    assert!(culls(&w, &goats).is_empty());
}

// ---- the irrigation cut (`channels::route`) ---------------------------------------------------

/// A pond at the west and a dry field of twelve tiles at the east, as the irrigation tests have.
fn dry_field(seed: u64) -> (World, CommunityId, TilePos) {
    let (mut w, cid, home) = meadow(seed);
    let mut pond = Vec::new();
    for dx in 0..2 {
        let p = w.grid.surface(home.x - 16 + dx, home.y + 6);
        let mut t = w.grid.get(p);
        t.flags = hf_sim::world::TileFlags(t.flags.0 | hf_sim::world::TileFlags::WATER);
        w.grid.set(p, t);
        pond.push(p);
    }
    w.waters.surveyed = true;
    w.waters.bodies.push(hf_sim::floods::Body {
        tiles: pond.clone(),
        surface: pond[0].z,
        ..Default::default()
    });
    let mut field = Vec::new();
    for dy in 0..3 {
        for dx in 0..4 {
            field.push(w.grid.surface(home.x + 7 + dx, home.y + 5 + dy));
        }
    }
    w.communities
        .iter_mut()
        .find(|c| c.id == cid)
        .unwrap()
        .field_tiles = field;
    (w, cid, home)
}

#[test]
fn a_cut_is_found_with_a_walkable_marker() {
    let (w, cid, _) = dry_field(3252);
    let path = hf_sim::channels::route(&w, cid).expect("a downhill cut from the pond");
    assert!(path.len() >= 10, "len {}", path.len());
}

#[test]
fn the_same_cut_is_found_with_the_marker_blocked_and_a_member_beside_it() {
    let (w0, cid, _) = dry_field(3252);
    let want = hf_sim::channels::route(&w0, cid).expect("a cut with the marker walkable");
    let (mut w, cid, home) = dry_field(3252);
    block_marker(&mut w, cid, home);
    let path = hf_sim::channels::route(&w, cid).expect("a cut a member can walk to");
    assert_eq!(path, want, "the same cut as the marker tile gave");
}

#[test]
fn no_cut_is_found_over_ground_only_a_stranger_can_reach() {
    let (mut w, cid, home) = dry_field(3252);
    shut_in(&mut w, cid, home);
    assert!(hf_sim::channels::route(&w, cid).is_none());
}

// ---- building ground (`houses::new_house`, `settlement::find_flat_area_within`) ---------------

#[test]
fn a_house_site_is_found_with_a_walkable_marker() {
    let (w, _, home) = meadow(18574);
    assert!(hf_sim::houses::new_house(&w, home.offset(-7, -5, 0), home, 4, 2).is_some());
    assert!(hf_sim::systems::settlement::find_flat_area_within(
        &w,
        home.offset(-7, -5, 0),
        3,
        3,
        1,
        12
    )
    .is_some());
}

#[test]
fn a_house_site_is_found_with_the_marker_blocked_and_a_member_beside_it() {
    let (mut w, cid, home) = meadow(18574);
    block_marker(&mut w, cid, home);
    let near = home.offset(-7, -5, 0);
    let plan = hf_sim::houses::new_house(&w, near, home, 4, 2).expect("a house a member can reach");
    let at = plan.floor[0];
    assert!(w.nav.as_ref().unwrap().reach(
        w.agents
            .iter()
            .find(|a| a.id == members(&w, cid)[0])
            .unwrap()
            .pos,
        at
    ));
    let site = hf_sim::systems::settlement::find_flat_area_within(&w, near, 3, 3, 1, 12)
        .expect("flat ground a member can reach");
    assert!(site.dist(near) <= 12);
}

#[test]
fn no_house_site_is_found_on_ground_only_a_stranger_can_reach() {
    let (mut w, cid, home) = meadow(18574);
    shut_in(&mut w, cid, home);
    let near = home.offset(-7, -5, 0);
    assert!(hf_sim::houses::new_house(&w, near, home, 4, 2).is_none());
    assert!(hf_sim::systems::settlement::find_flat_area_within(&w, near, 3, 3, 1, 12).is_none());
}
