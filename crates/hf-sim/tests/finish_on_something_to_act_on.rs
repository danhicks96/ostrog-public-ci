//! #1940 (siblings): an order to quarry, cut stairs, clear a roof or sweep a floor is done,
//! credited and recorded only if there is still something to act on when it is finished: rock to
//! cut, snow lying within reach of the ladder, dirt on the floor. Where there is none the order is
//! spent, nothing is made or recorded and nobody is credited. Rock, snow and dirt are worked as
//! before.

use hf_sim::building::Roof;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::society::HousePlan;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::vocation::Trade;
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile};
use hf_sim::World;

/// Where the order is, at the surface (z = 2) of a flattened meadow.
const T: TilePos = TilePos::new(26, 20, 2);

struct Scene {
    w: World,
    i: usize,
    who: AgentId,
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
    Scene { w, i, who }
}

impl Scene {
    /// Make the order, plan it for the worker if it can be planned and put them to it. Returns
    /// whether a job was planned.
    fn start(&mut self, kind: DesignationKind) -> bool {
        self.w.rebuild_caches();
        self.w.ensure_nav();
        let order = settlement::make(&mut self.w, kind, T, 3);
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

    /// Work and walk the worker for up to `max` ticks, until `stop` holds or the order is over.
    fn run(&mut self, max: usize, stop: impl Fn(&Scene) -> bool) {
        for _ in 0..max {
            if stop(self) {
                return;
            }
            if work::run(&mut self.w, self.i) {
                return;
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

    fn mined(&self) -> usize {
        self.w
            .events
            .pending
            .iter()
            .filter(|e| matches!(&e.kind, EventKind::Mined { at, .. } if *at == T))
            .count()
    }

    fn done(&self) -> bool {
        self.w.designations.first().is_none_or(|d| d.done)
    }

    fn items_lying(&self) -> usize {
        self.w.items.len()
    }
}

fn rock() -> Tile {
    Tile::solid(Material::GRANITE)
}

// ------------------------------------------------------------------ quarry

/// A scene with a face of rock standing at `T`.
fn face_scene() -> Scene {
    let mut s = scene();
    s.w.grid.set(T, rock());
    s
}

#[test]
fn a_face_of_rock_is_quarried_credited_and_recorded() {
    let mut s = face_scene();
    let before = s.items_lying();
    assert!(s.start(DesignationKind::Mine), "a job was planned");
    s.run(2500, |s| s.done());
    assert_ne!(s.w.grid.get(T).shape, Shape::Wall, "the face was cut");
    assert!(s.items_lying() > before, "stone came off it");
    assert_eq!(s.mined(), 1, "the cut is recorded");
    assert_eq!(s.credit(Trade::Miner), 1, "the miner is credited");
}

#[test]
fn a_face_cut_away_under_the_job_gives_no_stone_and_no_credit() {
    let mut s = face_scene();
    assert!(s.start(DesignationKind::Mine));
    s.until_work_begun();
    // Someone else has taken it out while the work was going on.
    s.w.grid.set(T, Tile::AIR);
    let before = s.items_lying();
    s.run(2500, |s| s.done());
    assert_eq!(s.items_lying(), before, "no stone was made");
    assert_eq!(s.mined(), 0, "no cut is recorded");
    assert_eq!(s.credit(Trade::Miner), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_quarry_order_on_open_ground_is_given_no_job() {
    let mut s = scene();
    assert!(!s.start(DesignationKind::Mine), "a job was planned");
}

#[test]
fn a_quarry_nobody_holds_on_open_ground_is_let_go_by_the_sweep() {
    let mut s = scene();
    s.w.rebuild_caches();
    let order = settlement::make(&mut s.w, DesignationKind::Mine, T, 3);
    s.w.designations.push(order);
    s.w.meta.autoplan = true;
    s.w.meta.tick = TICKS_PER_DAY * 31;
    settlement::step(&mut s.w);
    assert!(
        s.w.designations
            .iter()
            .all(|d| d.kind != DesignationKind::Mine),
        "the order was let go"
    );
}

// ------------------------------------------------------------------ stairs

/// A scene with a face of rock below the ground at `T` (the worker stands on the tile above).
fn shaft_scene() -> (Scene, TilePos) {
    let mut s = scene();
    let at = T.offset(0, 0, -1);
    s.w.grid.set(at, rock());
    (s, at)
}

fn start_shaft(s: &mut Scene, at: TilePos) -> bool {
    s.w.rebuild_caches();
    s.w.ensure_nav();
    let order = settlement::make(&mut s.w, DesignationKind::DigStairs, at, 3);
    let planned = planner::plan_for(&s.w, s.who, &order);
    s.w.designations.push(order);
    match planned {
        Some(job) => {
            assert!(s
                .w
                .reservations
                .acquire_all(s.who, &job.keys, s.w.meta.tick + 4000));
            s.w.agents[s.i].activity = Activity::Working { plan: job.plan };
            true
        }
        None => false,
    }
}

#[test]
fn a_shaft_is_cut_credited_where_there_is_rock() {
    let (mut s, at) = shaft_scene();
    assert!(start_shaft(&mut s, at), "a job was planned");
    s.run(3500, |s| s.done());
    assert_eq!(s.w.grid.get(at).shape, Shape::StairsUp, "the stair was cut");
    assert_eq!(s.credit(Trade::Shaft), 1, "the digger is credited");
}

#[test]
fn a_shaft_where_the_rock_is_gone_under_the_job_is_not_credited() {
    let (mut s, at) = shaft_scene();
    assert!(start_shaft(&mut s, at));
    s.until_work_begun();
    // The rock is cut away and leaves a floor to stand on.
    s.w.grid.set(at, Tile::floor(Material::GRANITE));
    s.run(3500, |s| s.done());
    assert_eq!(s.w.grid.get(at).shape, Shape::Floor, "no stair was cut");
    assert_eq!(s.credit(Trade::Shaft), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_shaft_order_where_the_rock_is_already_gone_is_given_no_job() {
    let (mut s, at) = shaft_scene();
    // The rock is already cut away and leaves a floor to stand on, so the tile above is
    // walkable and the only thing against the job is that there is nothing to cut.
    s.w.grid.set(at, Tile::floor(Material::GRANITE));
    assert!(!start_shaft(&mut s, at), "a job was planned");
}

// -------------------------------------------------------------------- roof

fn snowed(snow: f32) -> Roof {
    Roof {
        material: Material::WOOD,
        quality: 0.6,
        built: 0,
        snow,
    }
}

#[test]
fn snow_lying_on_the_roof_is_cleared_and_credited() {
    let mut s = scene();
    s.w.roofs.insert(T, snowed(6.0));
    s.w.roofs.insert(T.offset(2, 0, 0), snowed(6.0));
    assert!(s.start(DesignationKind::ClearRoof), "a job was planned");
    s.run(2500, |s| s.done());
    assert!(
        s.w.roofs.values().all(|r| r.snow == 0.0),
        "the snow is off the roof"
    );
    assert_eq!(s.credit(Trade::Snow), 1, "the worker is credited");
}

#[test]
fn snow_that_has_gone_under_the_job_is_not_credited() {
    let mut s = scene();
    s.w.roofs.insert(T, snowed(6.0));
    assert!(s.start(DesignationKind::ClearRoof));
    s.until_work_begun();
    // It thawed, or slid, while they climbed.
    for r in s.w.roofs.values_mut() {
        r.snow = 0.0;
    }
    s.run(2500, |s| s.done());
    assert_eq!(s.credit(Trade::Snow), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_roof_clear_of_snow_is_given_no_job() {
    let mut s = scene();
    s.w.roofs.insert(T, snowed(0.0));
    assert!(!s.start(DesignationKind::ClearRoof), "a job was planned");
}

#[test]
fn snow_on_a_roof_out_of_reach_does_not_count() {
    let mut s = scene();
    s.w.roofs.insert(T, snowed(0.0));
    s.w.roofs.insert(T.offset(9, 0, 0), snowed(6.0));
    assert!(!s.start(DesignationKind::ClearRoof), "a job was planned");
}

#[test]
fn a_roof_order_nobody_holds_on_clear_roofs_is_let_go_by_the_sweep() {
    let mut s = scene();
    s.w.roofs.insert(T, snowed(0.0));
    s.w.rebuild_caches();
    let order = settlement::make(&mut s.w, DesignationKind::ClearRoof, T, 3);
    s.w.designations.push(order);
    s.w.meta.autoplan = true;
    s.w.meta.tick = TICKS_PER_DAY * 31;
    settlement::step(&mut s.w);
    assert!(
        s.w.designations
            .iter()
            .all(|d| d.kind != DesignationKind::ClearRoof),
        "the order was let go"
    );
}

// ------------------------------------------------------------------- sweep

/// A scene with a house of the worker's community whose floor is the eight tiles x 26..30,
/// y 20..22 with `dirt` lying over two of them.
fn floor_scene(dirt: f32) -> Scene {
    let mut s = scene();
    let mut floor = Vec::new();
    for y in 20..22 {
        for x in 26..30 {
            floor.push(TilePos::new(x, y, 2));
        }
    }
    let cid = s.w.agents[s.i]
        .community
        .expect("the party has a community");
    {
        let c = s.w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        c.house_sites.push(floor[0]);
        c.house_stage.push(3);
        c.house_plans.push(HousePlan {
            floor: floor.clone(),
            ..HousePlan::default()
        });
    }
    if dirt > 0.0 {
        s.w.floor_dirt.insert(floor[1], dirt * 0.7);
        s.w.floor_dirt.insert(floor[2], dirt * 0.3);
    }
    s
}

fn dirt_on_the_floor(s: &Scene) -> f32 {
    s.w.floor_dirt.values().sum()
}

#[test]
fn a_dirty_floor_is_swept_and_the_sweeper_credited() {
    let mut s = floor_scene(0.8);
    assert!(s.start(DesignationKind::Sweep(T)), "a job was planned");
    s.run(2500, |s| s.done());
    assert!(dirt_on_the_floor(&s) < 0.8, "the dirt went down");
    assert_eq!(s.credit(Trade::Steward), 1, "the sweeper is credited");
}

#[test]
fn a_floor_swept_clean_under_the_job_is_not_credited() {
    let mut s = floor_scene(0.8);
    assert!(s.start(DesignationKind::Sweep(T)));
    s.until_work_begun();
    // Someone else has swept it while they were at it.
    s.w.floor_dirt.clear();
    s.run(2500, |s| s.done());
    assert_eq!(s.credit(Trade::Steward), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_clean_floor_is_given_no_sweeping_job() {
    let mut s = floor_scene(0.0);
    assert!(!s.start(DesignationKind::Sweep(T)), "a job was planned");
}

#[test]
fn a_sweep_order_nobody_holds_on_a_clean_floor_is_let_go_by_the_sweep() {
    let mut s = floor_scene(0.0);
    s.w.rebuild_caches();
    let order = settlement::make(&mut s.w, DesignationKind::Sweep(T), T, 3);
    s.w.designations.push(order);
    s.w.meta.autoplan = true;
    s.w.meta.tick = TICKS_PER_DAY * 31;
    settlement::step(&mut s.w);
    assert!(
        s.w.designations
            .iter()
            .all(|d| !matches!(d.kind, DesignationKind::Sweep(_))),
        "the order was let go"
    );
}
