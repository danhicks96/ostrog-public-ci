//! #1936: a carving, a snare and a ditch tile are finished, credited and recorded only if the
//! tile can still take them when the work is done. A wall that is gone or already carved, ground
//! that was built over, flooded or already holds a snare, and a ditch tile built over or of a cut
//! that has ended, take nothing: no carving, no snare, no cut is made, nobody is credited, and the
//! order is spent. A wall, a dry free tile and a free tile of an open cut are worked as before.

use hf_sim::channels;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::techniques::{Learned, Technique};
use hf_sim::mind::{Activity, Skill};
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::traps::{self, Trap};
use hf_sim::vocation::Trade;
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile, TileFlags};
use hf_sim::World;

struct Scene {
    w: World,
    who: AgentId,
}

/// A meadow with one worker and nothing else in the way.
fn meadow() -> Scene {
    let mut w = World::generate(1936, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    w.meta.lives = Some(Default::default());
    w.ensure_nav();
    Scene { w, who: ids[0] }
}

/// A stone house and an old smelter, who alone knows their craft and so has something to carve.
fn village() -> Scene {
    let mut w = World::generate(1936, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.build_house(
        36,
        24,
        7,
        6,
        1,
        Material::STONE_BLOCK,
        Material::STONE_BLOCK,
    );
    w.rebuild_caches();
    let ids = w.found_party(1);
    for a in w.agents.iter_mut() {
        a.techniques
            .list
            .retain(|k| !hf_sim::mind::techniques::CRAFTS.contains(&k.technique));
    }
    w.meta.autoplan = false;
    w.communities[0].house_sites.push(TilePos::new(36, 24, 2));
    w.place_structure(
        StructureKind::Smelter,
        TilePos::new(33, 30, 2),
        Material::STONE_BLOCK,
        true,
    );
    w.meta.lives = Some(Default::default());
    {
        let a = &mut w.agents[0];
        a.techniques
            .learn(Technique::Smelting, Learned::Past, 0.6, w.meta.tick);
        a.born = -((60 * TICKS_PER_YEAR) as i64);
        for _ in 0..400 {
            a.skills.practise(Skill::Construction, 1.0);
        }
    }
    w.ensure_nav();
    Scene { w, who: ids[0] }
}

impl Scene {
    fn credit(&self, t: Trade) -> u64 {
        self.w
            .meta
            .lives
            .as_ref()
            .unwrap()
            .careers
            .get(&self.who)
            .and_then(|c| c.work.get(&t))
            .copied()
            .unwrap_or(0)
    }

    fn done(&self) -> bool {
        self.w.designations.first().is_none_or(|d| d.done)
    }

    /// Set the settler to an order of `kind` at `at`, and run until the work on it has begun,
    /// then `change` the world once, with the rest of the work still to do, and run it out.
    /// Returns whether the order could be planned.
    fn work(
        &mut self,
        kind: DesignationKind,
        at: TilePos,
        change: impl FnOnce(&mut World),
    ) -> bool {
        let mut d = settlement::make(&mut self.w, kind, at, 6);
        d.requirements = vec![];
        d.owner = Some(self.who);
        d.community = self.w.agents[0].community;
        self.w.designations.push(d);
        self.w.rebuild_caches();
        self.w.ensure_nav();
        let Some(job) = planner::plan_for(&self.w, self.who, &self.w.designations[0]) else {
            return false;
        };
        let until = self.w.meta.tick + 4000;
        assert!(self.w.reservations.acquire_all(self.who, &job.keys, until));
        self.w.agents[0].activity = Activity::Working { plan: job.plan };
        let begun = self.w.designations[0].work_left;
        let mut change = Some(change);
        for _ in 0..TICKS_PER_DAY {
            if self.w.designations[0].work_left < begun {
                if let Some(c) = change.take() {
                    c(&mut self.w);
                }
            }
            if work::run(&mut self.w, 0) {
                break;
            }
            movement::step(&mut self.w);
            self.w.meta.tick += 1;
        }
        assert!(change.is_none(), "the settler never began the work");
        true
    }
}

fn nothing(_: &mut World) {}

fn flood(at: TilePos) -> impl FnOnce(&mut World) {
    move |w| {
        let mut t = w.grid.get(at);
        t.flags = TileFlags(TileFlags::WATER);
        w.grid.set(at, t);
    }
}

fn wall_in(at: TilePos) -> impl FnOnce(&mut World) {
    move |w| {
        w.grid.set(at, Tile::solid(Material::GRANITE));
    }
}

// ------------------------------------------------------------------- snare

const SPOT: TilePos = TilePos::new(34, 30, 2);

fn snares(s: &Scene) -> usize {
    s.w.traps.iter().filter(|t| t.pos == SPOT).count()
}

fn snare_events(s: &Scene) -> usize {
    s.w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::SnareSet { .. }))
        .count()
}

#[test]
fn a_snare_is_set_on_dry_free_ground_and_credited() {
    let mut s = meadow();
    assert!(s.work(DesignationKind::Snare, SPOT, nothing));
    assert_eq!(snares(&s), 1, "one snare");
    assert_eq!(snare_events(&s), 1, "one record");
    assert_eq!(s.credit(Trade::Hunter), 1, "credited");
}

#[test]
fn a_snare_is_not_set_in_a_wall_put_up_since() {
    let mut s = meadow();
    assert!(s.work(DesignationKind::Snare, SPOT, wall_in(SPOT)));
    assert_eq!(snares(&s), 0, "no snare in a wall");
    assert_eq!(snare_events(&s), 0, "no record");
    assert_eq!(s.credit(Trade::Hunter), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_snare_is_not_set_on_a_tile_flooded_since() {
    let mut s = meadow();
    assert!(s.work(DesignationKind::Snare, SPOT, flood(SPOT)));
    assert_eq!(snares(&s), 0, "no snare under water");
    assert_eq!(s.credit(Trade::Hunter), 0);
    assert!(s.done());
}

#[test]
fn a_second_snare_is_not_set_on_a_tile_that_holds_one() {
    let mut s = meadow();
    let who = s.who;
    let put = move |w: &mut World| {
        let set = w.meta.tick;
        w.traps.push(Trap {
            pos: SPOT,
            by: who,
            set,
        });
    };
    assert!(s.work(DesignationKind::Snare, SPOT, put));
    assert_eq!(snares(&s), 1, "still the one snare");
    assert_eq!(snare_events(&s), 0, "no record of another");
    assert_eq!(s.credit(Trade::Hunter), 0);
    assert!(s.done());
}

#[test]
fn a_snare_is_not_posted_where_a_hare_stands_in_water() {
    let mut s = meadow();
    let home = TilePos::new(30, 30, 2);
    let at = TilePos::new(32, 33, 2);
    // No other small game about: the hare in the water is the only one.
    s.w.agents.retain(|a| {
        !matches!(
            a.species,
            hf_sim::agents::Species::Hare | hf_sim::agents::Species::Fox
        )
    });
    s.w.spawn_agent(hf_sim::agents::Species::Hare, at);
    assert_eq!(traps::spot(&s.w, home, true), Some(at), "dry: a spot");
    flood(at)(&mut s.w);
    assert!(!traps::site_ok(&s.w, at));
    assert_eq!(traps::spot(&s.w, home, true), None, "flooded: none");
}

// ------------------------------------------------------------------ channel

const CUT: [TilePos; 3] = [
    TilePos::new(34, 33, 2),
    TilePos::new(35, 33, 2),
    TilePos::new(36, 33, 2),
];

fn open_cut(s: &mut Scene) {
    let cid = s.w.agents[0].community.unwrap();
    channels::begin(&mut s.w, cid, CUT.to_vec());
}

#[test]
fn a_ditch_tile_is_cut_and_credited() {
    let mut s = meadow();
    open_cut(&mut s);
    assert!(s.work(DesignationKind::DigChannel, CUT[0], nothing));
    assert!(s.w.channels[0].cut[0], "the tile is cut");
    assert_eq!(s.credit(Trade::Canal), 1, "credited");
}

#[test]
fn a_ditch_tile_built_over_since_is_not_marked_cut_and_the_cut_is_ended() {
    let mut s = meadow();
    open_cut(&mut s);
    assert!(s.work(DesignationKind::DigChannel, CUT[0], wall_in(CUT[0])));
    assert!(!s.w.channels[0].cut[0], "the tile is not marked cut");
    assert_eq!(s.credit(Trade::Canal), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
    // The next planning hour finds the way blocked and ends the cut.
    let cid = s.w.agents[0].community.unwrap();
    channels::plan(&mut s.w, cid, TilePos::new(30, 30, 2));
    assert!(s.w.channels[0].gave_up, "the cut is given up");
}

#[test]
fn a_ditch_tile_of_a_cut_that_has_ended_is_not_marked_cut() {
    let mut s = meadow();
    open_cut(&mut s);
    let end = |w: &mut World| w.channels[0].gave_up = true;
    assert!(s.work(DesignationKind::DigChannel, CUT[0], end));
    assert!(!s.w.channels[0].cut[0], "no cut is recorded");
    assert_eq!(s.credit(Trade::Canal), 0);
    assert!(s.done());
}

// ----------------------------------------------------------------- engrave

fn wall_of(s: &Scene) -> TilePos {
    hf_sim::engrave::wall_to_carve(&s.w, s.w.communities[0].id, s.w.communities[0].home, 40)
        .expect("a bare wall stands to carve")
}

fn engraved(s: &Scene) -> usize {
    s.w.events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Engraved { .. }))
        .count()
}

#[test]
fn a_wall_is_carved_and_the_carver_credited() {
    let mut s = village();
    let wall = wall_of(&s);
    assert!(s.work(DesignationKind::Engrave, wall, nothing));
    assert!(s.w.engravings.contains_key(&wall), "the wall is carved");
    assert_eq!(engraved(&s), 1);
    assert_eq!(s.credit(Trade::Engraver), 1, "credited");
}

#[test]
fn a_wall_taken_down_since_is_not_carved() {
    let mut s = village();
    let wall = wall_of(&s);
    let down = move |w: &mut World| {
        w.grid.set(wall, Tile::AIR);
    };
    assert!(s.work(DesignationKind::Engrave, wall, down));
    assert!(s.w.engravings.is_empty(), "nothing is carved in the air");
    assert_eq!(engraved(&s), 0, "no record");
    assert_eq!(s.credit(Trade::Engraver), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_wall_carved_by_another_hand_since_is_not_carved_again() {
    let mut s = village();
    let wall = wall_of(&s);
    let other = move |w: &mut World| hf_sim::engrave::carve(w, 0, wall);
    assert!(s.work(DesignationKind::Engrave, wall, other));
    assert_eq!(s.w.engravings.len(), 1, "the one carving");
    assert_eq!(engraved(&s), 1, "only the first is recorded");
    assert_eq!(s.credit(Trade::Engraver), 0, "the second is not credited");
    assert!(s.done());
}
