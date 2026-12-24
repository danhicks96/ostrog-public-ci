//! #1943: the quarry stops cutting a gallery once a community's stores hold 24 stone. That count
//! took in every stack within thirty tiles of home, whoever's it was nearer to, while every other
//! count of what a community holds leaves out what lies nearer another standing community's
//! home. A camp planted beside a settlement with a stack of its stone stopped cutting its own.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::{Designation, DesignationKind, Requirement};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const PARENT_HOME: TilePos = TilePos::new(14, 30, 2);
const CHILD_HOME: TilePos = TilePos::new(34, 30, 2);
const SITE: TilePos = TilePos::new(34, 40, 2);

/// Two standing communities twenty tiles apart on flat ground over granite. The child's quarry
/// shaft is already open from the surface to the foot of its gallery (level 0, where harder
/// stone was found), and it has no hearth and no stone of its own.
fn camps(seed: u64) -> (World, CommunityId, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.grid.soil.clear();
    w.plants.clear();
    w.items.clear();
    for y in 0..64 {
        for x in 0..64 {
            for z in -8..=0 {
                w.grid
                    .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
            }
        }
    }
    w.meta.founding_site = PARENT_HOME;
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let parent = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let child = w.found_community(CHILD_HOME);
    w.arrive_party(8, CHILD_HOME, Some(child));
    w.items.clear();
    // The open shaft at the quarry's site: the ground tile and the one under it.
    for z in 0..=1 {
        w.grid.set(TilePos::new(SITE.x, SITE.y, z), Tile::AIR);
    }
    let site = SITE;
    let c = w.communities.iter_mut().find(|c| c.id == child).unwrap();
    c.quarry_site = Some(site);
    c.mine = Some(hf_sim::delving::Mine {
        site,
        foot: TilePos::new(site.x, site.y, 0),
        seek: None,
        cut: Vec::new(),
        deep: false,
        stone_level: Some(0),
        rest_until: u64::MAX,
        look: None,
        chose: None,
    });
    // A wall the child means to build of stone, with forty blocks still to come: the planner
    // calls for the quarry while its stores hold fewer than that, so it is the quarry's own
    // twenty-four that decides whether the gallery is cut (without it the planner stops calling
    // for stone at four, and a test of the stock would be a test of that).
    let did = w.alloc_designation_id();
    w.designations.push(Designation {
        id: did,
        kind: DesignationKind::BuildWall(Material::GRANITE),
        pos: TilePos::new(CHILD_HOME.x + 3, CHILD_HOME.y - 6, 2),
        requirements: vec![Requirement {
            kind: ItemKind::StoneBlock,
            needed: 40,
            delivered: 0,
            material: Material::AIR,
            want: None,
            quality: 0.0,
            lots: Vec::new(),
        }],
        work_left: 400,
        work_total: 400,
        max_workers: 2,
        priority: 5,
        created: w.tick(),
        failures: 0,
        done: false,
        community: Some(child),
        owner: None,
    });
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.ensure_nav();
    (w, parent, child)
}

fn stack(w: &mut World, n: u32, at: TilePos) {
    w.create_item(ItemKind::RoughStone, n, ItemPlace::Ground(at), 0.6, "test");
}

/// The gallery cuts the child's planner posts after one hourly pass.
fn gallery_orders(w: &mut World, who: CommunityId) -> usize {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
    w.designations
        .iter()
        .filter(|d| !d.done && d.community == Some(who) && d.kind == DesignationKind::Mine)
        .count()
}

/// Control: with no stone lying anywhere the child cuts its gallery.
#[test]
fn a_camp_with_no_stone_cuts_its_gallery() {
    let (mut w, _, child) = camps(1943);
    assert_eq!(gallery_orders(&mut w, child), 3);
}

/// The fault: a stack lying at the parent's home, nearer the parent than the child, is the
/// parent's stone and no reason for the child to stop cutting.
#[test]
fn a_stack_at_the_neighbours_home_does_not_stop_the_gallery() {
    let (mut w, _, child) = camps(1943);
    stack(&mut w, 24, PARENT_HOME);
    assert_eq!(gallery_orders(&mut w, child), 3);
}

/// The same for a stack nearer the neighbour than the child's own home but still within the
/// quarry's thirty tiles, and for a sum of such stacks.
#[test]
fn stacks_nearer_the_neighbour_do_not_add_up_to_the_child_s_stock() {
    let (mut w, _, child) = camps(1943);
    stack(&mut w, 12, PARENT_HOME.offset(3, 0, 0));
    stack(&mut w, 12, PARENT_HOME.offset(0, 4, 0));
    assert_eq!(gallery_orders(&mut w, child), 3);
}

/// The child's own stone still counts: a stack by its home stops the gallery.
#[test]
fn a_stack_at_its_own_home_stops_the_gallery() {
    let (mut w, _, child) = camps(1943);
    stack(&mut w, 24, CHILD_HOME);
    assert_eq!(gallery_orders(&mut w, child), 0);
}

/// Its own stone and the neighbour's are told apart: two by its own home with a full stack
/// nearer the neighbour is two, not the twenty-six that would stop the gallery.
#[test]
fn its_own_stone_and_the_neighbours_are_not_summed() {
    let (mut w, _, child) = camps(1943);
    stack(&mut w, 2, CHILD_HOME);
    stack(&mut w, 24, PARENT_HOME);
    assert_eq!(gallery_orders(&mut w, child), 3);
}

/// Control: stone a unit short of the limit by its own home does not stop the gallery either.
#[test]
fn a_stack_short_of_the_limit_at_its_own_home_leaves_the_gallery_cut() {
    let (mut w, _, child) = camps(1943);
    stack(&mut w, 23, CHILD_HOME);
    assert_eq!(gallery_orders(&mut w, child), 3);
}

/// A stack halfway between the two homes is as near one as the other, and counts for both, as
/// in the ordinary count of what a community holds.
#[test]
fn a_stack_midway_between_the_homes_counts_for_both() {
    let (mut w, _, child) = camps(1943);
    stack(&mut w, 24, TilePos::new(24, 30, 2));
    assert_eq!(gallery_orders(&mut w, child), 0);
}

/// The neighbour's own quarry is read the same way from its side: its stack at the child's home
/// is the child's, and stops nothing of the neighbour's.
#[test]
fn a_dissolved_neighbour_holds_no_stone() {
    let (mut w, parent, child) = camps(1943);
    w.communities
        .iter_mut()
        .find(|c| c.id == parent)
        .unwrap()
        .dissolved = true;
    stack(&mut w, 24, PARENT_HOME);
    assert_eq!(
        gallery_orders(&mut w, child),
        0,
        "with no one else standing it is within the child's reach and counts"
    );
}

/// The radius is the quarry's own thirty tiles, kept as it was: a stack thirty tiles from the
/// child's home (and no nearer the neighbour) still counts and stops the gallery.
#[test]
fn a_stack_thirty_tiles_out_still_counts() {
    let (mut w, _, child) = camps(1943);
    let at = TilePos::new(CHILD_HOME.x, CHILD_HOME.y + 30, CHILD_HOME.z);
    assert_eq!(CHILD_HOME.dist(at), 30);
    stack(&mut w, 24, at);
    assert_eq!(gallery_orders(&mut w, child), 0);
}

/// Control: one tile past it is outside the radius and counts for nothing, so the count was not
/// widened to the forty-five tiles of the ordinary store (and the stack is no nearer the
/// neighbour either, so it is the radius alone that leaves it out).
#[test]
fn a_stack_thirty_one_tiles_out_is_outside_the_radius() {
    let (mut w, _, child) = camps(1943);
    let at = TilePos::new(CHILD_HOME.x, CHILD_HOME.y + 31, CHILD_HOME.z);
    assert_eq!(CHILD_HOME.dist(at), 31);
    assert!(
        CHILD_HOME.dist(at) <= PARENT_HOME.dist(at),
        "not nearer the neighbour"
    );
    stack(&mut w, 24, at);
    assert_eq!(gallery_orders(&mut w, child), 3);
}
