//! #2071: the settlement planner posts a craft order at a station a worker can reach.
//!
//! Two sites in the planner took the first finished station of a recipe's kind in the structures
//! list, held by the community, with no thought of whether anyone could walk to it: the wants
//! loop (`plan_community`) and the orders for what open building work is waiting on
//! (`building_chain`). A bench sealed in stone that stood first in the list took every order,
//! no worker could plan it, it was set aside after its failures, and the next pass posted the
//! same order at the same bench, while a second bench standing open was never used.
//!
//! Each site now takes the first finished station it can reach from the community's home, and
//! posts nothing when none can be reached. The tests drive the live planner through
//! `settlement::step`, with the sealed station placed first in the list.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::ThoughtKind;
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{recipes, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn valley(seed: u64) -> (World, CommunityId) {
    valley_of(seed, 4)
}

/// The workshops and the wants loop of the planner start at eight people.
fn valley_of(seed: u64, people: usize) -> (World, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 7;
    w.rebuild_caches();
    let ids = w.found_party(people);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.meta.autoplan = true;
    w.ensure_nav();
    (w, cid)
}

/// A morning on which the planner marks out a house, then two planner passes.
fn a_morning(w: &mut World, cid: CommunityId) {
    let tick = w.meta.tick;
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        a.thoughts.add(ThoughtKind::SleptRough, tick, None);
    }
    let day = w.meta.tick / TICKS_PER_DAY;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(w);
    for _ in 0..2 {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        hf_sim::systems::settlement::step(w);
    }
}

fn pass(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
}

fn station(w: &mut World, kind: StructureKind, at: TilePos) {
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind,
        pos: at,
        material: Material::WOOD,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
}

/// Granite on the eight sides of `p`, two high: the tile itself is open ground no walk reaches.
fn seal(w: &mut World, p: TilePos) {
    for z in 2..=3 {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if (dx, dy) != (0, 0) {
                    w.grid.set(
                        TilePos::new(p.x + dx, p.y + dy, z),
                        Tile::solid(Material::GRANITE),
                    );
                }
            }
        }
    }
}

fn crafts_of(w: &World, recipe: u8) -> Vec<TilePos> {
    w.designations
        .iter()
        .filter(|d| !d.done && d.kind == DesignationKind::Craft(recipe))
        .map(|d| d.pos)
        .collect()
}

fn home(w: &World, cid: CommunityId) -> TilePos {
    w.communities.iter().find(|c| c.id == cid).unwrap().home
}

/// Two benches of one kind, the sealed one first in the list and the open one second, both held
/// by the community; the first is sealed in granite.
fn sealed_then_open(w: &mut World, cid: CommunityId, kind: StructureKind) -> (TilePos, TilePos) {
    let h = home(w, cid);
    let sealed = h.offset(10, 0, 0);
    let open = h.offset(0, 6, 0);
    w.designations
        .retain(|d| !matches!(d.kind, DesignationKind::BuildStructure(k, _) if k == kind));
    station(w, kind, sealed);
    station(w, kind, open);
    seal(w, sealed);
    w.rebuild_caches();
    w.ensure_nav();
    (sealed, open)
}

fn reaches(w: &World, cid: CommunityId, p: TilePos) -> bool {
    let h = home(w, cid);
    w.nav.as_ref().is_some_and(|nav| nav.reach(h, p))
}

// -- the orders for what building waits on (`building_chain`) --

#[test]
fn the_fixture_has_a_sealed_bench_and_an_open_one() {
    let (mut w, cid) = valley(6711);
    a_morning(&mut w, cid);
    let (sealed, open) = sealed_then_open(&mut w, cid, StructureKind::CarpenterBench);
    assert!(
        !reaches(&w, cid, sealed),
        "nothing walks to the sealed bench"
    );
    assert!(reaches(&w, cid, open), "the other stands in the open");
    let first = w
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::CarpenterBench && s.progress >= 1.0)
        .map(|s| s.pos);
    assert_eq!(first, Some(sealed), "the sealed bench is first in the list");
}

#[test]
fn sawing_is_ordered_at_the_open_bench_when_the_first_is_sealed_in() {
    let (mut w, cid) = valley(6711);
    a_morning(&mut w, cid);
    let (sealed, open) = sealed_then_open(&mut w, cid, StructureKind::CarpenterBench);
    let h = home(&w, cid);
    w.create_item_of(
        ItemKind::Log,
        Material::WOOD,
        8,
        ItemPlace::Ground(h),
        0.6,
        "test",
    );
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = crafts_of(&w, recipes::PLANK);
    assert!(!at.is_empty(), "a plank order is posted: {at:?}");
    assert!(
        at.iter().all(|p| *p == open),
        "every one at the open bench {open:?}, not the sealed one {sealed:?}: {at:?}"
    );
}

#[test]
fn nothing_is_ordered_when_every_bench_of_the_kind_is_sealed_in() {
    let (mut w, cid) = valley(6711);
    a_morning(&mut w, cid);
    let (sealed, open) = sealed_then_open(&mut w, cid, StructureKind::CarpenterBench);
    seal(&mut w, open);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!reaches(&w, cid, open) && !reaches(&w, cid, sealed));
    let h = home(&w, cid);
    w.create_item_of(
        ItemKind::Log,
        Material::WOOD,
        8,
        ItemPlace::Ground(h),
        0.6,
        "test",
    );
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = crafts_of(&w, recipes::PLANK);
    assert!(
        at.is_empty(),
        "no order for a bench nobody can reach: {at:?}"
    );
}

#[test]
fn sawing_is_ordered_at_the_first_bench_when_it_stands_open() {
    // Control: the first station in the list, standing open, is still the one used.
    let (mut w, cid) = valley(6711);
    a_morning(&mut w, cid);
    let h = home(&w, cid);
    let (first, second) = (h.offset(0, 6, 0), h.offset(6, 0, 0));
    w.designations.retain(|d| {
        !matches!(
            d.kind,
            DesignationKind::BuildStructure(StructureKind::CarpenterBench, _)
        )
    });
    station(&mut w, StructureKind::CarpenterBench, first);
    station(&mut w, StructureKind::CarpenterBench, second);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(reaches(&w, cid, first) && reaches(&w, cid, second));
    w.create_item_of(
        ItemKind::Log,
        Material::WOOD,
        8,
        ItemPlace::Ground(h),
        0.6,
        "test",
    );
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = crafts_of(&w, recipes::PLANK);
    assert!(!at.is_empty(), "a plank order is posted: {at:?}");
    assert!(at.iter().all(|p| *p == first), "{at:?}");
}

// -- the wants loop (`plan_community`) --

#[test]
fn a_hide_is_ordered_tanned_at_the_open_workbench_when_the_first_is_sealed_in() {
    let (mut w, cid) = valley_of(6712, 8);
    let kind = hf_sim::work::recipes::recipe(recipes::LEATHER).station;
    let h = home(&w, cid);
    let (sealed, open) = (h.offset(10, 0, 0), h.offset(0, 6, 0));
    station(&mut w, kind, sealed);
    station(&mut w, kind, open);
    seal(&mut w, sealed);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!reaches(&w, cid, sealed) && reaches(&w, cid, open));
    w.create_item(ItemKind::Hide, 2, ItemPlace::Ground(h), 0.6, "test");
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = crafts_of(&w, recipes::LEATHER);
    assert!(!at.is_empty(), "a tanning order is posted: {at:?}");
    assert!(
        at.iter().all(|p| *p == open),
        "every one at the open station {open:?}, not the sealed one {sealed:?}: {at:?}"
    );
}

#[test]
fn no_hide_is_ordered_tanned_when_every_workbench_is_sealed_in() {
    let (mut w, cid) = valley_of(6712, 8);
    let kind = hf_sim::work::recipes::recipe(recipes::LEATHER).station;
    let h = home(&w, cid);
    let (a, b) = (h.offset(10, 0, 0), h.offset(0, 10, 0));
    station(&mut w, kind, a);
    station(&mut w, kind, b);
    seal(&mut w, a);
    seal(&mut w, b);
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!reaches(&w, cid, a) && !reaches(&w, cid, b));
    w.create_item(ItemKind::Hide, 2, ItemPlace::Ground(h), 0.6, "test");
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = crafts_of(&w, recipes::LEATHER);
    assert!(
        at.is_empty(),
        "no tanning order at a bench nobody can reach: {at:?}"
    );
}

#[test]
fn a_hide_is_ordered_tanned_at_the_first_workbench_when_it_stands_open() {
    // Control for the wants loop.
    let (mut w, cid) = valley_of(6712, 8);
    let kind = hf_sim::work::recipes::recipe(recipes::LEATHER).station;
    let h = home(&w, cid);
    let (first, second) = (h.offset(0, 6, 0), h.offset(6, 0, 0));
    station(&mut w, kind, first);
    station(&mut w, kind, second);
    w.rebuild_caches();
    w.ensure_nav();
    w.create_item(ItemKind::Hide, 2, ItemPlace::Ground(h), 0.6, "test");
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = crafts_of(&w, recipes::LEATHER);
    assert!(!at.is_empty(), "a tanning order is posted: {at:?}");
    assert!(at.iter().all(|p| *p == first), "{at:?}");
}

#[test]
fn a_hide_is_ordered_tanned_when_only_the_home_tile_is_shut_in() {
    let (mut w, cid) = valley_of(6712, 8);
    let kind = hf_sim::work::recipes::recipe(recipes::LEATHER).station;
    let h = home(&w, cid);
    let bench = h.offset(0, 8, 0);
    station(&mut w, kind, bench);
    seal(&mut w, h);
    for (k, a) in w
        .agents
        .iter_mut()
        .filter(|a| a.community == Some(cid))
        .enumerate()
    {
        a.pos = h.offset(4 + k as i32 % 4, 4 + k as i32 / 4, 0);
        a.from = a.pos;
        a.path.clear();
    }
    w.rebuild_caches();
    w.ensure_nav();
    assert!(!reaches(&w, cid, bench), "no way from the home itself");
    let hides = h.offset(0, 6, 0);
    w.create_item(ItemKind::Hide, 2, ItemPlace::Ground(hides), 0.6, "test");
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = crafts_of(&w, recipes::LEATHER);
    assert!(!at.is_empty(), "a tanning order is posted: {at:?}");
    assert!(at.iter().all(|p| *p == bench), "{at:?}");
}
