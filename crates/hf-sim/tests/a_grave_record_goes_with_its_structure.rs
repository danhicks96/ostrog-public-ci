//! A grave is two records, a `Grave` structure on its tile and a row in `w.graves`, and when a
//! cave-in takes the structure the row goes with it (#2009). The collapse in underground.rs
//! clears structures in two places: on every tile that falls, and on the ground tile that sinks
//! over thin rock. Before, both left the row behind, so the game disagreed with itself about
//! whether the grave stood: a newcomer was still read an account of a grave that was not there,
//! and nobody could be buried on the tile.

use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::underground;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

/// The cut that widens the eight-wide room below.
const CUT: TilePos = TilePos::new(50, 30, -2);

/// A flat meadow with its ground at `ground`, a shaft at (40,30) down to z-2 and, at z-2, a dug
/// room x 42..50, y 28..33 roofed (z-1) with limestone: the room of tests/cave_in.rs. With the
/// ground at 0 the room lies two levels under the surface, so a fall sinks the ground over it;
/// with it at 1 there is rock enough that the ground holds.
fn mine(ground: i32) -> World {
    let mut w = World::generate(2009, GenParams::small());
    w.flatten(2, 2, 60, 60, ground);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 7 * TICKS_PER_DAY + TICKS_PER_HOUR * 8;
    let set = |w: &mut World, p: TilePos, shape: Shape, m: Material| {
        w.grid.set(
            p,
            Tile {
                material: m,
                shape,
                flags: TileFlags::NONE,
            },
        )
    };
    set(
        &mut w,
        TilePos::new(40, 30, ground + 1),
        Shape::StairsDown,
        Material::STONE_BLOCK,
    );
    for z in -1..=ground {
        set(
            &mut w,
            TilePos::new(40, 30, z),
            Shape::StairsBoth,
            Material::GRANITE,
        );
    }
    set(
        &mut w,
        TilePos::new(40, 30, -2),
        Shape::StairsUp,
        Material::GRANITE,
    );
    set(&mut w, TilePos::new(41, 30, -2), Shape::Open, Material::AIR);
    w.dug.insert(TilePos::new(41, 30, -2));
    for x in 42..50 {
        for y in 28..33 {
            let p = TilePos::new(x, y, -2);
            set(&mut w, p, Shape::Open, Material::AIR);
            w.dug.insert(p);
            set(&mut w, p.offset(0, 0, 1), Shape::Wall, Material::LIMESTONE);
        }
    }
    for y in 28..33 {
        set(
            &mut w,
            TilePos::new(50, y, -1),
            Shape::Wall,
            Material::LIMESTONE,
        );
    }
    w.rebuild_caches();
    w
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// The world with three people: the first living (the one who will cut), the second dead, the
/// third living (a newcomer to read a grave).
fn village(ground: i32) -> (World, [AgentId; 3]) {
    let mut w = mine(ground);
    let ids = w.found_party(3);
    w.meta.autoplan = false;
    let dead = idx(&w, ids[1]);
    w.agents[dead].alive = false;
    // The cutter stands in the middle of the room, as in tests/cave_in.rs.
    let cutter = idx(&w, ids[0]);
    w.agents[cutter].pos = TilePos::new(46, 30, -2);
    // The reader is out of the way, up on the ground.
    let reader = idx(&w, ids[2]);
    w.agents[reader].pos = TilePos::new(30, 40, ground + 1);
    (w, [ids[0], ids[1], ids[2]])
}

/// Bury the second person (dead) at `at` as the burial code does it, and check that the grave
/// came out exactly there, structure and row, so a mis-staged tile cannot pass for a result.
fn bury_at(w: &mut World, dead: AgentId, at: TilePos) {
    let before = w.graves.len();
    let di = idx(w, dead);
    w.agents[di].pos = at;
    hf_sim::accounts::buried(w, dead, EventId(0), EventId(0), None);
    assert_eq!(w.graves.len(), before + 1, "a grave was dug");
    let g = w.graves.last().unwrap();
    assert_eq!(g.pos, at, "dug where the dead lay");
    assert!(stands(w, at), "its structure stands on the same tile");
}

fn stands(w: &World, at: TilePos) -> bool {
    w.structures
        .iter()
        .any(|s| s.pos == at && s.kind == StructureKind::Grave)
}

fn row_at(w: &World, at: TilePos) -> bool {
    w.graves.iter().any(|g| g.pos == at)
}

/// Make the cut: bring down everything the cut leaves unheld. Returns whether the ground sank.
fn bring_it_down(w: &mut World, cutter: AgentId) -> bool {
    let i = idx(w, cutter);
    let unheld = underground::unheld_if_opened(w, CUT);
    assert!(
        unheld.contains(&TilePos::new(44, 30, -2)) && unheld.contains(&TilePos::new(46, 30, -2)),
        "the cut brings down the middle of the room"
    );
    underground::collapse(w, i, CUT, &unheld);
    w.events.pending.iter().any(|e| {
        matches!(
            e.kind,
            hf_sim::events::EventKind::Collapse { sank: true, .. }
        )
    })
}

// ---------------------------------------------------------------------------------------------
// The tile that sinks.

#[test]
fn a_grave_on_ground_that_sinks_goes_from_the_record_with_its_structure() {
    let (mut w, [cutter, dead, _]) = village(0);
    let at = TilePos::new(44, 30, 1);
    bury_at(&mut w, dead, at);
    assert!(
        bring_it_down(&mut w, cutter),
        "the ground over the room sank"
    );
    assert!(!stands(&w, at), "the sink took the structure");
    assert!(!row_at(&w, at), "and the record of it");
    assert!(w.graves.is_empty());
}

#[test]
fn a_grave_on_ground_that_sinks_is_not_read_by_a_newcomer() {
    // The same newcomer, by the same tile an hour on: where the ground held they read the
    // grave; where it sank they find nothing there to read.
    for (sinks, reads) in [(false, true), (true, false)] {
        let (mut w, [cutter, dead, reader]) = village(if sinks { 0 } else { 1 });
        let at = TilePos::new(44, 30, if sinks { 1 } else { 2 });
        bury_at(&mut w, dead, at);
        assert_eq!(bring_it_down(&mut w, cutter), sinks);
        // A day on, on the hour, a newcomer who never knew the dead stands by the tile.
        w.meta.tick += TICKS_PER_DAY;
        w.meta.tick -= w.meta.tick % TICKS_PER_HOUR;
        let ri = idx(&w, reader);
        w.agents[ri].came = w.meta.tick - 1;
        w.agents[ri].relationships.clear();
        w.agents[ri].pos = at.offset(1, 0, 0);
        hf_sim::accounts::step(&mut w);
        assert_eq!(
            !w.agents[ri].accounts.is_empty(),
            reads,
            "sinks={sinks}: the newcomer's accounts {:?}",
            w.agents[ri].accounts.len()
        );
    }
}

#[test]
fn the_tile_where_the_ground_sank_can_take_a_new_grave() {
    // A grave stands in the way of another: the burial code leaves a tile with a grave on it
    // alone. Once the sink has taken the grave the tile is free again, and the next of the dead
    // is laid in it, not beside it.
    let (mut w, [cutter, dead, _]) = village(0);
    let at = TilePos::new(44, 30, 1);
    bury_at(&mut w, dead, at);
    assert!(bring_it_down(&mut w, cutter));
    // Someone else dies at the same tile.
    let id = w
        .agents
        .iter()
        .find(|a| a.alive && a.id != cutter)
        .unwrap()
        .id;
    let i = idx(&w, id);
    w.agents[i].alive = false;
    assert!(w.grid.walkable(at), "the sunk ground is open standing room");
    bury_at(&mut w, id, at);
}

// ---------------------------------------------------------------------------------------------
// The tiles that fall.

#[test]
fn a_grave_in_a_gallery_that_falls_goes_from_the_record_with_its_structure() {
    // Rock enough over the room that the ground holds: only the fallen tiles take the grave.
    let (mut w, [cutter, dead, _]) = village(1);
    let at = TilePos::new(44, 30, -2);
    bury_at(&mut w, dead, at);
    assert!(!bring_it_down(&mut w, cutter), "the ground did not sink");
    assert!(!stands(&w, at), "the fall took the structure");
    assert!(!row_at(&w, at), "and the record of it");
    assert!(w.graves.is_empty());
}

// ---------------------------------------------------------------------------------------------
// Controls: what the fall does not touch keeps both records.

#[test]
fn a_grave_away_from_the_fall_keeps_its_structure_and_its_record() {
    for ground in [0, 1] {
        let (mut w, [cutter, dead, _]) = village(ground);
        let at = TilePos::new(20, 30, ground + 1);
        bury_at(&mut w, dead, at);
        bring_it_down(&mut w, cutter);
        assert!(stands(&w, at), "ground {ground}: the structure stands");
        assert!(row_at(&w, at), "ground {ground}: the record stands");
    }
}

#[test]
fn a_grave_over_rock_that_holds_keeps_its_structure_and_its_record() {
    // Directly over the fallen room, but with three levels of rock: the ground does not sink.
    let (mut w, [cutter, dead, _]) = village(1);
    let at = TilePos::new(44, 30, 2);
    bury_at(&mut w, dead, at);
    assert!(!bring_it_down(&mut w, cutter), "the ground held");
    assert!(stands(&w, at), "the structure stands");
    assert!(row_at(&w, at), "the record stands");
}

#[test]
fn only_the_grave_that_went_goes_from_the_record() {
    // Two graves in one village: the one over the fall goes, the one beside the room stays, and
    // the record is the one that is left, not the first row.
    let (mut w, [cutter, dead, _]) = village(0);
    let over = TilePos::new(44, 30, 1);
    let aside = TilePos::new(20, 30, 1);
    bury_at(&mut w, dead, aside);
    // A second dead, laid over the room.
    let other = w
        .agents
        .iter()
        .find(|a| a.alive && a.id != cutter)
        .unwrap()
        .id;
    let oi = idx(&w, other);
    w.agents[oi].alive = false;
    bury_at(&mut w, other, over);
    assert!(bring_it_down(&mut w, cutter));
    assert_eq!(w.graves.len(), 1);
    assert_eq!(w.graves[0].pos, aside);
    assert_eq!(w.graves[0].dead, dead);
    assert!(stands(&w, aside));
}
