//! #1640: a body that can be walked to by a stair is a body the mourners can go to, whichever
//! level they start on. The rite step turned away every mourner on another level before asking
//! the navigation whether they could get there, so a body down a valid flight was laid to rest in
//! absence after six hours with no grave and nobody sent, the same as one nobody could reach.
//! Each case stages every living mourner on a raised floor, a flight of stairs up from the body.

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::systems::{life, movement, rites};
use hf_sim::time::{TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
use hf_sim::World;

const BODY: TilePos = TilePos::new(30, 30, 2);
const STAIRS: TilePos = TilePos::new(36, 31, 2);

/// Four of a camp on flat ground, all keeping one rite and all awake adults. Returns the world
/// and their indices; the first is the one who will die at `BODY`.
fn camp(seed: u64) -> (World, [usize; 4]) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = BODY;
    w.meta.tick = TICKS_PER_YEAR * 40 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(4);
    w.meta.autoplan = false;
    let at = |w: &World, id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let ix = [
        at(&w, ids[0]),
        at(&w, ids[1]),
        at(&w, ids[2]),
        at(&w, ids[3]),
    ];
    // They keep the burial rite, so a rite given at the body leaves a grave.
    let rite = hf_sim::realm::culture::Rite::Bury;
    let tick = w.meta.tick;
    for &i in &ix {
        w.agents[i].rite = rite;
        w.agents[i].born = tick as i64 - 25 * TICKS_PER_YEAR as i64;
        w.agents[i].path.clear();
        w.agents[i].activity = hf_sim::mind::Activity::Idle;
        w.agents[i].children.clear();
        w.agents[i].partner = None;
    }
    (w, ix)
}

fn floor() -> Tile {
    Tile {
        material: Material::WOOD,
        shape: Shape::Floor,
        flags: TileFlags::NONE,
    }
}

fn stairs(shape: Shape) -> Tile {
    Tile {
        material: Material::WOOD,
        shape,
        flags: TileFlags::NONE,
    }
}

/// A raised floor over (37..=40, 30..=32), standing level z = 3, and one flight of stairs at
/// `STAIRS` from the ground to its edge. With `broken` the top step is missing, so the floor
/// has no way down.
fn raise(w: &mut World, broken: bool) {
    for y in 30..=32 {
        for x in 37..=40 {
            w.grid.set(TilePos::new(x, y, 2), floor());
        }
    }
    w.grid.set(STAIRS, stairs(Shape::StairsUp));
    if !broken {
        w.grid
            .set(STAIRS.offset(0, 0, 1), stairs(Shape::StairsDown));
    }
    w.rebuild_caches();
    w.ensure_nav();
}

/// Put the person at `i` on the raised floor at `(x, y)`.
fn stand_up(w: &mut World, i: usize, x: i32, y: i32) {
    let p = TilePos::new(x, y, 3);
    assert!(w.grid.walkable(p), "the staging: {p:?} can be stood on");
    w.agents[i].pos = p;
    w.agents[i].from = p;
}

/// Stage the camp with the dead at the foot of the flight and everyone else on the raised floor.
fn staged(seed: u64, broken: bool) -> (World, [usize; 4]) {
    let (mut w, ix) = camp(seed);
    raise(&mut w, broken);
    let p = BODY;
    w.agents[ix[0]].pos = p;
    w.agents[ix[0]].from = p;
    for (k, &i) in ix[1..].iter().enumerate() {
        stand_up(&mut w, i, 38 + k as i32, 31);
    }
    (w, ix)
}

/// The dead dies, and the rite and movement steps run for `hours`: what became of them, as
/// `(laid_to_rest, in_absence, by)` if they were.
fn run(w: &mut World, dead: usize, hours: u64) -> Option<(bool, AgentId)> {
    let id = w.agents[dead].id;
    life::die(w, id, "a test".into());
    w.events.pending.clear();
    for _ in 0..hours * TICKS_PER_HOUR {
        w.meta.tick += 1;
        movement::step(w);
        rites::step(w);
        for e in &w.events.pending {
            if let EventKind::LaidToRest { by, in_absence, .. } = &e.kind {
                return Some((*in_absence, *by));
            }
        }
    }
    None
}

/// Whether a grave was dug for `dead`.
fn grave_of(w: &World, dead: AgentId) -> bool {
    w.graves.iter().any(|g| g.dead == dead)
}

#[test]
fn the_staged_flight_can_be_walked_and_a_broken_one_cannot() {
    let (w, ix) = staged(16401, false);
    let nav = w.nav.as_ref().unwrap();
    assert!(nav.reach(w.agents[ix[1]].pos, BODY), "by the flight");
    let (w, ix) = staged(16401, true);
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(w.agents[ix[1]].pos, BODY), "no way down");
}

#[test]
fn a_body_down_a_flight_is_gone_to_and_laid_to_rest_in_presence() {
    for seed in [16401, 16402, 16403] {
        let (mut w, ix) = staged(seed, false);
        let mourners: Vec<AgentId> = ix[1..].iter().map(|&i| w.agents[i].id).collect();
        let dead = w.agents[ix[0]].id;
        let done = run(&mut w, ix[0], 5);
        let Some((in_absence, by)) = done else {
            panic!("seed {seed}: no rite in five hours");
        };
        assert!(
            !in_absence,
            "seed {seed}: given at the body, not in absence"
        );
        assert!(
            mourners.contains(&by),
            "seed {seed}: by one of the mourners, got {by:?}"
        );
        assert!(grave_of(&w, dead), "seed {seed}: a grave was dug");
    }
}

#[test]
fn nobody_gives_the_rite_before_they_have_come_down_to_the_body() {
    for seed in [16401, 16402, 16403] {
        let (mut w, ix) = staged(seed, false);
        let id = w.agents[ix[0]].id;
        life::die(&mut w, id, "a test".into());
        w.events.pending.clear();
        // An hour on, the one sent is named and walking, still above, and no rite is given yet.
        w.meta.tick += TICKS_PER_HOUR + 1;
        rites::step(&mut w);
        let due = w.rites_due.iter().find(|r| r.dead == id).unwrap();
        let doer = due
            .doer
            .unwrap_or_else(|| panic!("seed {seed}: nobody sent"));
        let at = w.agents.iter().find(|a| a.id == doer).unwrap().pos;
        assert_eq!(at.z, 3, "seed {seed}: still on the raised floor");
        assert!(
            !w.events
                .pending
                .iter()
                .any(|e| matches!(e.kind, EventKind::LaidToRest { .. })),
            "seed {seed}: no rite from above"
        );
    }
}

#[test]
fn a_body_nobody_can_walk_to_is_still_mourned_in_absence_after_six_hours() {
    for seed in [16401, 16402, 16403] {
        let (mut w, ix) = staged(seed, true);
        let dead = w.agents[ix[0]].id;
        let done = run(&mut w, ix[0], 8);
        let Some((in_absence, _)) = done else {
            panic!("seed {seed}: no rite in eight hours");
        };
        assert!(in_absence, "seed {seed}: no way down, so in absence");
        assert!(!grave_of(&w, dead), "seed {seed}: and no grave");
        // And nobody was sent.
        assert!(
            w.rites_due.iter().all(|r| r.doer.is_none()),
            "seed {seed}: nobody was sent"
        );
    }
}

#[test]
fn a_body_that_is_away_is_still_mourned_at_home() {
    for seed in [16401, 16402, 16403] {
        let (mut w, ix) = staged(seed, false);
        let id = w.agents[ix[0]].id;
        life::die(&mut w, id, "a test".into());
        w.events.pending.clear();
        for r in w.rites_due.iter_mut() {
            r.away = true;
        }
        let mut in_absence = None;
        for _ in 0..8 * TICKS_PER_HOUR {
            w.meta.tick += 1;
            movement::step(&mut w);
            rites::step(&mut w);
            for e in &w.events.pending {
                if let EventKind::LaidToRest { in_absence: a, .. } = &e.kind {
                    in_absence = Some(*a);
                }
            }
            if in_absence.is_some() {
                break;
            }
        }
        assert_eq!(in_absence, Some(true), "seed {seed}: given in absence");
    }
}

#[test]
fn a_mourner_on_the_bodys_own_level_still_goes_to_it() {
    // The same camp with everyone on the ground: the rite is given at the body, as before.
    for seed in [16401, 16402, 16403] {
        let (mut w, ix) = camp(seed);
        let p = BODY;
        w.agents[ix[0]].pos = p;
        w.agents[ix[0]].from = p;
        for (k, &i) in ix[1..].iter().enumerate() {
            let q = w.grid.surface(38 + k as i32, 31);
            w.agents[i].pos = q;
            w.agents[i].from = q;
        }
        w.ensure_nav();
        let dead = w.agents[ix[0]].id;
        let done = run(&mut w, ix[0], 5);
        let Some((in_absence, _)) = done else {
            panic!("seed {seed}: no rite in five hours");
        };
        assert!(!in_absence, "seed {seed}");
        assert!(grave_of(&w, dead), "seed {seed}: a grave was dug");
    }
}
