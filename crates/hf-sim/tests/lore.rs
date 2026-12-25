//! Lore (issue #50 part 3, C14): tales of how the old valley's hamlets ended, held with who told
//! them; they drift as they pass; neighbours remember their own; ruins nobody has explained are
//! guessed at. History stays what happened.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::lore::{Claim, Tale};
use hf_sim::mind::Traits;
use hf_sim::World;

fn site_with_kin(w: &World) -> Option<(u32, String)> {
    w.history.sites.iter().find_map(|s| {
        let why = &s.ended.as_ref()?.1;
        why.strip_prefix("the last of them went to ")
            .map(|n| (s.id, n.to_string()))
    })
}

#[test]
fn tales_drift_as_they_pass_and_keep_their_tellers() {
    let mut w = World::opening_world(11);
    let ids = w.found_party(8);
    let site = w.history.sites[0].id;
    let why = w.history.sites[0].ended.clone().unwrap().1;
    let truth = Claim::truth(&why);
    let i0 = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i0].tales.push(Tale {
        site,
        claim: truth.clone(),
        teller: None,
        how: "their family's memory".into(),
        heard: 0,
    });
    let idx: Vec<usize> = ids
        .iter()
        .map(|id| w.agents.iter().position(|a| a.id == *id).unwrap())
        .collect();
    for round in 0..40 {
        for k in 0..idx.len() {
            let j = (k + 1 + round % 3) % idx.len();
            hf_sim::lore::on_talk(&mut w, idx[k], idx[j]);
            w.meta.tick += 1;
        }
    }
    let holders: Vec<&hf_sim::agents::Agent> = idx.iter().map(|&i| &w.agents[i]).collect();
    let told: Vec<&Tale> = holders
        .iter()
        .flat_map(|a| a.tales.iter())
        .filter(|t| t.teller.is_some())
        .collect();
    assert!(told.len() >= 4, "it passed around: {}", told.len());
    assert!(told.iter().all(|t| t.how.starts_with("told by")));
    assert!(
        told.iter().any(|t| t.claim != truth),
        "somewhere along the way it changed"
    );
    // What happened is unchanged.
    assert_eq!(w.history.sites[0].ended.clone().unwrap().1, why);
    let lines: Vec<String> = w
        .events
        .pending
        .iter()
        .filter(|e| matches!(e.kind, EventKind::TaleTold { changed: true, .. }))
        .map(|e| hf_sim::view::narrate::line(&w, e))
        .collect();
    assert!(lines.iter().any(|l| l.starts_with("In ")), "{lines:?}");
}

#[test]
fn neighbours_remember_their_own() {
    let mut found = 0;
    for seed in [7u64, 11, 19, 3] {
        let mut w = World::opening_world(seed);
        if site_with_kin(&w).is_none() {
            continue;
        }
        let p = w.meta.founding_site;
        let ids: Vec<_> = (0..24).map(|_| w.spawn_agent(Species::Person, p)).collect();
        hf_sim::lore::newcomers(&mut w, &ids);
        for id in &ids {
            let a = w.agents.iter().find(|a| a.id == *id).unwrap();
            for t in &a.tales {
                if t.how.starts_with("their family's memory") {
                    // Remembered in the place that hamlet's last people went to.
                    let why = &w
                        .history
                        .sites
                        .iter()
                        .find(|s| s.id == t.site)
                        .unwrap()
                        .ended
                        .as_ref()
                        .unwrap()
                        .1;
                    let place = why.trim_start_matches("the last of them went to ");
                    assert!(t.how.contains(place), "{} / {why}", t.how);
                    assert!(t.true_to(&w), "a family remembers it true");
                    found += 1;
                }
            }
        }
    }
    assert!(found >= 2, "{found}");
}

#[test]
fn a_ruin_nobody_explained_is_guessed_at() {
    let mut w = World::opening_world(11);
    let s = w.history.sites[0].clone();
    let ids = w.found_party(3);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].pos = s.centre;
    w.agents[i].tales.clear();
    w.meta.tick += hf_sim::time::TICKS_PER_HOUR - w.meta.tick % hf_sim::time::TICKS_PER_HOUR;
    hf_sim::lore::step(&mut w);
    let a = &w.agents[i];
    let t = a.tales.iter().find(|t| t.site == s.id).expect("a guess");
    // #1817: seed 11's site 0 truly ended by moving away, but has graves nearby (as any
    // long-lived hamlet does), so the settler's guess reads the graves as sickness — wrongly,
    // which is the point: a guess, not the truth.
    assert_eq!(t.claim, Claim::Fever);
    assert_eq!(t.how, "the graves there");
    assert!(w
        .events
        .pending
        .iter()
        .any(|e| matches!(&e.kind, EventKind::RuinWondered { site, .. } if *site == s.name)));
}

#[test]
fn an_old_hamlet_with_many_graves_reads_as_sickness() {
    // #1817: a hillside of graves reads as sickness before "the young left", and still
    // reads as a curse to a fearful settler regardless of the graves.
    let mut w = World::opening_world(11);
    let s = w.history.sites[0].clone();
    w.history.sites[0].ended = Some((s.founded.saturating_sub(1), "the young left".into()));
    w.history.graves.clear();
    for k in 0..3 {
        w.history.graves.push(hf_sim::deep::Grave {
            pos: s.centre.offset(k, 0, 0),
            figure: k as u32,
        });
    }
    let ids = w.found_party(3);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].pos = s.centre;
    w.agents[i].tales.clear();
    w.agents[i].traits = Traits { list: Vec::new() };
    w.meta.tick += hf_sim::time::TICKS_PER_HOUR - w.meta.tick % hf_sim::time::TICKS_PER_HOUR;
    hf_sim::lore::step(&mut w);
    let t = w.agents[i]
        .tales
        .iter()
        .find(|t| t.site == s.id)
        .expect("a guess");
    assert_eq!(t.claim, Claim::Fever, "the graves say sickness");
    assert_eq!(t.how, "the graves there");

    // Control: the same site with no graves guesses the young simply left.
    let mut open = World::opening_world(11);
    open.history.sites[0].ended = Some((s.founded.saturating_sub(1), "the young left".into()));
    open.history.graves.clear();
    let ids = open.found_party(3);
    let i = open.agents.iter().position(|a| a.id == ids[0]).unwrap();
    open.agents[i].pos = s.centre;
    open.agents[i].tales.clear();
    open.agents[i].traits = Traits { list: Vec::new() };
    open.meta.tick += hf_sim::time::TICKS_PER_HOUR - open.meta.tick % hf_sim::time::TICKS_PER_HOUR;
    hf_sim::lore::step(&mut open);
    let t = open.agents[i]
        .tales
        .iter()
        .find(|t| t.site == s.id)
        .expect("a guess");
    assert_eq!(t.claim, Claim::YoungLeft, "no graves to read");

    // A fearful settler at the graves still says curse.
    let mut fearful = World::opening_world(11);
    fearful.history.sites[0].ended = Some((s.founded.saturating_sub(1), "the young left".into()));
    fearful.history.graves.clear();
    for k in 0..3 {
        fearful.history.graves.push(hf_sim::deep::Grave {
            pos: s.centre.offset(k, 0, 0),
            figure: k as u32,
        });
    }
    let ids = fearful.found_party(3);
    let i = fearful.agents.iter().position(|a| a.id == ids[0]).unwrap();
    fearful.agents[i].pos = s.centre;
    fearful.agents[i].tales.clear();
    fearful.agents[i].traits = Traits {
        list: vec![hf_sim::mind::Trait::Cautious],
    };
    fearful.meta.tick +=
        hf_sim::time::TICKS_PER_HOUR - fearful.meta.tick % hf_sim::time::TICKS_PER_HOUR;
    hf_sim::lore::step(&mut fearful);
    let t = fearful.agents[i]
        .tales
        .iter()
        .find(|t| t.site == s.id)
        .expect("a guess");
    assert_eq!(t.claim, Claim::Curse, "fearful says curse regardless");
}

#[test]
fn a_band_stops_at_its_peoples_graves() {
    for seed in [7u64, 11, 19, 3] {
        let mut w = World::opening_world(seed);
        let Some((sid, place)) = site_with_kin(&w) else {
            continue;
        };
        let c = w.history.sites.iter().find(|s| s.id == sid).unwrap().centre;
        let m = w.spawn_agent(Species::Person, c);
        w.bands.push(hf_sim::threat::Band {
            id: 99,
            site: 0,
            site_name: place.clone(),
            members: vec![m],
            size: 1,
            camp: c,
            state: hf_sim::threat::BandState::Camped(w.meta.tick),
            formed: w.meta.tick,
            want: 6,
            taken: 0,
            lost: 0,
            sighted: true,
            welcomed: false,
            pursuits: vec![],
            raiders: vec![],
            rations: Vec::new(),
            envoys: vec![],
            eaten: 0,
            night: 0,
            night_taken: 0,
            remembered: false,
            seen: Vec::new(),
            heard: Vec::new(),
            host: false,
            captives: Vec::new(),
        });
        w.meta.tick += hf_sim::time::TICKS_PER_HOUR - w.meta.tick % hf_sim::time::TICKS_PER_HOUR;
        hf_sim::lore::step(&mut w);
        let line = w
            .events
            .pending
            .iter()
            .find(|e| matches!(e.kind, EventKind::BandRemembered { .. }))
            .map(|e| hf_sim::view::narrate::line(&w, e))
            .expect("they stopped at the graves");
        assert!(
            line.contains(&place) && line.contains("their people came from there"),
            "{line}"
        );
        assert!(w.bands.iter().find(|b| b.id == 99).unwrap().remembered);
        return;
    }
    panic!("no seed had a hamlet whose people went to a neighbour");
}

#[test]
fn a_small_child_hears_a_tale_in_talk_but_does_not_tell_one() {
    // OST-870 (D101): a small child who alone holds a tale talks over and over with a grown
    // person and never tells it; an older child holding the same tale does.
    use hf_sim::time::TICKS_PER_YEAR;
    let mut w = World::opening_world(11);
    let ids = w.found_party(4);
    let site = w.history.sites[0].id;
    let claim = Claim::truth(&w.history.sites[0].ended.clone().unwrap().1);
    let idx = |w: &World, k: usize| w.agents.iter().position(|a| a.id == ids[k]).unwrap();
    let now = w.meta.tick as i64;
    let years = |y: f64| now - (y * TICKS_PER_YEAR as f64) as i64;
    // 0: a small child, 1: an older child, 2 and 3: grown (a human's 4.5, 9 and 30 years,
    // scaled to the kind's maturity).
    for (k, part) in [(0, 0.3), (1, 0.6), (2, 2.0), (3, 2.0)] {
        let i = idx(&w, k);
        w.agents[i].born = years(w.agents[i].stage_years().0 as f64 * part);
        w.agents[i].tales.clear();
    }
    let now = w.meta.tick;
    assert_eq!(
        w.agents[idx(&w, 0)].childhood(now),
        Some(hf_sim::agents::Childhood::Small)
    );
    assert_eq!(
        w.agents[idx(&w, 1)].childhood(now),
        Some(hf_sim::agents::Childhood::Older)
    );
    for k in [0, 1] {
        let i = idx(&w, k);
        w.agents[i].tales.push(Tale {
            site,
            claim: claim.clone(),
            teller: None,
            how: "their family's memory".into(),
            heard: 0,
        });
    }
    for _ in 0..60 {
        let (small, grown) = (idx(&w, 0), idx(&w, 2));
        hf_sim::lore::on_talk(&mut w, small, grown);
        let (older, other) = (idx(&w, 1), idx(&w, 3));
        hf_sim::lore::on_talk(&mut w, older, other);
        w.meta.tick += 1;
    }
    let told_by = |w: &World, k: usize| {
        w.events
            .pending
            .iter()
            .filter(|e| matches!(e.kind, EventKind::TaleTold { teller, .. } if teller == ids[k]))
            .count()
    };
    assert_eq!(told_by(&w, 0), 0, "a small child told a tale");
    assert!(
        w.agents[idx(&w, 2)].tales.is_empty(),
        "the grown listener heard nothing from the small child"
    );
    assert!(told_by(&w, 1) >= 1, "an older child tells it");
    assert!(!w.agents[idx(&w, 3)].tales.is_empty());
}

/// #1704: what a settler standing in a ruin that nobody has explained to them reads, with a
/// `why` the place hid in its history and `scorch` scorched tiles lying within sight of its
/// centre. No graves, no fear, nobody's family memory.
fn read_ruin(why: &str, scorch: usize) -> Tale {
    let mut w = World::opening_world(11);
    let s = w.history.sites[0].clone();
    w.history.sites[0].ended = Some((s.founded.saturating_sub(1), why.into()));
    w.history.graves.clear();
    w.scorched.clear();
    for k in 0..scorch as i32 {
        w.scorched
            .insert(s.centre.offset(k - 1, 1, -1), w.meta.tick);
    }
    let ids = w.found_party(3);
    let i = w.agents.iter().position(|a| a.id == ids[0]).unwrap();
    w.agents[i].pos = s.centre;
    w.agents[i].tales.clear();
    w.agents[i].traits = Traits { list: Vec::new() };
    w.meta.tick += hf_sim::time::TICKS_PER_HOUR - w.meta.tick % hf_sim::time::TICKS_PER_HOUR;
    hf_sim::lore::step(&mut w);
    w.agents[i]
        .tales
        .iter()
        .find(|t| t.site == s.id)
        .expect("a guess")
        .clone()
}

#[test]
fn a_bare_ruin_is_not_read_as_burned_from_how_it_ended() {
    // The place ended in a fire, but nothing there shows it: the settler cannot know, and
    // reads it as the same ruin that ended any other way (#1704).
    let burned = read_ruin("a fire took the houses", 0);
    let famine = read_ruin("the famine winter", 0);
    assert_eq!(burned.claim, Claim::YoungLeft, "no burned timbers to see");
    assert_eq!(burned.how, "their own guess");
    assert_eq!(
        (&burned.claim, &burned.how),
        (&famine.claim, &famine.how),
        "what is hidden in the history cannot change the guess"
    );
}

#[test]
fn scorched_ground_is_what_a_settler_reads_a_fire_from_and_it_may_be_wrong() {
    // Three scorched tiles by the ruin read as a fire, whatever ended the place: the guess
    // rests on what is seen and can be wrong.
    let wrong = read_ruin("the famine winter", SCORCH);
    assert_eq!(wrong.claim, Claim::Fire);
    assert_eq!(wrong.how, "the scorched ground there");
    let right = read_ruin("a fire took the houses", SCORCH);
    assert_eq!((&right.claim, &right.how), (&wrong.claim, &wrong.how));
    // Two scorched tiles are a campfire, not a burned hamlet.
    let one = read_ruin("a fire took the houses", SCORCH - 1);
    assert_eq!(one.claim, Claim::YoungLeft);
}

const SCORCH: usize = hf_sim::lore::SCORCH_READ;
