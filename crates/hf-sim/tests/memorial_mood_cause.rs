//! A fey mood remembers kin who died only if the artisan knows of the death, and names only what
//! they learned of it (#1835). The cause list read the world's whole death log and the live
//! partner field: a child's death nobody saw or told them of gave an exact-cause remembrance,
//! while a spouse's death they witnessed, once the pairing was over, gave none.

use hf_sim::accounts::{Account, How, Said};
use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::items::{ItemKind as K, ItemPlace};
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::Material as M;
use hf_sim::World;

/// A plain settlement of six with no recorded past and nobody dead, a bench at home and marble
/// they all know of. The artisan is the first founder.
fn village(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 8;
    w.rebuild_caches();
    w.found_party(6);
    w.meta.autoplan = false;
    let home = w.communities[0].home;
    let id = w.alloc_structure_id();
    w.structures.push(Structure {
        id,
        kind: StructureKind::Workbench,
        pos: TilePos::new(home.x + 2, home.y, home.z),
        material: M::OAK,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    let at = home.offset(1, 1, 0);
    let marble = w.create_item_of(
        K::StoneBlock,
        M::MARBLE,
        4,
        ItemPlace::Ground(at),
        0.6,
        "test",
    );
    let tick = w.meta.tick;
    for a in w.agents.iter_mut().filter(|a| a.community.is_some()) {
        a.knowledge.note(
            hf_sim::mind::knowledge::Known::Item(marble),
            at,
            tick,
            K::StoneBlock as u16,
        );
    }
    w.ensure_nav();
    w
}

fn artisan(w: &World) -> usize {
    w.agents.iter().position(|a| a.community.is_some()).unwrap()
}

/// `kin` dies of `cause` at `dx` tiles east of the artisan, and the record flushes into the
/// culture log as a real death's does. Returns the death's row.
fn dies(w: &mut World, who: AgentId, dx: i32, cause: &str) -> hf_sim::ids::EventId {
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    let at = w.agents[artisan(w)].pos.offset(dx, 0, 0);
    w.agents[i].pos = at;
    hf_sim::systems::life::die(w, who, cause.into());
    hf_sim::systems::flush::step(w);
    hf_sim::systems::culture::observe(w);
    w.culture_log
        .iter()
        .rev()
        .find_map(|(id, _, k)| match k {
            hf_sim::events::EventKind::Died { agent, .. } if *agent == who => Some(*id),
            _ => None,
        })
        .expect("the death is in the culture log")
}

/// The artisan's grown child, alive.
fn child_of_artisan(w: &mut World) -> AgentId {
    let a = artisan(w);
    let at = w.agents[a].pos.offset(2, 0, 0);
    let id = w.spawn_agent(Species::Person, at);
    let ci = w.agents.iter().position(|x| x.id == id).unwrap();
    w.agents[ci].mother = Some(w.agents[a].id);
    let cid = w.agents[a].community;
    w.agents[ci].community = cid;
    w.agents[a].children.push(id);
    id
}

/// What a mood now would say, if the artisan is taken by one.
fn mood(w: &mut World) -> Option<String> {
    let a = artisan(w);
    assert!(w.agents[a].fey.is_none());
    hf_sim::systems::moods::take(w, a, 0).then(|| w.agents[a].fey.as_ref().unwrap().about.clone())
}

fn told(w: &World, death: hf_sim::ids::EventId, of: AgentId, said: Said) -> Account {
    Account {
        death,
        of: Some(of),
        at: w.agents[artisan(w)].pos,
        said,
        teller: Some(w.agents[artisan(w) + 1].id),
        how: How::Told,
        heard: w.meta.tick,
        capture: None,
    }
}

#[test]
fn a_child_who_died_in_sight_is_remembered_with_the_cause_they_saw() {
    // The control: witnessed two tiles away.
    let mut w = village(2984);
    let c = child_of_artisan(&mut w);
    let name = w.agents.iter().find(|a| a.id == c).unwrap().name.clone();
    dies(&mut w, c, 2, "fever");
    assert_eq!(
        mood(&mut w).as_deref(),
        Some(format!("remembering {name}, who died of fever").as_str())
    );
}

#[test]
fn a_child_who_died_out_of_sight_and_unreported_gives_no_remembrance() {
    let mut w = village(2984);
    let c = child_of_artisan(&mut w);
    dies(&mut w, c, 27, "fever");
    let a = artisan(&w);
    assert!(w.agents[a].accounts.is_empty(), "they heard nothing of it");
    assert_eq!(mood(&mut w), None, "an exact cause from nowhere");
}

#[test]
fn a_death_reported_to_them_is_named_only_as_they_were_told() {
    // Told that it was a sickness, whatever it was: no cause is named, as the report named
    // none (#1905). Told a darker version: no cause is named either.
    let mut w = village(2984);
    let c = child_of_artisan(&mut w);
    let name = w.agents.iter().find(|a| a.id == c).unwrap().name.clone();
    let death = dies(&mut w, c, 27, "fever");
    let a = artisan(&w);
    let acc = told(&w, death, c, Said::Sickness);
    w.agents[a].accounts.push(acc);
    assert_eq!(
        mood(&mut w).as_deref(),
        Some(format!("remembering {name}, who died here").as_str()),
        "told only that it was a sickness"
    );
    let mut w = village(2984);
    let c = child_of_artisan(&mut w);
    let death = dies(&mut w, c, 27, "fever");
    let a = artisan(&w);
    let acc = told(&w, death, c, Said::Cursed);
    w.agents[a].accounts.push(acc);
    let about = mood(&mut w).expect("a death they were told of");
    assert!(
        !about.contains("fever"),
        "the record's cause leaked: {about}"
    );
    assert!(about.contains("remembering"), "{about}");
}

#[test]
fn a_spouse_who_died_in_sight_is_remembered_after_the_pairing_ends() {
    let mut w = village(2984);
    let a = artisan(&w);
    let me = w.agents[a].id;
    let s = w.spawn_agent(Species::Person, w.agents[a].pos.offset(2, 0, 0));
    let si = w.agents.iter().position(|x| x.id == s).unwrap();
    w.agents[si].community = w.agents[a].community;
    w.agents[a].partner = Some(s);
    w.agents[si].partner = Some(me);
    assert_eq!(w.agents[a].partner, Some(s));
    let name = w.agents[si].name.clone();
    dies(&mut w, s, 2, "fever");
    assert_eq!(w.agents[a].partner, None, "the pairing is over");
    assert_eq!(
        mood(&mut w).as_deref(),
        Some(format!("remembering {name}, who died of fever").as_str())
    );
}

#[test]
fn a_spouse_who_died_out_of_sight_and_unreported_gives_no_remembrance() {
    let mut w = village(2984);
    let a = artisan(&w);
    let me = w.agents[a].id;
    let s = w.spawn_agent(Species::Person, w.agents[a].pos.offset(2, 0, 0));
    let si = w.agents.iter().position(|x| x.id == s).unwrap();
    w.agents[si].community = w.agents[a].community;
    w.agents[a].partner = Some(s);
    w.agents[si].partner = Some(me);
    dies(&mut w, s, 27, "fever");
    assert_eq!(mood(&mut w), None);
}

#[test]
fn no_death_and_an_old_death_give_no_mood() {
    // Controls: nobody dead; and a witnessed death after the forty days' window.
    let mut w = village(2984);
    assert_eq!(mood(&mut w), None);
    let c = child_of_artisan(&mut w);
    dies(&mut w, c, 2, "fever");
    w.meta.tick += 41 * TICKS_PER_DAY;
    assert_eq!(mood(&mut w), None);
}

// ---- #1905: a report keeps the vagueness it was told with ----

/// The mood of an artisan who was told, at the category `said`, of the death of their child of
/// `cause`; the child's name comes with it.
fn told_mood(cause: &str, said: Said, how: How) -> (String, String) {
    let mut w = village(2984);
    let c = child_of_artisan(&mut w);
    let name = w.agents.iter().find(|a| a.id == c).unwrap().name.clone();
    let death = dies(&mut w, c, 27, cause);
    let a = artisan(&w);
    let mut acc = told(&w, death, c, said);
    acc.how = how;
    w.agents[a].accounts.push(acc);
    (mood(&mut w).expect("a death they were told of"), name)
}

#[test]
fn generic_news_cannot_reveal_the_hidden_diagnosis() {
    let (fever, name) = told_mood("fever", Said::Sickness, How::Told);
    let (wound, other) = told_mood("a festering wound", Said::Sickness, How::Told);
    assert_eq!(name, other, "the same child in both worlds");
    assert_eq!(
        fever, wound,
        "the text changed with a cause nobody told them"
    );
    assert!(
        !fever.contains("fever") && !wound.contains("fester"),
        "{fever}"
    );
    assert_eq!(fever, format!("remembering {name}, who died here"));
}

#[test]
fn no_report_names_the_records_own_words() {
    for (cause, said) in [
        ("fever", Said::Sickness),
        ("starved", Said::Hunger),
        ("died of thirst", Said::Thirst),
        ("froze", Said::Cold),
        ("bled out", Said::Wounds),
        ("torn by a wolf", Said::Beast),
        ("old age", Said::Age),
    ] {
        let (about, name) = told_mood(cause, said, How::Told);
        assert_eq!(
            about,
            format!("remembering {name}, who died here"),
            "told of a death of {cause}"
        );
    }
}

#[test]
fn a_grave_read_does_not_name_it_either() {
    let (about, name) = told_mood("fever", Said::Sickness, How::Grave);
    assert_eq!(about, format!("remembering {name}, who died here"));
}

#[test]
fn what_they_saw_is_still_named_exactly() {
    // The control: the same two causes, seen from two tiles away.
    for cause in ["fever", "a festering wound"] {
        let mut w = village(2984);
        let c = child_of_artisan(&mut w);
        let name = w.agents.iter().find(|a| a.id == c).unwrap().name.clone();
        dies(&mut w, c, 2, cause);
        assert_eq!(
            mood(&mut w).as_deref(),
            Some(format!("remembering {name}, who died of {cause}").as_str())
        );
    }
}
