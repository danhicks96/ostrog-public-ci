use hf_sim::ids::TilePos;
use hf_sim::items::ItemKind;
use hf_sim::mind::knowledge::Known;
use hf_sim::mind::Activity;
use hf_sim::plants::{Plant, PlantKind};
use hf_sim::structures::StructureKind;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat meadow, one clothed person at camp (20, 20) on day 30 mid-morning, a known lit
/// hearth four tiles off, a known berry bush 40 tiles away, the food stores cleared, and a
/// hard -10 C cold. The tick starts on the hour-boundary cadence `cold_step` uses
/// (`tick % TICKS_PER_HOUR == 300`, hazards.rs).
fn cold_camp(seed: u64) -> (World, usize, TilePos, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(20, 20, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + 10 * hf_sim::time::TICKS_PER_HOUR + 300;
    w.rebuild_caches();
    let ids = w.found_party(1);
    w.items.retain(|it| {
        !matches!(
            it.kind,
            ItemKind::Meal | ItemKind::Berries | ItemKind::Root | ItemKind::GrainSheaf
        )
    });
    w.ensure_nav();
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].clothes_wear = 1.0;
    w.agents[i].needs.hunger = 0.4;
    w.agents[i].needs.rest = 0.9;
    w.agents[i].needs.social = 0.9;
    // A lit hearth they know of, as the founders would.
    let hearth = w.grid.surface(20, 24);
    w.place_structure(
        StructureKind::Hearth,
        hearth,
        hf_sim::world::Material::STONE_BLOCK,
        true,
    );
    let sid = w.structures.last().unwrap().id;
    let now = w.meta.tick;
    w.agents[i].knowledge.note(
        Known::Structure(sid),
        hearth,
        now,
        StructureKind::Hearth as u16,
    );
    // The far bush: 40 tiles of open ground from camp.
    let bush = TilePos::new(60, 20, 2);
    w.plants
        .push(Plant::new(bush, PlantKind::BerryBush, 1.0, 1));
    w.agents[i].knowledge.note(
        Known::FoodPlant(bush),
        bush,
        now,
        PlantKind::BerryBush as u16,
    );
    let mut wx = hf_sim::systems::weather::current(&w);
    wx.temperature_c = -10.0;
    w.weather = wx;
    (w, i, hearth, bush)
}

fn going_to(a: &hf_sim::agents::Agent) -> String {
    match &a.activity {
        Activity::Going { then, .. } => format!("going to {}", then.name()),
        other => other.name().to_string(),
    }
}
use hf_sim::body::{Part, Treatment, WoundKind};
use hf_sim::systems::{act, decide, hazards, health, movement};
use hf_sim::time::TICKS_PER_HOUR;

#[test]
fn care_window() {
    for (mode, part) in [
        ("stitched", Part::TORSO),
        ("muscle", Part::ARM_L),
        ("untreated", Part::TORSO),
    ] {
        let mut w = World::generate(29, GenParams::small());
        w.flatten(2, 2, 60, 60, 1);
        w.spawn_agent(hf_sim::agents::Species::Person, TilePos::new(30, 30, 2));
        health::wound(&mut w, 0, part, WoundKind::Cut, 0.60, 0.40, "cut", None);
        if mode == "stitched" {
            let wd = &mut w.agents[0].body.wounds[0];
            wd.treated = Some(Treatment::Stitched);
            wd.bleeding = 0.0;
        }
        let mut gap = None;
        let mut died = None;
        for h in 1..=100 {
            w.meta.tick = (h - 1) * TICKS_PER_HOUR + 600;
            health::step(&mut w);
            let a = &w.agents[0];
            if !a.alive {
                died = Some(h);
                break;
            }
            if let Some(d) = a.body.wounds.first() {
                if !a.body.needs_care() && d.bleeding > 0.0 && gap.is_none() {
                    gap = Some(h);
                    println!(
                        "{mode} hour {h} severity {:.4} bleeding {:.4} blood {:.4}",
                        d.severity, d.bleeding, a.body.blood
                    );
                }
            }
        }
        println!("{mode} first missed {gap:?} death {died:?}");
        assert_eq!(
            (gap, died),
            (None, None),
            "bleeding must not outlast care eligibility"
        );
    }
}

#[test]
fn warm_spot() {
    let mut missed = vec![];
    for mode in ["clear", "north", "unknown", "south", "expired"] {
        let (mut w, i, near, _) = cold_camp(2851);
        let now = w.meta.tick;
        let sid = w.structures.last().unwrap().id;
        w.heat_until
            .insert(sid, now + if mode == "expired" { 0 } else { 1200 });
        let far = w.grid.surface(27, 20);
        w.place_structure(
            StructureKind::Hearth,
            far,
            hf_sim::world::Material::STONE_BLOCK,
            true,
        );
        let other = w.structures.last().unwrap().id;
        w.heat_until.insert(other, now + 1200);
        hf_sim::systems::fuel::step(&mut w);
        if mode == "north" || mode == "south" {
            w.grid.set(
                near.offset(0, if mode == "north" { -1 } else { 1 }, 0),
                hf_sim::world::Tile::solid(hf_sim::world::Material::GRANITE),
            );
        }
        let a = &mut w.agents[i];
        a.knowledge.note(
            Known::Structure(other),
            far,
            now,
            StructureKind::Hearth as u16,
        );
        if mode == "unknown" {
            a.knowledge.forget(Known::Structure(sid));
        }
        a.pos = TilePos::new(20, 20, 2);
        a.from = a.pos;
        a.needs.warmth = 0.34;
        a.needs.hunger = 0.92;
        a.needs.thirst = 0.93;
        a.activity = Activity::Idle;
        w.items.clear();
        w.rebuild_caches();
        w.weather.temperature_c = -10.;
        w.ensure_nav();
        hazards::cold_step(&mut w);
        let before = w.agents[i].needs.warmth;
        assert!(before < 0.34, "fixture must actually be cold");
        w.meta.tick += 1;
        let mut control = w.clone();
        control.agents[i].pos = far.offset(0, 1, 0);
        hazards::cold_step(&mut control);
        assert!(control.agents[i].needs.warmth > before);
        decide::step(&mut w);
        let choice = going_to(&w.agents[i]);
        for _ in 0..160 {
            act::step(&mut w);
            movement::step(&mut w);
            w.meta.tick += 1;
            if !matches!(w.agents[i].activity, Activity::Going { .. }) {
                break;
            }
        }
        hazards::cold_step(&mut w);
        let a = &w.agents[i];
        println!(
            "{mode} {choice} {} warmth {before:.4} -> {:.4}, far control {:.4}",
            a.pos, a.needs.warmth, control.agents[i].needs.warmth
        );
        if a.needs.warmth <= before || choice != "going to warming" {
            missed.push(mode)
        }
    }
    assert!(missed.is_empty(), "missed usable heat in {missed:?}");
}
