//! #1935: a wall, a door, a roof or a structure is built and credited only where the site still
//! takes it when the work is finished. A roof whose wall has gone since it was planned is not
//! laid; a wall, a door or a structure is not built into water, and a wall or a structure is not
//! built over something already standing there; a structure on shut-in rock is not built. Nothing
//! is made, recorded or credited. A structure order is spent and what was delivered to it is
//! given back by the sweep; a wall, door or roof order waits on the board with its materials. A
//! roof its wall holds, a wall on open ground, a door set in a built wall and a structure on dry
//! ground are built as before.

use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::vocation::Trade;
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Shape, Tile, TileFlags};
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
    let mut w = World::generate(1935, GenParams::small());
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

fn water() -> Tile {
    Tile {
        material: Material::WATER,
        shape: Shape::Open,
        flags: TileFlags(TileFlags::WATER),
    }
}

impl Scene {
    /// Make the order with all its materials delivered, plan it for the worker if it can be
    /// planned and put them to it. Returns whether a job was planned.
    fn start(&mut self, kind: DesignationKind) -> bool {
        self.w.rebuild_caches();
        self.w.ensure_nav();
        let mut order = settlement::make(&mut self.w, kind, T, 3);
        for r in order.requirements.iter_mut() {
            r.delivered = r.needed;
            r.material = Material::WOOD;
            r.quality = 0.5;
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

    /// Work and walk the worker for up to `max` ticks, until `stop` holds or the job is over.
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
        self.run(1500, |s| {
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

    fn done(&self) -> bool {
        self.w.designations.first().is_none_or(|d| d.done)
    }

    /// Whether the order is on the board still, not spent.
    fn waiting(&self) -> bool {
        self.w.designations.first().is_some_and(|d| !d.done)
    }

    fn materials_held(&self) -> bool {
        self.w.designations.first().is_some_and(|d| {
            d.requirements
                .iter()
                .all(|r| r.delivered >= r.needed && r.needed > 0)
        })
    }

    /// The sweep at the next planning hour, then how many of `kind` lie about.
    fn sweep_and_count(&mut self, kind: ItemKind) -> u32 {
        self.w.meta.autoplan = true;
        self.w.meta.tick = (self.w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        settlement::step(&mut self.w);
        self.w
            .items
            .iter()
            .filter(|it| it.kind == kind)
            .map(|it| it.count)
            .sum()
    }

    fn hearth_at_t(&mut self) {
        self.w
            .place_structure(StructureKind::Hearth, T, Material::STONE_BLOCK, true);
    }

    fn standing(&self, kind: StructureKind) -> usize {
        self.w
            .structures
            .iter()
            .filter(|s| s.kind == kind && s.pos == T)
            .count()
    }
}

fn wall() -> Tile {
    Tile::solid(Material::WOOD)
}

// -------------------------------------------------------------------- roof

fn roof_scene() -> Scene {
    let mut s = scene();
    s.w.grid.set(T.offset(1, 0, 0), wall());
    s
}

const THATCH: DesignationKind = DesignationKind::BuildRoof(Material::THATCH);

#[test]
fn a_roof_a_wall_holds_is_laid_and_credited() {
    let mut s = roof_scene();
    assert!(s.start(THATCH), "a job was planned");
    s.run(2500, |s| s.done());
    assert!(s.w.roofs.contains_key(&T), "the roof is laid");
    assert_eq!(s.credit(Trade::Roofer), 1, "the roofer is credited");
}

#[test]
fn a_roof_whose_wall_is_gone_under_the_job_is_not_laid() {
    let mut s = roof_scene();
    assert!(s.start(THATCH));
    s.until_work_begun();
    // The wall that held it is gone.
    s.w.grid.set(T.offset(1, 0, 0), Tile::AIR);
    s.run(2500, |s| s.done());
    assert!(!s.w.roofs.contains_key(&T), "no roof was laid");
    assert_eq!(s.credit(Trade::Roofer), 0, "nobody is credited");
    assert!(s.waiting(), "the order waits for a wall");
    assert!(s.materials_held(), "its materials stay with it");
}

#[test]
fn a_roof_order_with_no_wall_to_hold_it_is_given_no_job() {
    let mut s = scene();
    assert!(!s.start(THATCH), "a job was planned");
}

// -------------------------------------------------------------------- wall

const TIMBER: DesignationKind = DesignationKind::BuildWall(Material::WOOD);

#[test]
fn a_wall_on_open_ground_is_built_and_credited() {
    let mut s = scene();
    assert!(s.start(TIMBER), "a job was planned");
    s.run(2500, |s| s.done());
    assert_eq!(s.w.grid.get(T).shape, Shape::Wall, "the wall stands");
    assert_eq!(s.credit(Trade::Framer), 1, "the framer is credited");
}

#[test]
fn a_wall_is_not_built_across_a_hearth_set_there_since() {
    let mut s = scene();
    assert!(s.start(TIMBER));
    s.until_work_begun();
    s.hearth_at_t();
    s.run(2500, |s| s.done());
    assert_ne!(s.w.grid.get(T).shape, Shape::Wall, "no wall was built");
    assert_eq!(s.standing(StructureKind::Hearth), 1, "the hearth stands");
    assert_eq!(s.credit(Trade::Framer), 0, "nobody is credited");
    assert!(s.waiting(), "the order waits");
    assert!(s.materials_held(), "its materials stay with it");
}

#[test]
fn a_wall_order_on_a_tile_with_a_hearth_is_given_no_job() {
    let mut s = scene();
    s.hearth_at_t();
    assert!(!s.start(TIMBER), "a job was planned");
}

#[test]
fn a_wall_is_not_built_into_water_that_has_flooded_the_site() {
    let mut s = scene();
    assert!(s.start(TIMBER));
    s.until_work_begun();
    s.w.grid.set(T, water());
    s.run(2500, |s| s.done());
    assert!(s.w.grid.get(T).is_water(), "the water is left as it was");
    assert_ne!(s.w.grid.get(T).shape, Shape::Wall, "no wall was built");
    assert_eq!(s.credit(Trade::Framer), 0, "nobody is credited");
    assert!(s.waiting(), "the order waits");
}

// -------------------------------------------------------------------- door

#[test]
fn a_door_is_set_in_a_built_wall_as_before() {
    // The wall-to-door conversion is a lawful one.
    let mut s = scene();
    s.w.grid.set(T, wall());
    assert!(s.start(DesignationKind::BuildDoor), "a job was planned");
    s.run(2500, |s| s.done());
    assert!(
        s.w.grid.get(T).flags.has(TileFlags::DOOR),
        "the door is set in the wall"
    );
    assert_eq!(s.credit(Trade::Joiner), 1, "the joiner is credited");
}

#[test]
fn a_door_is_not_set_over_flooded_ground() {
    let mut s = scene();
    assert!(s.start(DesignationKind::BuildDoor));
    s.until_work_begun();
    s.w.grid.set(T, water());
    s.run(2500, |s| s.done());
    assert!(s.w.grid.get(T).is_water(), "the water is left as it was");
    assert!(!s.w.grid.get(T).flags.has(TileFlags::DOOR), "no door");
    assert_eq!(s.credit(Trade::Joiner), 0, "nobody is credited");
    assert!(s.waiting(), "the order waits");
}

// --------------------------------------------------------------- structure

const BED: DesignationKind = DesignationKind::BuildStructure(StructureKind::Bed, Material::WOOD);
const BENCH: DesignationKind =
    DesignationKind::BuildStructure(StructureKind::Workbench, Material::WOOD);

#[test]
fn a_bed_on_dry_ground_is_built_and_credited() {
    let mut s = scene();
    assert!(s.start(BED), "a job was planned");
    s.run(2500, |s| s.done());
    assert_eq!(s.standing(StructureKind::Bed), 1, "the bed stands");
    assert_eq!(s.credit(Trade::Fitter), 1, "the fitter is credited");
}

#[test]
fn a_bed_is_not_built_in_water_and_its_materials_come_back() {
    let mut s = scene();
    assert!(s.start(BED));
    let planks = s.w.designations[0]
        .requirements
        .iter()
        .find(|r| r.kind == ItemKind::Plank)
        .map_or(0, |r| r.needed);
    s.until_work_begun();
    s.w.grid.set(T, water());
    s.run(2500, |s| s.done());
    assert_eq!(s.standing(StructureKind::Bed), 0, "no bed was built");
    assert_eq!(s.credit(Trade::Fitter), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
    assert_eq!(
        s.sweep_and_count(ItemKind::Plank),
        planks,
        "what was delivered comes back"
    );
}

#[test]
fn a_bench_is_not_built_over_a_hearth_set_there_since() {
    let mut s = scene();
    assert!(s.start(BENCH));
    s.until_work_begun();
    s.hearth_at_t();
    s.run(2500, |s| s.done());
    assert_eq!(
        s.standing(StructureKind::Workbench),
        0,
        "no bench was built"
    );
    assert_eq!(s.standing(StructureKind::Hearth), 1, "the hearth stands");
    assert_eq!(s.credit(Trade::Millwright), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_bench_is_not_built_in_rock_that_has_shut_the_site_in() {
    let mut s = scene();
    assert!(s.start(BENCH));
    s.until_work_begun();
    s.w.grid.set(T, Tile::solid(Material::GRANITE));
    s.run(2500, |s| s.done());
    assert_eq!(
        s.standing(StructureKind::Workbench),
        0,
        "no bench was built"
    );
    assert_eq!(s.credit(Trade::Millwright), 0, "nobody is credited");
    assert!(s.done(), "the order is spent");
}

#[test]
fn a_structure_order_on_a_wet_site_is_given_no_job() {
    let mut s = scene();
    s.w.grid.set(T, water());
    assert!(!s.start(BED), "a job was planned");
}

#[test]
fn a_structure_order_nobody_holds_on_a_flooded_site_is_let_go_and_gives_back() {
    let mut s = scene();
    s.w.rebuild_caches();
    let mut order = settlement::make(&mut s.w, BED, T, 3);
    for r in order.requirements.iter_mut() {
        r.delivered = r.needed;
        r.material = Material::WOOD;
        r.quality = 0.5;
    }
    let planks = order
        .requirements
        .iter()
        .find(|r| r.kind == ItemKind::Plank)
        .map_or(0, |r| r.needed);
    s.w.designations.push(order);
    s.w.grid.set(T, water());
    assert_eq!(
        s.sweep_and_count(ItemKind::Plank),
        planks,
        "what was delivered comes back"
    );
    assert!(
        s.w.designations.iter().all(|d| d.kind != BED),
        "the order was let go"
    );
}

#[test]
fn a_wall_order_on_a_flooded_site_stays_on_the_board_for_the_water_to_go() {
    // Unlike a structure, a wall of a house's plan is not let go: the house reposts what is gone.
    let mut s = scene();
    s.w.rebuild_caches();
    let order = settlement::make(&mut s.w, TIMBER, T, 3);
    s.w.designations.push(order);
    s.w.grid.set(T, water());
    s.w.meta.autoplan = true;
    s.w.meta.tick = TICKS_PER_DAY * 31;
    settlement::step(&mut s.w);
    assert!(
        s.w.designations.iter().any(|d| d.kind == TIMBER),
        "the wall order stays"
    );
}
