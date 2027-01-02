use hf_sim::{
    agents::Species,
    body::Part,
    events::EventKind,
    mind::Activity,
    setup::WorldSetup,
    structures::StructureKind,
    systems::culture,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    world::Material,
    World,
};
#[test]
fn a_story_about_the_other_side_needs_a_personal_record() {
    let mut s = WorldSetup::new(61);
    s.history_years = 0;
    s.realm_years = 0;
    let original = World::from_setup(&s);
    use hf_sim::mind::beliefs::{Account, Reception};
    let mut unverified = Vec::new();
    for arm in [
        "remembered",
        "namesake",
        "unknown",
        "undated",
        "future",
        "copied",
        "partial",
        "unlinked",
        "conflict",
    ] {
        let mut w = original.clone();
        let cid = w.communities[0].id;
        let who: Vec<_> = w
            .agents
            .iter()
            .enumerate()
            .filter(|(_, q)| {
                q.species == Species::Person
                    && q.alive
                    && q.community == Some(cid)
                    && q.band.is_none()
            })
            .map(|(i, _)| i)
            .take(3)
            .collect();
        assert_eq!(who.len(), 3);
        let (a, b, c) = (who[0], who[1], who[2]);
        let speaker = w.agents[a].id;
        let ids = [w.agents[b].id, w.agents[c].id];
        let home = w.communities[0].home;
        if culture::hearth_of(&w, cid).is_none() {
            w.place_structure(StructureKind::Hearth, home, Material::STONE_BLOCK, true);
        }
        let h = culture::hearth_of(&w, cid).unwrap();
        let now = ((w.meta.tick / TICKS_PER_DAY) + 1) * TICKS_PER_DAY
            + 19 * TICKS_PER_HOUR
            + TICKS_PER_HOUR / 2;
        w.meta.tick = now;
        let before = &w.agents[a].past;
        let cause = *before.last().unwrap();
        assert!(w.survivor_pool.iter().any(|p| p.past_events == *before));
        assert!(before.iter().all(|e| e.0 < w.events.next_id));
        let owner = w
            .survivor_pool
            .iter()
            .position(|p| p.past_events == *before)
            .unwrap();
        let peers = w.agents[b].past.clone();
        assert!(!peers.is_empty() && peers != *before);
        assert!(peers.iter().all(|e| e.0 < w.events.next_id));
        assert!(w.survivor_pool.iter().any(|p| p.past_events == peers));
        assert!(before.len() > 1 && peers.iter().all(|e| !before.contains(e)));
        match arm {
            "namesake" => w.agents[a].name = w.agents[b].name.clone(),
            "copied" => w.agents[a].past = peers,
            "partial" => {
                w.agents[a].past.remove(0);
            }
            "unlinked" => w.survivor_pool[owner].past_events.clear(),
            "conflict" => {
                w.agents[c].past.push(cause);
            }
            "unknown" => w.agents[a].past.clear(),
            "undated" => w.agents[a].came = 0,
            "future" => w.agents[a].came = now + 1,
            _ => (),
        }
        for (i, p) in w.agents.iter_mut().enumerate() {
            if !who.contains(&i) {
                p.pos = h.offset(11, 11, 0);
                continue;
            }
            p.pos = h;
            p.from = h;
            p.path.clear();
            p.activity = Activity::Idle;
            p.born = now as i64 - if i == a { 30 } else { 3 } * TICKS_PER_YEAR as i64;
            assert_eq!(p.of_age(now), i == a);
            assert!(p.body.sensory_share([Part::EAR_L, Part::EAR_R]) > 0.);
            p.tales.clear();
            p.stories.clear();
            p.beliefs = Default::default();
            p.hearth_heard.clear();
            p.repute.clear();
        }
        w.rebuild_caches();
        let count = w.events.pending.len();
        culture::step(&mut w);
        let rows = &w.events.pending[count..];
        let stories: Vec<_> = rows
            .iter()
            .filter_map(|e| match &e.kind {
                EventKind::HearthTale {
                    teller,
                    listeners,
                    what,
                } => Some((*teller, listeners, what, e.id)),
                _ => None,
            })
            .collect();
        assert!(!rows
            .iter()
            .any(|e| matches!(e.kind, EventKind::Talked { .. })));
        assert!(who.iter().all(|i| w.agents[*i].beliefs.list.is_empty()));
        let heard = who
            .iter()
            .filter(|&&i| w.agents[i].latest_account.is_some())
            .count();
        if !matches!(arm, "remembered" | "namesake") {
            if !stories.is_empty() || heard != 0 {
                unverified.push(arm);
            }
            continue;
        }
        let [(teller, listeners, words, event)] = stories.as_slice() else {
            panic!("one personal story")
        };
        assert_eq!(*teller, speaker);
        assert!(listeners.len() == 2 && ids.iter().all(|q| listeners.contains(q)));
        assert!(words.contains("the other side of the portal"));
        for l in [b, c] {
            let receipt = w.agents[l].latest_account.unwrap();
            assert_eq!(receipt.telling, *event);
            assert_eq!(
                receipt.account,
                Account::Recollection {
                    event: cause,
                    arrived: w.agents[a].came
                }
            );
            assert_eq!(receipt.reception, Reception::Recollection);
        }
    }
    assert!(
        unverified.is_empty(),
        "unverified accounts admitted for {unverified:?}"
    );
}
