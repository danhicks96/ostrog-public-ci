//! QA round 2026-10-21 (C68): guards for the simulation fixes, each against a filed issue.

use hf_sim::ids::TilePos;
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn meadow(seed: u64, people: usize) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w.found_party(people);
    w.ensure_nav();
    w
}

fn storied(
    w: &mut World,
    kind: ItemKind,
    at: TilePos,
    name: &str,
    made: u64,
) -> hf_sim::ids::ItemId {
    let id = w.create_lone_item(kind, 1, ItemPlace::Ground(at), 0.9, "test");
    w.items.iter_mut().find(|it| it.id == id).unwrap().story =
        Some(Box::new(hf_sim::legend::Story {
            maker_name: "the hunt".into(),
            name: Some(name.into()),
            made,
            ..Default::default()
        }));
    id
}

#[test]
fn word_of_the_territory_carries_one_treasure_at_most_and_not_always() {
    // #232: every band knew every named thing and its tile, and carried them all off in one
    // visit. Word of at most one reaches a band, by its fame, and often of none.
    let mut w = meadow(23201, 3);
    let home = w.communities[0].home;
    let tick = w.meta.tick;
    // Made two seasons ago: a thing in its first season is not heard of at all (#249).
    let made = tick.saturating_sub(60 * TICKS_PER_DAY);
    for k in 0..5 {
        storied(
            &mut w,
            ItemKind::Figurine,
            home.offset(3 + k, 4, 0),
            &format!("Figure {k}"),
            made,
        );
    }
    let new = hf_sim::legend::Story {
        name: Some("New".into()),
        made: tick,
        ..Default::default()
    };
    assert_eq!(
        hf_sim::threat::fame(&new, tick),
        0.0,
        "not in its first season"
    );
    assert_eq!(
        hf_sim::threat::heard_of(&w, home).len(),
        5,
        "five renowned things lie there"
    );
    let mut heard = 0;
    for t in 0..40u64 {
        let word = hf_sim::threat::word_of(&w, home, 1, tick + t * TICKS_PER_DAY);
        assert!(
            word.len() <= 1,
            "a band hears of one thing at most: {word:?}"
        );
        heard += word.len();
    }
    assert!(heard >= 1, "word gets out now and then");
    assert!(
        heard < 40,
        "but not to every band: {heard} of 40 heard of a new-made figure"
    );
}

#[test]
fn fame_grows_with_age_and_deeds() {
    use hf_sim::legend::Story;
    let year = hf_sim::time::TICKS_PER_YEAR;
    let new = Story {
        name: Some("Oldbiter".into()),
        made: 10 * year,
        ..Default::default()
    };
    let old = Story {
        deeds: vec![(0, "felled the great oak".into())],
        made: 8 * year,
        ..new.clone()
    };
    let now = 10 * year;
    assert!(hf_sim::threat::fame(&new, now) < hf_sim::threat::fame(&old, now));
    assert!(hf_sim::threat::fame(&old, now) <= 0.9);
}

fn camped_band(seed: u64, camp: TilePos, welcomed: bool) -> World {
    use hf_sim::agents::Species;
    use hf_sim::threat::{Band, BandState};
    let mut w = meadow(seed, 3);
    w.meta.autoplan = false;
    for a in w.agents.iter_mut() {
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
    }
    let id = 1;
    let members: Vec<_> = (0..2)
        .map(|k| {
            let m = w.spawn_agent(Species::Person, camp.offset(k, 0, 0));
            w.agents.iter_mut().find(|a| a.id == m).unwrap().band = Some(id);
            m
        })
        .collect();
    let tick = w.meta.tick;
    w.bands.push(Band {
        id,
        site: w.overworld.sites[0].id,
        site_name: "Tollmoor".into(),
        members,
        size: 2,
        camp,
        state: BandState::Camped(tick),
        formed: tick,
        want: 12,
        taken: 0,
        lost: 0,
        sighted: true,
        welcomed,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        envoys: Vec::new(),
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: Vec::new(),
        heard: Vec::new(),
        host: false,
        captives: Vec::new(),
    });
    w.meta.tick = (tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY + 23 * TICKS_PER_HOUR;
    w
}

fn targets(w: &World) -> Vec<hf_sim::ids::ItemId> {
    w.bands
        .iter()
        .flat_map(|b| b.raiders.iter().map(|r| r.1))
        .collect()
}

#[test]
fn guests_told_they_may_eat_leave_the_treasures_alone() {
    // #232: a welcomed pair walked out with the colony's only named figure and its trophy.
    let camp = TilePos::new(8, 8, 2);
    for welcomed in [false, true] {
        let mut w = camped_band(23202, camp, welcomed);
        let home = w.communities[0].home;
        let made = w.meta.tick;
        let crown = storied(
            &mut w,
            ItemKind::Jewel,
            home.offset(6, 6, 0),
            "the Antler Crown",
            made,
        );
        w.bands[0].heard = vec![(crown, home.offset(6, 6, 0))];
        if welcomed {
            // By day, as guests take openly.
            w.meta.tick += 11 * TICKS_PER_HOUR;
        }
        let mut went = false;
        for _ in 0..TICKS_PER_HOUR * 2 {
            w.step();
            went |= targets(&w).contains(&crown);
        }
        assert_eq!(
            went, !welcomed,
            "welcomed {welcomed}: went for the crown {went}"
        );
    }
}

// Moving camp (C60) after the QA round: #208, #209, #210, #213, #214.

fn big_territory(seed: u64) -> (World, hf_sim::ids::CommunityId) {
    let mut w = World::generate(seed, GenParams::default());
    w.flatten(2, 2, 120, 120, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(60, 60, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    let ids = w.found_party(8);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.meta.autoplan = true;
    w.ensure_nav();
    (w, cid)
}

fn hard_times(w: &mut World, cid: hf_sim::ids::CommunityId) {
    let tick = w.meta.tick;
    let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
    for (k, what) in [
        "Ana died of starvation",
        "strangers took from the store",
        "the rock came down",
        "Bren died of the cold",
    ]
    .iter()
    .enumerate()
    {
        c.hardships.push((
            tick - (4 - k as u64) * TICKS_PER_DAY,
            what.to_string(),
            hf_sim::ids::EventId(k as u32 + 1),
        ));
    }
}

fn regard_all(w: &mut World, cid: hf_sim::ids::CommunityId, opinion: f32) {
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.community == Some(cid))
        .map(|a| a.id)
        .collect();
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        for o in &ids {
            if *o != a.id {
                a.relationships.entry(*o).or_default().opinion = opinion;
            }
        }
    }
}

fn moves(w: &World, cid: hf_sim::ids::CommunityId) -> usize {
    w.projects
        .iter()
        .filter(|p| {
            p.community == cid && matches!(p.kind, hf_sim::project::ProjectKind::Move { .. })
        })
        .count()
}

#[test]
fn a_proposal_answers_its_hardships() {
    // #208: the same three raids drove three proposals twenty days apart.
    let (mut w, cid) = big_territory(20801);
    hard_times(&mut w, cid);
    regard_all(&mut w, cid, 0.6);
    hf_sim::systems::moving::consider(&mut w, cid);
    assert_eq!(moves(&w, cid), 1, "the hard times move them");
    let c = w.communities.iter().find(|c| c.id == cid).unwrap();
    assert!(
        c.hardships.is_empty(),
        "the proposal answered them: {:?}",
        c.hardships
    );
    assert_eq!(c.last_move_proposal, w.meta.tick);
    // Twenty-one days on, with nothing new, and the project list long gone past fifty.
    w.meta.tick += 21 * TICKS_PER_DAY;
    w.projects.clear();
    hf_sim::systems::moving::consider(&mut w, cid);
    assert_eq!(moves(&w, cid), 0, "no new hardships, no second proposal");
}

#[test]
fn the_cooldown_lives_on_the_community() {
    // #208, the second hole: the Move record could fall out of the capped project list.
    let (mut w, cid) = big_territory(20802);
    hard_times(&mut w, cid);
    regard_all(&mut w, cid, 0.6);
    hf_sim::systems::moving::consider(&mut w, cid);
    assert_eq!(moves(&w, cid), 1);
    w.projects.clear();
    w.meta.tick += 5 * TICKS_PER_DAY;
    hard_times(&mut w, cid);
    hf_sim::systems::moving::consider(&mut w, cid);
    assert_eq!(
        moves(&w, cid),
        0,
        "not twice in twenty days, whatever the project list holds"
    );
}

#[test]
fn this_is_home_counts_the_years_lived_here() {
    // #209: the hold was computed from age, so every grown arrival had it on day one.
    let (mut w, cid) = big_territory(20901);
    hard_times(&mut w, cid);
    // Nobody thinks anything of the proposer, nobody is unhappy: only the hold decides.
    regard_all(&mut w, cid, 0.0);
    for a in w.agents.iter_mut() {
        a.mood = 0.0;
    }
    let year = hf_sim::time::TICKS_PER_YEAR;
    // All of them forty years old, here a month.
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        a.born = w.meta.tick as i64 - 40 * year as i64;
    }
    hf_sim::systems::moving::consider(&mut w, cid);
    let stayed_home = w
        .events
        .drain()
        .iter()
        .filter(|e| matches!(&e.kind, hf_sim::events::EventKind::Chose { what, because, .. } if what == "stayed" && because == "this is home"))
        .count();
    assert_eq!(
        stayed_home, 0,
        "nobody a month in the territory stays for 'this is home'"
    );
    // The same people, here twenty-five years: it holds them, and says so.
    let (mut w, cid) = big_territory(20901);
    w.meta.tick += 30 * year;
    hard_times(&mut w, cid);
    regard_all(&mut w, cid, 0.0);
    let tick = w.meta.tick;
    for a in w.agents.iter_mut() {
        a.mood = 0.0;
        if a.community == Some(cid) {
            a.came = tick.saturating_sub(25 * year);
        }
    }
    hf_sim::systems::moving::consider(&mut w, cid);
    let evs = w.events.drain();
    let all: Vec<String> = evs
        .iter()
        .map(|e| hf_sim::view::narrate::line(&w, e))
        .collect();
    let stayed_home = all.iter().filter(|l| l.contains("this is home")).count();
    assert!(stayed_home >= 1, "those long here stay for it: {all:?}");
}

#[test]
fn food_given_openly_is_no_hardship() {
    // #213: a welcomed band's taking counted as a raid and split the village.
    let (mut w, cid) = big_territory(21301);
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    for open in [true, false] {
        let tick = w.meta.tick;
        w.events.push(
            tick,
            Some(home.offset(10, 0, 0)),
            hf_sim::events::Severity::Minor,
            hf_sim::events::EventKind::Raided {
                band: 7 + open as u32,
                what: "grain".into(),
                count: 4,
                open,
            },
        );
        w.last_events = w.events.drain();
        hf_sim::systems::moving::observe(&mut w);
    }
    let c = w.communities.iter().find(|c| c.id == cid).unwrap();
    assert_eq!(
        c.hardships.len(),
        1,
        "only the night's taking counts: {:?}",
        c.hardships
    );
}

#[test]
fn the_feed_gets_one_line_for_the_answers() {
    // #214: twenty Minor answers on one tick reached the screen as none.
    let (mut w, cid) = big_territory(21401);
    hard_times(&mut w, cid);
    regard_all(&mut w, cid, 0.6);
    hf_sim::systems::moving::consider(&mut w, cid);
    let evs = w.events.drain();
    let line = evs
        .iter()
        .find(|e| matches!(e.kind, hf_sim::events::EventKind::Answered { .. }))
        .expect("one line sums the answers");
    assert!(line.severity >= hf_sim::events::Severity::Notable);
    let text = hf_sim::view::narrate::line(&w, line);
    assert!(text.contains("went with"), "{text}");
    assert!(!text.contains('{'), "{text}");
}

#[test]
fn a_party_leaving_does_not_end_the_community_as_a_departure() {
    // #210: `left_for` was set when seven of forty-eight left, so the forty-one who later died
    // were recorded as having left the territory.
    let (mut w, cid) = big_territory(21001);
    hard_times(&mut w, cid);
    // Most think nothing of the proposer; the proposer and one friend go.
    regard_all(&mut w, cid, -0.5);
    for a in w.agents.iter_mut() {
        a.mood = 0.0;
    }
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.community == Some(cid))
        .map(|a| a.id)
        .collect();
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        a.relationships.entry(ids[0]).or_default().opinion =
            if a.id == ids[1] { 0.9 } else { -0.5 };
        a.relationships.entry(ids[1]).or_default().opinion =
            if a.id == ids[0] { 0.9 } else { -0.5 };
    }
    // No flat place in the territory to go to, and a settlement of the world known: they leave.
    w.overworld.sites[0].known_by.push(cid);
    for p in w.communities.iter_mut() {
        p.home = TilePos::new(4, 4, 2);
    }
    hf_sim::systems::moving::consider(&mut w, cid);
    let evs = w.events.drain();
    if evs
        .iter()
        .any(|e| matches!(e.kind, hf_sim::events::EventKind::LeftTheValley { .. }))
    {
        let c = w.communities.iter().find(|c| c.id == cid).unwrap();
        assert!(
            c.left_for.is_none(),
            "most stayed: the community did not leave"
        );
    }
}

#[test]
fn the_dead_are_laid_to_rest_by_someone_who_came_to_them() {
    // #220: the rite was given on the tick of the death by someone asleep across the territory.
    use hf_sim::events::EventKind;
    let mut w = meadow(22001, 4);
    w.meta.autoplan = false;
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.community.is_some())
        .map(|a| a.id)
        .collect();
    let far = TilePos::new(50, 50, 2);
    let dead = ids[0];
    let i = w.agents.iter().position(|a| a.id == dead).unwrap();
    w.agents[i].pos = far;
    for a in w.agents.iter_mut() {
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
    }
    let t0 = w.meta.tick;
    hf_sim::systems::life::die(&mut w, dead, "a fever".into());
    let first = w.events.drain();
    assert!(
        !first
            .iter()
            .any(|e| matches!(e.kind, EventKind::LaidToRest { .. })),
        "no rite on the tick of the death"
    );
    let mut laid = None;
    for _ in 0..TICKS_PER_DAY {
        w.step();
        if let Some(e) = w
            .last_events
            .iter()
            .find(|e| matches!(e.kind, EventKind::LaidToRest { agent, .. } if agent == dead))
        {
            laid = Some((e.tick, e.kind.clone()));
            break;
        }
    }
    let (t, kind) = laid.expect("laid to rest within the day");
    assert!(t > t0 + 60, "it took a walk: {} ticks", t - t0);
    let EventKind::LaidToRest { by, in_absence, .. } = kind else {
        unreachable!()
    };
    assert!(!in_absence);
    let b = w.agents.iter().find(|a| a.id == by).unwrap();
    assert!(
        b.pos.dist(far) <= 2,
        "{} stood by the body, at {:?}",
        b.name,
        b.pos
    );
}

#[test]
fn seeking_out_a_friend_is_said_once_a_day() {
    // #212: "sought out <friend>" was logged on every decision pass while walking there.
    use hf_sim::events::EventKind;
    let mut w = meadow(21201, 2);
    w.meta.autoplan = false;
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.community.is_some())
        .map(|a| a.id)
        .collect();
    for a in w.agents.iter_mut() {
        a.needs.hunger = 1.0;
        a.needs.rest = 1.0;
        for o in &ids {
            if *o != a.id {
                a.relationships.entry(*o).or_default().opinion = 0.9;
            }
        }
    }
    let i = w.agents.iter().position(|a| a.id == ids[1]).unwrap();
    w.agents[i].pos = TilePos::new(50, 50, 2);
    let mut sought = 0;
    for _ in 0..TICKS_PER_HOUR * 6 {
        w.step();
        sought += w
            .last_events
            .iter()
            .filter(|e| matches!(&e.kind, EventKind::Chose { agent, what, .. } if *agent == ids[0] && what.starts_with("sought out")))
            .count();
    }
    assert!(sought <= 1, "said {sought} times in six hours");
}

// The records and their words: #227, #228, #215, #226, #222, #223, #233, #211.

#[test]
fn a_name_the_territory_has_given_is_not_given_again() {
    // #227: two oak figures by one maker were both Ironmourner.
    use hf_sim::ids::ItemId;
    let first = hf_sim::legend::tool_name(1, ItemId(7), ItemKind::Figurine, &[]);
    let second = hf_sim::legend::tool_name(
        1,
        ItemId(7),
        ItemKind::Figurine,
        std::slice::from_ref(&first),
    );
    assert_ne!(first, second);
    assert!(!second.is_empty());
}

#[test]
fn a_hearth_tale_names_three_listeners_and_counts_the_rest() {
    // #228: a line of forty names ran to six rows.
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::EventId;
    let w = meadow(22801, 8);
    let ids: Vec<_> = w
        .agents
        .iter()
        .filter(|a| a.community.is_some())
        .map(|a| a.id)
        .collect();
    let e = Event {
        id: EventId(1),
        tick: w.meta.tick,
        at: None,
        severity: Severity::Notable,
        kind: EventKind::HearthTale {
            teller: ids[0],
            listeners: ids[1..].to_vec(),
            what: "how the territory was found".into(),
        },
    };
    let line = hf_sim::view::narrate::line(&w, &e);
    assert!(line.contains("and 4 others listened"), "{line}");
    assert!(line.matches(", ").count() <= 3, "{line}");
}

#[test]
fn items_are_named_in_words_not_variants() {
    // #215: "carried 8 grainsheaf", "went for grainsheaf".
    assert_eq!(
        hf_sim::systems::society::kind_name(ItemKind::GrainSheaf),
        "grain"
    );
    assert!(!hf_sim::systems::society::kind_name(ItemKind::GrainSheaf).contains("sheaf"));
    // #233: "took up Saewen's clothe".
    assert_eq!(
        hf_sim::legend::noun(ItemKind::Clothes, hf_sim::world::Material::WOOD),
        "clothes"
    );
}

#[test]
fn a_customs_narrative_is_told_once() {
    // #226: the record printed a custom's narrative in the line and again as its detail.
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::{CommunityId, EventId};
    let e = Event {
        id: EventId(1),
        tick: 0,
        at: None,
        severity: Severity::Notable,
        kind: EventKind::CustomFormed {
            community: CommunityId(0),
            custom: 0,
            label: "gather at the hearth at dusk".into(),
            origin: EventId(0),
            narrative: "Since the night ...".into(),
            proposer: None,
            agreed: 0,
        },
    };
    assert_eq!(hf_sim::view::narrate::detail(&e), None);
}

#[test]
fn a_site_page_tells_each_story_once_with_its_year_and_curses_are_rare() {
    // #222: every lament became a curse, and the same curse was printed four times.
    use hf_sim::chronicle::Chronicle;
    use hf_sim::realm::stories::StoryKind;
    use hf_sim::Session;
    let w = hf_sim::World::from_setup(&hf_sim::setup::WorldSetup::new(1));
    let mut s = Session::new(w, Chronicle::in_memory().unwrap());
    s.write_pending().unwrap();
    let (w, c) = (&s.world, &s.chronicle);
    let r = &w.realm;
    let curses = r
        .stories
        .iter()
        .filter(|st| st.kind == StoryKind::Curse)
        .count();
    let laments = r
        .stories
        .iter()
        .filter(|st| st.kind == StoryKind::Lament)
        .count();
    assert!(
        curses < laments,
        "{curses} curses against {laments} laments"
    );
    // A curse is for a loss worth one (#246: a curse for one person lost), and one lost is
    // told in the singular.
    assert!(r
        .stories
        .iter()
        .all(|st| st.kind != StoryKind::Curse || st.lost >= 5));
    if let Some(one) = r
        .stories
        .iter()
        .find(|st| st.kind == StoryKind::Lament && st.lost == 1)
    {
        let line = hf_sim::realm::stories::telling(r, one);
        assert!(line.contains("one of the"), "{line}");
        assert!(!line.contains("1 of the"), "{line}");
    }
    let mut pages_with_stories = 0;
    for id in 0..r.sites.len().min(40) as u32 {
        let text = hf_sim::view::legends::page(w, c, &format!("site:{id}"));
        let said: Vec<&str> = text.lines().filter(|l| l.contains(" say: ")).collect();
        if said.is_empty() {
            continue;
        }
        pages_with_stories += 1;
        let mut seen = std::collections::BTreeSet::new();
        for l in &said {
            assert!(seen.insert(*l), "site {id} repeats: {l}");
            assert!(
                l.contains("before the portal") || l.contains("after the portal"),
                "{l}"
            );
        }
    }
    assert!(pages_with_stories >= 3, "{pages_with_stories}");
}

#[test]
fn battle_deaths_are_one_cause() {
    // #223: the deaths tally had 704 "fell at <place>" keys.
    use hf_sim::realm::sites::RealmEventKind;
    let m = hf_sim::realm::generate(1, &hf_sim::realm::RealmParams::default());
    let (rl, events) = hf_sim::realm::sites::run(1, &m, 1000);
    let _ = rl;
    let fell: Vec<&String> = events
        .iter()
        .filter_map(|e| match &e.kind {
            RealmEventKind::Died { cause, .. } if cause.starts_with("fell") => Some(cause),
            _ => None,
        })
        .collect();
    assert!(
        fell.iter().all(|c| c.as_str() == "fell in battle"),
        "{:?}",
        fell.first()
    );
}

#[test]
fn a_dropped_order_gives_back_what_it_took_on_open_ground() {
    // #233: materials given back landed on the order's tile (rock, for a Mine order) at 0.5.
    use hf_sim::work::{DesignationKind, Requirement};
    use hf_sim::world::{Material, Tile};
    let mut w = meadow(23302, 2);
    let rock = TilePos::new(40, 40, 2);
    w.grid.set(rock, Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    let mut d = hf_sim::systems::settlement::make(&mut w, DesignationKind::Mine, rock, 5);
    d.requirements = vec![Requirement {
        kind: ItemKind::Plank,
        needed: 4,
        lots: Vec::new(),
        delivered: 3,
        material: Material::OAK,
        want: None,
        quality: 0.9,
    }];
    w.give_back(vec![d]);
    let it = w
        .items
        .iter()
        .find(|it| it.kind == ItemKind::Plank && it.count == 3)
        .expect("the planks came back");
    let ItemPlace::Ground(p) = it.place else {
        panic!("on the ground")
    };
    assert!(w.grid.walkable(p), "on open ground, not in the rock: {p:?}");
    assert!(p.dist(rock) <= 3);
    assert!(
        (it.quality - 0.9).abs() < 1e-3,
        "at the quality brought: {}",
        it.quality
    );
    assert_eq!(it.material, Material::OAK);
}

#[test]
fn the_pasts_deity_does_not_answer_the_same_stretch_every_five_years() {
    // #211: one hamlet's hard stretch was answered seven times running, "and it came to pass".
    let mut setup = hf_sim::setup::WorldSetup::new(1);
    setup.history_years = 300;
    let w = hf_sim::World::from_setup(&setup);
    let a = &w.history.answers;
    assert!(!a.is_empty(), "the deity answered something in 300 years");
    for x in a {
        let same_soon = a
            .iter()
            .filter(|y| {
                y.site == x.site
                    && y.trigger == x.trigger
                    && y.year < x.year
                    && x.year - y.year <= 20
            })
            .count();
        assert!(
            same_soon < 2,
            "site {} answered for {:?} {} times in twenty years",
            x.site,
            x.trigger,
            same_soon + 1
        );
    }
    // And the past's words: no "1 years".
    assert_eq!(hf_sim::deep::ago(1), "the year before the portal");
}

#[test]
fn an_echo_stands_for_one_of_the_territorys_own_who_died_alone() {
    // #229: no echo in 2,100 soak days; the lost are found alive within weeks, so "a lost
    // survivor who died" never happened. Now one who died with none of their own near is
    // echoed too.
    use hf_sim::events::EventKind;
    let mut w = World::opening_world(3);
    let s = hf_sim::thin::stone(&w).unwrap();
    w.ensure_nav();
    // Every lost survivor found at once, so only the territory's own dead can be echoed.
    for sl in w.survivor_pool.iter_mut() {
        if let hf_sim::opening::SurvivorState::Lost { agent, .. } = sl.state {
            sl.state = hf_sim::opening::SurvivorState::Lost { agent, found: true };
        }
    }
    // The stone awake and at full strength, left open.
    w.thin.woke = Some(w.meta.tick);
    w.thin.strength = 1.0;
    w.thin.chosen = Some((w.agents[0].id, false));
    // One of the community dies far from the rest.
    let who = w
        .agents
        .iter()
        .find(|a| a.community.is_some() && a.alive)
        .map(|a| a.id)
        .unwrap();
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    w.agents[i].pos = TilePos::new(s.x + 40, s.y, s.z);
    hf_sim::systems::life::die(&mut w, who, "froze".into());
    assert!(w.agents[i].died_alone, "none of their own were near");
    let mut seen = None;
    for _ in 0..20 * TICKS_PER_DAY {
        w.step();
        if let Some(e) = w
            .last_events
            .iter()
            .find(|e| matches!(e.kind, EventKind::EchoSeen { .. }))
        {
            seen = Some(e.kind.clone());
            break;
        }
    }
    let EventKind::EchoSeen {
        of, cause, known, ..
    } = seen.expect("an echo within twenty days")
    else {
        unreachable!()
    };
    assert_eq!(of, w.agents[i].name);
    assert_eq!(cause, "froze");
    assert!(!known);
    assert!(w.thin.echoed.contains(&who));
}

#[test]
fn the_director_looks_at_a_fire_nobody_stands_in() {
    // #219: an event cell with nobody in it scored a quarter, so a strike in the open was
    // not worth a look until someone stood in it.
    use hf_sim::events::{Event, EventKind, Severity};
    use hf_sim::ids::EventId;
    use hf_sim::view::director::Director;
    let tick = 1000;
    let fire = TilePos::new(80, 28, 3);
    let store = TilePos::new(20, 20, 3);
    let mut d = Director::default();
    d.observe(
        tick,
        &[
            Event {
                id: EventId(1),
                tick,
                at: Some(fire),
                severity: Severity::Major,
                kind: EventKind::FireStarted {
                    at: fire,
                    cause: "lightning".into(),
                },
            },
            Event {
                id: EventId(2),
                tick,
                at: Some(store),
                severity: Severity::Notable,
                kind: EventKind::Crafted {
                    agent: hf_sim::ids::AgentId(1),
                    kind: ItemKind::Plank,
                    tier: 1,
                },
            },
        ],
    );
    // Two busy people at the store, nobody at the fire.
    let people = [(store, true), (store.offset(1, 0, 0), true)];
    let s = d.suggest(tick + 1, store, &people);
    assert_eq!(s.at, fire, "{}: {}", s.reason, s.score);
}

// #1202: order accounting is in units, but the returned materials also have identities.
#[test]
fn mixed_workbench_deliveries_survive_cancellation_and_reload() {
    use hf_sim::mind::Activity;
    use hf_sim::structures::StructureKind;
    use hf_sim::systems::{settlement, work};
    use hf_sim::work::{split_off, DesignationKind, Plan, Step};
    use hf_sim::world::Material;
    let oak = (Material::OAK, 2, 0.8);
    let pine = (Material::PINE, 1, 0.2);
    for (first, second, complete) in [
        (oak, pine, false),
        (pine, oak, false),
        (oak, (Material::OAK, 1, 0.8), false),
        (oak, pine, true),
    ] {
        let mut w = meadow(1202, 1);
        let at = TilePos::new(42, 42, 2);
        w.agents[0].pos = at;
        let kind = DesignationKind::BuildStructure(StructureKind::Workbench, Material::WOOD);
        let order = settlement::make(&mut w, kind, at, 5);
        let site = order.id;
        assert_eq!(order.requirements[0].needed, 4);
        w.designations.push(order);
        let run = |w: &mut World, steps: Vec<Step>| {
            w.agents[0].activity = Activity::Working {
                plan: Plan {
                    designation: site,
                    steps,
                    cursor: 0,
                    label: "bench".into(),
                },
            };
            for _ in 0..(2 * TICKS_PER_DAY) {
                w.meta.tick += 1;
                if work::run(w, 0) {
                    return;
                }
            }
            panic!("order did not finish its plan {:?}", w.agents[0].activity);
        };
        let deliver = |w: &mut World, (material, count, quality)| {
            let item = w.create_item_of(
                ItemKind::Log,
                material,
                count,
                ItemPlace::Ground(at),
                quality,
                "test",
            );
            run(
                w,
                vec![
                    Step::PickUp { item, count },
                    Step::DropAt {
                        to: at,
                        kind: ItemKind::Log,
                        for_site: Some(site),
                    },
                ],
            );
        };
        for lot in [first, second] {
            deliver(&mut w, lot);
            let dir = tempfile::tempdir().unwrap();
            let slot = dir.path().join("bench.hfsave");
            let mut chronicle = hf_sim::chronicle::Chronicle::working().unwrap();
            hf_sim::save::write(&w, &mut chronicle, &slot).unwrap();
            w = hf_sim::save::read(&slot).unwrap().0;
        }
        let r = &w
            .designations
            .iter()
            .find(|d| d.id == site)
            .unwrap()
            .requirements[0];
        assert_eq!((r.material, r.delivered), (first.0, 3));
        assert_eq!(w.ledger.by_cause["-delivered"], 3);
        if complete {
            deliver(&mut w, pine);
            run(
                &mut w,
                vec![Step::Work {
                    designation: site,
                    station: None,
                }],
            );
            assert!(w
                .structures
                .iter()
                .any(|s| s.pos == at && s.kind == StructureKind::Workbench));
        }
        for _ in 0..2 {
            let dropped = split_off(&mut w.designations, |d| d.id != site);
            w.give_back(dropped);
        }
        let expected = if complete { 0 } else { 3 };
        assert_eq!(
            w.ledger.by_cause.get("+returned").copied().unwrap_or(0),
            expected
        );
        for (material, _, quality) in [oak, pine] {
            let expected: u32 = [first, second]
                .iter()
                .filter(|l| !complete && l.0 == material)
                .map(|l| l.1)
                .sum();
            let mut count = 0;
            let mut correct_quality = true;
            for it in w.items.iter().filter(|it| {
                it.kind == ItemKind::Log
                    && it.material == material
                    && it.place == ItemPlace::Ground(at)
            }) {
                count += it.count;
                correct_quality &= (it.quality - quality).abs() < 0.001;
            }
            assert_eq!(count, expected, "{material:?}");
            assert!(correct_quality);
        }
    }
}

// ---------------------------------------------------------------------------
// OST-1547: wrong bench delivery.
//
// A DropAt step must deliver the lot the plan picked up (including a split lot),
// keep unrelated cargo in hand, and do nothing at all when the site accepts none
// of it. Plans saved with only a DropAt left (no recorded pickup) still work when
// the carried load is unambiguous, and never guess between same-kind stacks.
// ---------------------------------------------------------------------------

const OAK: hf_sim::world::Material = hf_sim::world::Material::OAK;
const PINE: hf_sim::world::Material = hf_sim::world::Material::PINE;
fn bench_order(w: &mut World, at: TilePos) -> hf_sim::work::DesignationId {
    use hf_sim::structures::StructureKind;
    use hf_sim::systems::settlement;
    use hf_sim::work::DesignationKind;
    let kind =
        DesignationKind::BuildStructure(StructureKind::Workbench, hf_sim::world::Material::WOOD);
    let order = settlement::make(w, kind, at, 5);
    let id = order.id;
    assert_eq!(order.requirements[0].kind, ItemKind::Log);
    assert_eq!(order.requirements[0].needed, 4);
    w.designations.push(order);
    id
}

fn haul_order(w: &mut World, at: TilePos) -> hf_sim::work::DesignationId {
    use hf_sim::systems::settlement;
    use hf_sim::work::DesignationKind;
    let order = settlement::make(w, DesignationKind::Haul, at, 5);
    let id = order.id;
    w.designations.push(order);
    id
}
fn start_plan(w: &mut World, steps: Vec<hf_sim::work::Step>, site: hf_sim::work::DesignationId) {
    use hf_sim::mind::Activity;
    use hf_sim::work::Plan;
    w.agents[0].activity = Activity::Working {
        plan: Plan {
            designation: site,
            steps,
            cursor: 0,
            label: "test delivery".into(),
        },
    };
}

/// One tick of `work::run`; true when the activity ended.
fn step_plan(w: &mut World) -> bool {
    w.meta.tick += 1;
    hf_sim::systems::work::run(w, 0)
}

fn finish_plan(w: &mut World) {
    for _ in 0..(2 * TICKS_PER_DAY) {
        if step_plan(w) {
            return;
        }
    }
    panic!("plan did not finish: {:?}", w.agents[0].activity);
}

fn run_plan(w: &mut World, steps: Vec<hf_sim::work::Step>, site: hf_sim::work::DesignationId) {
    start_plan(w, steps, site);
    finish_plan(w);
}

fn hauled_events(w: &World) -> Vec<(hf_sim::ids::AgentId, hf_sim::ids::ItemId, TilePos)> {
    w.events
        .pending
        .iter()
        .filter_map(|e| match &e.kind {
            hf_sim::events::EventKind::Hauled { agent, item, to } => Some((*agent, *item, *to)),
            _ => None,
        })
        .collect()
}

fn req(w: &World, site: hf_sim::work::DesignationId) -> &hf_sim::work::Requirement {
    &w.designations
        .iter()
        .find(|d| d.id == site)
        .unwrap()
        .requirements[0]
}

fn carried_of(w: &World, who: hf_sim::ids::AgentId, material: hf_sim::world::Material) -> u32 {
    w.items
        .iter()
        .filter(|it| {
            it.place == ItemPlace::Carried(who)
                && it.kind == ItemKind::Log
                && it.material == material
        })
        .map(|it| it.count)
        .sum()
}

#[test]
fn bench_delivery_takes_the_picked_lot_and_leaves_unrelated_cargo() {
    use hf_sim::mind::Activity;
    use hf_sim::work::Step;

    let at = TilePos::new(42, 42, 2);
    // Whole stack and split lot; both inventory orders; with and without a save/reload
    // between pickup and delivery.
    for split in [false, true] {
        for oak_first in [false, true] {
            for reload in [false, true] {
                let label = format!("split={split} oak_first={oak_first} reload={reload}");
                let mut w = meadow(1547, 1);
                w.meta.lives = Some(Default::default());
                let who = w.agents[0].id;
                w.agents[0].pos = at;
                let site = bench_order(&mut w, at);

                let make_oak = |w: &mut World| {
                    w.create_item_of(
                        ItemKind::Log,
                        OAK,
                        if split { 2 } else { 1 },
                        ItemPlace::Ground(at),
                        0.8,
                        "test",
                    )
                };
                let oak = if oak_first {
                    let oak = make_oak(&mut w);
                    w.create_item_of(ItemKind::Log, PINE, 1, ItemPlace::Carried(who), 0.2, "test");
                    oak
                } else {
                    let pine = w.create_item_of(
                        ItemKind::Log,
                        PINE,
                        1,
                        ItemPlace::Carried(who),
                        0.2,
                        "test",
                    );
                    let oak = make_oak(&mut w);
                    assert!(pine.0 < oak.0);
                    oak
                };
                let pine = w
                    .items
                    .iter()
                    .find(|it| it.material == PINE && it.place == ItemPlace::Carried(who))
                    .unwrap()
                    .id;
                w.events.pending.clear();

                start_plan(
                    &mut w,
                    vec![
                        Step::PickUp {
                            item: oak,
                            count: 1,
                        },
                        Step::DropAt {
                            to: at,
                            kind: ItemKind::Log,
                            for_site: Some(site),
                        },
                    ],
                    site,
                );
                assert!(!step_plan(&mut w), "{label}: pickup ends its own step");
                let picked = w
                    .items
                    .iter()
                    .find(|it| {
                        it.place == ItemPlace::Carried(who)
                            && it.kind == ItemKind::Log
                            && it.material == OAK
                    })
                    .unwrap_or_else(|| panic!("{label}: no oak in hand after pickup"))
                    .id;
                if split {
                    assert_ne!(picked, oak, "{label}: a split lot is a new stack");
                } else {
                    assert_eq!(picked, oak, "{label}: a whole stack keeps its id");
                }
                if reload {
                    let dir = tempfile::tempdir().unwrap();
                    let slot = dir.path().join("bench.hfsave");
                    let mut chronicle = hf_sim::chronicle::Chronicle::working().unwrap();
                    hf_sim::save::write(&w, &mut chronicle, &slot).unwrap();
                    w = hf_sim::save::read(&slot).unwrap().0;
                }
                finish_plan(&mut w);

                let r = req(&w, site);
                assert_eq!(r.delivered, 1, "{label}");
                assert_eq!(r.material, OAK, "{label}: the picked oak reaches the bench");
                assert_eq!(r.lots.len(), 0, "{label}: one material, no mixed lots");
                let p = w
                    .items
                    .iter()
                    .find(|it| it.id == pine)
                    .unwrap_or_else(|| panic!("{label}: unrelated pine vanished"));
                assert_eq!(
                    p.place,
                    ItemPlace::Carried(who),
                    "{label}: pine stays in hand"
                );
                assert_eq!(p.count, 1, "{label}");
                assert_eq!(p.material, PINE, "{label}");
                assert_eq!(carried_of(&w, who, OAK), 0, "{label}: oak delivered");
                let oak_ground: u32 = w
                    .items
                    .iter()
                    .filter(|it| {
                        it.place == ItemPlace::Ground(at)
                            && it.kind == ItemKind::Log
                            && it.material == OAK
                    })
                    .map(|it| it.count)
                    .sum();
                assert_eq!(oak_ground, if split { 1 } else { 0 }, "{label}: remainder");
                let hauled = hauled_events(&w);
                assert_eq!(hauled.len(), 1, "{label}: one haul record");
                assert_eq!(hauled[0].0, who, "{label}");
                assert_eq!(hauled[0].1, picked, "{label}: record names the picked lot");
                assert_eq!(hauled[0].2, at, "{label}");
                assert_eq!(
                    w.ledger.by_cause.get("-delivered").copied().unwrap_or(0),
                    1,
                    "{label}"
                );
                assert!(
                    w.meta.lives.as_ref().unwrap().careers.contains_key(&who),
                    "{label}: a real delivery earns porter credit"
                );
                assert!(matches!(w.agents[0].activity, Activity::Idle));
            }
        }
    }
}

#[test]
fn zero_accepted_bench_delivery_records_nothing_and_the_lot_can_be_reused() {
    use hf_sim::mind::Activity;
    use hf_sim::work::Step;

    let at = TilePos::new(42, 42, 2);
    let store = at.offset(1, 0, 0);
    // Wrong material for the site, or a site whose requirement is already full.
    for (case, full) in [("want_oak_pick_pine", false), ("full_site", true)] {
        for later in ["reuse", "put_down"] {
            let label = format!("{case}/{later}");
            let mut w = meadow(1547, 1);
            w.meta.lives = Some(Default::default());
            let who = w.agents[0].id;
            w.agents[0].pos = at;
            let site = bench_order(&mut w, at);
            {
                let r = &mut w
                    .designations
                    .iter_mut()
                    .find(|d| d.id == site)
                    .unwrap()
                    .requirements[0];
                if full {
                    r.delivered = r.needed;
                    r.material = OAK;
                    r.quality = 0.5;
                } else {
                    r.want = Some(OAK);
                }
            }
            let material = if full { OAK } else { PINE };
            let lot = w.create_item_of(
                ItemKind::Log,
                material,
                1,
                ItemPlace::Ground(at),
                0.3,
                "test",
            );
            w.events.pending.clear();

            run_plan(
                &mut w,
                vec![
                    Step::PickUp {
                        item: lot,
                        count: 1,
                    },
                    Step::DropAt {
                        to: at,
                        kind: ItemKind::Log,
                        for_site: Some(site),
                    },
                ],
                site,
            );

            let r = req(&w, site);
            if full {
                assert_eq!(r.delivered, r.needed, "{label}: no progress past full");
            } else {
                assert_eq!(r.delivered, 0, "{label}: no progress");
                assert_eq!(
                    r.material,
                    hf_sim::world::Material::AIR,
                    "{label}: no material claimed"
                );
            }
            assert!(r.lots.is_empty(), "{label}: no delivery lots");
            assert!(
                hauled_events(&w).is_empty(),
                "{label}: no haul-success record"
            );
            assert_eq!(
                w.ledger.by_cause.get("-delivered").copied().unwrap_or(0),
                0,
                "{label}: nothing consumed"
            );
            assert!(
                !w.meta.lives.as_ref().unwrap().careers.contains_key(&who),
                "{label}: no porter career credit"
            );
            assert!(matches!(w.agents[0].activity, Activity::Idle), "{label}");
            let rejected = w
                .items
                .iter()
                .find(|it| it.id == lot)
                .unwrap_or_else(|| panic!("{label}: rejected lot vanished"));
            assert_eq!(
                (rejected.count, rejected.material),
                (1, material),
                "{label}"
            );

            // One later valid action reuses the rejected lot (another site) or puts it down.
            match later {
                "reuse" => {
                    let other = bench_order(&mut w, at);
                    w.designations
                        .iter_mut()
                        .find(|d| d.id == other)
                        .unwrap()
                        .requirements[0]
                        .want = Some(material);
                    w.events.pending.clear();
                    run_plan(
                        &mut w,
                        vec![
                            Step::PickUp {
                                item: lot,
                                count: 1,
                            },
                            Step::DropAt {
                                to: at,
                                kind: ItemKind::Log,
                                for_site: Some(other),
                            },
                        ],
                        other,
                    );
                    let r2 = req(&w, other);
                    assert_eq!((r2.delivered, r2.material), (1, material), "{label}");
                    assert_eq!(hauled_events(&w).len(), 1, "{label}");
                    assert!(w.items.iter().all(|it| it.id != lot), "{label}: used up");
                }
                _ => {
                    run_plan(
                        &mut w,
                        vec![
                            Step::PickUp {
                                item: lot,
                                count: 1,
                            },
                            Step::DropAt {
                                to: store,
                                kind: ItemKind::Log,
                                for_site: None,
                            },
                        ],
                        site,
                    );
                    let put = w
                        .items
                        .iter()
                        .find(|it| it.id == lot)
                        .unwrap_or_else(|| panic!("{label}: put-down lot vanished"));
                    assert_eq!(put.place, ItemPlace::Ground(store), "{label}");
                    assert_eq!((put.count, put.material), (1, material), "{label}");
                    assert_eq!(hauled_events(&w).len(), 1, "{label}");
                }
            }
        }
    }
}

/// OST-1547: a bench that accepts none of the load finishes the failure normally
/// (no haul record, no progress, no credit) yet leaves unrelated cargo in the
/// worker's hands and the rejected lot recoverable on the ground. This is the
/// focused regression: unrelated cargo must still be carried after rejection.
#[test]
fn zero_accepted_bench_delivery_keeps_unrelated_cargo_in_hand() {
    use hf_sim::mind::Activity;
    use hf_sim::work::Step;

    let at = TilePos::new(42, 42, 2);
    let mut w = meadow(1547, 1);
    w.meta.lives = Some(Default::default());
    let who = w.agents[0].id;
    w.agents[0].pos = at;
    let site = bench_order(&mut w, at);
    // The bench wants oak; the plan picks up pine, which it will refuse.
    w.designations
        .iter_mut()
        .find(|d| d.id == site)
        .unwrap()
        .requirements[0]
        .want = Some(OAK);
    let rejected = w.create_item_of(ItemKind::Log, PINE, 1, ItemPlace::Ground(at), 0.3, "test");
    // Unrelated cargo already in hand: a stone block, nothing to do with the order.
    let unrelated = w.create_item_of(
        ItemKind::StoneBlock,
        hf_sim::world::Material::GRANITE,
        1,
        ItemPlace::Carried(who),
        0.5,
        "test",
    );
    w.events.pending.clear();

    run_plan(
        &mut w,
        vec![
            Step::PickUp {
                item: rejected,
                count: 1,
            },
            Step::DropAt {
                to: at,
                kind: ItemKind::Log,
                for_site: Some(site),
            },
        ],
        site,
    );

    // The bench took none of the rejected lot.
    let r = req(&w, site);
    assert_eq!(r.delivered, 0, "no delivery progress");
    assert!(r.lots.is_empty(), "no delivery lots");
    assert!(hauled_events(&w).is_empty(), "no haul-success record");
    assert_eq!(
        w.ledger.by_cause.get("-delivered").copied().unwrap_or(0),
        0,
        "nothing consumed"
    );
    assert!(
        !w.meta.lives.as_ref().unwrap().careers.contains_key(&who),
        "no porter career credit"
    );
    assert!(
        matches!(w.agents[0].activity, Activity::Idle),
        "the plan finished as a failure"
    );

    // Unrelated cargo stays in the worker's hands (this is the focused regression).
    let stone = w
        .items
        .iter()
        .find(|it| it.id == unrelated)
        .unwrap_or_else(|| panic!("unrelated cargo vanished"));
    assert_eq!(
        stone.place,
        ItemPlace::Carried(who),
        "unrelated cargo stays carried after rejection"
    );
    assert_eq!(stone.kind, ItemKind::StoneBlock);

    // The rejected lot is recoverable on the ground, not consumed.
    let lot = w
        .items
        .iter()
        .find(|it| it.id == rejected)
        .unwrap_or_else(|| panic!("rejected lot vanished"));
    assert_eq!(
        lot.place,
        ItemPlace::Ground(at),
        "rejected lot is recoverable on the ground"
    );
    assert_eq!((lot.count, lot.material), (1, PINE), "rejected lot intact");
}

#[test]
fn plans_without_a_pickup_step_keep_unambiguous_legacy_loads_and_never_guess() {
    use hf_sim::mind::Activity;
    use hf_sim::work::Step;

    let at = TilePos::new(42, 42, 2);
    let store = at.offset(1, 0, 0);

    // Legacy site plan with one carried stack of the kind: still delivers.
    {
        let mut w = meadow(1547, 1);
        w.meta.lives = Some(Default::default());
        let who = w.agents[0].id;
        w.agents[0].pos = at;
        let site = bench_order(&mut w, at);
        let oak = w.create_item_of(ItemKind::Log, OAK, 1, ItemPlace::Carried(who), 0.8, "test");
        w.events.pending.clear();
        run_plan(
            &mut w,
            vec![Step::DropAt {
                to: at,
                kind: ItemKind::Log,
                for_site: Some(site),
            }],
            site,
        );
        let r = req(&w, site);
        assert_eq!(
            (r.delivered, r.material),
            (1, OAK),
            "legacy single load delivers"
        );
        let hauled = hauled_events(&w);
        assert_eq!(hauled.len(), 1);
        assert_eq!(hauled[0].1, oak);
        assert!(w.meta.lives.as_ref().unwrap().careers.contains_key(&who));
        assert!(matches!(w.agents[0].activity, Activity::Idle));
    }

    // Legacy site plan, two same-kind stacks, site wants oak: deliver oak, never the
    // pine that comes first in the inventory. Unrelated pine stays in hand.
    {
        let mut w = meadow(1547, 1);
        w.meta.lives = Some(Default::default());
        let who = w.agents[0].id;
        w.agents[0].pos = at;
        let site = bench_order(&mut w, at);
        w.designations
            .iter_mut()
            .find(|d| d.id == site)
            .unwrap()
            .requirements[0]
            .want = Some(OAK);
        let pine = w.create_item_of(ItemKind::Log, PINE, 1, ItemPlace::Carried(who), 0.2, "test");
        let oak = w.create_item_of(ItemKind::Log, OAK, 1, ItemPlace::Carried(who), 0.8, "test");
        w.events.pending.clear();
        run_plan(
            &mut w,
            vec![Step::DropAt {
                to: at,
                kind: ItemKind::Log,
                for_site: Some(site),
            }],
            site,
        );
        let r = req(&w, site);
        assert_eq!(
            (r.delivered, r.material),
            (1, OAK),
            "the only acceptable load"
        );
        let p = w.items.iter().find(|it| it.id == pine).expect("pine kept");
        assert_eq!(
            p.place,
            ItemPlace::Carried(who),
            "unrelated pine stays in hand"
        );
        let hauled = hauled_events(&w);
        assert_eq!(hauled.len(), 1);
        assert_eq!(hauled[0].1, oak);
    }

    // Legacy site plan, two acceptable same-kind stacks: ambiguous. Do not guess.
    {
        let mut w = meadow(1547, 1);
        w.meta.lives = Some(Default::default());
        let who = w.agents[0].id;
        w.agents[0].pos = at;
        let site = bench_order(&mut w, at);
        let pine = w.create_item_of(ItemKind::Log, PINE, 1, ItemPlace::Carried(who), 0.2, "test");
        let oak = w.create_item_of(ItemKind::Log, OAK, 1, ItemPlace::Carried(who), 0.8, "test");
        w.events.pending.clear();
        run_plan(
            &mut w,
            vec![Step::DropAt {
                to: at,
                kind: ItemKind::Log,
                for_site: Some(site),
            }],
            site,
        );
        let r = req(&w, site);
        assert_eq!(r.delivered, 0, "ambiguous legacy plan delivers nothing");
        assert!(hauled_events(&w).is_empty(), "and records no haul");
        assert!(!w.meta.lives.as_ref().unwrap().careers.contains_key(&who));
        // Both stacks survive (put down by the aborted plan).
        for id in [pine, oak] {
            assert!(w.items.iter().any(|it| it.id == id), "cargo kept: {id:?}");
        }
        assert!(matches!(w.agents[0].activity, Activity::Idle));
    }

    // Legacy stockpile plan with one carried stack: still puts it down and credits.
    {
        let mut w = meadow(1547, 1);
        w.meta.lives = Some(Default::default());
        let who = w.agents[0].id;
        w.agents[0].pos = at;
        let oak = w.create_item_of(ItemKind::Log, OAK, 1, ItemPlace::Carried(who), 0.8, "test");
        let haul = haul_order(&mut w, at);
        w.events.pending.clear();
        run_plan(
            &mut w,
            vec![Step::DropAt {
                to: store,
                kind: ItemKind::Log,
                for_site: None,
            }],
            haul,
        );
        let it = w
            .items
            .iter()
            .find(|it| it.id == oak)
            .expect("oak put down");
        assert_eq!(
            it.place,
            ItemPlace::Ground(store),
            "legacy stockpile put-down"
        );
        assert_eq!(it.count, 1);
        assert_eq!(hauled_events(&w).len(), 1);
        assert!(w.meta.lives.as_ref().unwrap().careers.contains_key(&who));
    }

    // Legacy stockpile plan, two same-kind stacks: ambiguous. Do not guess which to drop.
    {
        let mut w = meadow(1547, 1);
        w.meta.lives = Some(Default::default());
        let who = w.agents[0].id;
        w.agents[0].pos = at;
        let pine = w.create_item_of(ItemKind::Log, PINE, 1, ItemPlace::Carried(who), 0.2, "test");
        let oak = w.create_item_of(ItemKind::Log, OAK, 1, ItemPlace::Carried(who), 0.8, "test");
        let haul = haul_order(&mut w, at);
        w.events.pending.clear();
        run_plan(
            &mut w,
            vec![Step::DropAt {
                to: store,
                kind: ItemKind::Log,
                for_site: None,
            }],
            haul,
        );
        assert!(
            hauled_events(&w).is_empty(),
            "no haul record for a guessed drop"
        );
        assert!(!w.meta.lives.as_ref().unwrap().careers.contains_key(&who));
        for id in [pine, oak] {
            let it = w.items.iter().find(|it| it.id == id).expect("cargo kept");
            assert_ne!(
                it.place,
                ItemPlace::Ground(store),
                "nothing guessed into the store"
            );
        }
    }
}

#[test]
fn lost_picked_load_does_not_deliver_unrelated_cargo() {
    use hf_sim::mind::Activity;
    use hf_sim::work::Step;

    let at = TilePos::new(42, 42, 2);
    let mut w = meadow(1547, 1);
    w.meta.lives = Some(Default::default());
    let who = w.agents[0].id;
    w.agents[0].pos = at;
    let site = bench_order(&mut w, at);
    let pine = w.create_item_of(ItemKind::Log, PINE, 1, ItemPlace::Carried(who), 0.2, "test");
    let oak = w.create_item_of(ItemKind::Log, OAK, 1, ItemPlace::Ground(at), 0.8, "test");
    w.events.pending.clear();
    start_plan(
        &mut w,
        vec![
            Step::PickUp {
                item: oak,
                count: 1,
            },
            Step::DropAt {
                to: at,
                kind: ItemKind::Log,
                for_site: Some(site),
            },
        ],
        site,
    );
    assert!(!step_plan(&mut w));
    // The picked oak is lost (moved out of hand) before the drop.
    let ix = w.items.iter().position(|it| it.id == oak).unwrap();
    w.items[ix].place = ItemPlace::Ground(at);
    finish_plan(&mut w);
    let r = req(&w, site);
    assert_eq!(r.delivered, 0, "lost load delivers nothing");
    assert!(hauled_events(&w).is_empty(), "no haul-success record");
    assert!(!w.meta.lives.as_ref().unwrap().careers.contains_key(&who));
    assert!(w.items.iter().any(|it| it.id == pine), "pine kept");
    assert_eq!(
        carried_of(&w, who, PINE),
        0,
        "aborted plan sets cargo down, not delivered"
    );
    assert!(matches!(w.agents[0].activity, Activity::Idle));
}
