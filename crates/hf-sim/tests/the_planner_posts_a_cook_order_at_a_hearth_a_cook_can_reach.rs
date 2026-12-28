//! #2073: the settlement planner posts a Cook order at a hearth a cook can stand beside.
//!
//! The cooking step took the first finished, lit hearth the community holds, in list order, with
//! no thought of whether anyone could walk to it. A hearth cut off where it stood that came first
//! took every Cook order: no worker could plan it, the orders sat unworked and held the quota of
//! cooks, and a second hearth standing open was never used. The step now takes the first such
//! hearth it can reach from the community's home, and posts nothing when none can be reached.
//! The tests drive the live planner through `settlement::step`, with the sealed hearth first in
//! the structures list.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::ThoughtKind;
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

/// Eight people: the planner's workshop and cooking steps start there.
fn valley(seed: u64) -> (World, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 7;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.meta.autoplan = true;
    w.ensure_nav();
    let tick = w.meta.tick;
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        a.thoughts.add(ThoughtKind::SleptRough, tick, None);
    }
    let day = w.meta.tick / TICKS_PER_DAY;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    (w, cid)
}

fn pass(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
}

fn hearth(w: &mut World, at: TilePos) {
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind: StructureKind::Hearth,
        pos: at,
        material: Material::STONE_BLOCK,
        progress: 1.0,
        active: true,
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

fn home(w: &World, cid: CommunityId) -> TilePos {
    w.communities.iter().find(|c| c.id == cid).unwrap().home
}

fn reaches(w: &World, cid: CommunityId, p: TilePos) -> bool {
    let h = home(w, cid);
    w.nav.as_ref().is_some_and(|nav| nav.reach(h, p))
}

fn cooks(w: &World) -> Vec<TilePos> {
    w.designations
        .iter()
        .filter(|d| !d.done && d.kind == DesignationKind::Cook)
        .map(|d| d.pos)
        .collect()
}

fn pots(w: &World) -> Vec<TilePos> {
    w.designations
        .iter()
        .filter(|d| {
            !d.done
                && matches!(
                    d.kind,
                    DesignationKind::BuildStructure(StructureKind::CookingPot, _)
                )
        })
        .map(|d| d.pos)
        .collect()
}

/// A world with raw food at home and the given hearths, in list order; `sealed` ones are ringed
/// in granite. Returns the world, the community and the hearth tiles.
fn staged(seed: u64, hearths: &[(i32, i32, bool)]) -> (World, CommunityId, Vec<TilePos>) {
    let (mut w, cid) = valley(seed);
    let h = home(&w, cid);
    let tiles: Vec<TilePos> = hearths
        .iter()
        .map(|(dx, dy, _)| h.offset(*dx, *dy, 0))
        .collect();
    for (t, (_, _, sealed)) in tiles.iter().zip(hearths) {
        hearth(&mut w, *t);
        if *sealed {
            seal(&mut w, *t);
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    w.create_item(ItemKind::RawMeat, 6, ItemPlace::Ground(h), 0.6, "test");
    (w, cid, tiles)
}

#[test]
fn the_fixture_has_a_sealed_hearth_and_an_open_one() {
    let (w, cid, t) = staged(6713, &[(10, 0, true), (0, 6, false)]);
    assert!(w
        .structures
        .iter()
        .all(|s| s.progress >= 1.0 && s.active && !w.grid.over_head(s.pos)));
    assert!(!reaches(&w, cid, t[0]), "the sealed hearth is cut off");
    assert!(reaches(&w, cid, t[1]), "the open hearth can be reached");
}

#[test]
fn cooking_is_ordered_at_the_open_hearth_when_the_first_is_sealed_in() {
    let (mut w, _cid, t) = staged(6713, &[(10, 0, true), (0, 6, false)]);
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = cooks(&w);
    assert!(!at.is_empty(), "a Cook order is posted: {at:?}");
    assert!(
        at.iter().all(|p| *p == t[1]),
        "every one at the open hearth {:?}, not the sealed one {:?}: {at:?}",
        t[1],
        t[0]
    );
}

#[test]
fn no_cooking_is_ordered_when_every_hearth_is_sealed_in() {
    let (mut w, cid, t) = staged(6713, &[(10, 0, true), (0, 10, true)]);
    assert!(!reaches(&w, cid, t[0]) && !reaches(&w, cid, t[1]));
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = cooks(&w);
    assert!(
        at.is_empty(),
        "no Cook order at a hearth nobody can reach: {at:?}"
    );
}

#[test]
fn cooking_is_ordered_at_the_first_hearth_when_it_stands_open() {
    // Control: the list order still decides among hearths that can all be reached.
    let (mut w, _cid, t) = staged(6713, &[(0, 6, false), (6, 0, false)]);
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = cooks(&w);
    assert!(!at.is_empty(), "a Cook order is posted: {at:?}");
    assert!(at.iter().all(|p| *p == t[0]), "{at:?}");
}

#[test]
fn cooking_is_ordered_at_the_only_hearth_when_it_stands_open() {
    // Control: one open hearth, as in a settlement of one fire.
    let (mut w, _cid, t) = staged(6713, &[(0, 6, false)]);
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = cooks(&w);
    assert!(!at.is_empty(), "a Cook order is posted: {at:?}");
    assert!(at.iter().all(|p| *p == t[0]), "{at:?}");
}

#[test]
fn the_pot_for_the_fire_is_posted_by_the_hearth_that_is_cooked_at() {
    let (mut w, _cid, t) = staged(6713, &[(10, 0, true), (0, 6, false)]);
    let h = home(&w, _cid);
    w.create_item(ItemKind::Vessel, 1, ItemPlace::Ground(h), 0.6, "test");
    for _ in 0..3 {
        pass(&mut w);
    }
    let pots = pots(&w);
    assert!(!pots.is_empty(), "a pot is posted: {pots:?}");
    assert!(
        pots.iter().all(|p| p.dist(t[1]) <= 1),
        "beside the open hearth {:?}: {pots:?}",
        t[1]
    );
    assert!(
        pots.iter().all(|p| p.dist(t[0]) > 1),
        "none beside the sealed hearth {:?}: {pots:?}",
        t[0]
    );
}

#[test]
fn cooking_is_ordered_when_only_the_home_tile_is_shut_in() {
    // A house going up round the home, its door not yet hung: the people and the hearth are
    // outside it, and every one of them can walk to the hearth.
    let (mut w, cid, t) = staged(6713, &[(0, 8, false)]);
    let h = home(&w, cid);
    seal(&mut w, h);
    w.create_item(
        ItemKind::RawMeat,
        6,
        ItemPlace::Ground(h.offset(0, 6, 0)),
        0.6,
        "test",
    );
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
    assert!(!reaches(&w, cid, t[0]), "no way from the home itself");
    for _ in 0..3 {
        pass(&mut w);
    }
    let at = cooks(&w);
    assert!(!at.is_empty(), "a Cook order is posted: {at:?}");
    assert!(at.iter().all(|p| *p == t[0]), "{at:?}");
}
