//! #1661. Use real perception, aim formation, health and closure at their tick offsets.
use hf_sim::{
    agents::Species,
    aims::{self, AimKind, AimState},
    body::{Part, WoundKind},
    ids::TilePos,
    mind::Known,
    systems::{health, perceive},
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::gen::GenParams,
    World,
};
fn main() {
    let mut base = World::generate(3411, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let home = TilePos::new(10, 20, 2);
    base.meta.founding_site = home;
    let cid = base.found_community(home);
    let start = 2 * D + aims::AT;
    base.meta.tick = start - 1;
    base.spawn_agent(Species::Person, home);
    let child = base.spawn_agent(Species::Person, home.offset(1, 0, 0));
    base.agents[0].children.push(child);
    for a in &mut base.agents {
        a.community = Some(cid);
    }
    base.rebuild_caches();
    base.ensure_nav();
    health::wound(
        &mut base,
        1,
        Part::ARM_L,
        WoundKind::Bruise,
        0.35,
        0.,
        "test",
        None,
    );
    let key = Known::Agent(child);
    let aim = AimKind::CareFor(child);
    println!(
        "ambitions {} care {} adult {}",
        base.policy.ambitions,
        base.agents[1].body.needs_care(),
        base.agents[0].of_age(start)
    );
    let mut baseline = base.clone();
    perceive::step(&mut baseline);
    baseline.step();
    assert!(!baseline.agents[0].aims.holds(aim));
    base.policy = hf_sim::policy::DecisionPolicy::enhanced();
    let mut unseen = base.clone();
    unseen.step();
    assert!(!unseen.agents[0].aims.holds(aim));
    perceive::step(&mut base);
    assert_eq!(
        base.agents[0].knowledge.get(key).unwrap().seen_tick,
        start - 1
    );
    base.step();
    assert!(base.agents[0].aims.holds(aim));
    let want = *base.agents[0]
        .aims
        .wants
        .iter()
        .find(|x| x.kind == aim)
        .unwrap();
    assert_eq!(want.deadline, start + 2 * D);
    let mut bad = 0;
    for arm in [
        "seen",
        "absent",
        "away",
        "tended_away",
        "serious",
        "infected",
    ] {
        let mut w = base.clone();
        if arm != "seen" {
            w.agents[1].pos = home.offset(40, 0, 0);
        }
        if arm == "away" {
            w.agents[1].community = None;
        }
        if arm == "tended_away" {
            w.agents[1].tended_until = start + 6 * H;
        }
        if arm == "serious" {
            w.agents[1].body.wounds[0].severity = 0.7;
        }
        if arm == "infected" {
            let wd = &mut w.agents[1].body.wounds[0];
            wd.severity = 0.1;
            wd.infected = true;
        }
        w.meta.tick = start - aims::AT + 8 * H + 600;
        health::step(&mut w);
        w.meta.tick = start + D - 2;
        w.rebuild_caches();
        w.ensure_nav();
        w.step();
        let seen = w.agents[0].knowledge.get(key).unwrap().seen_tick;
        assert_eq!(seen > start, arm == "seen");
        let progress = aims::progress(&w, 0, &want);
        w.step();
        let met = w.agents[0]
            .aims
            .done
            .iter()
            .any(|a| a.kind == aim && a.state == AimState::Met);
        println!(
            "{arm} severity={:.4} seen_minus_start={} care={} progress={progress} met={met}",
            w.agents[1].body.worst_wound(),
            seen as i64 - start as i64,
            w.agents[1].body.needs_care()
        );
        if arm == "seen" {
            assert!(met);
        } else if matches!(arm, "serious" | "infected") {
            assert!(!met);
        } else if met {
            bad += 1;
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
