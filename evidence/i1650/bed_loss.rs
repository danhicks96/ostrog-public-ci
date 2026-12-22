//! #1650. Staged sleep orders, full ticks until the actual wake event.
use hf_sim::{
    agents::Species,
    body::{Part, WoundKind},
    events::EventKind as E,
    ids::TilePos,
    mind::Activity,
    structures::StructureKind::Bed,
    systems::{health, weather::Sky},
    time::TICKS_PER_HOUR as H,
    world::{gen::GenParams, Material},
    World,
};
fn main() {
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(30, 30, 2);
    let start = 21 * H;
    base.meta.tick = start;
    base.meta.founding_site = p;
    base.weather.sky = Sky::Clear;
    base.weather.temperature_c = 15.;
    base.force_weather = Some(base.weather);
    base.spawn_agent(Species::Person, p);
    health::wound(
        &mut base,
        0,
        Part::ARM_L,
        WoundKind::Bruise,
        0.6,
        0.,
        "test",
        None,
    );
    base.events.drain();
    let a = &mut base.agents[0];
    a.needs.rest = 0.1;
    a.needs.hunger = 1.;
    a.needs.thirst = 1.;
    a.needs.comfort = 0.5;
    let mut bad = 0;
    for arm in [
        "bed",
        "ground",
        "burn",
        "burn_drop_id",
        "remove_mid",
        "arrive",
        "gone_before",
    ] {
        let mut w = base.clone();
        if arm != "ground" {
            w.place_structure(Bed, p, Material::WOOD, true);
        }
        let bed = w.structures.first().map(|s| s.id);
        let sleep = Activity::Sleeping {
            bed,
            until: start + 9 * H,
        };
        let travel = matches!(arm, "arrive" | "gone_before");
        if travel {
            w.agents[0].pos = p.offset(-4, 0, 0);
        }
        w.rebuild_caches();
        w.ensure_nav();
        if travel {
            assert!(w.path_agent_to(0, p));
            w.agents[0].activity = Activity::Going {
                to: p,
                then: Box::new(sleep),
            };
        } else {
            w.agents[0].activity = sleep;
        }
        if arm.starts_with("burn") {
            assert!(w.ignite(p, "test"));
        }
        let mut lost = None;
        let mut invalid = 0;
        let mut first = None;
        let mut wake = None;
        let mut after = 0.;
        for t in 1..=12 * H {
            if (arm == "gone_before" && t == 2) || (arm == "remove_mid" && t == 3 * H) {
                w.structures.clear();
            }
            if arm == "burn_drop_id" && lost.is_some() {
                if let Activity::Sleeping { bed, .. } = &mut w.agents[0].activity {
                    *bed = None;
                }
            }
            w.step();
            let a = &w.agents[0];
            assert!(a.alive);
            if bed.is_some() && w.structures.is_empty() && lost.is_none() {
                lost = Some(t);
                after = a.needs.comfort;
            }
            if a.activity.is_asleep() {
                first.get_or_insert(t);
            }
            if matches!(a.activity, Activity::Sleeping { bed: Some(_), .. })
                && w.structures.is_empty()
            {
                invalid += 1;
            }
            if let Some(event) = w.last_events.iter().find_map(|e| match e.kind {
                E::Slept { hours, in_bed, .. } => Some((t, hours, in_bed)),
                _ => None,
            }) {
                wake = Some(event);
                break;
            }
        }
        let a = &w.agents[0];
        println!("{arm} asleep={first:?} lost={lost:?} held_missing={invalid} wake={wake:?} comfort_at_loss={after:.3} end={:.3} wound={:.4} distance={}",a.needs.comfort,a.body.worst_wound(),a.pos.dist(p));
        let (_, _, recorded) = wake.unwrap();
        if arm == "gone_before" {
            assert!(lost < first);
        }
        if lost.is_some() {
            if invalid > 0 && arm != "burn_drop_id" {
                bad += 1;
            }
        } else {
            assert_eq!(recorded, bed.is_some());
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
