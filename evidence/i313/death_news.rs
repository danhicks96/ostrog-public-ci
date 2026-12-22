//! #313: distinguish hearing, seeing, bereavement and grief on a real death tick.
use hf_sim::{
    accounts,
    agents::Species,
    body::{Part, PartState},
    events::EventKind as E,
    ids::TilePos,
    mind::{feelings::FeelingKind as F, perception::can_see, Activity, ThoughtKind as T},
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut errors = 0;
    for seed in 1..=4 {
        let mut w = World::generate(seed, GenParams::small());
        w.flatten(0, 0, 64, 64, 1);
        w.plants.clear();
        w.meta.autoplan = false;
        let p = TilePos::new(30, 30, 2);
        w.meta.founding_site = p;
        let cid = w.found_community(p);
        let t = 12 * H + 20;
        w.meta.tick = t - 1;
        for y in -4..=4 {
            w.grid
                .set(p.offset(3, y, 0), Tile::solid(Material::GRANITE));
        }
        let cases = [
            ("dying", 0, 0, 0.),
            ("visible", -3, 0, 0.8),
            ("sealed", 6, 0, 0.8),
            ("asleep", 0, 5, 0.8),
            ("far", -22, 0, 0.8),
            ("partner", 0, -23, 0.8),
            ("edge", 0, 21, 0.30),
            ("just", 4, 22, 0.31),
        ];
        for &(_, x, y, _) in &cases {
            let id = w.spawn_agent(Species::Person, p.offset(x, y, 0));
            w.communities[0].members.push(id);
            let a = w.agents.last_mut().unwrap();
            a.community = Some(cid);
            a.needs.thirst = 1.;
            a.needs.rest = 0.7;
            a.needs.hunger = 1.;
            a.activity = Activity::Idle;
        }
        let dead = w.agents[0].id;
        let kin = w.agents[5].id;
        w.agents[0].partner = Some(kin);
        w.agents[5].partner = Some(dead);
        for (a, &(name, _, _, op)) in w.agents.iter_mut().zip(&cases).skip(1) {
            a.relationships.entry(dead).or_default().opinion = op;
            if name == "asleep" {
                a.activity = Activity::Sleeping {
                    bed: None,
                    until: t + H,
                };
            }
            if matches!(name, "sealed" | "far") {
                for part in [Part::EAR_L, Part::EAR_R] {
                    a.body.parts.insert(part, PartState::Lost);
                }
            }
        }
        w.agents[0].needs.thirst = 0.;
        w.agents[0].needs.parched_ticks = (D as f32 * hf_sim::mind::needs::PARCHED_DAYS) as u32;
        w.rebuild_caches();
        w.ensure_nav();
        assert!(!can_see(&w.grid, w.agents[2].pos, p));
        w.step();
        let death = w
            .last_events
            .iter()
            .find(|e| matches!(e.kind,E::Died{agent,..} if agent==dead))
            .unwrap()
            .id;
        assert!(w.agents[3].activity.is_asleep());
        for (a, &(name, _, _, _)) in w.agents.iter().zip(&cases).skip(1) {
            let thought = |kind| {
                a.thoughts
                    .list
                    .iter()
                    .any(|x| x.kind == kind && x.source == Some(death))
            };
            let feeling = |kind| {
                a.feelings
                    .list
                    .iter()
                    .any(|x| x.kind == kind && x.source == Some(death) && x.since == t)
            };
            let account = a.accounts.iter().any(|x| x.death == death);
            let flags = [
                account,
                feeling(F::Fear),
                thought(T::SawDeath),
                feeling(F::Grief),
                thought(T::LostSomeone),
                a.bereaved.iter().any(|x| x.who == dead),
            ];
            println!("{seed} {name} {flags:?}");
            assert_eq!(
                flags,
                [
                    name == "visible",
                    name == "visible",
                    matches!(name, "visible" | "sealed" | "asleep"),
                    name != "edge",
                    name == "partner",
                    name == "partner"
                ]
            );
            if flags[2] && !account || flags[3] && !account {
                errors += 1;
            }
        }
        let meet = w.agents[5].pos.offset(1, 0, 0);
        w.agents[1].pos = meet;
        w.meta.tick += 400;
        assert!(accounts::break_news(&mut w, 1, 5));
        let a = &w.agents[5];
        assert!(a
            .accounts
            .iter()
            .any(|r| r.death == death && r.how == accounts::How::Told && r.heard == t + 400));
        assert_eq!(a.bereaved.len(), 1);
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(errors, 0);
    }
}
