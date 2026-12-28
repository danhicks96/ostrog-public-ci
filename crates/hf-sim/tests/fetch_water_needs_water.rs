//! #1937: a vessel of water is poured into the household's barrel only if it was really filled
//! and the barrel still stands. The water is taken at the source (a well, the water's edge, a
//! hearth melting snow, another household's barrel) when the worker stands there: if that source
//! is gone, or the household has no vessel left, nothing is taken and nothing is poured. A
//! barrel that was taken down leaves the water nowhere to go. Water already drawn is poured
//! though the source has gone since, and the household's own barrel is never the water fetched
//! for it: where it is all the water there is, people drink from it and nothing is added.

use hf_sim::ids::{AgentId, CommunityId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::Activity;
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::vocation::Trade;
use hf_sim::water::{self, DrinkSource};
use hf_sim::work::plan::Step;
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

struct Scene {
    w: World,
    who: AgentId,
    cid: CommunityId,
    barrel: TilePos,
    well: TilePos,
}

fn freeze(w: &mut World, c: f32) {
    let mut wx = hf_sim::systems::weather::current(w);
    wx.temperature_c = c;
    wx.sky = hf_sim::systems::weather::Sky::Clear;
    w.force_weather = Some(wx);
    w.weather = wx;
}

/// A meadow with one settler, a household barrel beside home holding nothing, a bucket at home
/// and a finished well a few tiles off.
fn scene() -> Scene {
    let mut w = World::generate(1937, GenParams::small());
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
    let cid = w.agents[0].community.expect("a household");
    let home = w.communities[0].home;
    let barrel = home.offset(2, 2, 0);
    let well = home.offset(7, 0, 0);
    w.place_structure(StructureKind::Barrel, barrel, Material::WOOD, true);
    w.place_structure(StructureKind::Well, well, Material::STONE_BLOCK, true);
    w.drop_item(ItemKind::Bucket, 1, home.offset(1, 0, 0));
    w.communities[0].water = 0;
    w.ensure_nav();
    Scene {
        w,
        who: ids[0],
        cid,
        barrel,
        well,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum When {
    /// After the order is planned, before the worker has taken a step.
    Start,
    /// Once the vessel has been filled at the source and the worker is on the way back.
    Drawn,
}

impl Scene {
    fn water(&self) -> u32 {
        self.w.communities[0].water
    }

    fn credit(&self) -> u64 {
        self.w
            .meta
            .lives
            .as_ref()
            .unwrap()
            .careers
            .get(&self.who)
            .and_then(|c| c.work.get(&Trade::Water))
            .copied()
            .unwrap_or(0)
    }

    fn order_done(&self) -> bool {
        self.w
            .designations
            .iter()
            .find(|d| d.kind == DesignationKind::FetchWater)
            .is_none_or(|d| d.done)
    }

    fn post(&mut self) {
        let mut d = settlement::make(&mut self.w, DesignationKind::FetchWater, self.barrel, 5);
        d.community = Some(self.cid);
        self.w.designations.push(d);
        self.w.rebuild_caches();
        self.w.ensure_nav();
    }

    fn drawn(&self) -> u32 {
        match &self.w.agents[0].activity {
            Activity::Working { plan } => plan
                .steps
                .iter()
                .find_map(|s| match s {
                    Step::Fill { drawn, .. } => Some(*drawn),
                    _ => None,
                })
                .unwrap_or(0),
            _ => 0,
        }
    }

    /// Post the order, plan it, and run the worker through it, changing the world once at
    /// `when`. Returns whether the order could be planned.
    fn fetch(&mut self, when: When, change: impl FnOnce(&mut World)) -> bool {
        self.post();
        let Some(job) = planner::plan_for(&self.w, self.who, &self.w.designations[0]) else {
            return false;
        };
        let until = self.w.meta.tick + 4000;
        assert!(self.w.reservations.acquire_all(self.who, &job.keys, until));
        self.w.agents[0].activity = Activity::Working { plan: job.plan };
        let mut change = Some(change);
        if when == When::Start {
            (change.take().unwrap())(&mut self.w);
        }
        for _ in 0..TICKS_PER_DAY {
            if when == When::Drawn && self.drawn() > 0 {
                if let Some(c) = change.take() {
                    c(&mut self.w);
                }
            }
            if work::run(&mut self.w, 0) {
                break;
            }
            movement::step(&mut self.w);
            self.w.meta.tick += 1;
            if !matches!(self.w.agents[0].activity, Activity::Working { .. }) {
                break;
            }
        }
        assert!(change.is_none(), "the change was never made");
        true
    }
}

fn take_down(w: &mut World, at: TilePos) {
    w.structures.retain(|s| s.pos != at);
    w.rebuild_caches();
}

#[test]
fn a_vessel_filled_at_the_well_is_poured_into_the_barrel_and_credited() {
    let mut s = scene();
    assert!(s.fetch(When::Start, |_| {}), "the order is planned");
    assert_eq!(s.water(), water::VESSEL);
    assert_eq!(s.credit(), 1);
    assert!(s.order_done());
}

#[test]
fn a_well_taken_down_before_the_vessel_is_filled_gives_no_water() {
    let mut s = scene();
    let well = s.well;
    assert!(s.fetch(When::Start, move |w| take_down(w, well)));
    assert_eq!(s.water(), 0, "no water came from a well that was gone");
    assert_eq!(s.credit(), 0);
}

#[test]
fn a_household_with_no_vessel_left_fills_nothing() {
    let mut s = scene();
    assert!(s.fetch(When::Start, |w| {
        w.items.retain(|it| it.kind != ItemKind::Bucket);
    }));
    assert_eq!(s.water(), 0, "no vessel, no water");
    assert_eq!(s.credit(), 0);
}

#[test]
fn a_barrel_taken_down_leaves_the_water_nowhere_to_go() {
    let mut s = scene();
    let barrel = s.barrel;
    assert!(s.fetch(When::Start, move |w| take_down(w, barrel)));
    assert_eq!(s.water(), 0, "the store holds nothing without its barrel");
    assert_eq!(s.credit(), 0);
    assert!(s.order_done(), "the order is spent");
}

#[test]
fn water_already_drawn_is_poured_though_the_well_has_gone_since() {
    let mut s = scene();
    let well = s.well;
    assert!(s.fetch(When::Drawn, move |w| take_down(w, well)));
    assert_eq!(s.water(), water::VESSEL, "the vessel was filled before");
    assert_eq!(s.credit(), 1);
}

#[test]
fn a_store_is_topped_up_to_its_limit_and_no_further() {
    let mut s = scene();
    s.w.communities[0].water = water::STORE_MAX - 2;
    assert!(s.fetch(When::Start, |_| {}));
    assert_eq!(s.water(), water::STORE_MAX);
}

#[test]
fn the_households_own_barrel_is_not_water_to_fetch_for_it() {
    // Frozen over, with no well and no hearth: the barrel is the only water there is. A person
    // drinks from it, and no one is sent to fill it from itself.
    let mut s = scene();
    freeze(&mut s.w, -15.0);
    take_down(&mut s.w, s.well);
    s.w.communities[0].water = 10;
    s.w.ensure_nav();
    let spot = water::nearest(&s.w, s.barrel, 40).expect("drinking from the barrel stands");
    assert_eq!(spot.source, s.barrel);
    assert!(water::nearest_for_store(&s.w, s.barrel, 40, s.cid).is_none());
    assert!(
        !s.fetch(When::Start, |_| {}),
        "no order to fill it from itself"
    );
    assert_eq!(s.water(), 10, "nothing was added");
    assert_eq!(s.credit(), 0);
    // And they can still drink from it.
    let i = 0;
    s.w.agents[i].pos = s.barrel.offset(1, 0, 0);
    assert!(water::drink(&mut s.w, i));
    assert_eq!(s.water(), 9);
}

#[test]
fn a_well_is_water_to_fetch_though_the_barrel_holds_water() {
    let mut s = scene();
    freeze(&mut s.w, -15.0);
    s.w.communities[0].water = 10;
    let spot = water::nearest_for_store(&s.w, s.barrel, 40, s.cid).expect("the well serves");
    assert_eq!(spot.source, s.well);
    assert!(s.fetch(When::Start, |_| {}));
    assert_eq!(s.water(), 16);
}

#[test]
fn another_households_barrel_gives_a_vessel_and_is_drawn_down() {
    let mut s = scene();
    // A second household with its own barrel and a little water in it.
    let mut other = s.w.communities[0].clone();
    other.id = CommunityId(s.cid.0 + 100);
    other.home = s.barrel.offset(20, 0, 0);
    other.water = 4;
    let theirs = other.home.offset(1, 1, 0);
    let oid = other.id;
    s.w.communities.push(other);
    s.w.place_structure(StructureKind::Barrel, theirs, Material::WOOD, true);
    s.w.ensure_nav();
    let source = DrinkSource::Barrel {
        at: theirs,
        community: oid,
    };
    s.w.agents[0].pos = theirs.offset(1, 0, 0);
    assert_eq!(water::fill(&mut s.w, 0, source, s.cid), 4, "what is left");
    assert_eq!(s.w.communities[1].water, 0);
    assert_eq!(
        water::fill(&mut s.w, 0, source, s.cid),
        0,
        "an empty barrel gives nothing"
    );
    s.w.communities[1].water = 20;
    assert_eq!(water::fill(&mut s.w, 0, source, s.cid), water::VESSEL);
    assert_eq!(s.w.communities[1].water, 20 - water::VESSEL);
}

#[test]
fn the_filling_is_refused_from_the_households_own_barrel_and_from_afar() {
    let mut s = scene();
    s.w.communities[0].water = 10;
    let own = DrinkSource::Barrel {
        at: s.barrel,
        community: s.cid,
    };
    s.w.agents[0].pos = s.barrel.offset(1, 0, 0);
    assert_eq!(water::fill(&mut s.w, 0, own, s.cid), 0);
    assert_eq!(s.water(), 10);
    let well = DrinkSource::Well(s.well);
    s.w.agents[0].pos = s.well.offset(1, 0, 0);
    assert_eq!(water::fill(&mut s.w, 0, well, s.cid), water::VESSEL);
    s.w.agents[0].pos = s.well.offset(5, 0, 0);
    assert_eq!(water::fill(&mut s.w, 0, well, s.cid), 0, "not beside it");
}

#[test]
fn an_order_for_a_barrel_that_is_gone_is_not_planned_and_is_let_go() {
    let mut s = scene();
    s.post();
    assert!(planner::plan_for(&s.w, s.who, &s.w.designations[0]).is_some());
    take_down(&mut s.w, s.barrel);
    assert!(
        planner::plan_for(&s.w, s.who, &s.w.designations[0]).is_none(),
        "nothing to pour into"
    );
    // The hourly sweep lets the order go, so it does not stand in for water on its way.
    s.w.meta.autoplan = true;
    s.w.meta.tick = TICKS_PER_HOUR * 9;
    settlement::step(&mut s.w);
    assert!(
        !s.w.designations
            .iter()
            .any(|d| d.kind == DesignationKind::FetchWater && d.pos == s.barrel),
        "the stale order was let go"
    );
}

/// Where the water is further than a short walk, the household's own barrel is the nearest place to
/// drink. The order to fill it goes to the water all the same.
#[test]
fn a_barrel_is_filled_from_the_far_well_and_not_from_itself() {
    let mut w = World::generate(1937, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.waters.bodies.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let who = w.found_party(1)[0];
    w.designations.clear();
    let cid = w.agents[0].community.expect("a household");
    let home = w.communities[0].home;
    let barrel = home.offset(2, 2, 0);
    let well = home.offset(22, 2, 0);
    w.place_structure(StructureKind::Barrel, barrel, Material::WOOD, true);
    w.place_structure(StructureKind::Well, well, Material::STONE_BLOCK, true);
    w.drop_item(ItemKind::Bucket, 1, home.offset(1, 0, 0));
    w.communities[0].water = 3;
    let mut d = settlement::make(&mut w, DesignationKind::FetchWater, barrel, 5);
    d.community = Some(cid);
    w.designations.push(d);
    w.rebuild_caches();
    w.ensure_nav();

    let job = planner::plan_for(&w, who, &w.designations[0]).expect("there is a well to go to");
    let until = w.meta.tick + 4000;
    assert!(w.reservations.acquire_all(who, &job.keys, until));
    w.agents[0].activity = Activity::Working { plan: job.plan };
    let mut nearest = i32::MAX;
    for _ in 0..TICKS_PER_DAY {
        nearest = nearest.min(w.agents[0].pos.dist(well));
        if work::run(&mut w, 0) {
            break;
        }
        movement::step(&mut w);
        w.meta.tick += 1;
        if !matches!(w.agents[0].activity, Activity::Working { .. }) {
            break;
        }
    }
    assert_eq!(
        w.communities[0].water,
        3 + water::VESSEL,
        "a vessel is poured in"
    );
    assert!(
        nearest <= 1,
        "the water came from the well, {nearest} tiles away at the closest"
    );
}

/// Two households near each other and one well further off: the water comes from the well. If a
/// neighbour's barrel counted as the nearest water, each would fill from the other for ever. With
/// no other water, the neighbour's barrel is still drawn on.
#[test]
fn a_neighbours_barrel_is_a_last_resort_and_not_the_nearest_water() {
    let mut s = scene();
    freeze(&mut s.w, 15.0);
    s.w.waters.bodies.clear();
    let (old, far) = (s.well, s.barrel.offset(20, 0, 0));
    take_down(&mut s.w, old);
    s.w.place_structure(StructureKind::Well, far, Material::STONE_BLOCK, true);
    let mut other = s.w.communities[0].clone();
    other.id = CommunityId(s.cid.0 + 100);
    other.home = s.barrel.offset(0, 16, 0);
    other.water = 12;
    let theirs = other.home.offset(1, 1, 0);
    s.w.communities.push(other);
    s.w.place_structure(StructureKind::Barrel, theirs, Material::WOOD, true);
    s.w.ensure_nav();
    assert!(theirs.dist(s.barrel) < far.dist(s.barrel), "the staging");
    let spot = water::nearest_for_store(&s.w, s.barrel, 40, s.cid).expect("water in reach");
    assert_eq!(spot.source, far, "the well, not the neighbour's store");
    take_down(&mut s.w, far);
    s.w.ensure_nav();
    let spot = water::nearest_for_store(&s.w, s.barrel, 40, s.cid).expect("a last resort");
    assert_eq!(spot.source, theirs);
}
