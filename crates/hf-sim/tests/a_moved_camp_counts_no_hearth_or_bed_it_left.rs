//! #1927: a settlement that moves camp goes twenty-five to forty-five tiles, so the hearth and
//! the beds it left behind still lay within the forty-five tiles the planner counts a camp's
//! things over. The moved camp counted the old hearth as its own and ordered none at its new
//! home, and counted the old beds, so people lived a winter far from their only fire. A hearth
//! or a bed that stands nearer a camp the community left in the last hundred days than the
//! camp it lives in now is no longer counted. Stores still are.

use hf_sim::expedition::Purpose;
use hf_sim::ids::{EventId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::beliefs::{Source, Topic};
use hf_sim::mind::ThoughtKind;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::project::ProjectKind;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const OLD: TilePos = TilePos::new(10, 30, 2);
const NEW: TilePos = TilePos::new(44, 30, 2);
const DAY: u64 = 150;

/// A wide flat meadow with four people founded at `OLD`, a hearth and four beds standing there.
fn old_camp(seed: u64) -> World {
    old_camp_of(seed, 4)
}

/// The same, with `people` founded there (the planner sends a party for stone from ten up).
fn old_camp_of(seed: u64, people: usize) -> World {
    let mut w = World::generate(
        seed,
        GenParams {
            width: 128,
            height: 64,
            ..GenParams::small()
        },
    );
    w.flatten(2, 2, 120, 60, 1);
    w.plants.clear();
    w.meta.founding_site = OLD;
    w.meta.tick = DAY * TICKS_PER_DAY + TICKS_PER_HOUR * 8;
    w.meta.autoplan = true;
    w.rebuild_caches();
    w.found_party(people);
    assert_eq!(w.communities.len(), 1);
    assert_eq!(w.communities[0].home, OLD);
    w.place_structure(
        StructureKind::Hearth,
        OLD.offset(2, 0, 0),
        Material::STONE_BLOCK,
        true,
    );
    for k in 0..4 {
        w.place_structure(
            StructureKind::Bed,
            OLD.offset(-3, k, 0),
            Material::WOOD,
            false,
        );
    }
    w
}

/// The camp moves: its home is `to`, the camp it left is recorded `days_ago`, and its people
/// are there.
fn move_to(w: &mut World, to: TilePos, days_ago: u64) {
    let tick = w.meta.tick;
    let c = &mut w.communities[0];
    c.old_camps.push((c.home, tick - days_ago * TICKS_PER_DAY));
    c.home = to;
    for (i, a) in w.agents.iter_mut().enumerate() {
        if a.community.is_some() {
            a.pos = to.offset(i as i32 % 2, i as i32 / 2, 0);
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
}

/// One hourly pass of the planner.
fn plan(w: &mut World) {
    w.rebuild_caches();
    w.ensure_nav();
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
}

fn hearth_orders(w: &World) -> Vec<TilePos> {
    w.designations
        .iter()
        .filter(|d| {
            !d.done
                && matches!(
                    d.kind,
                    DesignationKind::BuildStructure(StructureKind::Hearth, _)
                )
        })
        .map(|d| d.pos)
        .collect()
}

/// Control: a camp that has not moved counts its own hearth and orders no other.
#[test]
fn a_camp_that_has_not_moved_orders_no_hearth() {
    let mut w = old_camp(1927);
    plan(&mut w);
    assert!(hearth_orders(&w).is_empty(), "{:?}", hearth_orders(&w));
}

/// The fault: a camp that moved thirty-four tiles counted the hearth it left and ordered none.
#[test]
fn a_moved_camp_orders_a_hearth_at_its_new_home() {
    let mut w = old_camp(1927);
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    let at = hearth_orders(&w);
    assert_eq!(at.len(), 1, "{at:?}");
    assert!(at[0].dist(NEW) <= 8, "near the new home: {:?}", at[0]);
}

/// Control: with a hearth standing at the new home, the moved camp orders no other.
#[test]
fn a_moved_camp_with_its_own_hearth_orders_none() {
    let mut w = old_camp(1927);
    w.place_structure(
        StructureKind::Hearth,
        NEW.offset(-2, 0, 0),
        Material::STONE_BLOCK,
        true,
    );
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    assert!(hearth_orders(&w).is_empty(), "{:?}", hearth_orders(&w));
}

/// The hearth is counted by where it stands: no farther from the new home than from the old
/// camp it counts (at twenty-seven, seventeen from each, as at thirty), nearer the old camp it
/// does not (at twenty-six, eighteen from the new home and sixteen from the old camp).
#[test]
fn a_hearth_counts_by_which_camp_it_stands_nearer() {
    for (x, counted) in [
        (30, true),
        (27, true),
        (26, false),
        (20, false),
        (14, false),
    ] {
        let mut w = old_camp(1927);
        w.structures.retain(|s| s.kind != StructureKind::Hearth);
        w.place_structure(
            StructureKind::Hearth,
            TilePos::new(x, OLD.y, OLD.z),
            Material::STONE_BLOCK,
            true,
        );
        move_to(&mut w, NEW, 1);
        plan(&mut w);
        assert_eq!(
            hearth_orders(&w).is_empty(),
            counted,
            "hearth at x={x} ({} from the new home, {} from the old camp)",
            NEW.x - x,
            x - OLD.x
        );
    }
}

/// A camp left more than a hundred days ago is forgotten as moving forgets it: what stands
/// there counts again within the forty-five tiles.
#[test]
fn a_camp_left_over_a_hundred_days_ago_no_longer_discounts() {
    let mut w = old_camp(1927);
    move_to(&mut w, NEW, 101);
    plan(&mut w);
    assert!(hearth_orders(&w).is_empty(), "{:?}", hearth_orders(&w));
    let mut w = old_camp(1927);
    move_to(&mut w, NEW, 99);
    plan(&mut w);
    assert_eq!(hearth_orders(&w).len(), 1);
}

/// Control: a camp that moved only to somewhere within reach of its old hearth, with the old
/// camp farther from the hearth than the new home is, still counts it.
#[test]
fn a_hearth_the_new_home_is_nearer_than_the_old_camp_still_counts() {
    let mut w = old_camp(1927);
    w.structures.retain(|s| s.kind != StructureKind::Hearth);
    // The hearth stands beside where the camp now lives.
    w.place_structure(
        StructureKind::Hearth,
        NEW.offset(3, 1, 0),
        Material::STONE_BLOCK,
        true,
    );
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    assert!(hearth_orders(&w).is_empty());
}

fn trees_near(w: &mut World, at: TilePos) {
    for k in 0..6 {
        w.plants
            .push(Plant::new(at.offset(k, 0, 0), PlantKind::Tree, 1.0, 7));
    }
}

fn chops(w: &World) -> usize {
    w.designations
        .iter()
        .filter(|d| !d.done && d.kind == DesignationKind::Chop)
        .count()
}

/// Control: stores still count. The logs the party brought lie at the old camp, thirty-four
/// tiles from the new home, and a moved camp does not fell for wood it already has.
#[test]
fn stores_left_at_the_old_camp_still_count() {
    let mut w = old_camp(1927);
    assert!(
        w.items
            .iter()
            .any(|it| it.kind == ItemKind::Log && matches!(it.place, ItemPlace::Ground(_))),
        "the party's logs lie on the ground"
    );
    trees_near(&mut w, NEW.offset(5, 4, 0));
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    assert_eq!(chops(&w), 0, "logs in hand, no felling");
    // The contrast: with the logs gone the same camp does fell.
    let mut w = old_camp(1927);
    w.items
        .retain(|it| !matches!(it.kind, ItemKind::Log | ItemKind::Firewood));
    trees_near(&mut w, NEW.offset(5, 4, 0));
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    assert!(chops(&w) > 0, "no logs, trees near: felled");
}

/// The day's proposals, then the planner's hour, with everyone having slept on the ground.
fn a_morning_after_a_rough_night(w: &mut World) {
    let tick = w.meta.tick;
    for a in w.agents.iter_mut().filter(|a| a.community.is_some()) {
        a.thoughts.add(ThoughtKind::SleptRough, tick, None);
    }
    let day = w.meta.tick / TICKS_PER_DAY;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(w);
    for _ in 0..2 {
        plan(w);
    }
}

fn homes_proposed(w: &World) -> usize {
    w.projects
        .iter()
        .filter(|p| matches!(p.kind, ProjectKind::Home(_)))
        .count()
}

/// Control: four people with four beds, none of them on the ground, propose no home.
#[test]
fn people_with_beds_at_the_camp_propose_no_home() {
    let mut w = old_camp(1927);
    a_morning_after_a_rough_night(&mut w);
    assert_eq!(homes_proposed(&w), 0);
}

/// The fault: a camp that moved thirty-four tiles counted the four beds it left as places to
/// sleep, so nobody who slept on the ground proposed a home.
#[test]
fn a_moved_camp_does_not_count_the_beds_it_left() {
    let mut w = old_camp(1927);
    move_to(&mut w, NEW, 1);
    a_morning_after_a_rough_night(&mut w);
    assert_eq!(homes_proposed(&w), 1, "a home is proposed at the new camp");
}

/// Control: beds standing at the new home are counted.
#[test]
fn a_moved_camp_counts_the_beds_at_its_new_home() {
    let mut w = old_camp(1927);
    w.structures.retain(|s| s.kind != StructureKind::Bed);
    for k in 0..4 {
        w.place_structure(
            StructureKind::Bed,
            NEW.offset(-3, k, 0),
            Material::WOOD,
            false,
        );
    }
    move_to(&mut w, NEW, 1);
    a_morning_after_a_rough_night(&mut w);
    assert_eq!(homes_proposed(&w), 0);
}

/// Control: a camp left a hundred and one days ago is forgotten, and its beds count again.
#[test]
fn beds_at_a_camp_left_over_a_hundred_days_ago_count_again() {
    let mut w = old_camp(1927);
    move_to(&mut w, NEW, 101);
    a_morning_after_a_rough_night(&mut w);
    assert_eq!(homes_proposed(&w), 0);
}

/// A face of granite beside the new home, standing at the people's own level.
fn rock_face_near(w: &mut World, at: TilePos) {
    for k in 0..3 {
        w.grid
            .set(at.offset(8, k, 0), Tile::solid(Material::GRANITE));
    }
    w.rebuild_caches();
}

fn mining(w: &World) -> usize {
    w.designations
        .iter()
        .filter(|d| !d.done && d.kind == DesignationKind::Mine)
        .count()
}

/// The four blocks a hearth wants are counted as wanted when the camp has none of its own:
/// a moved camp with a face to cut quarries for the hearth it lacks, which it did not while the
/// hearth it left was counted.
#[test]
fn a_moved_camp_quarries_for_the_hearth_it_lacks() {
    let mut w = old_camp(1927);
    rock_face_near(&mut w, NEW);
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    assert!(mining(&w) > 0, "stone is cut for the hearth");
}

/// Controls: a camp with its hearth, moved or not, cuts no stone for one.
#[test]
fn a_camp_with_its_hearth_quarries_for_none() {
    let mut w = old_camp(1927);
    rock_face_near(&mut w, OLD);
    plan(&mut w);
    assert_eq!(mining(&w), 0, "not moved, hearth held");
    let mut w = old_camp(1927);
    w.place_structure(
        StructureKind::Hearth,
        NEW.offset(-2, 0, 0),
        Material::STONE_BLOCK,
        true,
    );
    rock_face_near(&mut w, NEW);
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    assert_eq!(mining(&w), 0, "moved, hearth at the new home");
}

/// Four tent-builders with a home proposed and no site yet found; the planner posts a tent for
/// each who lacks a place to sleep, at least one.
fn tent_folk(w: &mut World) {
    let sp = hf_sim::species::by_key("gnarrow").unwrap();
    let ids: Vec<_> = w.agents.iter().map(|a| a.id).collect();
    for id in ids {
        hf_sim::species::give(w, id, sp, None);
    }
    let cid = w.communities[0].id;
    let by = w.communities[0].members[0];
    let id = w.next_project_id;
    w.next_project_id += 1;
    let proposed = w.meta.tick;
    w.projects.push(hf_sim::project::Project {
        id,
        by,
        community: cid,
        kind: ProjectKind::Home(hf_sim::project::HomeForm::Tent),
        because: "slept on the ground".into(),
        source: None,
        proposed,
        work: None,
        done: false,
        site: None,
    });
}

fn tents_posted(w: &World) -> usize {
    w.designations
        .iter()
        .filter(|d| {
            matches!(
                d.kind,
                DesignationKind::BuildStructure(StructureKind::Tent, _)
            )
        })
        .count()
}

/// Control: with the four beds at the camp the tent-folk want no more than the one tent a
/// proposed home always posts.
#[test]
fn a_camp_with_its_beds_posts_one_tent_for_a_proposed_home() {
    let mut w = old_camp(1927);
    tent_folk(&mut w);
    plan(&mut w);
    assert_eq!(tents_posted(&w), 1, "{:?}", w.designations);
}

/// The fault: a camp that moved counted the four beds it left, and posted one tent for a camp
/// of four who have nowhere to sleep.
#[test]
fn a_moved_camp_posts_a_tent_for_each_who_has_no_bed() {
    let mut w = old_camp(1927);
    tent_folk(&mut w);
    move_to(&mut w, NEW, 1);
    plan(&mut w);
    assert_eq!(tents_posted(&w), 4, "{:?}", w.designations);
}

/// A valley short of stone with no face in reach, logs and meals to carry, and a peopled
/// settlement it knows that holds blocks to spare. Whether anyone is sent to fetch them is
/// then the planner's question of what the camp lacks, a hearth among it.
fn a_settlement_with_blocks_to_spare(w: &mut World) {
    let cid = w.communities[0].id;
    let at = w.communities[0].home;
    w.drop_item(ItemKind::Log, 60, at.offset(3, 0, 0));
    w.drop_item(ItemKind::Meal, 60, at.offset(3, 1, 0));
    for _ in 0..2 {
        hf_sim::trade::daily(w);
    }
    let k = w.overworld.sites.iter().position(|s| s.people > 0).unwrap();
    w.overworld.sites[k].known_by.push(cid);
    w.overworld.sites[k]
        .stores
        .insert(ItemKind::StoneBlock, 40.0);
    for a in w.agents.iter_mut() {
        a.beliefs
            .hold(Topic::Strangers, -0.3, 0.9, Source::Event(EventId(0)), 0);
    }
}

fn fetching_stone(w: &mut World) -> bool {
    for _ in 0..6 {
        let day = w.meta.tick / TICKS_PER_DAY + 1;
        w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
        hf_sim::systems::projects::step(w);
    }
    w.projects.iter().any(|p| {
        matches!(
            p.kind,
            ProjectKind::Journey(Purpose::Fetch {
                want: ItemKind::StoneBlock,
                ..
            })
        )
    })
}

/// Control: a camp with its hearth wants no stone to fetch.
#[test]
fn a_camp_with_its_hearth_sends_no_one_for_stone() {
    let mut w = old_camp_of(1927, 12);
    a_settlement_with_blocks_to_spare(&mut w);
    assert!(!fetching_stone(&mut w));
}

/// The fault: a moved camp counted the hearth it left, so wanted no stone for one and sent no
/// one to fetch it though there is no face to cut within reach.
#[test]
fn a_moved_camp_sends_for_the_stone_of_the_hearth_it_lacks() {
    let mut w = old_camp_of(1927, 12);
    move_to(&mut w, NEW, 1);
    a_settlement_with_blocks_to_spare(&mut w);
    assert!(fetching_stone(&mut w));
}
