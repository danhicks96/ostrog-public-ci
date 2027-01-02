use hf_sim::{
    aims::{self, AimKind},
    events::EventKind,
    ids::{AgentId, TilePos},
    mind::Activity,
    save::{self, snapshot::Snapshot},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    world::gen::GenParams,
    World,
};

fn group(portal: bool) -> (World, [AgentId; 3]) {
    let seed = if portal { 5 } else { 1901 };
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = if portal {
        w.meta.tick = hf_sim::past::epoch(seed, &[0; 10]) + 7 * TICKS_PER_HOUR;
        w.begin_opening(&[0, 1, 2], &[0; 10]);
        let homes = hf_sim::past::households(seed);
        assert_eq!(homes[0], homes[1]);
        assert_ne!(homes[0], homes[2]);
        [0, 1, 2].map(|slot| {
            let record = w.survivor_pool.iter().find(|s| s.index == slot).unwrap();
            assert!(!record.past_events.is_empty());
            let mut residents = w.agents.iter().filter(|a| a.past == record.past_events);
            let id = residents.next().unwrap().id;
            assert!(residents.next().is_none());
            id
        })
    } else {
        w.found_party(3).try_into().unwrap()
    };
    for p in w.agents.iter_mut().filter(|p| ids.contains(&p.id)) {
        assert!(p.alive && p.community.is_some() && p.band.is_none());
        p.partner = None;
        p.born = w.meta.tick as i64 - 26 * TICKS_PER_YEAR as i64;
        p.age_scale = 1.;
        p.people = hf_sim::species::SpeciesId::HUMAN;
        p.relationships.clear();
        p.thoughts.list.clear();
        p.memories.short.clear();
        p.memories.long.clear();
        p.activity = Activity::Idle;
        assert!(p.of_age(w.meta.tick));
        assert!(
            p.mother.is_none() && p.father.is_none() && p.foster.is_none() && p.children.is_empty()
        );
    }
    (w, ids)
}

fn index(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|p| p.id == id).unwrap()
}

fn admit(w0: &World, ids: [AgentId; 3], case: &str, approach: Option<bool>, reload: bool) -> bool {
    let mut w = w0.clone();
    let [a, sibling, other] = ids;
    let b = if case == "siblings" { sibling } else { other };
    let (i, j) = (index(&w, a), index(&w, b));
    assert_eq!(w.agents[i].community, w.agents[j].community);
    let tick = if let Some(on) = approach {
        w.policy.ambitions = on;
        43 * TICKS_PER_DAY + aims::AT
    } else {
        (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 5 * TICKS_PER_HOUR
    };
    w.meta.tick = tick;
    for (x, y, opinion) in [(i, b, 0.8), (j, a, 0.7)] {
        let p = &mut w.agents[x];
        let r = p.relationships.entry(y).or_default();
        r.opinion = opinion;
        r.familiarity = 0.7;
        r.met = tick - TICKS_PER_DAY;
        assert!(p.of_age(tick) && !p.leaving && !p.injured(tick));
    }
    w.agents[i].pos = w.grid.surface(30, 30);
    w.agents[j].pos = w.grid.surface(31, 30);
    match case {
        "unrelated" | "siblings" => (),
        "namesake" => w.agents[j].name = w.agents[i].name.clone(),
        "missing link" => {
            let slot = w.survivor_pool.iter_mut().find(|s| s.index == 2).unwrap();
            assert_eq!(slot.past_events, w.agents[j].past);
            slot.past_events.clear();
        }
        "shared father" => {
            w.agents[i].father = Some(sibling);
            w.agents[j].father = Some(sibling);
        }
        "shared guardian" => {
            w.agents[i].foster = Some(sibling);
            w.agents[j].foster = Some(sibling);
        }
        "guardian" => w.agents[i].foster = Some(b),
        "child" => w.agents[j].children.push(a),
        "parent" => w.agents[i].mother = Some(b),
        "fifteen" | "sixteen" => {
            let years = if case == "fifteen" { 15 } else { 16 };
            w.agents[j].born = tick as i64 - years * TICKS_PER_YEAR as i64;
            assert_eq!(w.agents[j].of_age(tick), years == 16);
        }
        _ => unreachable!(),
    }
    w.rebuild_caches();
    if reload {
        w = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
            .unwrap()
            .restore();
    }
    let start = w.events.pending.len();
    let outcome = if approach.is_some() {
        assert!(!w.agents[i].aims.holds(AimKind::Win(b)));
        aims::step(&mut w);
        w.agents[i].aims.holds(AimKind::Win(b))
    } else {
        hf_sim::systems::life::step(&mut w);
        let paired = w.agents[i].partner == Some(b);
        assert_eq!(paired, w.agents[j].partner == Some(a));
        assert_eq!(
            w.events.pending[start..]
                .iter()
                .filter(
                    |ev| matches!(ev.kind, EventKind::Paired{a:x,b:y} if (x,y)==(a,b)||(x,y)==(b,a))
                )
                .count(),
            usize::from(paired)
        );
        paired
    };
    println!("membership case={case} approach={approach:?} reload={reload} admitted={outcome}");
    outcome
}

#[test]
fn adults_need_compatible_family_records_before_approach_or_commitment() {
    let (w, ids) = group(false);
    let mut unexpected = vec![];
    for kind in [None, Some(false), Some(true)] {
        for case in [
            "unrelated",
            "parent",
            "child",
            "guardian",
            "shared guardian",
            "shared father",
            "fifteen",
            "sixteen",
        ] {
            let a = admit(&w, ids, case, kind, false);
            assert_eq!(a, admit(&w, ids, case, kind, true));
            if matches!(case, "unrelated" | "sixteen") {
                assert!(a, "unrelated positive {case} {kind:?}");
            } else if a {
                unexpected.push((case, kind));
            }
        }
    }
    assert!(unexpected.is_empty(), "{unexpected:?}");
}

#[test]
fn siblings_keep_their_household_across_the_portal() {
    let (w, ids) = group(true);
    let mut unexpected = vec![];
    for case in ["unrelated", "namesake", "siblings", "missing link"] {
        let a = admit(&w, ids, case, None, false);
        assert_eq!(a, admit(&w, ids, case, None, true));
        if matches!(case, "unrelated" | "namesake") {
            assert!(a, "unrelated positive {case}");
        } else if a {
            unexpected.push(case);
        }
    }
    assert!(unexpected.is_empty(), "{unexpected:?}");
}
