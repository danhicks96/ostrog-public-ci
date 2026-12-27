//! Three effects that only make sense for someone who saw the thing (#2006), each of which used
//! to key on radius and level and never ask for a line of sight:
//!
//! 1. kin take a little against the other side of a quarrel (social.rs `kin_take_sides`);
//! 2. someone of the community awake near a secret society's meeting suspects those at it
//!    (societies.rs `seen_meeting`);
//! 3. everyone near a cave-in learns what an unpropped roof does (underground.rs `collapse`).
//!
//! A person sealed in stone, who can see nothing of it, was moved exactly as one standing in the
//! open; the collapse lesson also reached the asleep. Each site is pinned alone below, with
//! controls for the open witness, the one beyond the radius and the one on another level.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::techniques::Technique;
use hf_sim::mind::{Activity, MemKind, Subject};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::underground;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

fn wall() -> Tile {
    Tile {
        material: Material::GRANITE,
        shape: Shape::Wall,
        flags: TileFlags::NONE,
    }
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// Stone two tiles thick round `at`, on its level, so that nothing can be seen out of it.
fn seal(w: &mut World, at: TilePos) {
    for dx in -3i32..=3 {
        for dy in -3i32..=3 {
            if dx.abs().max(dy.abs()) >= 2 {
                w.grid.set(at.offset(dx, dy, 0), wall());
            }
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

// ---------------------------------------------------------------------------------------------
// 1. Kin at a quarrel.

/// Flat meadow, four people: `a` and `b` quarrel, the brother shares a mother with `a`.
/// Returns the world, the brother's index and the ids of `a` and `b`.
fn quarrel_world() -> (World, usize, AgentId, AgentId) {
    let mut w = World::generate(2006, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let at: Vec<usize> = ids.iter().map(|id| idx(&w, *id)).collect();
    for (k, x) in [(0usize, 30), (1, 31), (2, 36), (3, 36)] {
        let i = at[k];
        w.agents[i].pos = w.grid.surface(x, 30);
        w.agents[i].activity = Activity::Idle;
    }
    let mother = AgentId(90001);
    let (ai, bro) = (at[0], at[2]);
    w.agents[ai].mother = Some(mother);
    w.agents[bro].mother = Some(mother);
    (w, bro, ids[0], ids[1])
}

/// Run a quarrel between `a` and `b` through the social observer, as the feud tests do.
fn quarrel(w: &mut World, a: AgentId, b: AgentId) {
    let tick = w.meta.tick;
    let id = w.events.push(
        tick,
        None,
        hf_sim::events::Severity::Notable,
        EventKind::Quarrelled { a, b },
    );
    let e = w
        .events
        .pending
        .iter()
        .find(|e| e.id == id)
        .unwrap()
        .clone();
    w.last_events = vec![e];
    hf_sim::social::observe(w);
}

/// How much the brother's opinion of `b` fell at the quarrel, with him placed at `x` and sealed
/// or not.
fn brother_takes_against(x: i32, sealed: bool) -> f32 {
    let (mut w, bro, a, b) = quarrel_world();
    w.agents[bro].pos = w.grid.surface(x, 30);
    if sealed {
        let p = w.agents[bro].pos;
        seal(&mut w, p);
    }
    let before = w.agents[bro].opinion_of(b);
    quarrel(&mut w, a, b);
    before - w.agents[bro].opinion_of(b)
}

#[test]
fn kin_in_the_open_take_a_little_against_the_other_side() {
    let drop = brother_takes_against(36, false);
    assert!((drop - 0.1).abs() < 0.03, "about 0.1 (#1806): {drop}");
}

#[test]
fn kin_sealed_in_stone_who_cannot_see_the_quarrel_take_no_side() {
    // Six tiles off, inside a ring of stone: within the ten-tile reach, and seeing nothing.
    let drop = brother_takes_against(36, true);
    assert!(
        drop.abs() < 0.001,
        "no sight of the quarrel, no side: {drop}"
    );
}

#[test]
fn kin_beyond_the_reach_take_no_side_even_in_the_open() {
    let drop = brother_takes_against(45, false);
    assert!(drop.abs() < 0.001, "fifteen tiles off: {drop}");
}

// ---------------------------------------------------------------------------------------------
// 2. A society's meeting.

/// Seven people founded, a society of three with `against` set on the first; the three at their
/// meeting place at one in the morning, the rest far off. The seer is put `reach` tiles west of
/// the spot, sealed or not. Returns the world, the seer and the three members.
fn meeting_world(reach: i32, sealed: bool) -> (World, AgentId, Vec<AgentId>) {
    let mut w = World::generate(2006, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = 50 * TICKS_PER_YEAR;
    w.rebuild_caches();
    let ids = w.found_party(7);
    w.meta.autoplan = false;
    let t = w.meta.tick;
    for id in &ids {
        let i = idx(&w, *id);
        w.agents[i].born = t as i64 - 30 * TICKS_PER_YEAR as i64;
    }
    let (target, members, seer, friend) = (ids[0], ids[1..4].to_vec(), ids[4], ids[5]);
    let cid = w.communities[0].id;
    w.societies.push(hf_sim::societies::Society {
        community: cid,
        against: target,
        members: members.clone(),
        formed: t,
        aim: None,
        struck: false,
    });
    let spot = hf_sim::societies::meeting_place(&w, &w.societies[0]).unwrap();
    for (n, m) in members.iter().enumerate() {
        let i = idx(&w, *m);
        w.agents[i].pos = w.grid.surface(spot.x, spot.y + n as i32 - 1);
        w.agents[i].activity = Activity::Idle;
    }
    let si = idx(&w, seer);
    w.agents[si].pos = w.grid.surface(spot.x - reach, spot.y);
    w.agents[si].activity = Activity::Idle;
    for id in [target, friend, ids[6]] {
        let i = idx(&w, id);
        w.agents[i].pos = w.grid.surface(spot.x - 25, spot.y);
    }
    if sealed {
        let p = w.agents[si].pos;
        seal(&mut w, p);
    }
    let day = t / TICKS_PER_DAY + 1;
    w.meta.tick = day * TICKS_PER_DAY + TICKS_PER_HOUR + 77;
    w.events.drain();
    (w, seer, members)
}

/// Run the one-in-the-morning step; how many of the three the seer comes to suspect (0.35), and
/// whether a meeting was seen at all.
fn seer_suspects(reach: i32, sealed: bool) -> (usize, bool) {
    let (mut w, seer, members) = meeting_world(reach, sealed);
    hf_sim::societies::step(&mut w);
    let seen = w
        .events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::MeetingSeen { by, .. } if by == seer));
    let si = idx(&w, seer);
    let n = members
        .iter()
        .filter(|m| {
            w.agents[si]
                .suspects
                .iter()
                .any(|x| x.0 == **m && x.1 >= 0.35)
        })
        .count();
    (n, seen)
}

#[test]
fn one_awake_in_the_open_sees_the_meeting_and_suspects_those_there() {
    assert_eq!(seer_suspects(6, false), (3, true));
}

#[test]
fn one_sealed_in_stone_six_tiles_off_sees_nothing_of_the_meeting() {
    assert_eq!(seer_suspects(6, true), (0, false));
}

#[test]
fn one_beyond_the_reach_sees_nothing_of_the_meeting_even_in_the_open() {
    assert_eq!(seer_suspects(15, false), (0, false));
}

// ---------------------------------------------------------------------------------------------
// 3. A fall.

/// The cut that widens the eight-wide room below (tests/cave_in.rs).
const CUT: TilePos = TilePos::new(50, 30, -2);
/// Where the open witnesses stand: the foot of the shaft, down the room's length from the cut.
const SHAFT_FOOT: TilePos = TilePos::new(41, 30, -2);
/// A pocket of rock opened beside the room, five tiles from the cut and walled off from it.
const POCKET: TilePos = TilePos::new(45, 34, -2);
/// An open tile on the same level, far past the reach of the fall.
const FAR: TilePos = TilePos::new(25, 30, -2);

/// A flat meadow with its ground at 1, a shaft at (40,30) down to z-2 and a dug room x 42..50,
/// y 28..33 at z-2 roofed (z-1) with limestone, as in tests/cave_in.rs; a pocket and a far tile
/// opened as well. Five founded: the cutter in the middle of the room, then the open witness and
/// the sleeper at the shaft foot, the one in the pocket and the one far off.
fn fall_world() -> (World, [AgentId; 5]) {
    let ground = 1;
    let mut w = World::generate(2006, GenParams::small());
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
    set(&mut w, SHAFT_FOOT, Shape::Open, Material::AIR);
    w.dug.insert(SHAFT_FOOT);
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
    for p in [POCKET, FAR] {
        set(&mut w, p, Shape::Open, Material::AIR);
        w.dug.insert(p);
    }
    w.rebuild_caches();
    let ids = w.found_party(5);
    w.meta.autoplan = false;
    // Founders come with whatever techniques their trades give them: none of them may know
    // shoring or hold a memory of a fall before it, so that what they have after is the fall's.
    for id in &ids {
        let i = idx(&w, *id);
        w.agents[i].techniques.list.clear();
        w.agents[i].memories.short.clear();
    }
    let place = |w: &mut World, id: AgentId, p: TilePos| {
        let i = idx(w, id);
        w.agents[i].pos = p;
        w.agents[i].activity = Activity::Idle;
    };
    place(&mut w, ids[0], TilePos::new(46, 30, -2));
    place(&mut w, ids[1], SHAFT_FOOT);
    place(&mut w, ids[2], SHAFT_FOOT);
    place(&mut w, ids[3], POCKET);
    place(&mut w, ids[4], FAR);
    let (sleeper, until) = (idx(&w, ids[2]), w.meta.tick + TICKS_PER_HOUR * 8);
    w.agents[sleeper].activity = Activity::Sleeping { bed: None, until };
    (w, [ids[0], ids[1], ids[2], ids[3], ids[4]])
}

/// Bring the room down with a cut at `CUT`, and say who then knew shoring and held the memory
/// of the fall: (taught, remembered) for each of `ids`.
fn after_the_fall(w: &mut World, ids: &[AgentId; 5]) -> Vec<(bool, bool)> {
    let cutter = idx(w, ids[0]);
    let unheld = underground::unheld_if_opened(w, CUT);
    assert!(
        unheld.contains(&TilePos::new(46, 30, -2)),
        "the cut brings down the middle of the room"
    );
    for p in [SHAFT_FOOT, POCKET, FAR] {
        assert!(!unheld.contains(&p), "{p:?} stands clear of the fall");
    }
    underground::collapse(w, cutter, CUT, &unheld);
    ids.iter()
        .map(|id| {
            let a = &w.agents[idx(w, *id)];
            (
                a.techniques.knows(Technique::Shoring),
                a.memories
                    .short
                    .iter()
                    .any(|r| r.kind == MemKind::Hardship && r.subject == Subject::Place(CUT)),
            )
        })
        .collect()
}

#[test]
fn the_cutter_and_a_witness_awake_in_line_of_sight_learn_what_the_fall_teaches() {
    let (mut w, ids) = fall_world();
    let got = after_the_fall(&mut w, &ids);
    assert_eq!(got[0], (true, true), "the cutter, under it");
    assert_eq!(
        got[1],
        (true, true),
        "awake at the shaft foot, with a clear view"
    );
}

#[test]
fn a_witness_in_a_pocket_with_no_sight_line_to_the_fall_learns_nothing() {
    let (mut w, ids) = fall_world();
    let got = after_the_fall(&mut w, &ids);
    assert_eq!(got[3], (false, false), "five tiles off, walled from it");
}

#[test]
fn someone_asleep_in_line_of_sight_learns_nothing_of_the_fall() {
    let (mut w, ids) = fall_world();
    let got = after_the_fall(&mut w, &ids);
    assert_eq!(got[2], (false, false), "asleep at the shaft foot");
}

#[test]
fn someone_beyond_the_reach_learns_nothing_of_the_fall() {
    let (mut w, ids) = fall_world();
    let got = after_the_fall(&mut w, &ids);
    assert_eq!(got[4], (false, false), "twenty-five tiles off");
}
