use hf_sim::{
    agents::{LifeStage, Species},
    events::EventKind,
    ids::{AgentId, TilePos},
    mind::{Activity, MemKind, Subject},
    save::{self, snapshot::Snapshot},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    world::gen::GenParams,
    World,
};
const T: u64 = 30 * TICKS_PER_DAY + 5 * TICKS_PER_HOUR;
const KNOWN: u64 = T - TICKS_PER_DAY;
fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn unrelated() -> (World, [AgentId; 3]) {
    let mut w = World::generate(1001, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids: [AgentId; 3] = w.found_party(3).try_into().unwrap();
    w.meta.autoplan = false;
    w.meta.tick = T;
    let group = w.agents[idx(&w, ids[0])].community.unwrap();
    for id in ids {
        let i = idx(&w, id);
        let p = &mut w.agents[i];
        p.born = -30 * (TICKS_PER_YEAR as i64);
        p.age_scale = 1.;
        p.people = hf_sim::species::SpeciesId::HUMAN;
        p.relationships.clear();
        p.thoughts.list.clear();
        p.memories.short.clear();
        p.memories.long.clear();
        p.partner = None;
        p.former.clear();
        p.activity = Activity::Idle;
        p.pos = w.meta.founding_site;
        p.needs.rest = 1.;
        p.needs.hunger = 1.;
        p.needs.thirst = 1.;
        p.needs.warmth = 1.;
        assert!(
            p.alive
                && p.species == Species::Person
                && p.community == Some(group)
                && p.band.is_none()
                && p.stage(T) == LifeStage::Adult
                && !p.injured(T)
                && p.mother.is_none()
                && p.father.is_none()
                && p.children.is_empty()
                && p.foster.is_none()
                && !hf_sim::mind::bereavement::forbids_pairing(p, T)
        );
    }
    w.events.pending.clear();
    (w, ids)
}
fn case(
    base: &World,
    ids: [AgentId; 3],
    kind: &str,
    restore: bool,
    watch: bool,
) -> (bool, bool, String) {
    use hf_sim::cooperation::{Promise, Service};
    use hf_sim::world::{Material, Tile};
    let mut w = base.clone();
    let [a, b, c] = ids;
    let [i, j, k] = ids.map(|id| idx(&w, id));
    let at = w.agents[i].pos;
    let mut set = |n: usize, y, v| {
        let r = w.agents[n].relationships.entry(y).or_default();
        r.opinion = v;
        r.familiarity = 0.7;
        r.met = KNOWN;
        r.last_contact = KNOWN;
    };
    set(i, b, 0.6);
    set(j, a, if kind == "no" { 0.1 } else { 0.6 });
    if matches!(
        kind,
        "mutual" | "unspoken" | "grief" | "cycle" | "elsewhere" | "tie"
    ) {
        set(j, c, if kind == "tie" { 0.6 } else { 0.9 });
        set(
            k,
            b,
            if kind == "unspoken" {
                -0.6
            } else if kind == "cycle" {
                0.4
            } else {
                0.9
            },
        );
    }
    if kind == "cycle" {
        set(k, a, 0.9);
        set(i, c, 0.4);
    }
    let steps = kind == "scheduler";
    if steps {
        w.meta.tick = T - 1;
    }
    match kind {
        "scheduler" | "speaking" => {
            w.agents[i].activity = Activity::Talking {
                with: b,
                ticks_left: 40,
            };
            w.agents[j].activity = Activity::Talking {
                with: a,
                ticks_left: 40,
            };
        }
        "speaking_to_c" => {
            w.agents[k].activity = Activity::Talking {
                with: b,
                ticks_left: 40,
            };
            w.agents[j].activity = Activity::Talking {
                with: c,
                ticks_left: 40,
            };
        }
        "hearsay" => w.agents[j].relationships.get_mut(&a).unwrap().met = 0,
        "future_meeting" => w.agents[j].relationships.get_mut(&a).unwrap().met = T + 1,
        "future_update" => w.agents[j].relationships.get_mut(&a).unwrap().last_contact = T + 1,
        "grief" => w.agents[k]
            .thoughts
            .add(hf_sim::mind::ThoughtKind::LostSomeone, KNOWN, None),
        "elsewhere" => w.agents[k].pos = at.offset(12, 0, 0),
        "travelling" => w.agents[j].caravan = Some(2),
        "away" => w.agents[j].leaving = true,
        "diagonal" | "corner" => {
            w.agents[j].pos = at.offset(1, 1, 0);
            assert!(w.grid.walkable(w.agents[j].pos));
            if kind == "corner" {
                assert!(w
                    .grid
                    .set(at.offset(1, 0, 0), Tile::solid(Material::GRANITE)));
            }
        }
        "promise" | "expired" => {
            let p = Promise {
                provider: b,
                recipient: c,
                service: Service::BringFood,
                community: w.agents[j].community.unwrap(),
                made: KNOWN,
                expires: if kind == "expired" { T } else { T + 1 },
            };
            w.agents[j].cooperation.promise = Some(p);
            w.agents[k].cooperation.promise = Some(p);
            w.agents[k].needs.hunger = 0.4;
        }
        "yes" | "no" | "mutual" | "cycle" | "unspoken" | "tie" => (),
        _ => unreachable!(),
    }
    if restore {
        w = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
            .unwrap()
            .restore();
    }
    if watch {
        w.trace_why(Some(b));
    }
    let before = ids.map(|id| {
        w.agents[idx(&w, id)]
            .relationships
            .iter()
            .map(|(id, r)| (*id, r.met))
            .collect::<Vec<_>>()
    });
    if steps {
        w.step();
    } else {
        hf_sim::systems::life::step(&mut w);
    }
    assert_eq!(T, w.meta.tick);
    if steps {
        assert!(matches!(w.agents[i].activity,Activity::Talking{with,..} if with==b));
        assert!(matches!(w.agents[j].activity,Activity::Talking{with,..} if with==a));
    }
    let ev = if steps {
        &w.last_events
    } else {
        &w.events.pending
    };
    let pairs = ev
        .iter()
        .filter_map(|e| {
            if let EventKind::Paired { a, b } = e.kind {
                assert_eq!(e.tick, T);
                assert_eq!(e.at, Some(at));
                Some((a.min(b), a.max(b), e.id))
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let ties = ids.map(|id| w.agents[idx(&w, id)].partner);
    let memories = ids.map(|id| {
        w.agents[idx(&w, id)]
            .memories
            .short
            .iter()
            .filter_map(|r| match r.subject {
                Subject::Person(x) if r.kind == MemKind::Company && r.tick == T => {
                    Some((x, r.event))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    });
    let contacts = ids.map(|id| {
        w.agents[idx(&w, id)]
            .relationships
            .iter()
            .map(|(id, r)| (*id, r.met))
            .collect::<Vec<_>>()
    });
    let wanted = match kind {
        "yes" | "expired" | "speaking" | "diagonal" | "scheduler" | "elsewhere" | "tie" => {
            Some((a, b))
        }
        "mutual" => Some((b, c)),
        _ => None,
    };
    let mut proof = true;
    let answer = if let Some((x, y)) = wanted {
        let pair = pairs.len() == 1 && (pairs[0].0, pairs[0].1) == (x, y);
        for (n, id) in ids.into_iter().enumerate() {
            if id == x || id == y {
                let friend = if id == x { y } else { x };
                proof &= pair && memories[n] == vec![(friend, Some(pairs[0].2))];
            }
        }
        pair && ids.into_iter().enumerate().all(|(n, id)| {
            let friend = if id == x {
                Some(y)
            } else if id == y {
                Some(x)
            } else {
                None
            };
            let mut expected = before[n].clone();
            for (p, t) in &mut expected {
                if Some(*p) == friend {
                    *t = T;
                }
            }
            ties[n] == friend
                && contacts[n] == expected
                && memories[n].iter().map(|r| r.0).collect::<Vec<_>>()
                    == friend.into_iter().collect::<Vec<_>>()
        })
    } else {
        pairs.is_empty()
            && ties == [None; 3]
            && memories.iter().all(Vec::is_empty)
            && contacts == before
    };
    println!("CIRCLE case={kind} restored={restore} watch={watch} pairs={pairs:?} ties={ties:?} memories={memories:?} answer={answer} receipts={proof}");
    (answer, proof, hf_sim::digest::digest(&w))
}
#[test]
fn mutuality_and_memory_share_a_single_encounter() {
    let (w, ids) = unrelated();
    let mut failures = Vec::new();
    for k in [
        "yes",
        "no",
        "mutual",
        "unspoken",
        "grief",
        "cycle",
        "tie",
        "elsewhere",
        "speaking",
        "speaking_to_c",
        "hearsay",
        "future_meeting",
        "future_update",
        "travelling",
        "away",
        "diagonal",
        "corner",
        "promise",
        "expired",
        "scheduler",
    ] {
        let out = case(&w, ids, k, false, false);
        assert_eq!(out, case(&w, ids, k, true, false), "restored {k}");
        assert_eq!(out, case(&w, ids, k, false, true), "watched {k}");
        if matches!(k, "yes" | "no") {
            assert!(out.0, "dyad control did not reach the intended contrast");
        }
        if !(out.0 && out.1) {
            failures.push((k, out.0, out.1));
        }
    }
    println!("MUTUAL_MISSES {failures:?}");
    assert!(
        failures.is_empty(),
        "each participant decides independently and remembers the committed event"
    );
}
