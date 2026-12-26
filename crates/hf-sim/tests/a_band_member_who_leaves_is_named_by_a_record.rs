//! #2023: a band member who walks off the map left no record with their name on it.
//!
//! A person of the valley who leaves has a `Left`; one who dies has a `Died`. A stranger of a
//! band who went home through `society::leave_valley` had neither, and the one event for them,
//! `BandLeft`, held the band, its site and its counts but no ids, so the chronicle's per-person
//! index never linked a band member to their own leaving. It now carries the members who walked
//! off (not those who died, who have their `Died`), and lists them as its participants. The
//! counts, the line and who counts as lost are as they were.

use hf_sim::agents::Species;
use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind};
use hf_sim::ids::AgentId;
use hf_sim::systems::life::die;
use hf_sim::threat::{Band, BandState};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::World;

struct Stage {
    w: World,
    /// The members of the band, in order.
    members: Vec<AgentId>,
}

/// A welcomed band of `size` strangers camped in the valley, from the first site of the world.
fn stage(size: usize) -> Stage {
    let mut w = World::opening_world(3);
    let tick = 12 * TICKS_PER_HOUR;
    w.meta.tick = tick;
    let camp = w.communities[0].home.offset(14, 0, 0);
    let members: Vec<AgentId> = (0..size)
        .map(|_| {
            let id = w.spawn_agent(Species::Person, camp);
            let i = w.agents.iter().position(|a| a.id == id).unwrap();
            w.agents[i].band = Some(1);
            id
        })
        .collect();
    let site = w.overworld.sites[0].id;
    w.bands.push(Band {
        id: 1,
        site,
        site_name: "Tollmoor".into(),
        members: members.clone(),
        size: size as u32,
        camp,
        state: BandState::Camped(tick),
        formed: tick,
        want: 8 * size as u32,
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: true,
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
        rations: Vec::new(),
    });
    Stage { w, members }
}

fn index(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

impl Stage {
    /// Member `n` walks off the map, as the band's leaving does it.
    fn walks_off(&mut self, n: usize) {
        let i = index(&self.w, self.members[n]);
        hf_sim::systems::society::leave_valley(&mut self.w, i);
    }

    /// Member `n` dies of a fever.
    fn dies(&mut self, n: usize) {
        die(&mut self.w, self.members[n], "fever".to_string());
    }

    /// The band's next step, which is when the band, with nobody left in the valley, is gone.
    fn step_band(&mut self) -> Vec<Event> {
        self.w.last_events = std::mem::take(&mut self.w.events.pending);
        self.w.meta.tick += 13;
        hf_sim::threat::step(&mut self.w);
        let seen = std::mem::take(&mut self.w.events.pending);
        self.w.meta.tick += 50 - 13;
        seen
    }
}

fn left_event(seen: &[Event]) -> &Event {
    seen.iter()
        .find(|e| matches!(e.kind, EventKind::BandLeft { .. }))
        .expect("the band is gone")
}

fn members_of(e: &Event) -> Vec<AgentId> {
    let EventKind::BandLeft { members, .. } = &e.kind else {
        unreachable!()
    };
    members.clone()
}

fn sorted(mut v: Vec<AgentId>) -> Vec<AgentId> {
    v.sort();
    v.dedup();
    v
}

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

// ---------------------------------------------------------------------------------------------
// The record names those who walked off.

#[test]
fn a_band_that_walks_home_names_each_of_them_on_the_record() {
    let mut s = stage(5);
    for n in 0..5 {
        s.walks_off(n);
    }
    let seen = s.step_band();
    let e = left_event(&seen);
    assert_eq!(sorted(members_of(e)), sorted(s.members.clone()));
    assert!(s.w.bands.is_empty(), "the band is gone");
}

#[test]
fn those_who_died_in_the_valley_are_not_named_as_leaving() {
    let mut s = stage(5);
    for n in 0..3 {
        s.dies(n);
    }
    for n in 3..5 {
        s.walks_off(n);
    }
    let seen = s.step_band();
    let e = left_event(&seen);
    assert_eq!(
        sorted(members_of(e)),
        sorted(vec![s.members[3], s.members[4]]),
        "only the two who walked off"
    );
}

#[test]
fn one_who_left_on_an_earlier_step_is_named_with_the_rest() {
    let mut s = stage(4);
    s.walks_off(0);
    let first = s.step_band();
    assert!(
        !first
            .iter()
            .any(|e| matches!(e.kind, EventKind::BandLeft { .. })),
        "three are still in the valley"
    );
    for n in 1..4 {
        s.walks_off(n);
    }
    let seen = s.step_band();
    let e = left_event(&seen);
    assert_eq!(sorted(members_of(e)), sorted(s.members.clone()));
}

#[test]
fn a_band_that_was_all_lost_names_nobody() {
    let mut s = stage(3);
    for n in 0..3 {
        s.dies(n);
    }
    let seen = s.step_band();
    let e = left_event(&seen);
    assert!(members_of(e).is_empty());
    assert!(e.participants().is_empty());
}

// ---------------------------------------------------------------------------------------------
// The people the record names, and the index.

#[test]
fn the_record_lists_them_as_its_participants() {
    let mut s = stage(4);
    for n in 0..4 {
        s.walks_off(n);
    }
    let seen = s.step_band();
    let e = left_event(&seen);
    assert_eq!(e.participants(), members_of(e));
    assert_eq!(sorted(e.participants()), sorted(s.members.clone()));
}

#[test]
fn the_chronicle_holds_the_leaving_under_each_of_them_and_nobody_else() {
    let mut s = stage(4);
    for n in 0..3 {
        s.walks_off(n);
    }
    s.dies(3);
    let seen = s.step_band();
    let e = left_event(&seen).clone();
    let mut c = Chronicle::in_memory().unwrap();
    c.record(std::slice::from_ref(&e)).unwrap();
    let held = indexed(&c, &e);
    assert_eq!(held, sorted(vec![s.members[0], s.members[1], s.members[2]]));
    assert!(!held.contains(&s.members[3]), "the dead have their own");
    let settler =
        s.w.agents
            .iter()
            .find(|a| a.species == Species::Person && a.community.is_some())
            .unwrap()
            .id;
    assert!(!held.contains(&settler));
}

// ---------------------------------------------------------------------------------------------
// What is as it was.

#[test]
fn the_counts_and_the_line_are_as_they_were() {
    // The matched staging of the #1613 case: five came, three died of a fever, two went home.
    let mut s = stage(5);
    for n in 0..3 {
        s.dies(n);
    }
    // The band's next step notes the dead and sends it home; the two left then walk off.
    s.step_band();
    for n in 3..5 {
        s.walks_off(n);
    }
    let seen = s.step_band();
    let e = left_event(&seen);
    assert_eq!(
        sorted(members_of(e)),
        sorted(vec![s.members[3], s.members[4]])
    );
    let EventKind::BandLeft {
        band,
        took,
        lost,
        peaceful,
        ..
    } = &e.kind
    else {
        unreachable!()
    };
    assert_eq!((*band, *took, *lost), (1, 0, 3));
    assert!(*peaceful, "nobody fell in a fight");
    let text = hf_sim::view::narrate::line(&s.w, e);
    assert!(
        text.contains("3 fewer than came") && text.contains("none fell in a fight"),
        "{text}"
    );
}

#[test]
fn no_left_event_is_made_for_a_stranger() {
    let mut s = stage(3);
    for n in 0..3 {
        s.walks_off(n);
    }
    let seen = s.step_band();
    assert!(
        !seen
            .iter()
            .any(|e| matches!(e.kind, EventKind::Left { .. })),
        "the one record is the band's"
    );
}

#[test]
fn a_record_saved_before_the_members_were_kept_still_loads_with_none() {
    let mut s = stage(2);
    for n in 0..2 {
        s.walks_off(n);
    }
    let seen = s.step_band();
    let e = left_event(&seen);
    let mut json: serde_json::Value = serde_json::to_value(&e.kind).unwrap();
    let body = json
        .get_mut("BandLeft")
        .and_then(|b| b.as_object_mut())
        .expect("an externally tagged BandLeft");
    assert!(body.remove("members").is_some(), "the field is written");
    let old: EventKind = serde_json::from_value(json).unwrap();
    let EventKind::BandLeft { members, .. } = old else {
        unreachable!()
    };
    assert!(members.is_empty());
}
