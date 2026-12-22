//! #1669. Use the same BBCode provider as the CLI and Godot.
use hf_sim::{chronicle::Chronicle, setup::WorldSetup, view::legends::page, Session, World};
fn main() {
    let mut wrong = 0;
    for (years, chosen) in [(1000, Some(17522)), (500, None), (1000, None)] {
        let mut setup = WorldSetup::new(1);
        setup.realm_years = years;
        setup.region = chosen;
        let mut session = Session::new(World::from_setup(&setup), Chronicle::in_memory().unwrap());
        session.write_pending().unwrap();
        let w = &session.world;
        let ch = &session.chronicle;
        let r = &w.realm;
        let region = w.meta.setup.as_ref().unwrap().region.unwrap();
        let n = r.map_size;
        let d2 =
            |i: usize| (region % n).abs_diff(i % n).pow(2) + (region / n).abs_diff(i / n).pow(2);
        let mut sites: Vec<_> = r.sites.iter().filter(|s| !s.deep).collect();
        sites.sort_by_key(|s| (d2(s.region), s.id));
        let near = sites[0];
        let live = *sites.iter().find(|s| s.alive()).unwrap();
        println!("years={years} region={region}");
        for s in [near, live] {
            let count = sites
                .iter()
                .filter(|v| v.alive() && v.people == s.people && d2(v.region) <= 36)
                .count();
            println!(
                "{} id={} d2={} people={} local={} ended={:?}",
                s.name,
                s.id,
                d2(s.region),
                r.peoples[s.people as usize].name,
                count,
                s.ended.as_ref().map(|(y, why)| (1 + r.arrived - y, why))
            );
        }
        let desc = |w: &World| {
            page(w, ch, "world:0")
                .lines()
                .find(|l| l.contains("lies among"))
                .unwrap_or("(omitted)")
                .to_owned()
        };
        let line = desc(w);
        println!("original {line}");
        let want = format!("[url=people:{}]", live.people);
        if !line.contains(&want) {
            wrong += 1;
        }
        if chosen.is_some() {
            assert_eq!(chosen, Some(region));
            for s in &w.overworld.sites {
                if let Some(i) = s.realm_site {
                    let old = &r.sites[i as usize];
                    println!(
                        "travel {:?} {} {}",
                        s.kind, s.name, r.peoples[old.people as usize].name
                    );
                }
            }
            let history = page(w, ch, &format!("site:{}", near.id));
            println!(
                "history {}",
                history.lines().take(3).collect::<Vec<_>>().join(" ")
            );
            assert!(!near.alive() && near.people != live.people);
            let mut control = w.clone();
            control.realm.sites[near.id as usize].ended = None;
            println!("revived {}", desc(&control));
            let mut empty = w.clone();
            for v in &mut empty.realm.sites {
                if !v.deep && v.alive() {
                    v.ended = Some((r.arrived, "staged".into()));
                    v.population = 0.;
                }
            }
            println!("all ended {}", desc(&empty));
            let mut only = w.clone();
            for v in &mut only.realm.sites {
                if !v.deep && !v.alive() {
                    v.region = 0;
                }
            }
            println!("ruins moved far away {}", desc(&only));
            assert!(desc(&only).contains(&want));
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(wrong, 0);
    }
}
