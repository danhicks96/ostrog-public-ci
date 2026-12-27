//! #2101: the hearth is the one build costed in rough stone, and a requirement is met by its item
//! kind exactly, so a dressed block never fills it. The planner's stone count added dressed
//! blocks and rough stone together against what its orders wanted, so a camp whose whole stock
//! was dressed stone read as supplied, posted no mine, and kept a hearth order nobody could fill
//! through a winter (seven of ten founders froze). The hearth's own stone is now wanted as rough
//! stone alone: all four until an order stands, what the order still lacks once one does, and
//! nothing once a hearth stands.

use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::{Designation, DesignationKind, Requirement};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

const HOME: TilePos = TilePos::new(30, 30, 2);

/// One camp of eight on flat ground over granite, with no hearth and nothing lying anywhere.
fn camp(seed: u64) -> (World, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.grid.soil.clear();
    w.plants.clear();
    w.items.clear();
    for y in 0..64 {
        for x in 0..64 {
            for z in -8..=0 {
                w.grid
                    .set(TilePos::new(x, y, z), Tile::solid(Material::GRANITE));
            }
        }
    }
    w.meta.founding_site = HOME;
    w.meta.tick = TICKS_PER_HOUR * 10;
    w.meta.autoplan = true;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.items.clear();
    w.structures.retain(|s| s.kind != StructureKind::Hearth);
    w.designations.clear();
    w.rebuild_caches();
    w.ensure_nav();
    (w, cid)
}

fn lay(w: &mut World, kind: ItemKind, n: u32) {
    w.create_item(
        kind,
        n,
        ItemPlace::Ground(HOME.offset(3, 3, 0)),
        0.6,
        "test",
    );
}

/// A hearth order of the community's with `delivered` of its four rough stone already in.
fn hearth_order(w: &mut World, cid: CommunityId, delivered: u32) {
    let did = w.alloc_designation_id();
    w.designations.push(Designation {
        id: did,
        kind: DesignationKind::BuildStructure(StructureKind::Hearth, Material::STONE_BLOCK),
        pos: HOME.offset(-3, -3, 0),
        requirements: vec![Requirement {
            kind: ItemKind::RoughStone,
            needed: 4,
            delivered,
            material: Material::AIR,
            want: None,
            quality: 0.0,
            lots: Vec::new(),
        }],
        work_left: 200,
        work_total: 200,
        max_workers: 2,
        priority: 8,
        created: w.tick(),
        failures: 0,
        done: false,
        community: Some(cid),
        owner: None,
    });
    w.rebuild_caches();
}

/// The cuts into the ground the planner posts for stone after one hourly pass.
fn stone_orders(w: &mut World, who: CommunityId) -> usize {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
    w.designations
        .iter()
        .filter(|d| {
            !d.done
                && d.community == Some(who)
                && matches!(d.kind, DesignationKind::Mine | DesignationKind::DigStairs)
        })
        .count()
}

/// The fault: twenty dressed blocks and no rough stone, no hearth. The planner posts the hearth
/// order and must also post the cut that gives it its stone.
#[test]
fn a_camp_holding_only_dressed_stone_posts_a_cut_for_its_hearth() {
    let (mut w, cid) = camp(2101);
    lay(&mut w, ItemKind::StoneBlock, 20);
    assert!(
        stone_orders(&mut w, cid) >= 1,
        "no cut was posted for the hearth's rough stone"
    );
    assert!(
        w.designations.iter().any(|d| !d.done
            && d.community == Some(cid)
            && matches!(
                d.kind,
                DesignationKind::BuildStructure(StructureKind::Hearth, _)
            )),
        "the hearth order itself is posted"
    );
}

/// Control: rough stone to hand fills the hearth, so no cut is called for however few blocks.
#[test]
fn a_camp_with_four_rough_stone_posts_no_cut() {
    let (mut w, cid) = camp(2101);
    lay(&mut w, ItemKind::StoneBlock, 20);
    lay(&mut w, ItemKind::RoughStone, 4);
    assert_eq!(stone_orders(&mut w, cid), 0);
}

/// Control: with no stone of either kind the camp cuts, as before.
#[test]
fn a_camp_with_no_stone_cuts() {
    let (mut w, cid) = camp(2101);
    assert!(stone_orders(&mut w, cid) >= 1);
}

/// Control: once a hearth stands the camp wants no rough stone for one, so dressed stone alone
/// calls for no cut.
#[test]
fn a_camp_with_a_hearth_standing_posts_no_cut_on_dressed_stone() {
    let (mut w, cid) = camp(2101);
    w.place_structure(
        StructureKind::Hearth,
        HOME.offset(2, 0, 0),
        Material::STONE_BLOCK,
        true,
    );
    lay(&mut w, ItemKind::StoneBlock, 20);
    assert_eq!(stone_orders(&mut w, cid), 0);
}

/// Control: a hearth order whose four rough stone are all delivered lacks nothing, so dressed
/// stone alone calls for no cut while it stands unbuilt.
#[test]
fn a_filled_hearth_order_wants_no_more_rough_stone() {
    let (mut w, cid) = camp(2101);
    hearth_order(&mut w, cid, 4);
    lay(&mut w, ItemKind::StoneBlock, 20);
    assert_eq!(stone_orders(&mut w, cid), 0);
}

/// A hearth order half filled still lacks two, and a dressed block fills neither.
#[test]
fn a_half_filled_hearth_order_still_calls_for_the_rest() {
    let (mut w, cid) = camp(2101);
    hearth_order(&mut w, cid, 2);
    lay(&mut w, ItemKind::StoneBlock, 20);
    assert!(stone_orders(&mut w, cid) >= 1);
}
