//! #1656. Contrast a real prior expert observation with an unknown sealed site.
use hf_sim::{
    agents::Species,
    aims::{self, AimKind},
    body::{Part, PartState},
    events::EventKind,
    ids::TilePos,
    mind::{perception::can_see, Dispositions, Reading, Skill},
    policy::DecisionPolicy,
    systems::{perceive, settlement},
    time::TICKS_PER_DAY as D,
    work::{DesignationId, DesignationKind},
    world::{gen::GenParams, Material as M, Tile},
    World,
};
fn seal(w: &mut World, q: TilePos) {
    for x in -1..=1 {
        for y in -1..=1 {
            if (x, y) != (0, 0) {
                w.grid.set(q.offset(x, y, 0), Tile::solid(M::GRANITE));
            }
        }
    }
    w.nav = None;
    w.rebuild_caches();
    w.ensure_nav();
}
fn main() {
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    base.policy = DecisionPolicy::enhanced();
    let p = TilePos::new(20, 30, 2);
    base.meta.founding_site = p;
    let cid = base.found_community(p);
    base.spawn_agent(Species::Person, p);
    let a = &mut base.agents[0];
    a.community = Some(cid);
    a.dispositions = Some(Dispositions {
        industry: 1.0,
        ..Default::default()
    });
    a.skills.states[Skill::Construction as usize].level = 15.;
    a.needs.rest = 1.;
    a.needs.social = 1.;
    base.drop_item(hf_sim::items::ItemKind::GrainSheaf, 40, p);
    let tick = 4 * D + aims::AT;
    let id = DesignationId(777);
    let mut bad = 0;
    for arm in [
        "open",
        "known_sealed",
        "unknown_sealed",
        "below_blind",
        "far",
        "young",
        "untouched",
        "baseline",
    ] {
        let mut w = base.clone();
        w.meta.tick = tick - 41;
        let q = p.offset(
            if arm == "far" { 10 } else { 4 },
            0,
            if arm == "below_blind" { -1 } else { 0 },
        );
        if arm == "baseline" {
            w.policy = DecisionPolicy::baseline();
        }
        if arm == "below_blind" {
            w.grid.set(q, Tile::AIR);
            for part in [Part::EYE_L, Part::EYE_R] {
                w.agents[0].body.parts.insert(part, PartState::Lost);
            }
        }
        let mut d = settlement::make(&mut w, DesignationKind::BuildWall(M::WOOD), q, 5);
        d.id = id;
        d.community = Some(cid);
        d.created = tick - if arm == "young" { D } else { D + 100 };
        if arm != "untouched" {
            d.work_left /= 2;
        }
        w.designations.push(d);
        if matches!(arm, "unknown_sealed" | "below_blind") {
            seal(&mut w, q);
        }
        w.rebuild_caches();
        w.ensure_nav();
        perceive::step(&mut w);
        if arm == "known_sealed" {
            seal(&mut w, q);
        }
        let seen = can_see(&w.grid, p, q);
        let reach = w.nav.as_ref().unwrap().reach(p, q);
        let noticed = w.agents[0]
            .learning
            .observations
            .iter()
            .any(|o| o.pos == q && matches!(o.reading, Some(Reading::Lacks { .. })));
        let known = w.agents[0].knowledge.map.values().any(|b| b.pos == q);
        w.meta.tick = tick - 1;
        w.step();
        let a = &w.agents[0];
        let aim = a.aims.wants.iter().find(|v| v.kind == AimKind::Finish(id));
        let formed = aim.is_some();
        println!("{:?}", a.aims.wants);
        let reason=w.last_events.iter().any(|e|matches!(&e.kind,EventKind::AimTaken{because,..} if because.contains("unfinished work")));
        println!("{arm} sight={seen} reach={reach} noticed={noticed} map={known} finish={formed} stated={reason}");
        assert_eq!(reason, formed);
        if let Some(v) = aim {
            assert_eq!(v.deadline, tick + 3 * D);
        }
        match arm {
            "open" => assert!(noticed && seen && reach && formed),
            "known_sealed" => assert!(noticed && !seen && !reach && formed),
            "unknown_sealed" | "below_blind" => {
                assert!(!seen && !reach && !noticed && !known);
                if formed {
                    bad += 1;
                }
            }
            _ => assert!(!formed),
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
