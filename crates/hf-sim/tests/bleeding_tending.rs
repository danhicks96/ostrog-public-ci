//! #1660: someone still bleeding inside stays worth a healer's visit after the wound has eased
//! under the care line, and a visit with a poultice sews it and stops the bleeding. The controls
//! (a clotted wound, a stitched one, low blood alone) are not visited for a past wound.
use hf_sim::body::{Part, Tissue, Treatment, Wound, WoundKind};
use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn wound(tissue: Tissue, severity: f32, bleeding: f32, treated: Option<Treatment>) -> Wound {
    Wound {
        part: Part::TORSO,
        kind: WoundKind::Cut,
        severity,
        bleeding,
        infected: false,
        since: 0,
        by: None,
        tissue,
        treated,
        in_anger: false,
    }
}

fn body_with(w: Wound) -> hf_sim::body::Body {
    let mut b = hf_sim::body::Body::default();
    b.wounds.push(w);
    b
}

#[test]
fn an_unstitched_organ_wound_bleeds_on_below_the_care_line() {
    let b = body_with(wound(Tissue::Organ, 0.30, 0.4, None));
    assert!(!b.needs_care(), "the wound has eased under the care line");
    assert!(b.bleeds_on());
    assert!(b.needs_tending());
}

#[test]
fn a_stitched_organ_wound_does_not() {
    let b = body_with(wound(Tissue::Organ, 0.30, 0.0, Some(Treatment::Stitched)));
    assert!(!b.bleeds_on());
    assert!(!b.needs_tending());
    // Even if some bleeding were left on a stitched wound, it is sewn.
    let b = body_with(wound(Tissue::Organ, 0.30, 0.4, Some(Treatment::Stitched)));
    assert!(!b.needs_tending());
}

#[test]
fn a_clotted_or_ordinary_wound_does_not() {
    for tissue in [Tissue::Skin, Tissue::Muscle, Tissue::Bone] {
        let b = body_with(wound(tissue, 0.30, 0.0, None));
        assert!(!b.needs_tending(), "{tissue:?} with no bleeding");
    }
    // A wound in the organs that has stopped (nothing left to bleed) is not one that bleeds on.
    let b = body_with(wound(Tissue::Organ, 0.30, 0.0, None));
    assert!(!b.needs_tending());
}

#[test]
fn low_blood_alone_is_not_a_reason_to_be_tended() {
    let b = hf_sim::body::Body {
        blood: 0.4,
        ..Default::default()
    };
    assert!(!b.needs_tending());
}

#[test]
fn a_wound_that_needs_care_still_does_whatever_it_bleeds() {
    let b = body_with(wound(Tissue::Muscle, 0.5, 0.0, None));
    assert!(b.needs_care() && b.needs_tending());
}

/// Six settlers on a meadow; one knows the poultice and has some to hand. The patient is
/// `ids[0]`, a long way from nobody.
fn village(seed: u64) -> (World, usize, hf_sim::ids::AgentId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.place_structure(
        hf_sim::structures::StructureKind::Well,
        TilePos::new(36, 33, 2),
        hf_sim::world::Material::STONE_BLOCK,
        true,
    );
    w.rebuild_caches();
    let ids = w.found_party(6);
    w.meta.autoplan = true;
    w.drop_item(ItemKind::Poultice, 6, TilePos::new(36, 30, 2));
    let h = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    w.agents[h].techniques.learn(
        hf_sim::mind::Technique::Poultice,
        hf_sim::mind::techniques::Learned::Past,
        0.6,
        0,
    );
    w.ensure_nav();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    (w, i, ids[0])
}

fn poultices(w: &World) -> u32 {
    w.items
        .iter()
        .filter(|it| it.kind == ItemKind::Poultice)
        .map(|it| it.count)
        .sum()
}

/// The patient hurt in the same way, with the wound as it stands some days on: eased under the
/// care line, blood down.
fn eased(w: &mut World, i: usize, tissue_wound: Wound) {
    w.agents[i].body.wounds.clear();
    w.agents[i].body.wounds.push(tissue_wound);
    w.agents[i].body.blood = 0.6;
}

fn hours(w: &mut World, n: u64) {
    for _ in 0..TICKS_PER_HOUR * n {
        w.step();
    }
}

#[test]
fn a_healer_still_comes_to_a_bleeder_the_wound_has_eased_on() {
    let (mut w, i, _) = village(1660);
    eased(&mut w, i, wound(Tissue::Organ, 0.30, 0.4, None));
    assert!(!w.agents[i].body.needs_care() && w.agents[i].body.bleeds_on());
    let before = poultices(&w);
    hours(&mut w, 30);
    let a = &w.agents[i];
    assert!(a.alive, "bled out untended");
    assert!(poultices(&w) < before, "nobody used a poultice on them");
    assert!(
        a.body
            .wounds
            .iter()
            .all(|wd| wd.treated == Some(Treatment::Stitched) && wd.bleeding == 0.0),
        "the wound was not sewn shut: {:?}",
        a.body.wounds
    );
}

#[test]
fn a_stitched_patient_is_not_visited_for_a_past_wound() {
    let (mut w, i, _) = village(1660);
    eased(
        &mut w,
        i,
        wound(Tissue::Organ, 0.30, 0.0, Some(Treatment::Stitched)),
    );
    let before = poultices(&w);
    hours(&mut w, 20);
    assert_eq!(poultices(&w), before, "a poultice went on a sewn wound");
}

#[test]
fn a_clotted_patient_is_not_visited_for_a_past_wound() {
    let (mut w, i, _) = village(1660);
    eased(&mut w, i, wound(Tissue::Muscle, 0.30, 0.0, None));
    let before = poultices(&w);
    hours(&mut w, 20);
    assert_eq!(poultices(&w), before, "a poultice went on a clotted wound");
}
