//! Reproduce #1613. No edits to the lost count, credit, or active pursuits after setup.
use hf_sim::{
    agents::Species,
    events::EventKind as E,
    ids::AgentId,
    threat::{self, Band, BandState},
    time::TICKS_PER_DAY,
    view::narrate,
    World,
};
fn ix(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}
fn main() {
    let mut base = World::opening_world(3);
    base.meta.autoplan = false;
    let site = base
        .overworld
        .sites
        .iter()
        .position(|s| s.people > 0)
        .unwrap();
    let who = base
        .agents
        .iter()
        .find(|a| a.community.is_some() && a.alive && a.species == Species::Person)
        .unwrap()
        .id;
    let k = ix(&base, who);
    let home = base.agents[k].pos;
    let siteid = base.overworld.sites[site].id;
    let start = (base.tick() / 100 + 1) * 100;
    base.meta.tick = start + 19;
    base.overworld.sites[site].edge = hf_sim::expedition::Edge::North;
    let camp = (10..80)
        .map(|x| base.grid.surface(x, 2))
        .find(|p| base.grid.walkable(*p) && p.dist(home) > 30)
        .unwrap();
    let ids: Vec<_> = (0..4)
        .map(|_| {
            let id = base.spawn_agent(Species::Person, camp);
            let j = ix(&base, id);
            base.agents[j].band = Some(77);
            id
        })
        .collect();
    base.bands.push(Band {
        id: 77,
        site: siteid,
        site_name: "test".into(),
        members: ids.clone(),
        size: 4,
        camp,
        state: BandState::Camped(start),
        formed: start,
        want: 30,
        taken: 0,
        lost: 0,
        sighted: true,
        welcomed: false,
        pursuits: vec![],
        raiders: vec![],
        envoys: vec![],
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: vec![],
        captives: vec![],
        heard: vec![],
        host: true,
    });
    base.events.drain();
    base.last_events.clear();
    let mut false_credit = 0;
    for (label, deaths, guest, absent) in [
        ("none", 0, false, 0),
        ("below", 1, false, 0),
        ("thirst", 2, false, 0),
        ("mixed", 1, false, 1),
        ("unknown", 0, false, 2),
        ("welcome", 2, true, 0),
        ("welcome healthy", 0, true, 0),
    ] {
        let mut w = base.clone();
        if guest {
            w.bands[0].host = false;
            threat::welcome(&mut w, who, 77);
        }
        let s = &mut w.overworld.sites[site];
        s.grudge = 3;
        let before = s.beaten.len();
        assert!(s.grudge_set_aside_until <= start);
        for &id in &ids[..deaths] {
            let j = ix(&w, id);
            let a = &mut w.agents[j];
            a.needs.thirst = 0.;
            a.needs.parched_ticks =
                (TICKS_PER_DAY as f32 * hf_sim::mind::needs::PARCHED_DAYS) as u32;
        }
        if absent > 0 {
            w.bands[0].members.truncate(4 - absent);
            w.agents.retain(|a| !ids[4 - absent..].contains(&a.id));
        }
        let mut causes = vec![];
        let mut routes = vec![];
        let mut fights = 0;
        let mut welcome = 0;
        while w.tick() < start + 63 {
            w.step();
            for e in &w.last_events {
                match &e.kind {
                    E::Died { agent, cause } if ids.contains(agent) => causes.push(cause.clone()),
                    E::Fought { .. } => fights += 1,
                    E::Welcomed { .. } => welcome += 1,
                    E::Routed { lost, .. } => routes.push((*lost, narrate::line(&w, e))),
                    _ => {}
                }
            }
        }
        let s = &w.overworld.sites[site];
        let credit = s.beaten.len() - before;
        println!("{label}: Died={causes:?} welcomed={welcome} fights={fights} routed={routes:?} grudge={} beaten=+{credit}",s.grudge);
        assert_eq!(causes, vec!["thirst"; deaths]);
        assert_eq!(fights, 0);
        assert!(w
            .agents
            .iter()
            .filter(|a| ids.contains(&a.id))
            .all(|a| a.body.wounds.is_empty()));
        false_credit += credit;
        if let Some((lost, line)) = routes.first() {
            assert_eq!(*lost, 2);
            assert!(line.contains("hurt"));
        }
        assert_eq!(welcome, guest as i32);
        let broke = deaths + absent >= 2;
        assert_eq!(routes.len(), broke as usize);
        assert_eq!(credit, (broke && !guest) as usize);
        assert_eq!(s.grudge, 3 + broke as u32);
        if guest {
            w.bands[0].state = BandState::Leaving;
            for id in &ids {
                let j = ix(&w, *id);
                w.agents[j].pos = camp;
                w.agents[j].path.clear();
            }
            w.meta.tick = start + 112;
            w.step();
            let peaceful = w
                .last_events
                .iter()
                .find_map(|e| {
                    if let E::BandLeft { peaceful, .. } = e.kind {
                        Some(peaceful)
                    } else {
                        None
                    }
                })
                .unwrap();
            println!("  staged departure peaceful={peaceful}");
            assert_eq!(peaceful, !broke);
        }
    }
    // A separate two-person host reaches half lost through actual confrontation.
    for n in 0..100 {
        let mut w = base.clone();
        w.bands[0].members.truncate(2);
        w.agents.retain(|a| !ids[2..].contains(&a.id));
        w.bands[0].size = 2;
        w.meta.tick = start + 62 + n * 100;
        let j = ix(&w, ids[0]);
        w.agents[j].pos = home.offset(1, 0, 0);
        let before = w.overworld.sites[site].beaten.len();
        threat::pursue(&mut w, who, ids[0]);
        w.step();
        let fight = w
            .last_events
            .iter()
            .any(|e| matches!(e.kind,E::Fought{a,b} if a==who&&b==ids[0]));
        let routed = w
            .last_events
            .iter()
            .any(|e| matches!(e.kind, E::Routed { lost: 1, .. }));
        if fight && routed {
            let wounds = w.agents[ix(&w, ids[0])].body.wounds.len();
            assert!(wounds > 0);
            assert_eq!(w.overworld.sites[site].beaten.len(), before + 1);
            println!(
                "combat: n={n} tick={} Fought, wounds={wounds} Routed lost=1 beaten=+1",
                w.tick()
            );
            if std::env::var_os("ACCEPT").is_some() {
                assert_eq!(false_credit, 0, "noncombat or unknown host losses credited");
            }
            return;
        }
    }
    panic!("no combat control");
}
