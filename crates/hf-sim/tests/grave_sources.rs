//! #1819: where knowledge of a grave comes from. That a grave stands somewhere and whose it is
//! are two things: anyone who sees a marker knows the first, and only those who dug it, saw it
//! dug, read the marker or were told by someone who knew know the second. A talk passes on what
//! the teller holds and no more. A mourner who knows of a grave but not whose it is may go and
//! look, and the words on the marker tell them.

use hf_sim::accounts::{knows_grave_of, Account, Grave, How, Said, GRAVES_KEPT};
use hf_sim::agents::Species;
use hf_sim::body::{Part, PartState};
use hf_sim::ids::{AgentId, EventId, StructureId, TilePos};
use hf_sim::mind::bereavement::{visit_key, Bereavement, Tie};
use hf_sim::mind::perception::can_see;
use hf_sim::mind::skills::Skill;
use hf_sim::mind::{Activity, Dispositions, Known, ThoughtKind};
use hf_sim::policy::DecisionPolicy;
use hf_sim::save::{self, snapshot::Snapshot};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::systems::{decide, feel};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::why::Cycle;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn meadow() -> (World, AgentId, AgentId) {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = 22.0;
    w.ensure_nav();
    let me = w.spawn_agent(Species::Person, at(30));
    let home = w.found_community(at(30));
    let tick = w.meta.tick;
    let a = &mut w.agents[0];
    a.community = Some(home);
    a.born = tick as i64 - (25 * TICKS_PER_YEAR) as i64;
    a.traits.list.clear();
    a.skills = Default::default();
    a.techniques = Default::default();
    a.thoughts = Default::default();
    a.feelings = Default::default();
    a.beliefs = Default::default();
    a.needs.rest = 1.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.dispositions = Some(Dispositions {
        curiosity: 0.0,
        caution: 1.0,
        independence: 0.0,
        ..Default::default()
    });
    let dead = w.spawn_agent(Species::Person, at(55));
    w.agents[1].alive = false;
    w.agents[0].bereaved.push(Bereavement {
        who: dead,
        tie: Tie::Partner,
        bond: 1.0,
        since: tick,
    });
    w.trace_why(Some(me));
    (w, me, dead)
}

fn set_wall(w: &mut World, hidden: bool, target: TilePos) {
    if hidden {
        for y in 28..=32 {
            w.grid
                .set(TilePos::new(34, y, 2), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    assert_eq!(can_see(&w.grid, at(30), target), !hidden);
    assert!(
        w.nav.as_ref().unwrap().reach(at(30), target),
        "grave must be reachable around the wall"
    );
}

fn place_grave(w: &mut World, dead: AgentId, pos: TilePos) -> StructureId {
    let tick = w.meta.tick;
    let sid = w.alloc_structure_id();
    w.structures.push(Structure {
        id: sid,
        kind: StructureKind::Grave,
        pos,
        material: Material::SOIL,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    w.graves.push(Grave {
        pos,
        dead,
        death: EventId(1),
        rite: EventId(2),
        laid: tick,
        words: Some("Dead, who carried the load".into()),
    });
    sid
}

fn choose(w: &mut World) -> Cycle {
    decide::step(w);
    w.why.as_ref().unwrap().latest().unwrap().clone()
}

fn visit_option(c: &Cycle) -> Option<&str> {
    c.options
        .iter()
        .find(|o| o.cycle == "visit_grave" && o.rejected.is_none())
        .map(|o| o.what.as_str())
}

#[test]
fn hidden_unknown_grave_is_not_offered_even_with_death_account() {
    // No grave: no visit.
    let (mut w, _, _) = meadow();
    set_wall(&mut w, true, at(37));
    assert_eq!(visit_option(&choose(&mut w)), None);

    // Hidden reachable grave at two positions, even when the mourner holds a death account:
    // knowing they died does not reveal where they were buried.
    for gap in [7, 8] {
        let (mut w, _, dead) = meadow();
        let target = at(30 + gap);
        let tick = w.meta.tick;
        w.agents[0].accounts.push(Account {
            death: EventId(1),
            of: Some(dead),
            at: target,
            said: Said::Sickness,
            teller: None,
            how: How::Told,
            heard: tick,
            capture: None,
        });
        place_grave(&mut w, dead, target);
        set_wall(&mut w, true, target);
        let c = choose(&mut w);
        assert_eq!(
            visit_option(&c),
            None,
            "unknown hidden grave at {target} must not be offered: {c:#?}"
        );
    }

    // Out-of-sight grave on flat ground beyond sight_radius is also unknown.
    let (mut w, _, dead) = meadow();
    let far = at(50);
    place_grave(&mut w, dead, far);
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    assert_eq!(visit_option(&choose(&mut w)), None);
}

/// The tile of an option of this cycle that was open to them, if there was one.
fn option_of(c: &Cycle, cycle: &str) -> Option<String> {
    c.options
        .iter()
        .find(|o| o.cycle == cycle && o.rejected.is_none())
        .map(|o| o.what.clone())
}

fn look_option(c: &Cycle) -> Option<String> {
    option_of(c, "look_at_grave")
}

fn at_rest(w: &mut World) {
    w.agents[0].activity = Activity::Idle;
    w.agents[0].idle_ticks = 0;
    w.agents[0].path.clear();
    w.meta.tick += 1;
}

/// One hourly pass of reading, at the next full hour.
fn an_hour_passes(w: &mut World) {
    w.meta.tick += TICKS_PER_HOUR - w.meta.tick % TICKS_PER_HOUR;
    hf_sim::accounts::step(w);
}

/// Someone who can talk well, standing at `x`.
fn talker(w: &mut World, x: i32) -> usize {
    let id = w.spawn_agent(Species::Person, at(x));
    let i = w.agents.iter().position(|a| a.id == id).unwrap();
    let tick = w.meta.tick;
    w.agents[i].born = tick as i64 - (25 * TICKS_PER_YEAR) as i64;
    w.agents[i].skills.practise(Skill::Social, 500.0);
    i
}

/// `teller` comes to the mourner and they have a warm talk.
fn warm_talk(w: &mut World, teller: usize) {
    let (me, them) = (w.agents[0].id, w.agents[teller].id);
    w.agents[teller].pos = at(31);
    w.agents[teller]
        .relationships
        .entry(me)
        .or_default()
        .opinion = 0.9;
    w.agents[0].relationships.entry(them).or_default().opinion = 0.9;
    w.agents[teller].activity = Activity::Talking {
        with: me,
        ticks_left: 1,
    };
    hf_sim::systems::act::step(w);
    at_rest(w);
}

fn blind(w: &mut World, i: usize) {
    for part in [Part::EYE_L, Part::EYE_R] {
        w.agents[i].body.parts.insert(part, PartState::Lost);
    }
}

fn grave_id(w: &World) -> StructureId {
    w.structures
        .iter()
        .find(|s| s.kind == StructureKind::Grave)
        .expect("a grave stands")
        .id
}

/// What the inspector says someone knows of where the dead lie.
fn lies(w: &World, i: usize) -> Vec<String> {
    hf_sim::accounts::heard(w, &w.agents[i])
        .into_iter()
        .filter(|l| l.contains(" lies at "))
        .collect()
}

#[test]
fn an_unread_marker_in_sight_is_gone_to_and_looked_at_not_visited() {
    // It is the grave of the one they mourn, and they have no way to know that yet.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    let c = choose(&mut w);
    assert_eq!(visit_option(&c), None, "whose it is is not known: {c:#?}");
    let look = look_option(&c).expect("a mourner may go and see whose grave it is");
    assert!(look.contains(&target.to_string()), "{look}");
    let name = &w.agents[1].name;
    assert!(
        !look.contains(name.as_str()),
        "the option names nobody: {look}"
    );
}

#[test]
fn reading_the_marker_is_what_tells_a_mourner_whose_grave_it_is() {
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    // Seven tiles off the marker is seen but its words are not read.
    an_hour_passes(&mut w);
    assert_eq!(visit_option(&choose(&mut w)), None);
    // Beside it they are.
    w.agents[0].pos = at(36);
    at_rest(&mut w);
    an_hour_passes(&mut w);
    let l = lies(&w, 0);
    assert_eq!(l.len(), 1, "{l:?}");
    assert!(l[0].contains("read the marker"), "{l:?}");
    let c = choose(&mut w);
    let visit = visit_option(&c).expect("the grave of their own dead, now they have read it");
    assert!(visit.contains(&target.to_string()), "{visit}");
    assert_eq!(look_option(&c), None, "there is nothing left to go and see");
}

#[test]
fn a_mourner_sent_to_look_walks_there_and_reads_it() {
    // The whole way through the game's own step: chosen, walked, read.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    // Within the hour, so what tells them is the stop to look and not the hourly reading.
    let start = w.meta.tick;
    assert_eq!(start % TICKS_PER_HOUR, 0);
    assert!(look_option(&choose(&mut w)).is_some());
    while lies(&w, 0).is_empty() && w.meta.tick < start + TICKS_PER_HOUR - 1 {
        w.step();
    }
    assert_eq!(lies(&w, 0).len(), 1, "read when they stopped to look");
}

/// Rock on every side of `target`, so nobody can get to it.
fn wall_in(w: &mut World, target: TilePos) {
    for dx in -1..=1 {
        for dy in -1..=1 {
            if (dx, dy) != (0, 0) {
                w.grid
                    .set(target.offset(dx, dy, 0), Tile::solid(Material::GRANITE));
            }
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
}

#[test]
fn a_marker_with_no_way_to_it_does_not_hide_one_they_can_walk_to() {
    let (mut w, _, dead) = meadow();
    // They know of a marker three tiles off that is walled in, and see their own dead's, unread,
    // six tiles off the other way.
    let (shut, open) = (at(33), at(24));
    let sid = place_grave(&mut w, AgentId(900), shut);
    let tick = w.meta.tick;
    w.agents[0].knowledge.note(
        Known::Structure(sid),
        shut,
        tick,
        StructureKind::Grave as u16,
    );
    wall_in(&mut w, shut);
    let nav = w.nav.as_ref().unwrap();
    assert!(!nav.reach(at(30), shut) && nav.reach(at(30), open));

    // With nothing else to look at, there is no look to be had, and the trace says why.
    let c = choose(&mut w);
    assert_eq!(look_option(&c), None);
    assert!(
        c.options
            .iter()
            .any(|o| o.cycle == "look_at_grave" && o.rejected.is_some()),
        "{c:#?}"
    );

    place_grave(&mut w, dead, open);
    at_rest(&mut w);
    let c = choose(&mut w);
    let look = look_option(&c).expect("the marker they can walk to is still a choice");
    assert!(look.contains(&open.to_string()), "{look}");
}

/// The mourner stands on each of these tiles in turn and reads the marker there.
fn reads_each(w: &mut World, graves: &[TilePos]) {
    for &g in graves {
        w.agents[0].pos = g;
        hf_sim::accounts::read_markers(w, 0, &[g]);
    }
}

/// `n` markers of people the mourner never knew, the first numbered `from`, one to a tile.
fn strangers(w: &mut World, from: u32, n: u32) -> Vec<TilePos> {
    (from..from + n)
        .map(|k| {
            let p = TilePos::new(4 + (k % 20) as i32 * 2, 4 + (k / 20) as i32 * 2, 2);
            place_grave(w, AgentId(900 + k), p);
            p
        })
        .collect()
}

#[test]
fn reading_many_strangers_markers_does_not_lose_them_their_own_dead() {
    let (mut w, _, dead) = meadow();
    let own = at(37);
    place_grave(&mut w, dead, own);
    reads_each(&mut w, &[own]);
    let others = strangers(&mut w, 0, GRAVES_KEPT as u32 + 10);
    reads_each(&mut w, &others);
    assert!(w.agents[0].graves_known.len() <= GRAVES_KEPT);
    assert!(
        knows_grave_of(&w, &w.agents[0], dead).is_some(),
        "they read their partner's marker first and still know where the partner lies"
    );
    w.agents[0].pos = at(30);
    at_rest(&mut w);
    let c = choose(&mut w);
    let visit = visit_option(&c).expect("and can still go there");
    assert!(visit.contains(&own.to_string()), "{visit}");
}

#[test]
fn markers_with_no_words_are_forgotten_before_strangers_and_never_the_one_just_read() {
    let (mut w, _, dead) = meadow();
    let own = at(37);
    place_grave(&mut w, dead, own);
    let others = strangers(&mut w, 0, GRAVES_KEPT as u32 + 1);
    let blank = |w: &mut World, x: i32| {
        place_grave(w, AgentId(1900), at(x));
        w.graves.last_mut().unwrap().words = None;
        at(x)
    };
    let (first_blank, last_blank) = (blank(&mut w, 40), blank(&mut w, 44));
    let holds = |w: &World, p: TilePos| w.agents[0].graves_known.iter().any(|g| g.at == p);

    // Full: their own dead, a stranger, a marker with no words, then strangers.
    let fill = GRAVES_KEPT - 2;
    reads_each(&mut w, &[own, others[0], first_blank]);
    reads_each(&mut w, &others[1..fill]);
    assert_eq!(w.agents[0].graves_known.len(), GRAVES_KEPT);

    reads_each(&mut w, &others[fill..=fill]);
    assert!(
        !holds(&w, first_blank),
        "the marker with no words goes first"
    );
    assert!(holds(&w, own) && holds(&w, others[0]));

    // A marker just found to have no words is kept, or they would go straight back to it.
    reads_each(&mut w, &[last_blank]);
    assert!(holds(&w, last_blank));
    assert!(!holds(&w, others[0]), "then the stranger read longest ago");
    assert!(holds(&w, own));
    assert_eq!(w.agents[0].graves_known.len(), GRAVES_KEPT);
}

#[test]
fn a_marker_of_someone_else_or_with_no_words_is_looked_at_once() {
    for words in [Some("Stranger, who dug the stone".to_string()), None] {
        let (mut w, _, _) = meadow();
        let target = at(37);
        let other = w.spawn_agent(Species::Person, at(56));
        w.agents.iter_mut().find(|a| a.id == other).unwrap().alive = false;
        place_grave(&mut w, other, target);
        w.graves[0].words = words.clone();
        set_wall(&mut w, false, target);
        assert!(look_option(&choose(&mut w)).is_some(), "{words:?}");
        w.agents[0].pos = at(36);
        at_rest(&mut w);
        an_hour_passes(&mut w);
        let c = choose(&mut w);
        assert_eq!(visit_option(&c), None, "{words:?}");
        assert_eq!(look_option(&c), None, "seen for what it is: {words:?}");
    }
}

#[test]
fn a_marker_without_words_tells_a_mourner_nothing_even_over_their_own_dead() {
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    w.graves[0].words = None;
    set_wall(&mut w, false, target);
    w.agents[0].pos = at(36);
    an_hour_passes(&mut w);
    assert!(lies(&w, 0).is_empty());
    assert_eq!(visit_option(&choose(&mut w)), None);
}

#[test]
fn someone_who_cannot_see_is_not_sent_to_read_a_marker() {
    let (mut w, _, dead) = meadow();
    let target = at(37);
    let sid = place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    let tick = w.meta.tick;
    w.agents[0].knowledge.note(
        Known::Structure(sid),
        target,
        tick,
        StructureKind::Grave as u16,
    );
    assert!(
        look_option(&choose(&mut w)).is_some(),
        "the sighted control"
    );
    at_rest(&mut w);
    blind(&mut w, 0);
    let c = choose(&mut w);
    assert_eq!(look_option(&c), None);
    assert_eq!(visit_option(&c), None);
    w.agents[0].pos = at(36);
    an_hour_passes(&mut w);
    assert!(lies(&w, 0).is_empty(), "a blind person reads no marker");
}

#[test]
fn a_bystander_who_only_saw_the_marker_tells_where_a_grave_is_and_not_whose() {
    let (mut w, _, dead) = meadow();
    let target = at(37);
    let sid = place_grave(&mut w, dead, target);
    set_wall(&mut w, true, target);
    let t = talker(&mut w, 31);
    let tick = w.meta.tick;
    w.agents[t].knowledge.note(
        Known::Structure(sid),
        target,
        tick,
        StructureKind::Grave as u16,
    );
    assert_eq!(look_option(&choose(&mut w)), None, "not known of before");
    warm_talk(&mut w, t);
    assert!(
        w.agents[0].knowledge.get(Known::Structure(sid)).is_some(),
        "told that a grave stands there"
    );
    assert!(
        lies(&w, 0).is_empty(),
        "nobody has said whose: {:?}",
        lies(&w, 0)
    );
    let c = choose(&mut w);
    assert_eq!(visit_option(&c), None, "the game fills in no name: {c:#?}");
    let look = look_option(&c).expect("they may go and look");
    assert!(look.contains(&target.to_string()), "{look}");
}

#[test]
fn a_teller_who_knows_the_grave_is_another_s_does_not_offer_it() {
    let (mut w, _, _) = meadow();
    let target = at(37);
    let other = w.spawn_agent(Species::Person, at(56));
    w.agents.iter_mut().find(|a| a.id == other).unwrap().alive = false;
    let sid = place_grave(&mut w, other, target);
    set_wall(&mut w, true, target);
    let t = talker(&mut w, 38);
    let tick = w.meta.tick;
    w.agents[t].knowledge.note(
        Known::Structure(sid),
        target,
        tick,
        StructureKind::Grave as u16,
    );
    an_hour_passes(&mut w);
    assert_eq!(lies(&w, t).len(), 1, "the teller has read it");
    warm_talk(&mut w, t);
    assert!(w.agents[0].knowledge.get(Known::Structure(sid)).is_none());
}

#[test]
fn someone_who_read_the_marker_tells_whose_grave_it_is_and_how_they_know() {
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, true, target);
    let t = talker(&mut w, 38);
    an_hour_passes(&mut w);
    warm_talk(&mut w, t);
    let l = lies(&w, 0);
    assert_eq!(l.len(), 1, "{l:?}");
    let teller = w.agents[t].name.clone();
    assert!(l[0].contains(&format!("told by {teller}")), "{l:?}");
    assert!(l[0].contains("read the marker"), "{l:?}");
    let c = choose(&mut w);
    let visit = visit_option(&c).expect("told whose it is, they may visit");
    assert!(visit.contains(&target.to_string()), "{visit}");
}

#[test]
fn being_told_whose_a_grave_is_helps_one_who_already_knew_the_marker() {
    // The mourner saw the marker later than the teller did, and never knew whose it was.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    let sid = place_grave(&mut w, dead, target);
    set_wall(&mut w, true, target);
    let t = talker(&mut w, 38);
    an_hour_passes(&mut w);
    let tick = w.meta.tick;
    w.agents[0].knowledge.note(
        Known::Structure(sid),
        target,
        tick,
        StructureKind::Grave as u16,
    );
    warm_talk(&mut w, t);
    assert!(visit_option(&choose(&mut w)).is_some());
}

#[test]
fn a_burial_is_known_to_those_who_dug_or_saw_it_and_told_on_by_them() {
    let (mut w, _, dead) = meadow();
    let target = at(37);
    w.agents[1].pos = target;
    let dug = talker(&mut w, 38);
    let saw = talker(&mut w, 40);
    set_wall(&mut w, true, target);
    let by = w.agents[dug].id;
    hf_sim::accounts::buried(&mut w, dead, EventId(1), EventId(2), Some(by));
    let sid = grave_id(&w);
    for (i, how) in [(dug, "dug the grave"), (saw, "saw the burial")] {
        assert!(w.agents[i].knowledge.get(Known::Structure(sid)).is_some());
        let l = lies(&w, i);
        assert_eq!(l.len(), 1, "{l:?}");
        assert!(l[0].contains(how), "{l:?}");
    }
    // The mourner, behind the wall, learned nothing of it.
    assert!(w.agents[0].knowledge.get(Known::Structure(sid)).is_none());
    assert!(lies(&w, 0).is_empty());
    let c = choose(&mut w);
    assert_eq!((visit_option(&c), look_option(&c)), (None, None));

    warm_talk(&mut w, dug);
    let l = lies(&w, 0);
    assert_eq!(l.len(), 1, "{l:?}");
    assert!(l[0].contains("dug the grave"), "{l:?}");
    let c = choose(&mut w);
    let visit = visit_option(&c).expect("a grave they were told of by the one who dug it");
    let place = w.graves[0].pos;
    assert!(visit.contains(&place.to_string()), "{visit}");

    // What they know, and how, is kept in a save.
    let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
    let back = save::decode(&bytes).unwrap().restore();
    assert_eq!(lies(&back, 0), lies(&w, 0));
}

#[test]
fn a_tile_dug_again_after_a_cave_in_is_known_for_whoever_lies_there_now() {
    // A cave-in takes a grave and its record (#2009), and someone else is buried on the tile.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    w.agents[1].pos = target;
    let saw = talker(&mut w, 40);
    let read = talker(&mut w, 38);
    hf_sim::accounts::buried(&mut w, dead, EventId(1), EventId(2), None);
    let place = w.graves[0].pos;
    for i in [saw, read] {
        assert!(knows_grave_of(&w, &w.agents[i], dead).is_some());
    }
    w.structures.retain(|s| s.pos != place);
    hf_sim::accounts::graves_taken(&mut w, place);
    let next = w.spawn_agent(Species::Person, place);
    let n = w.agents.iter().position(|a| a.id == next).unwrap();
    w.agents[n].alive = false;

    // One is there to see it; the other is asleep, and reads the new marker later.
    w.agents[read].activity = Activity::Sleeping {
        bed: None,
        until: u64::MAX,
    };
    let by = w.agents[saw].id;
    hf_sim::accounts::buried(&mut w, next, EventId(3), EventId(4), Some(by));
    assert_eq!(w.graves.last().unwrap().pos, place, "the same tile is dug");
    assert!(knows_grave_of(&w, &w.agents[saw], next).is_some());
    assert!(knows_grave_of(&w, &w.agents[read], next).is_none());
    w.agents[read].activity = Activity::Idle;
    an_hour_passes(&mut w);
    assert!(knows_grave_of(&w, &w.agents[read], next).is_some());
    // Each knows one grave there, not two.
    for i in [saw, read] {
        let known = &w.agents[i].graves_known;
        assert_eq!(known.iter().filter(|g| g.at == place).count(), 1);
    }
}

#[test]
fn the_words_of_a_marker_retold_name_the_grave() {
    // Told the marked grave's epitaph (How::Told + Said::Marked) naming the grave's tile.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, true, target);
    let tick = w.meta.tick;
    w.agents[0].accounts.push(Account {
        death: EventId(1),
        of: Some(dead),
        at: target,
        said: Said::Marked("Dead, who carried the load".into()),
        teller: None,
        how: How::Told,
        heard: tick,
        capture: None,
    });
    let c = choose(&mut w);
    let opt = visit_option(&c).expect("retold marked grave must be offered");
    assert!(opt.contains(&target.to_string()), "{opt}");
}

#[test]
fn guards_and_away_body_mourning_still_hold() {
    // Visit cooldown still suppresses a visible grave.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    let until = w.meta.tick + TICKS_PER_DAY;
    w.agents[0].work_cooldowns.insert(visit_key(dead), until);
    assert_eq!(visit_option(&choose(&mut w)), None);

    // Hunger guard still suppresses a visible grave.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    w.agents[0].needs.hunger = 0.2;
    assert_eq!(visit_option(&choose(&mut w)), None);

    // Away-body mourning (no grave) keeps the Mourning thought intact without offering a visit.
    let (mut w, _, _) = meadow();
    let since = w.agents[0].bereaved[0].since;
    w.meta.tick = since - since % TICKS_PER_DAY + TICKS_PER_DAY + 450;
    feel::step(&mut w);
    let now = w.meta.tick;
    let mourning = w.agents[0]
        .thoughts
        .list
        .iter()
        .find(|t| t.kind == ThoughtKind::Mourning && t.until > now)
        .map(|t| t.weight)
        .unwrap_or(0.0);
    assert!(
        mourning < 0.0,
        "away-body mourning thought must stay active"
    );
    assert_eq!(visit_option(&choose(&mut w)), None);
}
