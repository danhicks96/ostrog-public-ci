//! The patient's original tile is an intention, never evidence of present contact.
use hf_sim::{
    agents::Species,
    events::EventKind,
    ids::TilePos,
    items::{ItemKind, ItemPlace},
    mind::Activity,
    systems::{settlement, work},
    time::TICKS_PER_HOUR,
    work::{DesignationKind, Plan, Step},
    world::gen::GenParams,
    World,
};
fn scene(medicine: bool) -> World {
    let mut w = World::generate(1134, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.agents.clear();
    w.meta.tick = 10 * TICKS_PER_HOUR;
    let at = TilePos::new(30, 30, 2);
    let healer = w.spawn_agent(Species::Person, at);
    let patient = w.spawn_agent(Species::Person, at);
    w.rebuild_caches();
    w.ensure_nav();
    hf_sim::systems::health::wound(
        &mut w,
        1,
        hf_sim::body::Part::LEG_L,
        hf_sim::body::WoundKind::Cut,
        0.6,
        0.,
        "test",
        None,
    );
    if medicine {
        w.create_item(
            ItemKind::Poultice,
            1,
            ItemPlace::Carried(healer),
            0.5,
            "test",
        );
    }
    let mut d = settlement::make(&mut w, DesignationKind::Tend(patient), at, 8);
    d.owner = Some(healer);
    d.work_left = 1;
    let designation = d.id;
    w.designations.push(d);
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation,
            steps: vec![
                Step::GoTo {
                    to: at,
                    adjacent: false,
                },
                Step::Work {
                    designation,
                    station: None,
                },
            ],
            cursor: 1,
            label: "tending".into(),
        },
    };
    w.events.drain();
    w
}
fn treated(w: &World) -> bool {
    w.events
        .pending
        .iter()
        .any(|e| matches!(e.kind, EventKind::Tended { .. }))
}
#[test]
fn an_empty_bed_cannot_receive_treatment() {
    for medicine in [false, true] {
        for case in ["far", "other level", "gone", "dead"] {
            let mut w = scene(medicine);
            let patient = w.agents[1].pos;
            match case {
                "far" => w.agents[1].pos = patient.offset(20, 0, 0),
                "other level" => w.agents[1].pos.z -= 1,
                "gone" => {
                    w.agents.pop();
                }
                _ => w.agents[1].alive = false,
            }
            work::run(&mut w, 0);
            assert!(!treated(&w), "{case}");
            assert_eq!(
                w.items
                    .iter()
                    .filter(|x| x.kind == ItemKind::Poultice)
                    .count(),
                usize::from(medicine)
            );
        }
    }
}
#[test]
fn a_visible_patient_can_move_to_bed_before_care_finishes() {
    for medicine in [false, true] {
        let mut w = scene(medicine);
        let bed = w.agents[1].pos.offset(3, 0, 0);
        w.agents[1].pos = bed;
        w.agents[1].activity = Activity::Sleeping {
            bed: None,
            until: w.tick() + TICKS_PER_HOUR,
        };
        work::run(&mut w, 0);
        assert!(!treated(&w));
        assert!(!w.agents[0].path.is_empty());
        assert_eq!(w.designations.last().unwrap().work_left, 1);
        for _ in 0..100 {
            w.meta.tick += 1;
            hf_sim::systems::movement::step(&mut w);
            work::run(&mut w, 0);
            if treated(&w) {
                break;
            }
        }
        assert!(treated(&w));
        assert!(w.agents[0].pos.dist(bed) <= 1);
        assert!(!w.items.iter().any(|it| it.kind == ItemKind::Poultice));
    }
}
