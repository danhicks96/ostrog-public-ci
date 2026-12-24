//! #1923: a wild plant cut for fibre, dye or medicine, and the reeds bundled for thatch, are cut
//! when they are grown, as a field crop is harvested ripe. A seedling is not posted for cutting,
//! is given no job, and pays nothing; a grown one is posted, cut and pays what its row says.

use std::collections::BTreeSet;

use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, ItemId, TilePos};
use hf_sim::items::ItemKind;
use hf_sim::mind::Activity;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::structures::StructureKind;
use hf_sim::systems::{movement, settlement, work};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::{planner, DesignationKind};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

const SEED: u64 = 1923;
const T: TilePos = TilePos::new(26, 20, 2);
const SEEDLING: f32 = 0.01;

// ------------------------------------------------------------ one worker, one order

struct Scene {
    w: World,
    i: usize,
    who: AgentId,
    before: BTreeSet<ItemId>,
}

fn scene() -> Scene {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + 10 * TICKS_PER_HOUR;
    w.meta.autoplan = false;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.retain(|it| !it.kind.is_food());
    w.designations.clear();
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
    fn with(kind: PlantKind, growth: f32) -> Scene {
        let mut s = scene();
        s.w.plants.push(Plant::new(T, kind, growth, 0));
        s
    }

    /// Make the harvest order and plan it for the worker if it can be planned. Returns whether a
    /// job was planned.
    fn start(&mut self) -> bool {
        self.before = self.w.items.iter().map(|it| it.id).collect();
        self.w.rebuild_caches();
        self.w.ensure_nav();
        let order = settlement::make(&mut self.w, DesignationKind::Harvest, T, 3);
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

    fn run(&mut self, max: usize) {
        for _ in 0..max {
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

    fn made(&self, kind: ItemKind) -> u32 {
        self.w
            .items
            .iter()
            .filter(|it| !self.before.contains(&it.id) && it.kind == kind)
            .map(|it| it.count)
            .sum()
    }

    fn cuts(&self) -> usize {
        self.w
            .events
            .pending
            .iter()
            .filter(|e| matches!(&e.kind, EventKind::Harvested { at, .. } if *at == T))
            .count()
    }
}

/// The kinds cut for fibre and for dye, with what the row of data says one cut yields.
const FIBRE: [PlantKind; 2] = [PlantKind::Reed, PlantKind::Nettle];
const DYE: [PlantKind; 3] = [PlantKind::Woad, PlantKind::Madder, PlantKind::Weld];

#[test]
fn a_grown_fibre_plant_is_cut_for_what_its_row_says() {
    for kind in FIBRE {
        let mut s = Scene::with(kind, 1.0);
        assert!(s.start(), "{kind:?}: a job was planned for a grown plant");
        s.run(1500);
        assert!(
            s.w.plants.iter().all(|p| p.pos != T),
            "{kind:?}: the plant was cut"
        );
        assert_eq!(s.made(ItemKind::Fibre), kind.lore().yields, "{kind:?}");
        assert_eq!(s.cuts(), 1, "{kind:?}: the cut is recorded");
    }
}

#[test]
fn a_grown_dye_plant_is_cut_for_what_its_row_says() {
    for kind in DYE {
        let mut s = Scene::with(kind, 1.0);
        assert!(s.start(), "{kind:?}: a job was planned for a grown plant");
        s.run(1500);
        assert_eq!(s.made(ItemKind::Dye), kind.lore().yields, "{kind:?}");
        assert_eq!(s.cuts(), 1, "{kind:?}");
    }
}

#[test]
fn a_grown_healing_herb_is_cut_for_what_its_row_says() {
    // Those who do not know the herb's use bring back the root.
    for kind in [PlantKind::Yarrow, PlantKind::Comfrey] {
        let mut s = Scene::with(kind, 1.0);
        assert!(s.start(), "{kind:?}: a job was planned for a grown plant");
        s.run(1500);
        assert_eq!(s.made(ItemKind::Root), kind.lore().yields, "{kind:?}");
        assert_eq!(s.cuts(), 1, "{kind:?}");
    }
}

#[test]
fn a_seedling_of_each_kind_is_given_no_job() {
    for kind in FIBRE
        .into_iter()
        .chain(DYE)
        .chain([PlantKind::Yarrow, PlantKind::Comfrey])
    {
        let mut s = Scene::with(kind, SEEDLING);
        assert!(!s.start(), "{kind:?}: a job was planned for a seedling");
    }
}

#[test]
fn a_seedling_posted_for_cutting_pays_nothing_and_is_left_standing() {
    for kind in FIBRE.into_iter().chain(DYE) {
        let mut s = Scene::with(kind, SEEDLING);
        s.before = s.w.items.iter().map(|it| it.id).collect();
        s.w.rebuild_caches();
        s.w.ensure_nav();
        // The order is on the board; the plant is a seedling.
        let order = settlement::make(&mut s.w, DesignationKind::Harvest, T, 3);
        s.w.designations.push(order);
        s.w.meta.autoplan = true;
        s.w.meta.tick = TICKS_PER_DAY * 31;
        settlement::step(&mut s.w);
        assert!(
            s.w.designations
                .iter()
                .all(|d| d.kind != DesignationKind::Harvest),
            "{kind:?}: the order was let go"
        );
        assert!(s.w.plants.iter().any(|p| p.pos == T), "{kind:?}: standing");
        assert_eq!(s.made(ItemKind::Fibre) + s.made(ItemKind::Dye), 0);
        assert_eq!(s.cuts(), 0, "{kind:?}");
    }
}

#[test]
fn a_plant_that_grows_to_maturity_is_cut_then() {
    let mut s = Scene::with(PlantKind::Nettle, SEEDLING);
    assert!(!s.start(), "a seedling is not cut");
    s.w.designations.clear();
    s.w.plants[0].growth = 1.0;
    assert!(s.start(), "the same plant, grown, is");
    s.run(1500);
    assert_eq!(s.made(ItemKind::Fibre), PlantKind::Nettle.lore().yields);
}

// ------------------------------------------------------------ the community's posting

/// A community of eight (the planner posts crafts and cuts from that size) with a loom and nothing to weave, and fibre, dye and reed plants of the given growth
/// 8 to 12 tiles from home. `reed_need` also stages a thatch roof waiting for its bundles.
fn community(growth: f32, reed_need: bool) -> (World, hf_sim::ids::CommunityId) {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_DAY * 31;
    w.meta.autoplan = true;
    w.rebuild_caches();
    let home = TilePos::new(30, 30, 2);
    let cid = w.found_community(home);
    w.arrive_party(8, TilePos::new(30, 28, 2), Some(cid));
    w.items.retain(|it| !it.kind.is_food());
    w.place_structure(
        StructureKind::Loom,
        TilePos::new(33, 30, 2),
        Material::WOOD,
        true,
    );
    for (n, kind) in [PlantKind::Nettle, PlantKind::Woad, PlantKind::Reed]
        .into_iter()
        .enumerate()
    {
        let at = TilePos::new(38 + n as i32 * 2, 34, 2);
        w.plants.push(Plant::new(at, kind, growth, n as u32));
    }
    if reed_need {
        let mut d = settlement::make(
            &mut w,
            DesignationKind::BuildRoof(Material::THATCH),
            TilePos::new(30, 26, 2),
            5,
        );
        d.community = Some(cid);
        w.designations.push(d);
    }
    w.rebuild_caches();
    (w, cid)
}

fn harvest_posts(w: &World) -> Vec<(PlantKind, f32)> {
    w.designations
        .iter()
        .filter(|d| d.kind == DesignationKind::Harvest)
        .filter_map(|d| w.plants.iter().find(|p| p.pos == d.pos))
        .map(|p| (p.kind, p.growth))
        .collect()
}

#[test]
fn the_wild_cut_is_posted_for_grown_plants() {
    let (mut w, _) = community(1.0, false);
    settlement::step(&mut w);
    let posts = harvest_posts(&w);
    assert!(
        posts.iter().any(|(k, _)| *k == PlantKind::Nettle),
        "fibre is cut: {posts:?}"
    );
    assert!(
        posts.iter().any(|(k, _)| *k == PlantKind::Woad),
        "dye is cut: {posts:?}"
    );
}

#[test]
fn the_wild_cut_is_not_posted_for_seedlings() {
    let (mut w, _) = community(SEEDLING, false);
    settlement::step(&mut w);
    assert_eq!(harvest_posts(&w), vec![], "nothing is posted for seedlings");
}

/// The same community with its loom taken away, so that nothing but a roof waiting for its thatch
/// asks for reeds.
fn thatch_only(growth: f32) -> World {
    let (mut w, _) = community(growth, true);
    w.structures.retain(|s| s.kind != StructureKind::Loom);
    w.rebuild_caches();
    w
}

#[test]
fn reeds_for_thatch_are_posted_when_grown() {
    let mut w = thatch_only(1.0);
    settlement::step(&mut w);
    assert!(
        harvest_posts(&w).iter().any(|(k, _)| *k == PlantKind::Reed),
        "grown reeds are posted for the thatch: {:?}",
        harvest_posts(&w)
    );
}

#[test]
fn reeds_for_thatch_are_not_posted_as_seedlings() {
    let mut w = thatch_only(SEEDLING);
    settlement::step(&mut w);
    assert_eq!(harvest_posts(&w), vec![], "seedling reeds are left to grow");
}

#[test]
fn a_grown_plant_is_chosen_over_a_seedling_of_the_same_kind() {
    let (mut w, _) = community(SEEDLING, false);
    // Beside the seedling nettle a grown one stands further off: it is the one posted.
    let far = TilePos::new(44, 38, 2);
    w.plants.push(Plant::new(far, PlantKind::Nettle, 1.0, 9));
    w.rebuild_caches();
    settlement::step(&mut w);
    let posted: Vec<TilePos> = w
        .designations
        .iter()
        .filter(|d| d.kind == DesignationKind::Harvest)
        .map(|d| d.pos)
        .collect();
    assert_eq!(posted, vec![far], "only the grown plant is posted");
}
