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
        self.run_fetch(when, change)
    }

    fn run_fetch(&mut self, when: When, change: impl FnOnce(&mut World)) -> bool {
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

fn finite_source() -> Scene {
    let mut s = scene();
    take_down(&mut s.w, s.well);
    s.w.waters.bodies.clear();
    freeze(&mut s.w, 15.0);
    let mut other = s.w.communities[0].clone();
    other.id = CommunityId(s.cid.0 + 100);
    other.home = s.barrel.offset(18, 0, 0);
    other.water = 9;
    let theirs = other.home.offset(1, 0, 0);
    let oid = other.id;
    s.w.communities.push(other);
    s.w.place_structure(StructureKind::Barrel, theirs, Material::WOOD, true);
    s.w.rebuild_caches();
    s.w.ensure_nav();
    let from = water::nearest_for_store(&s.w, s.barrel, 40, s.cid).unwrap();
    assert_eq!(from.source, theirs);
    s.post();
    let plan = planner::plan_for(&s.w, s.who, &s.w.designations[0])
        .unwrap()
        .plan;
    assert!(plan.steps.iter().any(|step| matches!(step,
        Step::Fill { source: DrinkSource::Barrel { at, community }, drawn: 0 }
        if *at == theirs && *community == oid)));
    s.w.designations.clear();
    s
}

fn check_return(headroom: Option<u32>) {
    let mut s = finite_source();
    let barrel = s.barrel;
    let existing = headroom.map_or(0, |room| water::STORE_MAX - room);
    assert!(s.fetch(When::Drawn, |w| {
        assert_eq!(w.communities[1].water, 3);
        assert_eq!(w.communities[0].water, 0);
        w.communities[0].water = existing;
        if headroom.is_none() {
            take_down(w, barrel);
        }
    }));
    let accepted = headroom.unwrap_or(0).min(water::VESSEL);
    assert_eq!(s.water(), existing + accepted);
    let spills: Vec<_> =
        s.w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .collect();
    let lost: u32 = spills
        .iter()
        .map(|e| {
            serde_json::to_value(&e.kind).unwrap()["FetchSpilled"]["amount"]
                .as_u64()
                .unwrap() as u32
        })
        .sum();
    assert_eq!(
        s.w.communities[1].water + s.water() + s.drawn() + lost,
        9 + existing,
        "each drink has a destination"
    );
    assert_eq!(spills.len(), usize::from(accepted < water::VESSEL));
    assert_eq!(s.credit(), u64::from(accepted > 0));
    assert!(s.order_done());
}

#[test]
fn a_finite_draw_delivered_in_full_needs_no_spill() {
    check_return(Some(water::VESSEL));
}

#[test]
fn a_barrel_filling_during_the_return_does_not_erase_the_excess() {
    check_return(Some(1));
}

#[test]
fn a_full_barrel_accepts_nothing_and_gives_no_work_credit() {
    check_return(Some(0));
}

#[test]
fn losing_the_barrel_during_the_return_does_not_erase_the_load() {
    check_return(None);
}

#[test]
fn retiring_the_order_mid_return_still_accounts_for_the_draw() {
    let mut s = finite_source();
    assert!(s.fetch(When::Drawn, |w| {
        assert_eq!(w.communities[1].water, 3);
        w.designations.clear();
    }));
    assert_eq!(s.water(), 0);
    assert_eq!(s.credit(), 0);
    let losses: Vec<_> =
        s.w.events
            .pending
            .iter()
            .filter(|event| event.kind_name() == "fetch_spilled")
            .collect();
    assert_eq!(losses.len(), 1);
    assert_eq!(losses[0].participants(), [s.who]);
    assert_eq!(losses[0].at, Some(s.w.agents[0].pos));
    assert_eq!(
        serde_json::to_value(&losses[0].kind).unwrap()["FetchSpilled"]["amount"],
        6
    );
}

#[test]
fn zero_delivered_cannot_earn_a_successful_trip() {
    let mut s = finite_source();
    assert!(s.fetch(When::Drawn, |w| {
        w.communities[0].water = water::STORE_MAX;
    }));
    assert_eq!(s.water(), water::STORE_MAX);
    assert_eq!(s.credit(), 0);
}

/// A nearer barrel may become the preferred place for the next trip.
/// It is no reason to turn away the worker standing beside this one.
fn change_store(remove_receiver: bool) {
    let mut s = finite_source();
    let target = s.barrel;
    assert!(s.fetch(When::Drawn, |w| {
        let home = w.communities[0].home;
        let new = home.offset(-1, 0, 0);
        w.place_structure(StructureKind::Barrel, new, Material::WOOD, true);
        if remove_receiver {
            take_down(w, target);
        }
        assert_eq!(water::barrel(w, home), Some(new));
    }));
    assert_eq!(s.w.communities[1].water, 3);
    assert_eq!(s.credit(), u64::from(!remove_receiver));
    assert_eq!(s.water(), if remove_receiver { 0 } else { water::VESSEL });
    let lost: u64 =
        s.w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .map(|e| {
                serde_json::to_value(&e.kind).unwrap()["FetchSpilled"]["amount"]
                    .as_u64()
                    .unwrap()
            })
            .sum();
    assert_eq!(u64::from(s.water()) + lost, u64::from(water::VESSEL));
}

#[test]
fn a_new_nearer_barrel_does_not_stop_a_valid_pour() {
    change_store(false);
}

#[test]
fn a_new_barrel_elsewhere_cannot_take_the_load_by_itself() {
    change_store(true);
}

fn partial_trip(reload: bool, watched: bool) -> (String, u64, serde_json::Value) {
    use hf_sim::save::{self, snapshot::Snapshot};
    let mut s = finite_source();
    if watched {
        s.w.trace_why(Some(s.who));
    }
    let mut order = None;
    assert!(s.fetch(When::Drawn, |w| {
        assert_eq!(w.communities[1].water, 3);
        order = Some(w.designations[0].id);
        w.communities[0].water = water::STORE_MAX - 1;
        if reload {
            let saved = save::encode(&Snapshot::capture(w)).unwrap();
            *w = save::decode(&saved).unwrap().restore();
            w.ensure_nav();
        }
    }));
    assert_eq!(s.w.communities[1].water, 3);
    assert_eq!(s.water(), water::STORE_MAX);
    assert_eq!(s.credit(), 1);
    assert_eq!(s.drawn(), 0);
    let losses: Vec<_> =
        s.w.events
            .pending
            .iter()
            .filter(|event| event.kind_name() == "fetch_spilled")
            .collect();
    assert_eq!(losses.len(), 1);
    let e = losses[0];
    assert_eq!(e.participants(), [s.who]);
    assert_eq!(e.at, Some(s.w.agents[0].pos));
    assert_eq!(e.tick, s.w.meta.tick);
    let receipt = serde_json::to_value(&e.kind).unwrap();
    let fields = &receipt["FetchSpilled"];
    assert_eq!(fields["amount"], water::VESSEL - 1);
    assert_eq!(fields["stored"], 1);
    assert_eq!(
        fields["order"],
        serde_json::to_value(order.unwrap()).unwrap()
    );
    assert_eq!(fields["cause"], "Capacity");
    let donor = &s.w.communities[1];
    assert_eq!(
        fields["source"],
        serde_json::to_value(DrinkSource::Barrel {
            at: donor.home.offset(1, 0, 0),
            community: donor.id,
        })
        .unwrap()
    );
    (hf_sim::digest::digest(&s.w), e.tick, receipt)
}

#[test]
fn reload_on_return_preserves_the_draw_and_the_one_spill() {
    let ordinary = partial_trip(false, false);
    assert_eq!(ordinary, partial_trip(false, true));
    assert_eq!(ordinary, partial_trip(true, false));
}

fn interrupted(when: When, stop: impl FnOnce(&mut World, AgentId)) {
    let mut s = finite_source();
    let who = s.who;
    let mut where_when = None;
    let charged = when == When::Drawn;
    assert!(s.fetch(when, |w| {
        assert_eq!(w.communities[1].water, if charged { 3 } else { 9 });
        where_when = Some((w.agents[0].pos, w.meta.tick, w.designations[0].id));
        stop(w, who);
        assert!(
            !matches!(&w.agents[0].activity, Activity::Working { plan }
            if plan.designation == where_when.unwrap().2),
            "no actual interruption"
        );
    }));
    assert_eq!(s.water(), 0);
    assert_eq!(s.drawn(), 0);
    assert_eq!(s.credit(), 0);
    let spills: Vec<_> =
        s.w.events
            .pending
            .iter()
            .filter(|event| event.kind_name() == "fetch_spilled")
            .collect();
    assert_eq!(
        spills.len(),
        usize::from(charged),
        "settle one real draw once"
    );
    if charged {
        let e = spills[0];
        let (pos, tick, did) = where_when.unwrap();
        assert_eq!((e.at, e.tick), (Some(pos), tick));
        assert_eq!(e.participants(), [who]);
        let receipt = serde_json::to_value(&e.kind).unwrap();
        let fields = &receipt["FetchSpilled"];
        assert_eq!(fields["order"], serde_json::to_value(did).unwrap());
        assert_eq!(fields["amount"], 6);
        assert_eq!(fields["stored"], 0);
        assert_eq!(fields["cause"], "Interrupted");
    }
}

fn death(w: &mut World, who: AgentId) {
    hf_sim::systems::life::die(w, who, "illness".into());
    hf_sim::systems::life::die(w, who, "illness".into());
    assert!(!w.agents[0].alive);
}

#[test]
fn interruption_by_death_before_the_draw_has_no_spill() {
    interrupted(When::Start, death);
}

#[test]
fn interruption_by_death_records_the_load_once() {
    interrupted(When::Drawn, death);
}

#[test]
fn interruption_by_a_new_activity_records_the_load_once() {
    interrupted(When::Drawn, |w, _| {
        hf_sim::systems::decide::commit(w, 0, Activity::Idle);
        assert!(matches!(w.agents[0].activity, Activity::Idle));
    });
}

#[test]
fn interruption_by_an_answered_cry_records_the_load_once() {
    interrupted(When::Drawn, |w, _| {
        let at = w.agents[0].pos.offset(-3, 1, 0);
        let child = w.spawn_agent(hf_sim::agents::Species::Person, at);
        w.agents[0].children.push(child);
        w.agents[0].heard_cry = Some(hf_sim::agents::HeardCry {
            who: child,
            at,
            tick: w.meta.tick,
            pull: 20.0,
        });
        hf_sim::systems::decide::step(w);
        assert!(
            matches!(w.agents[0].activity, Activity::Going { to, .. } if to == at),
            "actual response was {:?}",
            w.agents[0].activity
        );
    });
}

fn summoned(open: bool, search: bool) {
    use hf_sim::{agents::Species, justice, world::Tile};
    let mut s = finite_source();
    let who = s.who;
    let cid = s.cid;
    assert!(s.fetch(When::Drawn, |w| {
        let here = w.agents[0].pos;
        let at = justice::hearing_place(w, cid).unwrap();
        assert!(here.dist(at) > 4);
        let caller = w.spawn_agent(Species::Person, at);
        if !search {
            let witness = justice::accuse(w, cid, caller, who, who, "theft", at);
            assert!(witness.is_some());
        }
        w.meta.tick = 18 * TICKS_PER_HOUR;
        w.reservations.renew(who, w.meta.tick + TICKS_PER_HOUR);
        let held = w.reservations.held_by(who);
        assert!(!held.is_empty());
        let activity = w.agents[0].activity.clone();
        let needs = &mut w.agents[0].needs;
        needs.hunger = 1.0;
        needs.thirst = 1.0;
        needs.rest = 1.0;
        let mut original = Vec::new();
        if !open {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    if (dx, dy) != (0, 0) {
                        let p = here.offset(dx, dy, 0);
                        original.push((p, w.grid.get(p)));
                        w.grid.set(p, Tile::solid(Material::STONE_BLOCK));
                    }
                }
            }
            w.rebuild_caches();
            w.nav = None;
            w.ensure_nav();
        }
        let path = w.agents[0].path.clone();
        if search {
            let child = w.spawn_agent(Species::Person, at);
            w.agents[0].children.push(child);
            let cavern = w.grid.caverns.len();
            w.grid.caverns.push(hf_sim::world::gen::caverns::Cavern {
                name: "Lower".into(), centre: at, rx: 2, ry: 2, pool: false, deep: true,
                opened: true, underworld: false, breach: Some(at.offset(-2,0,0)), sealed: false,
                gate_of: Some(cid), keeper: None,
            });
            let opened = w.meta.tick;
            hf_sim::taken::gone(w, &hf_sim::societies::Taking {
                community: cid, cavern, site: "Lower".into(), opener: caller, against: who,
                members: vec![caller], child, takers: vec![], seen_by: None, opened,
                taken: true, found: true, glimpsed_by: vec![], accused: vec![]
            });
            assert!(w.gone_below[0].party.contains(&who));
            assert!(here.dist(w.gone_below[0].stand)>2);
        } else {
            justice::step(w);
        }
        let spills = w
            .events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .count();
        if open {
            if search {
                assert!(matches!(w.agents[0].activity,Activity::Wandering{to} if to == w.gone_below[0].stand));
            } else {
            assert!(
                matches!(&w.agents[0].activity,Activity::Going{then,..}
                if matches!(**then,Activity::Staying{why:hf_sim::mind::Stay::AtMeeting,..})),
                "no actual summons"
            );
            }
            assert!(w.reservations.held_by(who).is_empty());
            assert_eq!(spills, 1);
        } else {
            assert!(
                matches!(&w.agents[0].activity, Activity::Working { .. }),
                "no blocked route"
            );
            assert_eq!(spills, 0, "no handoff on a rejected route");
            assert_eq!(
                w.reservations.held_by(who),
                held,
                "lease must survive a rejected walk"
            );
            assert_eq!(w.agents[0].activity, activity);
            assert_eq!(w.agents[0].path, path);
            for (p, t) in original {
                w.grid.set(p, t);
            }
            w.rebuild_caches();
            w.nav = None;
            w.ensure_nav();
        }
    }));
    assert_eq!(s.water(), if open { 0 } else { water::VESSEL });
    assert_eq!(s.credit(), u64::from(!open));
}

#[test]
fn custody_a_blocked_hearing_leaves_the_worker_with_the_draw() {
    summoned(false, false);
}

#[test]
fn custody_a_real_hearing_walk_ends_the_fetch() {
    summoned(true, false);
}

#[test]
fn custody_run_home_ends_the_fetch() {
    interrupted(When::Drawn, |w, _| {
        hf_sim::systems::combat::run_home(w, 0);
        assert!(matches!(w.agents[0].activity, Activity::Wandering { .. }));
    });
}

#[test]
fn custody_departure_ends_the_fetch() {
    interrupted(When::Drawn, |w, _| {
        hf_sim::systems::society::leave_valley(w, 0);
        assert!(!w.agents[0].alive);
    });
}

#[test]
fn custody_continuation_keeps_the_draw() {
    let mut s = finite_source();
    assert!(s.fetch(When::Drawn, |w| {
        let original = w.agents[0].activity.clone();
        hf_sim::systems::decide::commit(w, 0, original.clone());
        assert_eq!(w.agents[0].activity, original);
    }));
    assert_eq!(s.water(), water::VESSEL);
    assert_eq!(s.credit(), 1);
    assert!(!s
        .w
        .events
        .pending
        .iter()
        .any(|e| e.kind_name() == "fetch_spilled"));
}

#[test]
fn custody_a_direct_switch_cannot_revoke_an_unrelated_key() {
    use hf_sim::work::ResKey;
    interrupted(When::Drawn, |w, who| {
        let other = ResKey::Plant(w.agents[0].pos);
        assert!(w
            .reservations
            .acquire_all(who, &[other], w.meta.tick + 1000));
        let current = ResKey::Designation(w.designations[0].id);
        assert_eq!(w.reservations.holder(current), Some(who));
        hf_sim::systems::decide::commit(w, 0, Activity::Idle);
        assert_eq!(
            w.reservations.holder(other),
            Some(who),
            "another purpose still holds the key"
        );
        assert_eq!(w.reservations.holder(current), None);
    });
}

#[test]
fn custody_a_blocked_search_does_not_revoke_the_lease() {
    summoned(false, true);
}
#[test]
fn custody_a_successful_search_walk_ends_the_fetch() {
    summoned(true, true);
}

impl Scene {
    fn first_choice(&mut self, when: When, change: impl FnOnce(&mut World)) -> bool {
        self.post();
        hf_sim::systems::decide::step(&mut self.w);
        if !matches!(&self.w.agents[0].activity,Activity::Working{plan} if plan.designation==self.w.designations[0].id)
        {
            eprintln!(
                "no first scheduled fetch, got {:?}",
                self.w.agents[0].activity
            );
            return false;
        }
        self.run_fetch(when, change)
    }
}

fn rethink_at_the_source(blocked: bool, initial: u32, watched: bool, reload: bool) {
    use hf_sim::systems::{decide, perceive};
    use hf_sim::work::ResKey;
    let mut s = finite_source();
    s.w.communities[1].water = initial;
    let n = &mut s.w.agents[0].needs;
    n.hunger = 1.;
    n.thirst = 1.;
    n.rest = 1.;
    n.warmth = 1.;
    s.w.agents[0].activity = Activity::Idle;
    s.w.agents[0].idle_ticks = 0;
    if watched {
        s.w.trace_why(Some(s.who));
    }
    let who = s.who;
    assert!(s.first_choice(When::Drawn, |w| {
        if reload {
            use hf_sim::save::{self, snapshot::Snapshot};
            let saved = save::encode(&Snapshot::capture(w)).unwrap();
            *w = save::decode(&saved).unwrap().restore();
            w.ensure_nav();
        }
        let did = w.designations[0].id;
        let original = w.agents[0].activity.clone();
        let before = (w.agents[0].switches, w.agents[0].activity_ticks);
        let lease = ResKey::Designation(did);
        assert_eq!(w.reservations.holder(lease), Some(who));
        let at = w.agents[0].pos.offset(-3, 1, 0);
        let child = w.spawn_agent(hf_sim::agents::Species::Person, at);
        w.agents[0].children.push(child);
        if blocked {
            w.agents[0]
                .work_cooldowns
                .insert(decide::no_way_key(at), w.meta.tick + 400);
        }
        w.sounds
            .push(perceive::Sound::scream(at, Some(child), None));
        perceive::hear(w);
        let cry = w.agents[0].heard_cry.expect("did not hear");
        assert_eq!((cry.who, cry.at), (child, at));
        assert_eq!(w.communities[1].water, initial - water::VESSEL);
        decide::step(w);
        let next = &w.agents[0].activity;
        let loss = w
            .events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .count();
        assert!(w.agents[0].heard_cry.is_none());
        if blocked {
            assert!(
                matches!(next,Activity::Working{plan} if plan.designation==did),
                "no ordinary same-order win"
            );
            assert_eq!(w.reservations.holder(lease), Some(who));
            assert_eq!(*next, original);
            assert_eq!((w.agents[0].switches, w.agents[0].activity_ticks), before);
            assert_eq!(loss, 0);
        } else {
            assert!(
                matches!(next,Activity::Going{to,..} if *to==at),
                "no real response"
            );
            assert_eq!(w.reservations.holder(lease), None);
            assert_eq!(loss, 1);
        }
    }));
    assert_eq!(s.water(), if blocked { water::VESSEL } else { 0 });
    assert_eq!(s.w.communities[1].water, initial - water::VESSEL);
    assert_eq!(s.credit(), u64::from(blocked));
    assert_eq!(
        s.w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .count(),
        usize::from(!blocked)
    );
}
#[test]
fn a_cry_can_interrupt_a_scheduled_fetch() {
    rethink_at_the_source(false, 9, false, false);
}
#[test]
fn a_blocked_cry_keeps_the_existing_fetch() {
    rethink_at_the_source(true, 9, false, false);
}
#[test]
fn a_watched_carrier_keeps_the_existing_fetch() {
    rethink_at_the_source(true, 9, true, false);
}
#[test]
fn a_restored_carrier_keeps_the_existing_fetch() {
    rethink_at_the_source(true, 9, false, true);
}
#[test]
fn reconsidering_after_the_last_draw_still_allows_a_return() {
    rethink_at_the_source(true, 6, false, false);
}

fn displaced(in_flight: bool) {
    use hf_sim::work::ResKey;
    let mut s = finite_source();
    let who = s.who;
    let mut assignment = None;
    assert!(
        s.fetch(if in_flight { When::Drawn } else { When::Start }, |w| {
            let did = w.designations[0].id;
            let key = ResKey::Designation(did);
            let other = w.spawn_agent(hf_sim::agents::Species::Person, w.agents[0].pos);
            assert_eq!(w.reservations.holder(key), Some(who));
            w.reservations.release(who, key);
            assert!(w
                .reservations
                .acquire_all(other, &[key], w.meta.tick + 4000));
            assignment = Some((key, other));
        })
    );
    let (key, other) = assignment.unwrap();
    assert_eq!(s.w.reservations.holder(key), Some(other));
    assert_eq!(s.w.communities[1].water, if in_flight { 3 } else { 9 });
    assert_eq!(s.water(), 0);
    assert_eq!(s.credit(), 0);
    assert_eq!(
        s.w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .count(),
        usize::from(in_flight)
    );
    assert!(!s.order_done());
    assert_eq!(s.w.designations[0].failures, 0);
}

#[test]
fn a_displaced_fetcher_cannot_draw() {
    displaced(false);
}
#[test]
fn a_displaced_fetcher_cannot_pour() {
    displaced(true);
}

#[test]
fn same_order_new_plan_keeps_its_new_reservation() {
    use hf_sim::work::ResKey;
    let mut s = finite_source();
    let who = s.who;
    assert!(s.fetch(When::Drawn, |w| {
        let did = w.designations[0].id;
        let lease = ResKey::Designation(did);
        let another = planner::plan_for(w, who, &w.designations[0]).unwrap();
        assert!(another.keys.contains(&lease));
        assert!(w.reservations.acquire_all(
            who,
            &another.keys,
            w.meta.tick + u64::from(another.estimate) + 600
        ));
        assert_eq!(w.reservations.holder(lease), Some(who));
        let next = Activity::Working { plan: another.plan };
        assert_ne!(w.agents[0].activity, next);
        hf_sim::systems::decide::commit(w, 0, next.clone());
        assert_eq!(w.agents[0].activity, next);
        assert_eq!(
            w.events
                .pending
                .iter()
                .filter(|e| e.kind_name() == "fetch_spilled")
                .count(),
            1
        );
        assert_eq!(w.reservations.holder(lease), Some(who));
    }));
    assert_eq!(s.water(), 3);
    assert_eq!(s.w.communities[1].water, 0);
    assert_eq!(s.credit(), 1);
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Harvest {
    Gone,
    Busy,
    Open,
}

fn alternate_job(state: Harvest, intentions: bool) {
    use hf_sim::systems::{decide, perceive};
    use hf_sim::work::ResKey;
    let mut s = finite_source();
    let n = &mut s.w.agents[0].needs;
    n.hunger = 1.;
    n.thirst = 1.;
    n.rest = 1.;
    n.warmth = 1.;
    s.w.agents[0].activity = Activity::Idle;
    s.w.agents[0].idle_ticks = 0;
    s.w.policy.intentions = intentions;
    s.w.trace_why(Some(s.who));
    let who = s.who;
    assert!(s.first_choice(When::Drawn, |w| {
        let me = w.agents[0].pos;
        let held = ResKey::Designation(w.designations[0].id);
        assert_eq!(w.reservations.holder(held), Some(who));
        let prior = w.agents[0].activity.clone();
        let intent = w.agents[0].intent.clone();
        if intentions {
            assert!(intent.active.is_some());
        }
        let cry = me.offset(-3, 1, 0);
        let child = w.spawn_agent(hf_sim::agents::Species::Person, cry);
        w.agents[0].children.push(child);
        w.agents[0]
            .work_cooldowns
            .insert(decide::no_way_key(cry), w.meta.tick + 400);
        w.sounds
            .push(perceive::Sound::scream(cry, Some(child), None));
        perceive::hear(w);
        assert_eq!(w.agents[0].heard_cry.expect("not heard").who, child);
        let spot = me.offset(-1, 0, 0);
        let crop = hf_sim::systems::plants::crop_for(w, spot);
        w.plants.push(hf_sim::plants::Plant::new(spot, crop, 1., 0));
        let mut d = settlement::make(w, DesignationKind::Harvest, spot, 5);
        d.community = w.agents[0].community;
        let other = d.id;
        let key = ResKey::Plant(spot);
        assert!(planner::plan_for(w, who, &d).unwrap().keys.contains(&key));
        match state {
            Harvest::Gone => {
                w.plants.last_mut().unwrap().alive = false;
                assert!(planner::plan_for(w, who, &d).is_none());
            }
            Harvest::Busy => assert!(w
                .reservations
                .acquire_all(child, &[key], w.meta.tick + 4000)),
            Harvest::Open => {}
        }
        w.designations.push(d);
        decide::step(w);
        let next = &w.agents[0].activity;
        let why = w.why.as_ref().unwrap().latest().unwrap();
        assert_eq!(why.tick, w.meta.tick);
        assert!(w.agents[0].heard_cry.is_none());
        let order = ResKey::Designation(other);
        if state == Harvest::Open {
            assert!(
                matches!(next,Activity::Working{plan} if plan.designation==other),
                "no admitted alternative"
            );
            assert_eq!(w.reservations.holder(held), None);
            assert_eq!(w.reservations.holder(order), Some(who));
            assert_eq!(w.reservations.holder(key), Some(who));
            assert!(matches!(why.mode, hf_sim::why::Mode::Interrupted { .. }));
        } else {
            assert!(
                w.agents[0].work_cooldowns.contains_key(&other.0),
                "no failed attempt"
            );
            assert_eq!(w.reservations.holder(order), None);
            assert_eq!(
                w.reservations.holder(key),
                (state == Harvest::Busy).then_some(child)
            );
            assert_eq!(w.reservations.holder(held), Some(who));
            assert_eq!(*next, prior);
            assert_eq!(w.agents[0].intent, intent);
            assert!(matches!(why.mode, hf_sim::why::Mode::Deliberate));
            assert!(!why.because.iter().any(|line| line.contains("stopped")));
        }
    }));
    assert_eq!(s.w.communities[1].water, 3);
    assert_eq!(
        s.w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .count(),
        usize::from(state == Harvest::Open)
    );
    assert_eq!(s.water(), if state == Harvest::Open { 0 } else { 6 });
    assert_eq!(s.credit(), u64::from(state != Harvest::Open));
}
#[test]
fn alternate_job_gone() {
    alternate_job(Harvest::Gone, true);
}
#[test]
fn alternate_job_busy() {
    alternate_job(Harvest::Busy, true);
}
#[test]
fn alternate_job_open() {
    alternate_job(Harvest::Open, true);
}
#[test]
fn alternate_job_direct_refusal() {
    alternate_job(Harvest::Gone, false);
}
#[test]
fn a_fetch_lease_that_expired_this_tick_cannot_be_renewed() {
    use hf_sim::work::ResKey;
    let mut s = finite_source();
    assert!(s.fetch(When::Drawn, |w| {
        let k = ResKey::Designation(w.designations[0].id);
        w.reservations.leases.get_mut(&k).unwrap().expires = w.meta.tick;
    }));
    assert_eq!(s.w.communities[1].water, 3);
    assert_eq!(s.water(), 0);
    assert_eq!(s.credit(), 0);
    assert_eq!(s.w.designations[0].failures, 0);
    assert_eq!(
        s.w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "fetch_spilled")
            .count(),
        1
    );
}
