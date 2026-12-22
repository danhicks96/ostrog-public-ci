//! #1648. Full noon observance tick with one or two potential attendees.
use hf_sim::{
    agents::Species,
    body::{Part, PartState},
    events::EventKind as E,
    heresy::Faction,
    ids::TilePos,
    justice::Domain,
    mind::{
        beliefs::{Source, Topic},
        Activity, ThoughtKind,
    },
    time::{TICKS_PER_DAY as D, TICKS_PER_HOUR as H},
    world::{gen::GenParams, Material, Tile},
    World,
};
fn main() {
    let mut base = World::generate(2977, GenParams::small());
    base.flatten(0, 0, 64, 64, 1);
    base.plants.clear();
    base.meta.autoplan = false;
    let p = TilePos::new(20, 30, 2);
    base.meta.founding_site = p;
    let cid = base.found_community(p);
    let tick = base.meta.epoch + 5 * D + 12 * H;
    base.meta.tick = tick - 1;
    let mut bad = 0;
    for arm in [
        "open",
        "sealed",
        "gap",
        "blind_deaf",
        "leader",
        "mixed",
        "sleep",
        "far",
        "below",
    ] {
        let mut w = base.clone();
        let q = p.offset(
            match arm {
                "blind_deaf" => 19,
                "far" => 25,
                _ => 8,
            },
            0,
            if arm == "below" { -2 } else { 0 },
        );
        if arm == "below" {
            w.grid.set(q, Tile::AIR);
        }
        if matches!(arm, "sealed" | "blind_deaf" | "leader" | "mixed" | "gap") {
            let at = if arm == "leader" { p } else { q };
            for x in -1..=1 {
                for y in -1..=1 {
                    if (x, y) != (0, 0) && !(arm == "gap" && (x, y) == (-1, 0)) {
                        w.grid
                            .set(at.offset(x, y, 0), Tile::solid(Material::GRANITE));
                    }
                }
            }
        }
        let leader = w.spawn_agent(Species::Person, p);
        let one = w.spawn_agent(Species::Person, q);
        let two = w.spawn_agent(
            Species::Person,
            p.offset(if arm == "mixed" { -3 } else { 35 }, 0, 0),
        );
        let keeper = w.spawn_agent(Species::Person, p.offset(-6, 0, 0));
        for a in &mut w.agents {
            a.community = Some(cid);
            a.beliefs
                .hold(Topic::DeitySigns, 0.2, 0.5, Source::Culture(0), 0);
        }
        if arm == "blind_deaf" {
            for part in [Part::EYE_L, Part::EYE_R, Part::EAR_L, Part::EAR_R] {
                w.agents[1].body.parts.insert(part, PartState::Lost);
            }
        }
        if arm == "sleep" {
            w.agents[1].activity = Activity::Sleeping {
                bed: None,
                until: tick + H,
            };
            w.agents[1].needs.rest = 0.1;
        }
        w.faith.factions.push(Faction {
            community: cid,
            leader,
            keeper,
            members: vec![leader, one, two],
            formed: tick - D,
            kept: 0,
        });
        w.rebuild_caches();
        w.ensure_nav();
        let reach = w.nav.as_ref().unwrap().reach(p, q);
        w.step();
        let count = w
            .last_events
            .iter()
            .chain(w.events.pending.iter())
            .find_map(|e| match e.kind {
                E::FactionObservance { by, came, .. } if by == leader => Some(came),
                _ => None,
            })
            .unwrap_or(0);
        let kept = w.faith.factions[0].kept;
        let a = &w.agents[1];
        assert!(a.pos.dist(q) <= 1);
        assert_eq!(reach, w.nav.as_ref().unwrap().reach(w.agents[0].pos, a.pos));
        if !reach && arm != "leader" {
            assert_eq!(a.pos, q);
        }
        let thought = a
            .thoughts
            .list
            .iter()
            .any(|t| t.kind == ThoughtKind::KeptObservance);
        let lean = a.beliefs.lean(Topic::DeitySigns);
        let credit = a
            .defers
            .iter()
            .find(|v| v.0 == leader)
            .map_or(0., |v| v.1[Domain::Spirit as usize]);
        println!("{arm} reach={reach} came={count} kept={kept} thought={thought} lean={lean:.4} credit={credit:.3}");
        match arm {
            "open" | "gap" => assert!(reach && count == 1 && kept == 1 && thought && lean > 0.1),
            "sleep" | "far" | "below" => assert!(count == 0 && kept == 0 && !thought),
            _ => {
                assert!(!reach);
                let want = u32::from(arm == "mixed");
                if count != want || kept != want || thought || lean != 0.1 || credit > 0. {
                    bad += 1;
                }
            }
        }
    }
    if std::env::var_os("ACCEPT").is_some() {
        assert_eq!(bad, 0);
    }
}
