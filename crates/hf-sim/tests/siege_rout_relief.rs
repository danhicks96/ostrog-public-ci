//! #159 (OST-519): a siege that ends in a rout is over like any other. The people who were under
//! it lose the weight of it, are relieved, and remember where the host camped.
//!
//! `bands_step` settles pursuits, and with them a rout, before it looks at how a camped host
//! fares. A routed host was already going home by then, so its siege never ended on record and
//! nobody was relieved: the one ending the settlers win by their own hand.

use hf_sim::agents::Species;
use hf_sim::body::{Part, WoundKind};
use hf_sim::events::{Event, EventKind};
use hf_sim::ids::AgentId;
use hf_sim::mind::{MemKind, Subject, ThoughtKind};
use hf_sim::systems::life::die;
use hf_sim::threat::{Band, BandState};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::World;

struct Stage {
    w: World,
    /// The members of the band, in order.
    members: Vec<AgentId>,
    /// A settler, who can strike them.
    settler: AgentId,
}

/// A band of `size` strangers camped in the territory, from the first site of the world.
fn stage(seed: u64, size: usize, host: bool, welcomed: bool) -> Stage {
    let mut w = World::opening_world(seed);
    let tick = 12 * TICKS_PER_HOUR;
    w.meta.tick = tick;
    let settler = w
        .agents
        .iter()
        .find(|a| a.species == Species::Person && a.community.is_some())
        .expect("a settler")
        .id;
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
        welcomed,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        rations: Vec::new(),
        envoys: Vec::new(),
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: Vec::new(),
        heard: Vec::new(),
        host,
        captives: Vec::new(),
    });
    w.overworld.sites[0].grudge = 0;
    w.overworld.sites[0].beaten.clear();
    w.overworld.sites[0].grudge_set_aside_until = 0;
    Stage {
        w,
        members,
        settler,
    }
}

fn index(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

impl Stage {
    /// Member `n` dies of `cause`, with no wound.
    fn dies_of(&mut self, n: usize, cause: &str) {
        die(&mut self.w, self.members[n], cause.to_string());
    }

    /// Member `n` is cut by a settler and bleeds out.
    fn is_felled(&mut self, n: usize) {
        let i = index(&self.w, self.members[n]);
        hf_sim::systems::health::wound(
            &mut self.w,
            i,
            Part::TORSO,
            WoundKind::Cut,
            0.9,
            0.9,
            "in a fight with a stranger",
            Some(self.settler),
        );
        die(&mut self.w, self.members[n], "bled out".to_string());
    }

    /// The band's next step, which is when the dead of the tick before are noted and a band that
    /// has lost half its number is judged.
    fn step_band(&mut self) -> Vec<Event> {
        self.w.last_events = std::mem::take(&mut self.w.events.pending);
        self.w.meta.tick += 13;
        hf_sim::threat::step(&mut self.w);
        let seen = std::mem::take(&mut self.w.events.pending);
        self.w.meta.tick += 50 - 13;
        seen
    }
}

fn routed(seen: &[Event]) -> Option<&Event> {
    seen.iter()
        .find(|e| matches!(e.kind, EventKind::Routed { .. }))
}

/// A host of six three days into its siege, with everyone grown and the siege weighing on them.
fn under_siege(seed: u64) -> (Stage, Vec<AgentId>) {
    let mut s = stage(seed, 6, true, false);
    s.w.meta.tick += 20 * TICKS_PER_DAY;
    s.w.bands[0].state = BandState::Camped(s.w.meta.tick - 3 * TICKS_PER_DAY);
    let born = s.w.meta.tick as i64 - 30 * TICKS_PER_YEAR as i64;
    for a in s.w.agents.iter_mut().filter(|a| a.community.is_some()) {
        a.born = born;
    }
    hf_sim::siege::endure(&mut s.w, 0);
    let held: Vec<AgentId> = hf_sim::siege::besieged(&s.w, s.w.bands[0].camp)
        .into_iter()
        .map(|i| s.w.agents[i].id)
        .collect();
    assert!(held.len() >= 2, "someone is besieged");
    for id in &held {
        let a = &s.w.agents[index(&s.w, *id)];
        assert!(a.thoughts.has(ThoughtKind::UnderSiege));
        assert!(!a.thoughts.has(ThoughtKind::Relieved));
    }
    (s, held)
}

/// What the band's step brought about, read by the people as the pipeline has them read it.
fn felt(s: &mut Stage, seen: &[Event]) {
    s.w.last_events = seen.to_vec();
    hf_sim::systems::feel::observe(&mut s.w);
}

fn ends(seen: &[Event]) -> Vec<String> {
    seen.iter()
        .filter_map(|e| match &e.kind {
            EventKind::SiegeLifted { why, .. } => Some(why.clone()),
            EventKind::HostSated { .. } => Some("sated".into()),
            _ => None,
        })
        .collect()
}

fn assert_relieved(s: &Stage, held: &[AgentId]) {
    let camp = s.w.bands[0].camp;
    for id in held {
        let a = &s.w.agents[index(&s.w, *id)];
        assert!(
            !a.thoughts.has(ThoughtKind::UnderSiege),
            "still under siege"
        );
        assert!(a.thoughts.has(ThoughtKind::Relieved), "not relieved");
        assert!(
            a.memories.short.iter().any(|r| r.kind == MemKind::Hardship
                && r.subject == Subject::Place(camp)
                && r.valence < 0.0),
            "does not remember the camp"
        );
    }
}

#[test]
fn a_host_routed_by_the_settlers_leaves_its_people_relieved() {
    let (mut s, held) = under_siege(3);
    for n in 0..3 {
        s.is_felled(n);
    }
    let seen = s.step_band();
    assert!(routed(&seen).is_some(), "half of them lost: a rout");
    felt(&mut s, &seen);
    assert_relieved(&s, &held);
    assert_eq!(ends(&seen), ["driven off"]);
}

#[test]
fn a_host_that_dwindled_away_leaves_its_people_relieved() {
    let (mut s, held) = under_siege(3);
    for n in 0..3 {
        s.dies_of(n, "thirst");
    }
    let seen = s.step_band();
    assert!(routed(&seen).is_some());
    felt(&mut s, &seen);
    assert_relieved(&s, &held);
    assert_eq!(ends(&seen), ["lost half its number"]);
}

#[test]
fn a_siege_ends_once_on_record() {
    let (mut s, _) = under_siege(3);
    for n in 0..3 {
        s.is_felled(n);
    }
    let mut all = Vec::new();
    for _ in 0..20 {
        all.extend(s.step_band());
    }
    assert_eq!(ends(&all).len(), 1);
}

/// The control: a host that gives up is over on record already, and its people are relieved.
#[test]
fn a_host_that_tires_leaves_its_people_relieved() {
    let (mut s, held) = under_siege(3);
    s.w.bands[0].state = BandState::Camped(s.w.meta.tick - 11 * TICKS_PER_DAY);
    let seen = s.step_band();
    assert!(routed(&seen).is_none());
    assert_eq!(ends(&seen), ["tired of waiting"]);
    felt(&mut s, &seen);
    assert_relieved(&s, &held);
}

/// The control: a hungry band is not a siege, and a host broken on its way in never laid one.
#[test]
fn a_rout_with_no_siege_ends_none() {
    let mut band = stage(3, 6, false, false);
    let mut coming = stage(3, 6, true, false);
    coming.w.bands[0].state = BandState::Approaching;
    for s in [&mut band, &mut coming] {
        for n in 0..3 {
            s.is_felled(n);
        }
        let seen = s.step_band();
        assert!(routed(&seen).is_some());
        assert!(ends(&seen).is_empty());
        felt(s, &seen);
        assert!(!s
            .w
            .agents
            .iter()
            .any(|a| a.thoughts.has(ThoughtKind::Relieved)));
    }
}
