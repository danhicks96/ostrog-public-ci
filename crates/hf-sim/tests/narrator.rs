use hf_sim::{
    agents::Species,
    events::EventKind,
    lore::{Claim, Tale},
    mind::Activity,
    setup::WorldSetup,
    structures::StructureKind,
    systems::culture,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR},
    world::Material,
    World,
};

#[test]
fn a_downed_witness_can_hear_but_cannot_take_the_floor() {
    let mut s = WorldSetup::new(41);
    s.history_years = 50;
    s.realm_years = 50;
    let mut base = World::from_setup(&s);
    let cid = base.communities[0].id;
    let home = base.communities[0].home;
    if culture::hearth_of(&base, cid).is_none() {
        base.place_structure(StructureKind::Hearth, home, Material::STONE_BLOCK, true);
    }
    let h = culture::hearth_of(&base, cid).unwrap();
    let now = (base.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY
        + 19 * TICKS_PER_HOUR
        + TICKS_PER_HOUR / 2;
    base.meta.tick = now;
    let ids: Vec<_> = base
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            a.alive && a.species == Species::Person && a.community == Some(cid) && a.band.is_none()
        })
        .map(|(i, _)| i)
        .take(3)
        .collect();
    assert_eq!(ids.len(), 3);
    let [a, b, c] = [ids[0], ids[1], ids[2]];
    let teller = base.agents[a].id;
    let people = [base.agents[b].id, base.agents[c].id];
    let gone = base.spawn_agent(Species::Person, h.offset(11, 11, 0));
    let q = base.agents.iter_mut().find(|p| p.id == gone).unwrap();
    let name = q.name.clone();
    q.community = Some(cid);
    q.alive = false;
    for (i, p) in base.agents.iter_mut().enumerate() {
        if !ids.contains(&i) {
            p.pos = h.offset(11, 11, 0);
            continue;
        }
        p.pos = h;
        p.from = h;
        p.path.clear();
        p.born = now as i64 - (if i == a { 30 } else { 3 }) * TICKS_PER_YEAR as i64;
        assert_eq!(p.of_age(now), i == a);
        p.activity = Activity::Idle;
        p.stories.clear();
        p.tales.clear();
        p.repute.clear();
        p.beliefs = Default::default();
        p.hearth_heard.clear();
    }
    base.rebuild_caches();
    let story = base.realm.stories.last().unwrap().id;
    let site = base.history.sites.first().unwrap().id;
    assert!(!base.agents[a].past.is_empty());
    // The adult alone can tell. A second young listener stays awake in every arm.
    for kind in ["realm", "old_site", "late_member", "recollection"] {
        let mut preset = base.clone();
        let prefix = match kind {
            "realm" => {
                preset.agents[a].stories.push(story);
                "how their people tell it: ".to_string()
            }
            "old_site" => {
                preset.agents[a].tales.push(Tale {
                    site,
                    claim: Claim::Unknown,
                    teller: None,
                    how: "their own guess".into(),
                    heard: now - 1,
                });
                "the tale that ".into()
            }
            "late_member" => {
                preset.agents[a].repute.push((gone, 0, 0.8, now - 1));
                format!("how {name} ")
            }
            _ => "what they remember of the other side of the portal".into(),
        };
        for down in [None, Some(a), Some(b)] {
            let blocked = down == Some(a);
            let mut w = preset.clone();
            if let Some(i) = down {
                w.agents[i].activity = Activity::Down {
                    until: now + TICKS_PER_DAY,
                };
            }
            let n = w.events.pending.len();
            culture::step(&mut w);
            let rows: Vec<_> = w.events.pending[n..]
                .iter()
                .filter_map(|e| match &e.kind {
                    EventKind::HearthTale {
                        teller: id,
                        listeners,
                        what,
                    } => Some((*id, listeners, what)),
                    _ => None,
                })
                .collect();
            for &(id, listeners, what) in &rows {
                assert_eq!(id, teller);
                assert!(what.starts_with(&prefix), "{kind} {what:?}");
                assert!(listeners.len() == 2 && people.iter().all(|q| listeners.contains(q)));
            }
            let heard = [b, c].map(|i| {
                let q = &w.agents[i];
                match kind {
                    "realm" => q.stories.contains(&story),
                    "old_site" => q
                        .tales
                        .iter()
                        .any(|t| t.site == site && t.teller == Some(teller)),
                    "late_member" => q.repute.iter().any(|r| r.0 == gone && r.1 == 0),
                    _ => q.hearth_heard.contains(&(teller, None, now)),
                }
            });
            let marked = w.communities[0].hearth_told.1.contains(&teller);
            if !blocked {
                assert!(rows.len() == 1 && marked && heard == [true, true]);
            } else {
                assert!(
                    !marked && rows.is_empty() && heard == [false, false],
                    "{kind}"
                );
            }
        }
    }
}
