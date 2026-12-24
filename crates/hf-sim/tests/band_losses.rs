//! #1613: a band that dwindles of something other than a fight is not credited to the territory.
//!
//! A band that loses half its number goes home. Before, that loss was a bare count: a host that
//! died of thirst was recorded as hurt and routed, the territory was credited with beating it, and
//! its people's grudge went up. The count now keeps what each loss came of, and the rout, the
//! grudge, the beaten record and the chronicle's line follow the cause.

use hf_sim::agents::Species;
use hf_sim::body::{Part, WoundKind};
use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, EventKind};
use hf_sim::ids::AgentId;
use hf_sim::save;
use hf_sim::systems::life::die;
use hf_sim::threat::{Band, BandState};
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::World;

struct Stage {
    w: World,
    /// The members of the band, in order.
    members: Vec<AgentId>,
    /// A settler of the territory, who can strike them.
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

    fn grudge(&self) -> u32 {
        self.w.overworld.sites[0].grudge
    }

    fn beaten(&self) -> usize {
        self.w.overworld.sites[0].beaten.len()
    }
}

fn routed(seen: &[Event]) -> Option<&Event> {
    seen.iter()
        .find(|e| matches!(e.kind, EventKind::Routed { .. }))
}

fn say(w: &World, e: &Event) -> String {
    hf_sim::view::narrate::line(w, e)
}

#[test]
fn a_host_that_dies_of_thirst_retreats_and_the_territory_is_not_credited() {
    let mut s = stage(3, 6, true, false);
    for n in 0..3 {
        s.dies_of(n, "thirst");
    }
    let seen = s.step_band();
    let e = routed(&seen).expect("a host that lost half its number goes home");
    let EventKind::Routed {
        lost,
        fought,
        causes,
        ..
    } = &e.kind
    else {
        unreachable!()
    };
    assert_eq!((*lost, *fought), (3, 0));
    assert_eq!(causes, &vec![("thirst".to_string(), 3)]);
    assert_eq!(s.w.bands[0].state, BandState::Leaving);
    // No grudge, no host beaten.
    assert_eq!(s.grudge(), 0, "the territory did not wrong them");
    assert_eq!(s.beaten(), 0, "nobody beat them");
    let text = say(&s.w, e);
    assert!(text.contains("3 of thirst"), "{text}");
    assert!(!text.contains("hurt") && !text.contains("nerve"), "{text}");
}

#[test]
fn a_host_that_is_cut_down_by_the_territory_is_still_a_rout_with_its_credit() {
    let mut s = stage(3, 6, true, false);
    for n in 0..3 {
        s.is_felled(n);
    }
    let seen = s.step_band();
    let e = routed(&seen).expect("a host that lost half its number goes home");
    let EventKind::Routed {
        lost,
        fought,
        causes,
        ..
    } = &e.kind
    else {
        unreachable!()
    };
    assert_eq!((*lost, *fought), (3, 3));
    assert!(causes.is_empty(), "{causes:?}");
    assert_eq!(s.grudge(), 1, "the territory wronged them");
    assert_eq!(s.beaten(), 1, "a host driven off is on record");
    let text = say(&s.w, e);
    assert_eq!(
        text,
        "The strangers from Tollmoor lost their nerve after 3 of them were hurt, and ran for home."
    );
}

#[test]
fn a_death_of_thirst_is_not_a_fight_though_the_dead_was_once_cut() {
    // Cut by a settler earlier, and dead of thirst: the cause on record is what counts.
    let mut s = stage(3, 6, true, false);
    for n in 0..3 {
        let i = index(&s.w, s.members[n]);
        hf_sim::systems::health::wound(
            &mut s.w,
            i,
            Part::ARM_L,
            WoundKind::Bruise,
            0.1,
            0.0,
            "in a fight with a stranger",
            Some(s.settler),
        );
        s.dies_of(n, "thirst");
    }
    let seen = s.step_band();
    let e = routed(&seen).expect("a rout");
    let EventKind::Routed { fought, causes, .. } = &e.kind else {
        unreachable!()
    };
    assert_eq!(*fought, 0);
    assert_eq!(causes, &vec![("thirst".to_string(), 3)]);
    assert_eq!(s.grudge(), 0);
    assert_eq!(s.beaten(), 0);
}

#[test]
fn a_member_who_bled_out_of_a_beasts_wound_is_not_a_fight_with_the_territory() {
    // Bled out of a wound a beast struck: a loss with a cause, but not the settlers' hand.
    let mut s = stage(3, 6, true, false);
    let beast = s.w.spawn_agent(Species::Wolf, s.w.bands[0].camp);
    for n in 0..3 {
        let i = index(&s.w, s.members[n]);
        hf_sim::systems::health::wound(
            &mut s.w,
            i,
            Part::TORSO,
            WoundKind::Cut,
            0.9,
            0.9,
            "torn",
            Some(beast),
        );
        s.dies_of(n, "bled out");
    }
    let seen = s.step_band();
    let e = routed(&seen).expect("a rout");
    let EventKind::Routed { fought, causes, .. } = &e.kind else {
        unreachable!()
    };
    assert_eq!(*fought, 0, "a beast is not the territory's people");
    assert_eq!(causes, &vec![("bled out".to_string(), 3)]);
    assert_eq!(s.grudge(), 0);
    assert_eq!(s.beaten(), 0);
}

#[test]
fn a_mixed_toll_is_credited_only_when_the_fights_alone_broke_the_band() {
    // Three of six lost, one in a fight and two of thirst: without the thirst it would have
    // stayed. The chronicle says what is on record, in that order, and no more.
    let mut s = stage(3, 6, true, false);
    s.is_felled(0);
    s.dies_of(1, "thirst");
    s.dies_of(2, "thirst");
    let seen = s.step_band();
    let e = routed(&seen).expect("a rout");
    let EventKind::Routed {
        lost,
        fought,
        causes,
        ..
    } = &e.kind
    else {
        unreachable!()
    };
    assert_eq!((*lost, *fought), (3, 1));
    assert_eq!(causes, &vec![("thirst".to_string(), 2)]);
    assert_eq!((s.grudge(), s.beaten()), (0, 0));
    assert_eq!(
        say(&s.w, e),
        "The strangers from Tollmoor ran for home after losing 3 of their number (1 hurt in a fight, 2 of thirst)."
    );

    // Four of six lost, three in fights and one of thirst: the fights alone are half the band.
    let mut s = stage(3, 6, true, false);
    for n in 0..3 {
        s.is_felled(n);
    }
    s.dies_of(3, "thirst");
    let seen = s.step_band();
    let e = routed(&seen).expect("a rout");
    assert_eq!((s.grudge(), s.beaten()), (1, 1));
    assert_eq!(
        say(&s.w, e),
        "The strangers from Tollmoor ran for home after losing 4 of their number (3 hurt in a fight, 1 of thirst)."
    );
}

#[test]
fn a_loss_with_no_cause_on_record_is_counted_and_not_given_one() {
    // The count was set by hand: nobody was seen to die, nobody was seen hurt.
    let mut s = stage(3, 6, true, false);
    s.w.bands[0].lost = 3;
    let seen = s.step_band();
    let e = routed(&seen).expect("a rout");
    let EventKind::Routed {
        lost,
        fought,
        causes,
        ..
    } = &e.kind
    else {
        unreachable!()
    };
    assert_eq!((*lost, *fought), (3, 0));
    assert!(causes.is_empty());
    let text = say(&s.w, e);
    assert_eq!(
        text,
        "The strangers from Tollmoor ran for home after losing 3 of their number."
    );
    // Nothing explains it away, so it is judged as it always was.
    assert_eq!((s.grudge(), s.beaten()), (1, 1));
}

#[test]
fn a_welcomed_band_whose_members_died_of_fever_goes_home_in_peace() {
    // The matched staging of the issue's second comment: a welcomed band of five, the site's
    // grudge at three, three of the five dead of a fever.
    let mut s = stage(3, 5, false, true);
    s.w.overworld.sites[0].grudge = 3;
    for n in 0..3 {
        s.dies_of(n, "fever");
    }
    let seen = s.step_band();
    let e = routed(&seen).expect("a band that lost most of its number goes home");
    let text = say(&s.w, e);
    assert!(text.contains("3 of fever"), "{text}");
    assert!(!text.contains("hurt"), "{text}");
    assert_eq!(s.grudge(), 3, "no retaliatory grudge");
    assert_eq!(s.beaten(), 0);

    // The two left walk off the map, and the band is gone at its next step.
    for m in s.members.clone().into_iter().skip(3) {
        let i = index(&s.w, m);
        hf_sim::systems::society::leave_territory(&mut s.w, i);
    }
    let seen = s.step_band();
    let left = seen
        .iter()
        .find(|e| matches!(e.kind, EventKind::BandLeft { .. }))
        .expect("the band is gone");
    let EventKind::BandLeft { lost, peaceful, .. } = &left.kind else {
        unreachable!()
    };
    assert_eq!(*lost, 3);
    assert!(*peaceful, "the welcome stands: nobody was lost in a fight");
    let text = say(&s.w, left);
    assert!(
        text.contains("3 fewer than came") && text.contains("none fell in a fight"),
        "{text}"
    );
    assert_eq!(s.grudge(), 3);
    assert!(s.w.bands.is_empty() && s.w.band_tolls.is_empty());
}

#[test]
fn a_welcomed_band_that_lost_members_in_a_fight_is_not_peaceful() {
    let mut s = stage(3, 5, false, true);
    s.w.overworld.sites[0].grudge = 3;
    for n in 0..3 {
        s.is_felled(n);
    }
    let seen = s.step_band();
    assert!(routed(&seen).is_some());
    assert_eq!(s.grudge(), 4, "a fight with the territory is a wrong");
    for m in s.members.clone().into_iter().skip(3) {
        let i = index(&s.w, m);
        hf_sim::systems::society::leave_territory(&mut s.w, i);
    }
    let seen = s.step_band();
    let left = seen
        .iter()
        .find(|e| matches!(e.kind, EventKind::BandLeft { .. }))
        .expect("the band is gone");
    let EventKind::BandLeft { peaceful, .. } = &left.kind else {
        unreachable!()
    };
    assert!(!*peaceful);
}

#[test]
fn a_band_that_is_not_broken_keeps_its_losses_on_record_and_is_not_routed() {
    // One of six dead of thirst: on the toll, no rout, and the band is still camped.
    let mut s = stage(3, 6, true, false);
    s.dies_of(0, "thirst");
    let seen = s.step_band();
    assert!(routed(&seen).is_none());
    assert_eq!(s.w.band_tolls.len(), 1);
    assert_eq!(
        s.w.band_tolls[0].of,
        vec![("thirst".to_string(), 1)],
        "the cause is kept while the band stays"
    );
    assert_ne!(s.w.bands[0].state, BandState::Leaving);
}

#[test]
fn the_toll_is_saved_with_the_world() {
    let mut s = stage(3, 6, true, false);
    s.dies_of(0, "thirst");
    s.is_felled(1);
    let _ = s.step_band();
    let before = s.w.band_tolls.clone();
    assert!(!before.is_empty());
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("toll.hfsave");
    save::write(&s.w, &mut Chronicle::in_memory().unwrap(), &path).unwrap();
    let (back, _) = save::read(&path).unwrap();
    assert_eq!(back.band_tolls, before);
}
