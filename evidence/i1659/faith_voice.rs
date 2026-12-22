//! #1659. Generate the spoken reading from a staged answer. Compare hearing on a clone.
use hf_sim::{
    agents::Species,
    body::{Part, PartState},
    deity::{Answer, Lever, Scope, Trigger},
    events::{EventKind as E, Severity},
    faith,
    ids::TilePos,
    justice::Domain,
    mind::{
        beliefs::{Source, Topic},
        feelings::FeelingKind,
        Activity, ObservationKind,
    },
    systems::perceive,
    time::TICKS_PER_DAY as D,
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2851, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let tick = 10 * D + 14400;
    base.meta.tick = tick;
    base.meta.engine = hf_sim::engine::Engine::Relentless;
    let p = TilePos::new(25, 30, 2);
    let q = p.offset(8, 0, 0);
    let cid = base.found_community(p);
    let reader = base.spawn_agent(Species::Person, p);
    let listener = base.spawn_agent(Species::Person, q);
    for a in &mut base.agents {
        a.community = Some(cid);
    }
    base.communities[0].leaders[Domain::Spirit as usize] = Some(reader);
    let mut bad = 0;
    for arm in ["open", "sealed", "deaf", "both", "asleep", "far", "below"] {
        for doubter in [false, true] {
            let mut w = base.clone();
            let a = &mut w.agents[1];
            if matches!(arm, "deaf" | "both") {
                for part in [Part::EAR_L, Part::EAR_R] {
                    a.body.parts.insert(part, PartState::Lost);
                }
            }
            if matches!(arm, "sealed" | "both") {
                for x in -3i32..=3 {
                    for y in -3i32..=3 {
                        if x != 0 || y != 0 {
                            w.grid
                                .set(q.offset(x, y, 0), Tile::solid(Material::GRANITE));
                        }
                    }
                }
            }
            if arm == "asleep" {
                a.activity = Activity::Sleeping {
                    bed: None,
                    until: tick + 500,
                };
            }
            if arm == "far" {
                a.pos = p.offset(20, 0, 0);
            }
            if arm == "below" {
                a.pos = q.offset(0, 0, -2);
                w.grid.set(a.pos, Tile::AIR);
            }
            let initial = if doubter { -0.8 } else { 0.2 };
            a.beliefs.hold(
                Topic::DeitySigns,
                initial,
                0.5,
                Source::Culture(0),
                tick - 1,
            );
            let initial = a.beliefs.lean(Topic::DeitySigns);
            w.rebuild_caches();
            w.ensure_nav();
            let mut sound = w.clone();
            sound
                .sounds
                .push(perceive::Sound::scream(p, Some(reader), None));
            perceive::hear(&mut sound);
            let heard = sound.agents[1]
                .learning
                .observations
                .iter()
                .any(|o| o.kind == ObservationKind::Noise && o.pos == p);
            let event = w.events.push(
                tick,
                None,
                Severity::Trace,
                E::DeityAnswered {
                    deity: "Hask".into(),
                    trigger: "plenty".into(),
                    lever: "cold".into(),
                    place: "valley".into(),
                    strength: -4.,
                    days: 4,
                },
            );
            w.deity_answers.push(Answer {
                trigger: Trigger::Plenty,
                lever: Lever::Cold,
                scope: Scope::Valley,
                strength: -4.,
                from: tick,
                until: tick + 4 * D,
                event,
            });
            w.last_events = w.events.drain();
            faith::observe(&mut w);
            w.last_events = w.events.drain();
            let spoken = w
                .last_events
                .iter()
                .find(|v| matches!(v.kind,E::DeityRead{reader:r,good:false,..} if r==reader))
                .unwrap()
                .id;
            w.meta.tick += 1;
            faith::observe(&mut w);
            let credit = w.faith.heard.contains(&(spoken, listener));
            let lean = w.agents[1].beliefs.lean(Topic::DeitySigns);
            let fear = w.agents[1].feelings.of(FeelingKind::Fear);
            let scoff = w
                .events
                .pending
                .iter()
                .any(|v| matches!(v.kind,E::Scoffed{by,at}if by==listener&&at==reader));
            let opinions = (
                w.agents[0].opinion_of(listener),
                w.agents[1].opinion_of(reader),
            );
            println!("{arm} doubter={doubter} scream={heard} credit={credit} lean={lean:.4} fear={fear:.3} scoff={scoff} opinions={opinions:?}");
            if arm == "open" {
                assert!(heard && credit);
                assert_eq!(scoff, doubter);
                if !doubter {
                    assert!(lean > initial && fear > 0.);
                }
            } else if matches!(arm, "deaf" | "sealed" | "both") {
                assert!(!heard);
                if credit || lean != initial || fear > 0. || scoff || opinions != (0., 0.) {
                    bad += 1;
                }
            } else {
                assert!(!credit && !scoff && fear == 0. && lean == initial);
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
