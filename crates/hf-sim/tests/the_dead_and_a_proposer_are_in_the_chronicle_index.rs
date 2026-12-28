//! A person's history and biography are read from the chronicle's per-person index
//! (`entity_ref`), written from `Event::participants()`. Six places named a person in their
//! fields and left them out of the list (#2016): the dead in a telling of their death
//! (`BrokeTheNews`, `AccountTold`), the one who proposed a custom (`CustomFormed`), whoever
//! burrowed in (`BurrowedIn`), the family a feud is taken up against (`FeudInherited`) and the
//! judge who ended one (`FeudEnded`), so that person's page could never show the record. These
//! pin that they are indexed, and that nobody else is, and that no feeling is moved by it.

use hf_sim::agents::Species;
use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind, Severity};
use hf_sim::ids::{AgentId, CommunityId, EventId};
use hf_sim::view::biography::biography;
use hf_sim::World;

/// A world and three living people: a teller, a listener or kinsperson, and a third who is in
/// none of the events.
fn three() -> (World, AgentId, AgentId, AgentId) {
    let w = World::opening_world(7);
    let p: Vec<AgentId> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.species == Species::Person)
        .map(|a| a.id)
        .take(3)
        .collect();
    assert_eq!(p.len(), 3);
    (w, p[0], p[1], p[2])
}

fn ev(id: u32, kind: EventKind) -> Event {
    Event {
        id: EventId(id),
        tick: 1_000 + id as u64,
        at: None,
        severity: Severity::Notable,
        kind,
    }
}

fn news(teller: AgentId, kin: AgentId, dead: AgentId) -> EventKind {
    EventKind::BrokeTheNews {
        teller,
        kin,
        dead,
        taken: false,
    }
}

fn told(teller: AgentId, listener: AgentId, dead: AgentId) -> EventKind {
    EventKind::AccountTold {
        teller,
        listener,
        dead,
        version: "he fell from the ledge".into(),
        changed: false,
    }
}

fn formed(proposer: Option<AgentId>) -> EventKind {
    EventKind::CustomFormed {
        community: CommunityId(1),
        custom: 7,
        label: "a song at the first frost".into(),
        origin: EventId(0),
        narrative: "they began to sing at the first frost".into(),
        proposer,
        agreed: 3,
    }
}

/// Who the chronicle indexes the recorded event under.
fn indexed(c: &Chronicle, e: &Event) -> Vec<AgentId> {
    let hid = c.history_id(e.id).unwrap().expect("the event was recorded");
    let mut st = c
        .conn
        .prepare(
            "SELECT entity_id FROM entity_ref WHERE history_id = ?1 AND entity_kind = 'agent' \
             ORDER BY entity_id",
        )
        .unwrap();
    st.query_map([hid], |r| Ok(AgentId(r.get::<_, i64>(0)? as u32)))
        .unwrap()
        .map(|r| r.unwrap())
        .collect()
}

fn sorted(mut v: Vec<AgentId>) -> Vec<AgentId> {
    v.sort();
    v.dedup();
    v
}

// ---------------------------------------------------------------------------------------------
// The list of participants.

#[test]
fn the_dead_is_a_participant_in_the_news_of_their_death() {
    let (_, teller, kin, dead) = three();
    let e = ev(1, news(teller, kin, dead));
    assert_eq!(e.participants(), vec![teller, kin, dead]);
}

#[test]
fn the_dead_is_a_participant_in_a_telling_of_how_they_died() {
    let (_, teller, listener, dead) = three();
    let e = ev(2, told(teller, listener, dead));
    assert_eq!(e.participants(), vec![teller, listener, dead]);
}

#[test]
fn the_one_who_proposed_a_custom_is_a_participant_in_its_forming() {
    let (_, proposer, _, _) = three();
    let e = ev(3, formed(Some(proposer)));
    assert_eq!(e.participants(), vec![proposer]);
}

#[test]
fn a_custom_formed_without_a_proposer_names_nobody() {
    let e = ev(4, formed(None));
    assert!(e.participants().is_empty());
}

#[test]
fn the_teller_still_comes_first_where_the_bridge_reads_the_first_participant() {
    let (_, teller, other, dead) = three();
    assert_eq!(ev(5, news(teller, other, dead)).participants()[0], teller);
    assert_eq!(ev(6, told(teller, other, dead)).participants()[0], teller);
}

// ---------------------------------------------------------------------------------------------
// The chronicle's index and the pages read from it.

#[test]
fn the_index_holds_the_dead_under_the_news_and_under_the_telling() {
    let (_, teller, kin, dead) = three();
    let (a, b) = (
        ev(10, news(teller, kin, dead)),
        ev(11, told(teller, kin, dead)),
    );
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&[a.clone(), b.clone()]).unwrap();
    assert_eq!(indexed(&c, &a), sorted(vec![teller, kin, dead]));
    assert_eq!(indexed(&c, &b), sorted(vec![teller, kin, dead]));
}

#[test]
fn the_index_holds_the_proposer_under_the_forming_of_a_custom() {
    let (_, proposer, _, _) = three();
    let e = ev(12, formed(Some(proposer)));
    let mut c = Chronicle::in_memory().unwrap();
    c.record(std::slice::from_ref(&e)).unwrap();
    assert_eq!(indexed(&c, &e), vec![proposer]);
}

#[test]
fn a_custom_without_a_proposer_is_indexed_under_nobody() {
    let e = ev(13, formed(None));
    let mut c = Chronicle::in_memory().unwrap();
    c.record(std::slice::from_ref(&e)).unwrap();
    assert!(indexed(&c, &e).is_empty());
}

#[test]
fn someone_who_is_in_none_of_them_is_in_no_row() {
    let (_, teller, kin, outsider) = three();
    let dead = AgentId(900_001);
    let events = [
        ev(20, news(teller, kin, dead)),
        ev(21, told(teller, kin, dead)),
        ev(22, formed(Some(teller))),
    ];
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&events).unwrap();
    for e in &events {
        assert!(!indexed(&c, e).contains(&outsider), "{:?}", e.kind);
    }
}

#[test]
fn the_dead_page_shows_the_telling_of_their_death_and_the_proposers_shows_the_custom() {
    let (w, teller, kin, dead) = three();
    let (n, f) = (ev(30, news(teller, kin, dead)), ev(31, formed(Some(kin))));
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&[n.clone(), f.clone()]).unwrap();
    let (nid, fid) = (
        c.history_id(n.id).unwrap().unwrap(),
        c.history_id(f.id).unwrap().unwrap(),
    );
    let dead_page: Vec<i64> = biography(&w, &c, dead)
        .unwrap()
        .iter()
        .map(|l| l.history_id)
        .collect();
    assert!(
        dead_page.contains(&nid),
        "the news of their death is on their page"
    );
    let proposer_page: Vec<i64> = biography(&w, &c, kin)
        .unwrap()
        .iter()
        .map(|l| l.history_id)
        .collect();
    assert!(
        proposer_page.contains(&fid),
        "the custom they proposed is on their page"
    );
    assert!(proposer_page.contains(&nid), "and the news they were told");
}

// ---------------------------------------------------------------------------------------------
// The three further places: a burrowing, a feud taken up, a feud ended.

fn burrowed(agent: AgentId) -> EventKind {
    EventKind::BurrowedIn {
        agent,
        at: hf_sim::ids::TilePos::new(10, 10, 2),
    }
}

fn inherited(agent: AgentId, from: AgentId, against: AgentId) -> EventKind {
    EventKind::FeudInherited {
        agent,
        from,
        against,
    }
}

fn ended(a: AgentId, b: AgentId, by: Option<AgentId>) -> EventKind {
    EventKind::FeudEnded {
        a,
        b,
        how: "a judgement".into(),
        by,
    }
}

#[test]
fn whoever_burrowed_in_is_a_participant() {
    let (_, who, _, _) = three();
    assert_eq!(ev(50, burrowed(who)).participants(), vec![who]);
}

#[test]
fn the_family_a_feud_is_taken_up_against_is_a_participant_and_the_heir_still_comes_first() {
    let (_, heir, from, against) = three();
    assert_eq!(
        ev(51, inherited(heir, from, against)).participants(),
        vec![heir, from, against]
    );
}

#[test]
fn the_judge_who_ended_a_feud_is_a_participant_and_an_ending_without_one_names_two() {
    let (_, a, b, judge) = three();
    assert_eq!(
        ev(52, ended(a, b, Some(judge))).participants(),
        vec![a, b, judge]
    );
    assert_eq!(ev(53, ended(a, b, None)).participants(), vec![a, b]);
}

#[test]
fn the_index_and_the_pages_hold_them_too() {
    let (w, x, y, z) = three();
    let (bur, inh, end) = (
        ev(54, burrowed(z)),
        ev(55, inherited(x, y, z)),
        ev(56, ended(x, y, Some(z))),
    );
    let mut c = Chronicle::in_memory().unwrap();
    c.record(&[bur.clone(), inh.clone(), end.clone()]).unwrap();
    assert_eq!(indexed(&c, &bur), vec![z]);
    assert_eq!(indexed(&c, &inh), sorted(vec![x, y, z]));
    assert_eq!(indexed(&c, &end), sorted(vec![x, y, z]));
    let page: Vec<i64> = biography(&w, &c, z)
        .unwrap()
        .iter()
        .map(|l| l.history_id)
        .collect();
    for e in [&bur, &inh, &end] {
        assert!(
            page.contains(&c.history_id(e.id).unwrap().unwrap()),
            "{:?} is on the page of {z:?}",
            e.kind
        );
    }
}

#[test]
fn a_feud_ended_without_a_judge_is_indexed_under_the_two_families_only() {
    let (_, a, b, outsider) = three();
    let e = ev(57, ended(a, b, None));
    let mut c = Chronicle::in_memory().unwrap();
    c.record(std::slice::from_ref(&e)).unwrap();
    let rows = indexed(&c, &e);
    assert_eq!(rows, sorted(vec![a, b]));
    assert!(!rows.contains(&outsider));
}

// ---------------------------------------------------------------------------------------------
// Behaviour: widening the lists moves no feeling. `feel::observe` reads the participants, so the
// six kinds are put through it and nobody, named newly or not, comes away feeling anything.

#[test]
fn none_of_the_six_moves_a_feeling_in_anyone() {
    let (mut w, x, y, z) = three();
    for a in w.agents.iter_mut() {
        a.feelings.list.clear();
    }
    w.last_events = vec![
        ev(60, news(x, y, z)),
        ev(61, told(x, y, z)),
        ev(62, formed(Some(z))),
        ev(63, burrowed(z)),
        ev(64, inherited(x, y, z)),
        ev(65, ended(x, y, Some(z))),
    ];
    hf_sim::systems::feel::observe(&mut w);
    let moved: Vec<_> = w
        .agents
        .iter()
        .filter(|a| !a.feelings.list.is_empty())
        .map(|a| a.id)
        .collect();
    assert!(moved.is_empty(), "feelings moved in {moved:?}");
}

// ---------------------------------------------------------------------------------------------
// Controls: the kinds that already index their people still do.

#[test]
fn the_neighbouring_kinds_index_as_they_did() {
    let (_, a, b, dead) = three();
    let events = [
        (
            ev(
                40,
                EventKind::SignSettled {
                    reader: a,
                    of: "a bad winter".into(),
                    good: false,
                    dead,
                },
            ),
            vec![a, dead],
        ),
        (
            ev(
                41,
                EventKind::CustomAdopted {
                    agent: b,
                    community: CommunityId(1),
                    custom: 7,
                    origin: EventId(0),
                    narrative: "they sang".into(),
                    version: 1,
                },
            ),
            vec![b],
        ),
    ];
    let mut c = Chronicle::in_memory().unwrap();
    for (e, _) in &events {
        c.record(std::slice::from_ref(e)).unwrap();
    }
    for (e, want) in &events {
        assert_eq!(indexed(&c, e), sorted(want.clone()), "{:?}", e.kind);
    }
}
