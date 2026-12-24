//! #1940: an order to harvest, dig earth or mend is done, credited and recorded only if there is
//! still something to act on when it is finished. A crop that is not ripe, ground that is no
//! longer clay or sand, or a thing that is gone since the plank was brought gives no yield, no
//! credit and no harvest record; the order is spent, and a plank delivered to a mend that cannot
//! be made comes back when the order is swept. A ripe crop, a clay bank and a standing bench are
//! worked as before.

use std::collections::BTreeSet;

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, ItemId, StructureId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::Activity;
use hf_sim::plants::Plant;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, plants, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::vocation::Trade;
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const T: TilePos = TilePos::new(26, 20, 2);
const SRC: TilePos = TilePos::new(22, 22, 2);

struct Scene {
    w: World,
    i: usize,
    who: AgentId,
    /// Items that were already lying about before the order was set going.
    before: BTreeSet<ItemId>,
}

/// A meadow with one worker, careers recorded, and nothing else in the way.
fn scene() -> Scene {
    let mut w = World::generate(1940, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + 10 * TICKS_PER_HOUR;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
    // Credits are kept only where lives are recorded.
    w.meta.lives = Some(Default::default());
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    let at = w.grid.surface(20, 20);
    {
        let a = &mut w.agents[i];
        a.pos = at;
        a.from = at;
        a.path.clear();
        a.activity = Activity::Idle;
        a.needs.hunger = 1.0;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.social = 1.0;
        a.needs.warmth = 1.0;
    }
    let who = w.agents[i].id;
    Scene {
        w,
        i,
        who,
        before: BTreeSet::new(),
    }
}

impl Scene {
    /// Make the order, plan it for the worker if it can be planned and put them to it. Returns
    /// whether a job was planned.
    fn start(&mut self, kind: DesignationKind, owned: bool) -> bool {
        self.before = self.w.items.iter().map(|it| it.id).collect();
        self.w.rebuild_caches();
        self.w.ensure_nav();
        let mut order = settlement::make(&mut self.w, kind, T, 3);
        if owned {
            order.owner = Some(self.who);
        }
        let planned = planner::plan_for(&self.w, self.who, &order);
        self.w.designations.push(order);
        match planned {
            Some(job) => {
                assert!(self.w.reservations.acquire_all(
                    self.who,
                    &job.keys,
                    self.w.meta.tick + 4000
                ));
                self.w.agents[self.i].activity = Activity::Working { plan: job.plan };
                true
            }
            None => false,
        }
    }

    /// Work and walk the worker for up to `max` ticks, until `stop` holds or the order is over. A
    /// job that brings materials ends at the delivery, and the work itself is planned afresh, as
    /// it is in play.
    fn run(&mut self, max: usize, stop: impl Fn(&Scene) -> bool) {
        for _ in 0..max {
            if stop(self) {
                return;
            }
            if work::run(&mut self.w, self.i) {
                let open = self.w.designations.first().is_some_and(|d| !d.done);
                if !open {
                    return;
                }
                let Some(job) = planner::plan_for(&self.w, self.who, &self.w.designations[0])
                else {
                    return;
                };
                assert!(self.w.reservations.acquire_all(
                    self.who,
                    &job.keys,
                    self.w.meta.tick + 4000
                ));
                self.w.agents[self.i].activity = Activity::Working { plan: job.plan };
                continue;
            }
            movement::step(&mut self.w);
            self.w.meta.tick += 1;
        }
    }

    /// Run until the work on the order has begun, so what is changed next is changed with the rest
    /// of the work still to do.
    fn until_work_begun(&mut self) {
        let begun = self.w.designations[0].work_left;
        self.run(1200, |s| {
            s.w.designations
                .first()
                .is_some_and(|d| d.work_left < begun)
        });
        assert!(
            self.w.designations[0].work_left < begun,
            "the work never began"
        );
    }

    fn new_items(&self) -> Vec<(ItemKind, u32)> {
        self.w
            .items
            .iter()
            .filter(|it| !self.before.contains(&it.id))
            .map(|it| (it.kind, it.count))
            .collect()
    }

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

    fn harvested(&self) -> usize {
        self.w
            .events
            .pending
            .iter()
            .filter(|e| matches!(&e.kind, EventKind::Harvested { at, .. } if *at == T))
            .count()
    }

    fn done(&self) -> bool {
        self.w.designations.first().is_none_or(|d| d.done)
    }
}

/// A scene with a crop of the given growth standing at `T`.
fn crop_scene(growth: f32) -> Scene {
    let mut s = scene();
    let crop = plants::crop_for(&s.w, T);
    s.w.plants.push(Plant::new(T, crop, growth, 0));
    s
}

fn ripe_crop_standing(s: &Scene) -> bool {
    s.w.plants.iter().any(|p| p.alive && p.pos == T)
}

// ---------------------------------------------------------------- harvest

#[test]
fn a_ripe_crop_is_harvested_credited_and_recorded() {
    let mut s = crop_scene(1.0);
    assert!(s.start(DesignationKind::Harvest, false));
    s.run(1500, |_| false);
    assert!(!ripe_crop_standing(&s), "the crop was cut");
    assert!(
        s.new_items().iter().any(|(_, n)| *n > 0),
        "a harvest was made"
    );
    assert_eq!(s.harvested(), 1, "the cut is recorded");
    assert_eq!(s.credit(Trade::Reaper), 1, "the reaper is credited");
}

#[test]
fn a_seedling_crop_is_given_no_harvest_job() {
    let mut s = crop_scene(0.02);
    assert!(
        !s.start(DesignationKind::Harvest, false),
        "a job was planned"
    );
}

#[test]
fn a_crop_cut_back_to_a_seedling_under_the_job_yields_nothing() {
    let mut s = crop_scene(1.0);
    assert!(s.start(DesignationKind::Harvest, false));
    s.until_work_begun();
    s.w.plants[0].growth = 0.02;
    s.run(1500, |_| false);
    assert!(ripe_crop_standing(&s), "the seedling is left standing");
    assert!(
        s.new_items().is_empty(),
        "nothing was made: {:?}",
        s.new_items()
    );
    assert_eq!(s.harvested(), 0, "no cut is recorded");
    assert_eq!(s.credit(Trade::Reaper), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_crop_gone_under_the_job_yields_nothing() {
    let mut s = crop_scene(1.0);
    assert!(s.start(DesignationKind::Harvest, false));
    s.until_work_begun();
    s.w.plants.clear();
    s.run(1500, |_| false);
    assert!(
        s.new_items().is_empty(),
        "nothing was made: {:?}",
        s.new_items()
    );
    assert_eq!(s.harvested(), 0);
    assert_eq!(s.credit(Trade::Reaper), 0);
    assert!(s.done());
}

#[test]
fn a_harvest_nobody_holds_on_a_seedling_is_let_go_by_the_sweep() {
    let mut s = crop_scene(0.02);
    s.w.rebuild_caches();
    let order = settlement::make(&mut s.w, DesignationKind::Harvest, T, 3);
    s.w.designations.push(order);
    s.w.meta.autoplan = true;
    s.w.meta.tick = TICKS_PER_DAY * 31;
    settlement::step(&mut s.w);
    assert!(
        s.w.designations
            .iter()
            .all(|d| d.kind != DesignationKind::Harvest),
        "the order was let go"
    );
}

// ------------------------------------------------------------------- mend

/// A bench worn to 0.3, a plank lying about, and a mend of it owned by the worker.
fn mend_scene() -> (Scene, StructureId, ItemId) {
    let mut s = scene();
    s.w.place_structure(StructureKind::Workbench, T, Material::STONE_BLOCK, true);
    let sid = s.w.structures.last().unwrap().id;
    s.w.structures.last_mut().unwrap().condition = 0.3;
    let plank =
        s.w.create_item(ItemKind::Plank, 1, ItemPlace::Ground(SRC), 0.6, "test");
    let now = s.w.meta.tick;
    s.w.agents[s.i]
        .knowledge
        .note(Known::Item(plank), SRC, now, ItemKind::Plank as u16);
    (s, sid, plank)
}

fn delivered(s: &Scene) -> u32 {
    s.w.designations
        .first()
        .map_or(0, |d| d.requirements.iter().map(|r| r.delivered).sum())
}

#[test]
fn a_mend_of_a_thing_still_standing_mends_it_and_uses_the_plank() {
    let (mut s, sid, plank) = mend_scene();
    assert!(
        s.start(DesignationKind::Mend(sid), true),
        "a job is planned"
    );
    s.run(2500, |_| false);
    let bench = s.w.structures.iter().find(|b| b.id == sid).unwrap();
    assert_eq!(bench.condition, 1.0, "mended");
    assert!(
        s.w.items.iter().all(|it| it.id != plank),
        "the plank was used"
    );
    assert_eq!(s.credit(Trade::Repair), 1, "credited");
}

/// The sweep at the next planning hour, then every plank in the world.
fn sweep_and_count_planks(s: &mut Scene) -> u32 {
    s.w.meta.autoplan = true;
    s.w.meta.tick = (s.w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    settlement::step(&mut s.w);
    s.w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Plank)
        .map(|it| it.count)
        .sum()
}

#[test]
fn a_mend_of_a_thing_gone_after_the_plank_came_is_not_made_and_the_plank_comes_back() {
    let (mut s, sid, _plank) = mend_scene();
    assert!(
        s.start(DesignationKind::Mend(sid), true),
        "a job is planned"
    );
    let order = s.w.designations[0].id;
    s.run(2500, |s| delivered(s) >= 1);
    assert_eq!(delivered(&s), 1, "the plank was delivered to the order");
    s.w.structures.retain(|b| b.id != sid);
    s.run(2500, |_| false);
    assert_eq!(s.credit(Trade::Repair), 0, "nobody is credited");
    assert_eq!(delivered(&s), 1, "the plank is still with the order");
    assert_eq!(sweep_and_count_planks(&mut s), 1, "the plank is back");
    assert!(
        s.w.designations.iter().all(|d| d.id != order),
        "the order was let go"
    );
}

#[test]
fn a_mend_of_a_thing_gone_under_the_work_is_not_credited_and_the_plank_comes_back() {
    let (mut s, sid, _plank) = mend_scene();
    assert!(
        s.start(DesignationKind::Mend(sid), true),
        "a job is planned"
    );
    let order = s.w.designations[0].id;
    s.until_work_begun();
    s.w.structures.retain(|b| b.id != sid);
    s.run(2500, |_| false);
    assert_eq!(s.credit(Trade::Repair), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
    assert_eq!(sweep_and_count_planks(&mut s), 1, "the plank is back");
    assert!(
        s.w.designations.iter().all(|d| d.id != order),
        "the order was swept"
    );
}

// ------------------------------------------------------------------- dig

fn dig_scene(ground: Material) -> Scene {
    let mut s = scene();
    s.w.grid.set(T.offset(0, 0, -1), Tile::solid(ground));
    s
}

#[test]
fn clay_is_dug_from_a_clay_bank() {
    let mut s = dig_scene(Material::CLAY);
    assert!(s.start(DesignationKind::DigEarth, false));
    s.run(1500, |_| false);
    assert_eq!(s.new_items(), vec![(ItemKind::Clay, 3)], "three clay");
    assert_eq!(s.credit(Trade::Excavator), 1, "credited");
}

#[test]
fn a_dig_on_ground_that_is_no_clay_is_given_no_job() {
    let mut s = dig_scene(Material::GRANITE);
    assert!(
        !s.start(DesignationKind::DigEarth, false),
        "a job was planned"
    );
}

#[test]
fn ground_covered_under_the_job_gives_no_clay_and_no_credit() {
    let mut s = dig_scene(Material::CLAY);
    assert!(s.start(DesignationKind::DigEarth, false));
    s.until_work_begun();
    s.w.grid
        .set(T.offset(0, 0, -1), Tile::solid(Material::GRANITE));
    s.run(1500, |_| false);
    assert!(
        s.new_items().is_empty(),
        "nothing was dug: {:?}",
        s.new_items()
    );
    assert_eq!(s.credit(Trade::Excavator), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}
