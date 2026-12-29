//! W1342: two who both care for somebody carried off, and whose hope for them lies far apart, may
//! talk of it; how it ends is weighed (fondness, warmth, stubbornness, how worn they are), not
//! rolled. Two who agree, and a stranger, are not touched.

use hf_sim::accounts::{disagree_on_hope, Account, How, Said};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, EventId, TilePos};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

struct Scene {
    w: World,
    partner: usize,
    parent: usize,
    stranger: usize,
}

/// The captive's partner (who saw it just now) and parent (told, `told_days_ago` days back) stand
/// together, fond of each other; a stranger stands by. The captive is away.
fn scene(told_days_ago: u64) -> Scene {
    let mut w = World::generate(7651, GenParams::default());
    w.flatten(2, 2, 120, 120, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(60, 60, 2);
    w.meta.tick = TICKS_PER_DAY * 60 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(4);
    let [captive, partner, stranger, parent] = [ids[0], ids[1], ids[2], ids[3]];
    let ix = |w: &World, id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let (ci, pi, ki) = (ix(&w, captive), ix(&w, partner), ix(&w, parent));
    w.agents[pi].partner = Some(captive);
    w.agents[ci].partner = Some(partner);
    w.agents[ci].father = Some(parent);
    w.agents[ki].children.push(captive);
    let t = w.meta.tick;
    w.agents[pi].relate(captive, 0.8, 0.8, 0);
    w.agents[ki].relate(captive, 0.6, 0.8, 0);
    w.agents[pi].relate(parent, 0.7, 0.5, 0);
    w.agents[ki].relate(partner, 0.7, 0.5, 0);
    let at = w.agents[ci].pos;
    let c = w.agents.remove(ci);
    w.overworld.away.push(c);
    // Carried off is held somewhere, as `siege::carry_off` leaves it.
    w.overworld.sites[0]
        .captives
        .push((captive, t - told_days_ago * TICKS_PER_DAY));
    let acc = |how, heard| Account {
        death: EventId(0),
        of: Some(captive),
        at,
        said: Said::Taken,
        teller: None,
        how,
        heard,
        capture: None,
    };
    let (pi, ki, si) = (ix(&w, partner), ix(&w, parent), ix(&w, stranger));
    w.agents[pi].accounts.push(acc(How::Saw, t));
    w.agents[ki]
        .accounts
        .push(acc(How::Told, t - told_days_ago * TICKS_PER_DAY));
    w.agents[si].accounts.push(acc(How::Told, t));
    for k in [pi, ki, si] {
        w.agents[k].stress = 0.1;
    }
    Scene {
        w,
        partner: pi,
        parent: ki,
        stranger: si,
    }
}

fn regard(s: &Scene, from: usize, to: usize) -> f32 {
    let id = s.w.agents[to].id;
    s.w.agents[from].opinion_of(id)
}

fn spoke(s: &mut Scene) -> Option<String> {
    s.w.events.drain().into_iter().find_map(|e| match e.kind {
        EventKind::Chose { because, .. } if because.contains("one still hopes") => Some(because),
        _ => None,
    })
}

#[test]
fn two_far_apart_in_hope_who_are_fond_and_warm_grow_closer() {
    let mut s = scene(50);
    let (a, b) = (s.partner, s.parent);
    let (ra, rb) = (regard(&s, a, b), regard(&s, b, a));
    disagree_on_hope(&mut s.w, a, b);
    assert!(regard(&s, a, b) > ra && regard(&s, b, a) > rb);
    assert!(spoke(&mut s).unwrap().contains("closer"));
}

#[test]
fn stubborn_worn_people_leave_a_sore_place_the_same_words_the_other_way() {
    let mut s = scene(50);
    let (a, b) = (s.partner, s.parent);
    for k in [a, b] {
        s.w.agents[k].stress = 1.0;
        s.w.agents[k].dispositions.as_mut().unwrap().independence = 1.0;
        s.w.agents[k].dispositions.as_mut().unwrap().warmth = 0.1;
    }
    let (ra, rb) = (regard(&s, a, b), regard(&s, b, a));
    disagree_on_hope(&mut s.w, a, b);
    assert!(regard(&s, a, b) < ra && regard(&s, b, a) < rb);
    assert!(spoke(&mut s).unwrap().contains("sore place"));
}

#[test]
fn two_who_agree_and_a_stranger_are_not_touched() {
    let mut s = scene(0);
    let (a, b) = (s.partner, s.parent);
    // Both saw it, just now.
    s.w.agents[b].accounts[0].how = How::Saw;
    let (ra, rb) = (regard(&s, a, b), regard(&s, b, a));
    disagree_on_hope(&mut s.w, a, b);
    assert_eq!((regard(&s, a, b), regard(&s, b, a)), (ra, rb), "they agree");
    let mut s = scene(50);
    let (a, c) = (s.partner, s.stranger);
    let before = regard(&s, a, c);
    disagree_on_hope(&mut s.w, a, c);
    assert_eq!(regard(&s, a, c), before, "a stranger does not hold it");
}

#[test]
fn a_news_of_the_captive_changes_it_at_once_and_it_is_spoken_once_a_day() {
    let mut s = scene(50);
    let (a, b) = (s.partner, s.parent);
    disagree_on_hope(&mut s.w, a, b);
    let once = regard(&s, a, b);
    disagree_on_hope(&mut s.w, a, b);
    assert_eq!(regard(&s, a, b), once, "once a day");
    // The captive is home: there is nothing to disagree about.
    let mut s = scene(50);
    let (a, b) = (s.partner, s.parent);
    s.w.overworld.away.clear();
    let before = regard(&s, a, b);
    disagree_on_hope(&mut s.w, a, b);
    assert_eq!(regard(&s, a, b), before);
}

/// W1373-M: what the family has been told since weighs on how much they hope.
fn hope_told(news: f32, wed: f32) -> f32 {
    use hf_sim::accounts::{hope_of, CaptureClue};
    let s = scene(0);
    let w = &s.w;
    let a = &w.agents[s.partner];
    let captive = a.partner.unwrap();
    let mut x = a.accounts[0].clone();
    x.heard = 0; // long ago
    x.capture = Some(CaptureClue {
        captured_at: 0,
        seen_members: Vec::new(),
        seen_count: 5,
        direction: None,
        direct_direction: false,
        confidence: 0.5,
        tried_sites: Vec::new(),
        news,
        wed,
        news_at: 0,
        let_go: false,
    });
    hope_of(a, &x, captive, w.meta.tick)
}

#[test]
fn word_that_the_captive_lives_holds_hope_up_and_word_of_a_death_cuts_it() {
    let (told_dead, nothing, told_alive) = (
        hope_told(-1.0, 0.0),
        hope_told(0.0, 0.0),
        hope_told(1.0, 0.0),
    );
    assert!(
        told_alive > nothing,
        "alive {told_alive} vs nothing {nothing}"
    );
    assert!(told_dead < nothing, "dead {told_dead} vs nothing {nothing}");
}

#[test]
fn word_that_she_married_in_leaves_them_less_hopeful_of_having_her_back_than_word_that_she_lives() {
    let (alive, wed) = (hope_told(1.0, 0.0), hope_told(1.0, 1.0));
    assert!(wed < alive, "married {wed} vs alive {alive}");
}

#[test]
fn nobody_argues_over_somebody_who_came_home_and_is_off_on_a_journey() {
    let mut s = scene(50);
    let (a, b) = (s.partner, s.parent);
    let captive = s.w.agents[a].partner.unwrap();
    s.w.overworld.sites[0].captives.clear();
    let since = s.w.meta.tick;
    let away = &mut s.w.overworld.away;
    away.iter_mut()
        .find(|x| x.id == captive)
        .unwrap()
        .home_from_road = since;
    let (ra, rb) = (regard(&s, a, b), regard(&s, b, a));
    disagree_on_hope(&mut s.w, a, b);
    assert_eq!((regard(&s, a, b), regard(&s, b, a)), (ra, rb));
    assert!(spoke(&mut s).is_none(), "there is nobody to hope for");
}
