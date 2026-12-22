//! #1652. Compare nightly victim ranking on identical draws. Include the separate curse selector.
use hf_sim::{
    agents::Species,
    cascade::Vermin,
    conditions::{self, ConditionKind as C},
    events::EventKind as E,
    ids::{EventId, TilePos},
    mind::Activity,
    time::{Calendar, TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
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
}
fn main() {
    let mut base = World::generate(3411, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(30, 30, 2);
    base.meta.founding_site = p;
    base.meta.tick = 0;
    let mut bad = 0;
    for mode in ["vermin", "thirst", "beast"] {
        let vermin = mode == "vermin";
        let beast = mode == "beast";
        let tick = if vermin {
            21 * H + 53
        } else {
            (3..30)
                .map(|d| d * D + H + 7)
                .find(|&t| Calendar::full_moon(t))
                .unwrap()
        };
        for arm in [
            "open",
            "sealed",
            "source",
            "paired",
            "near_awake",
            "open_pair",
            "roof",
            "sealed_roof",
            "awake",
            "far",
            "other",
        ] {
            let mut w = base.clone();
            if !vermin {
                w.spawn_agent(Species::Person, p);
                conditions::take(
                    &mut w,
                    0,
                    if beast { C::BeastHunger } else { C::Thirst },
                    "test",
                    None,
                );
            } else {
                w.vermin.push(Vermin {
                    at: p,
                    since: 0,
                    row: EventId(11),
                    cause: EventId(10),
                });
            }
            let pair = matches!(arm, "paired" | "near_awake" | "open_pair");
            let q = p.offset(
                if pair {
                    3
                } else if arm == "far" {
                    24
                } else {
                    9
                },
                0,
                if arm == "other" { -2 } else { 0 },
            );
            if arm == "other" {
                w.grid.set(q, Tile::AIR);
            }
            if matches!(arm, "sealed" | "paired" | "sealed_roof") {
                seal(&mut w, q);
            }
            if arm == "source" {
                seal(&mut w, p);
            }
            if arm.ends_with("roof") {
                w.grid.set(q.offset(0, 0, 1), Tile::solid(M::GRANITE));
            }
            let first = w.agents.len();
            for at in [q, p.offset(-6, 0, 0)]
                .into_iter()
                .take(if pair { 2 } else { 1 })
            {
                w.spawn_agent(Species::Person, at);
                let a = w.agents.last_mut().unwrap();
                if arm != "awake" && !(arm == "near_awake" && at == q) {
                    a.activity = Activity::Sleeping {
                        bed: None,
                        until: tick + H,
                    };
                    a.needs.rest = 0.1;
                }
            }
            w.rebuild_caches();
            w.ensure_nav();
            let nav = w.nav.as_ref().unwrap();
            let reach = nav.reach(p, q);
            if pair {
                assert!(nav.reach(p, p.offset(-6, 0, 0)));
            }
            w.meta.tick = tick - 1;
            w.step();
            let victim = w
                .events
                .pending
                .iter()
                .chain(w.last_events.iter())
                .find_map(|e| match e.kind {
                    E::VerminBite { agent, .. } => Some(agent),
                    E::Bitten { of, .. } => Some(of),
                    _ => None,
                });
            let index = victim
                .map(|id| w.agents.iter().position(|a| a.id == id).unwrap() - first + 1)
                .unwrap_or(0);
            let a = &w.agents[first];
            println!("{mode} {tick} {arm} reachable={reach} victim={index} first_blood={:.2} infected={} curse={}",a.body.blood,a.body.wounds.iter().any(|wd|wd.infected),!a.conditions.is_empty());
            let want = match arm {
                "paired" | "near_awake" => 2,
                "open" | "open_pair" => 1,
                "roof" if !beast => 1,
                _ => 0,
            };
            if matches!(arm, "sealed" | "source" | "paired" | "sealed_roof") {
                assert!(!reach);
                if index != want {
                    bad += 1;
                }
            } else {
                assert_eq!(index, want);
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
