use hf_sim::{
    agents::{LifeStage, Species},
    events::EventKind,
    ids::{AgentId, TilePos},
    mind::{Activity, ThoughtKind},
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
fn run(has_ring: bool, reload: bool) -> (bool, bool, String) {
    use hf_sim::items::{ItemKind, ItemPlace};
    let mut w = World::generate(1001, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(3);
    assert_eq!(ids.len(), 3);
    w.meta.tick = T;
    w.meta.autoplan = false;
    let cid = w.agents[idx(&w, ids[0])].community.unwrap();
    let [a, b, c] = [ids[0], ids[1], ids[2]];
    for (n, id) in ids.iter().enumerate() {
        let i = idx(&w, *id);
        let p = &mut w.agents[i];
        assert!(
            p.alive && p.species == Species::Person && p.community == Some(cid) && p.band.is_none()
        );
        p.born = -30 * (TICKS_PER_YEAR as i64);
        p.age_scale = 1.;
        p.people = hf_sim::species::SpeciesId::HUMAN;
        p.partner = None;
        p.mother = None;
        p.father = None;
        p.children.clear();
        p.former.clear();
        p.thoughts.list.clear();
        p.relationships.clear();
        p.memories.short.clear();
        p.activity = Activity::Idle;
        p.pos = w.grid.surface(30 + n as i32, 30);
        assert!(p.stage(T) == LifeStage::Adult && !p.injured(T));
        assert!(!hf_sim::mind::bereavement::forbids_pairing(p, T));
    }
    for (x, y, op) in [(a, b, 0.6), (b, a, 0.9), (b, c, 0.9), (c, b, 0.9)] {
        if x == c || y == c {
            continue;
        }
        let i = idx(&w, x);
        let r = w.agents[i].relationships.entry(y).or_default();
        r.familiarity = 0.7;
        r.opinion = op;
        r.met = KNOWN;
    }
    let local = w.agents[idx(&w, b)].pos;
    assert!(!w.items.iter().any(|it| it.kind == ItemKind::Jewel));
    let ring = has_ring.then(|| {
        w.create_item(
            ItemKind::Jewel,
            1,
            ItemPlace::Ground(local),
            0.8,
            "workshop",
        )
    });
    let restore = |state: &World| {
        save::decode(&save::encode(&Snapshot::capture(state)).unwrap())
            .unwrap()
            .restore()
    };
    w.events.pending.clear();
    if reload {
        w = restore(&w);
    }
    let next = w.events.next_id;
    hf_sim::systems::life::step(&mut w);
    let mut same = None;
    for post in [false, true] {
        let z = if post { restore(&w) } else { w.clone() };
        assert_eq!(
            (z.agents[idx(&z, a)].partner, z.agents[idx(&z, b)].partner),
            (Some(b), Some(a))
        );
        let paired = z
            .events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::Paired { .. }))
            .collect::<Vec<_>>();
        let [pair] = paired.as_slice() else {
            panic!("expected one actual bond")
        };
        assert!(pair.id.0 >= next && pair.tick == T);
        let gifts = z
            .events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::GaveRing { .. }))
            .collect::<Vec<_>>();
        let reaction = |id| {
            z.agents[idx(&z, id)]
                .thoughts
                .list
                .iter()
                .filter(|r| r.kind == ThoughtKind::GivenARing)
                .map(|r| (r.since, r.source))
                .collect::<Vec<_>>()
        };
        let both = [reaction(a), reaction(b)];
        assert!(reaction(c).is_empty());
        let (item_ok, source_ok) = if let Some(id) = ring {
            let [g] = gifts.as_slice() else {
                panic!("expected a single transfer")
            };
            assert_eq!((g.tick, g.at), (T, Some(local)));
            assert!(g.id.0 > pair.id.0 && g.id.0 < z.events.next_id);
            assert!(matches!(g.kind,EventKind::GaveRing{giver,to,..} if (giver,to)==(b,a)));
            let held = z.items.iter().filter(|it| it.id == id).collect::<Vec<_>>();
            let [it] = held.as_slice() else {
                panic!("missing or ambiguous item")
            };
            assert_eq!((it.count, it.place), (1, ItemPlace::Held(a)));
            let tale = it.story.as_ref().unwrap();
            assert!(tale.cherished && tale.owners.last().is_some_and(|o| o.0 == a && o.2 == T));
            let raw = serde_json::to_value(&g.kind).unwrap();
            assert!(both.iter().all(|r| r.len() == 1 && r[0].0 == T));
            (
                raw["GaveRing"].get("ring") == Some(&serde_json::to_value(id).unwrap()),
                both.iter().all(|r| r[0].1 == Some(g.id)),
            )
        } else {
            assert!(gifts.is_empty() && both.iter().all(|r| r.is_empty()));
            (true, true)
        };
        let digest = hf_sim::digest::digest(&z);
        println!("CUSTODY present={has_ring} reload={reload} post={post} pair={:?} transfer={:?} item={ring:?} reactions={both:?} item_ok={item_ok} source_ok={source_ok} digest={digest}",pair.id,gifts.first().map(|e|e.id));
        let value = (item_ok, source_ok, digest);
        assert_eq!(&*same.get_or_insert(value.clone()), &value);
    }
    same.unwrap()
}

#[test]
fn a_handoff_has_its_own_source() {
    let mut failures = Vec::new();
    for has_ring in [false, true] {
        let x = run(has_ring, false);
        let y = run(has_ring, true);
        assert_eq!(x, y);
        if !x.0 || !x.1 {
            failures.push((has_ring, x.0, x.1));
        }
    }
    println!("CUSTODY_MISSES {failures:?}");
    assert!(
        failures.is_empty(),
        "the two gift reactions must cite the actual handoff and its exact ring"
    );
}
