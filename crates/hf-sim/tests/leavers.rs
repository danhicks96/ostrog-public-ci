//! OST-1315/1316/1317: someone leaving the valley heads for an edge tile they can reach, turns
//! back and stays when no way out is found for a day, and a small child does not walk off the
//! map unless a parent is leaving with them.

use hf_sim::events::EventKind;
use hf_sim::ids::TilePos;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn water_tile() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Floor,
        flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
    }
}

/// Flat ground at level 1 (people stand at 2) and `n` people at (30, 30), none of them in a
/// community and all leaving.
fn leavers(seed: u64, n: usize) -> (World, Vec<usize>) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 9;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.meta.autoplan = false;
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for &i in &idx {
        let a = &mut w.agents[i];
        a.community = None;
        a.leaving = true;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.comfort = 1.0;
        a.needs.warmth = 1.0;
    }
    w.ensure_nav();
    (w, idx)
}

#[test]
fn a_leaver_aims_at_an_edge_they_can_reach() {
    // OST-1315: a band of water across the whole north side leaves the straight-line north edge
    // unreachable from (30, 15); the target is a tile they can walk to, on another side.
    let (mut w, idx) = leavers(4101, 1);
    for y in 8..=10 {
        for x in 0..=63 {
            for z in 2..=3 {
                w.grid.set(TilePos::new(x, y, z), water_tile());
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    let p = TilePos::new(30, 15, 2);
    w.agents[idx[0]].pos = p;
    let target = hf_sim::systems::society::leaver_target(&w, p);
    assert!(
        w.nav.as_ref().unwrap().reach(p, target),
        "target {target:?} is not reachable from {p:?}"
    );
    assert!(target.y > 12, "aimed across the water: {target:?}");
}

#[test]
fn a_leaver_with_no_way_out_turns_back_and_stays() {
    // OST-1316: ringed by water, they find no way out; after a day they stop leaving, with a
    // line on record, rather than standing there for ever.
    let (mut w, idx) = leavers(4102, 1);
    for y in 26..=34 {
        for x in 26..=34 {
            let edge = x == 26 || x == 34 || y == 26 || y == 34;
            if edge {
                for z in 2..=3 {
                    w.grid.set(TilePos::new(x, y, z), water_tile());
                }
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    let id = w.agents[idx[0]].id;
    let mut said = false;
    for _ in 0..TICKS_PER_DAY * 3 / 2 {
        w.step();
        said |= w.last_events.iter().any(|e| {
            matches!(&e.kind, EventKind::Chose { agent, because, .. }
                if *agent == id && because == "found no way out")
        });
    }
    let a = w.agents.iter().find(|a| a.id == id).unwrap();
    assert!(a.alive, "they did not leave the valley");
    assert!(!a.leaving, "still leaving after a day with no way out");
    assert!(said, "no line on record that they turned back");
}

#[test]
fn a_small_child_does_not_walk_off_alone() {
    // OST-1317: a child at the edge with no parent leaving stays; one beside a leaving parent
    // goes.
    let (mut w, idx) = leavers(4103, 3);
    let (parent, alone, with) = (idx[0], idx[1], idx[2]);
    let born = w.meta.tick as i64 - 4 * TICKS_PER_YEAR as i64;
    for &c in &[alone, with] {
        w.agents[c].born = born;
        w.agents[c].pos = TilePos::new(2, 30, 2);
    }
    let with_id = w.agents[with].id;
    w.agents[parent].children.push(with_id);
    let (alone_id, with_id) = (w.agents[alone].id, w.agents[with].id);
    for _ in 0..TICKS_PER_HOUR {
        w.step();
    }
    let a = w.agents.iter().find(|a| a.id == alone_id).unwrap();
    assert!(a.alive, "the child with no parent left the valley");
    assert!(!a.leaving, "the child with no parent is still leaving");
    let b = w.agents.iter().find(|a| a.id == with_id).unwrap();
    assert!(!b.alive, "the child with a leaving parent did not leave");
}
