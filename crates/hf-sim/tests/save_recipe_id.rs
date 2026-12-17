//! #1457: the file hashes cannot vouch for a recipe id, since anyone who edits the world can
//! recompute them. A save naming a recipe this build does not have loaded and then panicked at
//! the planner on the next tick; it is refused at load instead.

use hf_sim::chronicle::Chronicle;
use hf_sim::save;
use hf_sim::systems::settlement;
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;

#[test]
fn a_save_naming_an_unknown_recipe_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut w = hf_sim::World::generate(1, GenParams::small());
    let at = w.meta.founding_site;
    let plank = DesignationKind::Craft(hf_sim::work::recipes::PLANK);
    let order = settlement::make(&mut w, plank, at, 9);
    w.designations.push(order);

    let good = dir.path().join("good.hfsave");
    save::write(&w, &mut Chronicle::in_memory().unwrap(), &good).unwrap();
    assert!(save::read(&good).is_ok(), "a known recipe still loads");

    w.designations.last_mut().unwrap().kind = DesignationKind::Craft(u8::MAX);
    let bad = dir.path().join("bad.hfsave");
    save::write(&w, &mut Chronicle::in_memory().unwrap(), &bad).unwrap();
    let error = save::read(&bad).err().expect("the save must be refused");
    assert!(format!("{error:#}").contains("unknown recipe"), "{error:#}");
}
