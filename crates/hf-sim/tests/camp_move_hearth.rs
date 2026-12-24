//! #1927: a settlement that moves camp counts neither the hearth nor the beds it left behind,
//! so it plans a hearth at its new home.
use hf_sim::ids::TilePos;
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material;
use hf_sim::World;

/// A camp at (14,30) with a finished hearth, that has moved 30 tiles east to (44,30), or has
/// not moved yet; one planner step is then run.
fn hearth_ordered(moved: bool) -> bool {
    let mut w = World::generate(1927, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.meta.autoplan = true;
    w.rebuild_caches();
    let ids = w.found_party(6);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    let old = w.communities[0].home;
    w.place_structure(
        StructureKind::Hearth,
        old.offset(-3, -3, 0),
        Material::STONE_BLOCK,
        true,
    );
    if moved {
        let tick = w.meta.tick;
        let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
        c.old_camps.push((old, tick));
        c.home = old.offset(30, 0, 0);
        for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
            a.pos = old.offset(30, 0, 0);
        }
    }
    w.rebuild_caches();
    w.ensure_nav();
    hf_sim::systems::settlement::step(&mut w);
    w.designations.iter().any(|d| {
        matches!(
            d.kind,
            DesignationKind::BuildStructure(StructureKind::Hearth, _)
        )
    })
}

#[test]
fn a_camp_that_moved_away_from_its_hearth_plans_a_new_one() {
    assert!(hearth_ordered(true));
}

#[test]
fn control_a_camp_still_beside_its_hearth_plans_none() {
    assert!(!hearth_ordered(false));
}
