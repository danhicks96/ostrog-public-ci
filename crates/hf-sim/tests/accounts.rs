//! #452: a death becomes accounts that can differ and spread, and a grave a later person reads,
//! while the record of the death stays as it happened (docs/design-stories.md).

use hf_sim::accounts::{How, Said};
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Trait;
use hf_sim::save::{self, snapshot::Snapshot};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

fn valley(seed: u64, n: usize) -> (World, Vec<AgentId>) {
    let mut w = World::generate(seed, GenParams::default());
    w.flatten(2, 2, 120, 120, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(60, 60, 2);
    w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
    w.rebuild_caches();
    let ids = w.found_party(n);
    w.ensure_nav();
    for a in w.agents.iter_mut() {
        a.traits.list.clear();
        a.beliefs = Default::default();
    }
    (w, ids)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

fn put(w: &mut World, id: AgentId, x: i32, y: i32) {
    let i = idx(w, id);
    let p = w.grid.surface(x, y);
    w.agents[i].pos = p;
    w.agents[i].activity = hf_sim::mind::Activity::Idle;
}

fn died_row(w: &World, id: AgentId) -> (hf_sim::ids::EventId, String) {
    w.events
        .pending
        .iter()
        .find_map(|e| match &e.kind {
            EventKind::Died { agent, cause } if *agent == id => Some((e.id, cause.clone())),
            _ => None,
        })
        .expect("the death is on record")
}

#[test]
fn those_who_saw_a_death_hold_it_true_and_nobody_else_holds_it() {
    let (mut w, ids) = valley(4521, 4);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 63, 60);
    put(&mut w, ids[2], 95, 95);
    put(&mut w, ids[3], 62, 61);
    let child = idx(&w, ids[3]);
    w.agents[child].born = (w.meta.tick - TICKS_PER_DAY) as i64;
    hf_sim::systems::life::die(&mut w, ids[0], "fever".into());
    let (row, cause) = died_row(&w, ids[0]);
    assert_eq!(cause, "fever");
    let near = &w.agents[idx(&w, ids[1])].accounts;
    assert_eq!(near.len(), 1, "the one beside them saw it");
    assert_eq!(near[0].death, row);
    assert_eq!(near[0].said, Said::Sickness);
    assert_eq!(near[0].how, How::Saw);
    assert!(
        w.agents[idx(&w, ids[2])].accounts.is_empty(),
        "one across the valley did not see it and holds nothing"
    );
    assert!(
        w.agents[child].accounts.is_empty(),
        "a child keeps no account of it"
    );
}

/// Tell `t`'s account to `l` until it is told (talk passes it half the time), at later ticks.
fn tell_until(w: &mut World, t: AgentId, l: AgentId) {
    for _ in 0..64 {
        let (i, j) = (idx(w, t), idx(w, l));
        hf_sim::accounts::on_talk(w, i, j);
        if !w.agents[j].accounts.is_empty() {
            return;
        }
        w.meta.tick += 1;
    }
    panic!("never told");
}

#[test]
fn a_telling_keeps_its_teller_can_drift_and_never_changes_the_record() {
    let (mut w, ids) = valley(4522, 12);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    for (k, id) in ids.iter().enumerate().skip(2) {
        put(&mut w, *id, 100, 20 + k as i32 * 3);
    }
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    let (row, _) = died_row(&w, ids[0]);
    // The witness is cautious: they tell it darker, sometimes.
    let wi = idx(&w, ids[1]);
    w.agents[wi].traits.list = vec![Trait::Cautious];
    let mut versions = Vec::new();
    for l in &ids[2..] {
        tell_until(&mut w, ids[1], *l);
        let acc = w.agents[idx(&w, *l)].accounts[0].clone();
        assert_eq!(acc.death, row, "the telling points at the row");
        assert_eq!(acc.teller, Some(ids[1]), "and at who told it");
        assert_eq!(acc.how, How::Told);
        versions.push(acc.said);
    }
    assert!(versions.contains(&Said::Fell), "some were told it true");
    assert!(
        versions.contains(&Said::Killed),
        "and in some tellings the fall became a killing: {versions:?}"
    );
    // The listeners hold different versions; the record still says what happened.
    let (_, cause) = died_row(&w, ids[0]);
    assert_eq!(cause, "fell");
    assert_eq!(
        w.agents[idx(&w, ids[0])].death.as_deref(),
        Some("fell"),
        "the dead's own record is unchanged"
    );
    // The feed tells a changed telling as that teller's, not as what happened.
    let changed = w
        .events
        .pending
        .iter()
        .find(|e| matches!(e.kind, EventKind::AccountTold { changed: true, .. }))
        .expect("a changed telling is in the feed")
        .clone();
    let line = hf_sim::view::narrate::line(&w, &changed);
    assert!(line.starts_with("In "), "{line}");
    assert!(line.contains("'s telling to "), "{line}");
}

#[test]
fn only_one_who_holds_a_dark_account_is_uneasy_at_the_place() {
    let (mut w, ids) = valley(4523, 4);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    put(&mut w, ids[2], 100, 30);
    put(&mut w, ids[3], 100, 40);
    hf_sim::systems::life::die(&mut w, ids[0], "torn apart in the night".into());
    let at = w.agents[idx(&w, ids[0])].pos;
    // Make the witness's own account a taking, as if a fearful teller had told it them.
    let wi = idx(&w, ids[1]);
    w.agents[wi].accounts[0].said = Said::Taken;
    tell_until(&mut w, ids[1], ids[2]);
    let now = w.meta.tick;
    for id in [ids[2], ids[3]] {
        let i = idx(&w, id);
        w.agents[i].memories.consolidate(now, false, false);
    }
    let told = &w.agents[idx(&w, ids[2])];
    let other = &w.agents[idx(&w, ids[3])];
    assert_eq!(
        told.accounts[0].said,
        Said::Taken,
        "a taking stays a taking"
    );
    assert!(
        told.memories.aversion(at, now, false) > 0.0,
        "told that something took them there, they are uneasy there"
    );
    assert_eq!(
        other.memories.aversion(at, now, false),
        0.0,
        "one who was never told it is not"
    );
}

#[test]
fn a_grave_is_read_by_one_who_came_after_and_the_reading_can_be_wrong() {
    let (mut w, ids) = valley(4524, 6);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    for (k, id) in ids.iter().enumerate().skip(2) {
        put(&mut w, *id, 90, 20 + k as i32 * 3);
    }
    let cid = w.agents[idx(&w, ids[1])].community.unwrap();
    for a in w.agents.iter_mut() {
        a.rite = hf_sim::realm::culture::Rite::Bury;
    }
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    let (row, _) = died_row(&w, ids[0]);
    assert!(hf_sim::systems::rites::lay_to_rest(
        &mut w,
        ids[0],
        cid,
        Some(ids[1]),
        false
    ));
    assert_eq!(
        w.graves.len(),
        1,
        "buried where they lay, they have a grave"
    );
    let g = w.graves[0].clone();
    assert_eq!(g.death, row);
    assert!(w
        .structures
        .iter()
        .any(|s| s.pos == g.pos && s.kind == hf_sim::structures::StructureKind::Grave));
    // Two who came later and never knew them stand by it; one is cautious.
    w.meta.tick += TICKS_PER_DAY;
    for (k, id) in [ids[4], ids[5]].iter().enumerate() {
        let i = idx(&w, *id);
        w.agents[i].came = w.meta.tick - TICKS_PER_HOUR;
        w.agents[i].relationships.clear();
        w.agents[i].pos = g.pos.offset(k as i32 + 1, 0, 0);
        w.agents[i].pos = w.grid.surface(w.agents[i].pos.x, w.agents[i].pos.y);
        if k == 1 {
            w.agents[i].traits.list = vec![Trait::Cautious];
        }
    }
    // One who knew them stands there too, and reads nothing new.
    let knew = idx(&w, ids[2]);
    w.agents[knew].pos = w.grid.surface(g.pos.x, g.pos.y + 1);
    w.meta.tick -= w.meta.tick % TICKS_PER_HOUR;
    hf_sim::accounts::step(&mut w);
    let plain = &w.agents[idx(&w, ids[4])].accounts;
    let fearful = &w.agents[idx(&w, ids[5])].accounts;
    assert_eq!(plain.len(), 1);
    assert_eq!(plain[0].how, How::Grave);
    // #1743: the one who buried them marked the grave, so even a reader who never knew them
    // now learns the name and what the burier wrote them as known for.
    assert_eq!(plain[0].of, Some(ids[0]), "a marked grave names its dead");
    assert_eq!(plain[0].at, g.pos, "the reading names its evidence");
    assert_eq!(plain[0].death, g.death);
    let words = g.words.clone().expect("the burier marked the grave");
    assert_eq!(plain[0].said, Said::Marked(words.clone()));
    assert_eq!(
        fearful[0].said,
        Said::Marked(words),
        "a marked grave is read true, fearful or not"
    );
    assert!(w.agents[knew].accounts.is_empty());
    // #1743: the marked grave already told them who it was, so being told the same death
    // afterwards adds nothing more.
    for _ in 0..16 {
        let (i, j) = (idx(&w, ids[1]), idx(&w, ids[4]));
        hf_sim::accounts::on_talk(&mut w, i, j);
        w.meta.tick += 1;
    }
    let still = &w.agents[idx(&w, ids[4])].accounts;
    assert_eq!(
        still.len(),
        1,
        "already named by the grave, nothing more to be told"
    );
    // The grave's hover gives the record, then what is said and by whom.
    let note = hf_sim::accounts::note(&w, g.pos).unwrap();
    assert!(note.contains("The record: fell."), "{note}");
    assert!(note.contains("Said: "), "{note}");
}

/// #1743: the one who buries a person marks the grave with the dead's name and their
/// strongest skill, and a newcomer standing by it later reads that back; a grave with no
/// words (dug with no one to write it) still only lets them guess "someone".
#[test]
fn a_marked_grave_tells_a_newcomer_who_lies_there() {
    let (mut w, ids) = valley(4524, 6);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    for (k, id) in ids.iter().enumerate().skip(2) {
        put(&mut w, *id, 90, 20 + k as i32 * 3);
    }
    let cid = w.agents[idx(&w, ids[1])].community.unwrap();
    for a in w.agents.iter_mut() {
        a.rite = hf_sim::realm::culture::Rite::Bury;
    }
    // The dead held a trained skill: this is the "known for" stand-in (#1201 does not exist
    // yet) that the burier writes on the grave.
    let di = idx(&w, ids[0]);
    w.agents[di]
        .skills
        .practise(hf_sim::mind::skills::Skill::Hauling, 500.0);
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    assert!(hf_sim::systems::rites::lay_to_rest(
        &mut w,
        ids[0],
        cid,
        Some(ids[1]),
        false
    ));
    assert_eq!(w.graves.len(), 1);
    let g = w.graves[0].clone();
    let dead_name = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .name
        .clone();
    let words = g.words.clone().expect("the burier wrote on the grave");
    assert!(words.starts_with(&dead_name), "{words}");
    assert!(words.contains("carried the load"), "{words}");

    // A newcomer who never knew them stands by the marked grave and reads it.
    w.meta.tick += TICKS_PER_DAY;
    let ni = idx(&w, ids[4]);
    w.agents[ni].came = w.meta.tick - TICKS_PER_HOUR;
    w.agents[ni].relationships.clear();
    w.agents[ni].pos = g.pos.offset(1, 0, 0);
    w.agents[ni].pos = w.grid.surface(w.agents[ni].pos.x, w.agents[ni].pos.y);
    w.meta.tick -= w.meta.tick % TICKS_PER_HOUR;
    hf_sim::accounts::step(&mut w);
    let acc = &w.agents[idx(&w, ids[4])].accounts;
    assert_eq!(acc.len(), 1);
    assert_eq!(acc[0].of, Some(ids[0]), "the marked grave names its dead");
    assert_eq!(acc[0].said, Said::Marked(words));

    // A grave dug with no one to write it (buried in_absence) carries no words, and a reader
    // still can only say someone lies there.
    w.graves[0].words = None;
    w.agents[ni].accounts.clear();
    // OST-165: a grave already read stays read, so forget the reading to read it afresh.
    w.agents[ni].graves_read.clear();
    w.meta.tick += TICKS_PER_HOUR;
    hf_sim::accounts::step(&mut w);
    let acc = &w.agents[idx(&w, ids[4])].accounts;
    assert_eq!(acc.len(), 1, "the unmarked grave is still read");
    assert_eq!(acc[0].of, None, "no name without words on the grave");
    assert_eq!(acc[0].said, Said::Unknown);
}

#[test]
fn accounts_and_graves_survive_a_save() {
    let (mut w, ids) = valley(4525, 4);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    let cid = w.agents[idx(&w, ids[1])].community.unwrap();
    for a in w.agents.iter_mut() {
        a.rite = hf_sim::realm::culture::Rite::Bury;
    }
    hf_sim::systems::life::die(&mut w, ids[0], "froze".into());
    hf_sim::systems::rites::lay_to_rest(&mut w, ids[0], cid, Some(ids[1]), false);
    let bytes = save::encode(&Snapshot::capture(&w)).unwrap();
    let back = save::decode(&bytes).unwrap().restore();
    assert_eq!(back.graves, w.graves);
    assert_eq!(
        back.agents[idx(&back, ids[1])].accounts,
        w.agents[idx(&w, ids[1])].accounts
    );
    assert!(!back.graves.is_empty());
}

/// OST-165: the reading of a grave outlives the account of it, so forgetting what they
/// believe of the death does not send a person back to read the same stone every few weeks.
#[test]
fn a_grave_is_read_once_even_when_its_account_is_forgotten() {
    let (mut w, ids) = valley(4524, 5);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    for (k, id) in ids.iter().enumerate().skip(2) {
        put(&mut w, *id, 90, 20 + k as i32 * 3);
    }
    let cid = w.agents[idx(&w, ids[1])].community.unwrap();
    for a in w.agents.iter_mut() {
        a.rite = hf_sim::realm::culture::Rite::Bury;
    }
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    assert!(hf_sim::systems::rites::lay_to_rest(
        &mut w,
        ids[0],
        cid,
        Some(ids[1]),
        false
    ));
    let g = w.graves[0].clone();
    w.meta.tick += TICKS_PER_DAY;
    let r = idx(&w, ids[4]);
    w.agents[r].came = w.meta.tick - TICKS_PER_HOUR;
    w.agents[r].relationships.clear();
    let p = g.pos.offset(1, 0, 0);
    w.agents[r].pos = w.grid.surface(p.x, p.y);
    w.meta.tick -= w.meta.tick % TICKS_PER_HOUR;
    let reads = |w: &World| {
        w.events
            .pending
            .iter()
            .filter(|e| matches!(&e.kind, EventKind::GraveRead { agent, .. } if *agent == ids[4]))
            .count()
    };
    hf_sim::accounts::step(&mut w);
    assert_eq!(reads(&w), 1, "the newcomer reads the grave once");
    // Thirty told accounts of other deaths push the reading out of what they keep.
    w.agents[r].accounts.clear();
    for _ in 0..30 {
        w.agents[r].accounts.push(hf_sim::accounts::Account {
            death: hf_sim::ids::EventId(u32::MAX),
            of: None,
            at: g.pos,
            said: Said::Unknown,
            teller: None,
            how: How::Told,
            heard: w.meta.tick,
            capture: None,
        });
    }
    w.agents[r].accounts.retain(|x| x.death != g.death);
    for _ in 0..10 {
        w.meta.tick += TICKS_PER_HOUR;
        hf_sim::accounts::step(&mut w);
    }
    assert_eq!(
        reads(&w),
        1,
        "standing there longer gives no second reading"
    );
}

#[test]
fn a_small_child_is_not_told_of_a_death() {
    // OST-512: an adult holding an account talks over and over with a baby and with a ten-year-old
    // (grown at heart, here a grown stand-in); only the older one is told.
    let (mut w, ids) = valley(4530, 6);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    for (k, id) in ids.iter().enumerate().skip(2) {
        put(&mut w, *id, 100, 20 + k as i32 * 3);
    }
    for id in &ids[1..] {
        let i = idx(&w, *id);
        w.agents[i].born = -30 * hf_sim::time::TICKS_PER_YEAR as i64;
    }
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    assert!(
        !w.agents[idx(&w, ids[1])].accounts.is_empty(),
        "set up: the witness holds it"
    );
    // ids[2] is a newborn; ids[3] is grown.
    let baby = idx(&w, ids[2]);
    w.agents[baby].born = w.meta.tick as i64;
    for _ in 0..80 {
        let (t, b, g) = (idx(&w, ids[1]), idx(&w, ids[2]), idx(&w, ids[3]));
        hf_sim::accounts::on_talk(&mut w, t, b);
        hf_sim::accounts::on_talk(&mut w, t, g);
        w.meta.tick += 1;
    }
    assert!(
        w.agents[idx(&w, ids[2])].accounts.is_empty(),
        "a baby is not told of a death"
    );
    assert!(
        !w.agents[idx(&w, ids[3])].accounts.is_empty(),
        "a grown person is"
    );
}

/// OST-228: one who saw a death goes to find the partner and tells them, before anyone near
/// them hears it. A witness by the dead, the partner 20 tiles off and three others near the
/// witness (out of sight range of the death): the partner holds the account before any of the
/// three. Guards against accounts passing only in whatever talk comes next (#316: on seed 8 a
/// partner away from the death heard of it five days on, after 24 others).
#[test]
fn kin_are_told_first() {
    let (mut w, ids) = valley(2281, 6);
    let (dead, witness, partner) = (ids[0], ids[1], ids[2]);
    let others = [ids[3], ids[4], ids[5]];
    // Nobody is kin of anybody but the two partners.
    for a in w.agents.iter_mut() {
        a.partner = None;
        a.mother = None;
        a.father = None;
        a.children.clear();
        a.former.clear();
    }
    let (di, pi) = (idx(&w, dead), idx(&w, partner));
    w.agents[di].partner = Some(partner);
    w.agents[pi].partner = Some(dead);
    put(&mut w, dead, 60, 60);
    put(&mut w, witness, 62, 60);
    put(&mut w, partner, 62, 80);
    put(&mut w, others[0], 70, 58);
    put(&mut w, others[1], 70, 62);
    put(&mut w, others[2], 72, 60);
    // Well fed and rested; the witness and the three would all welcome a talk.
    for a in w.agents.iter_mut() {
        a.needs.hunger = 0.9;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.warmth = 1.0;
        a.needs.comfort = 1.0;
        a.needs.social = 0.2;
    }
    hf_sim::systems::life::die(&mut w, dead, "fever".into());
    let (row, _) = died_row(&w, dead);
    let holds = |w: &World, id: AgentId| {
        w.agents[idx(w, id)]
            .accounts
            .iter()
            .any(|x| x.death == row && x.of == Some(dead))
    };
    assert!(holds(&w, witness), "the witness saw it");
    assert!(!holds(&w, partner), "the partner did not see it");
    for o in others {
        assert!(!holds(&w, o), "the three near the witness did not see it");
    }
    let mut told = None;
    let mut first_other = None;
    let mut news = None;
    for t in 0..(4 * TICKS_PER_HOUR) {
        w.step();
        news = news.or_else(|| {
            w.last_events
                .iter()
                .find(|e| matches!(e.kind, EventKind::BrokeTheNews { kin, .. } if kin == partner))
                .cloned()
        });
        if told.is_none() && holds(&w, partner) {
            told = Some(t);
        }
        if first_other.is_none() && others.iter().any(|o| holds(&w, *o)) {
            first_other = Some(t);
        }
        if told.is_some() {
            break;
        }
    }
    let told = told.expect("the partner was told within four hours");
    assert!(
        first_other.is_none_or(|o| o > told),
        "the partner was told (tick {told}) before any of the three ({first_other:?})"
    );
    let acc = w.agents[idx(&w, partner)]
        .accounts
        .iter()
        .find(|x| x.death == row)
        .unwrap()
        .clone();
    assert_eq!(acc.teller, Some(witness), "by the one who saw it");
    assert_eq!(acc.said, Said::Sickness, "as it was seen");
    let news = news.expect("the telling is on record");
    let line = hf_sim::view::narrate::line(&w, &news);
    assert!(line.contains(" found "), "{line}");
    assert!(line.ends_with(" was dead."), "{line}");
}

/// OST-228 (#316): a death nobody saw is still carried to the partner. Nobody is within sight
/// of the dead, the partner is far off; whoever comes to lay the dead to rest finds the body and
/// holds the account, and the partner holds it within the day (census seeds 1 and 4: no
/// witness, and the partner never heard).
#[test]
fn the_one_who_lays_the_dead_to_rest_carries_the_news() {
    let (mut w, ids) = valley(2282, 4);
    let (dead, partner) = (ids[0], ids[1]);
    for a in w.agents.iter_mut() {
        a.partner = None;
        a.mother = None;
        a.father = None;
        a.children.clear();
        a.former.clear();
    }
    let (di, pi) = (idx(&w, dead), idx(&w, partner));
    w.agents[di].partner = Some(partner);
    w.agents[pi].partner = Some(dead);
    put(&mut w, dead, 30, 30);
    put(&mut w, partner, 100, 100);
    put(&mut w, ids[2], 100, 98);
    put(&mut w, ids[3], 98, 100);
    for a in w.agents.iter_mut() {
        a.needs.hunger = 0.9;
        a.needs.thirst = 1.0;
        a.needs.rest = 1.0;
        a.needs.warmth = 1.0;
        a.needs.comfort = 1.0;
        a.needs.social = 0.2;
    }
    hf_sim::systems::life::die(&mut w, dead, "fever".into());
    let (row, _) = died_row(&w, dead);
    let holds = |w: &World, id: AgentId| {
        w.agents[idx(w, id)]
            .accounts
            .iter()
            .any(|x| x.death == row && x.of == Some(dead))
    };
    assert!(
        ids.iter().all(|&id| !holds(&w, id)),
        "nobody saw it, so nobody holds it"
    );
    let mut told = None;
    for t in 0..TICKS_PER_DAY {
        w.step();
        if told.is_none() && holds(&w, partner) {
            told = Some(t);
        }
    }
    assert!(told.is_some(), "the partner heard within the day");
    assert!(
        ids.iter().skip(1).any(|&id| w.agents[idx(&w, id)]
            .accounts
            .iter()
            .any(|x| x.death == row && x.teller.is_none())),
        "someone laid them to rest and holds it first-hand"
    );
}

// #1766: a name-only epitaph, retold, does not stand in for an eyewitness's account of how.

fn account(
    death: hf_sim::ids::EventId,
    of: AgentId,
    said: Said,
    how: How,
) -> hf_sim::accounts::Account {
    hf_sim::accounts::Account {
        death,
        of: Some(of),
        at: TilePos::new(60, 60, 2),
        said,
        teller: None,
        how,
        heard: 0,
        capture: None,
    }
}

/// Four adults of a camp: the dead (alive for the staging), an eyewitness holding how they
/// died, a reader who read the grave's words, and a third who holds nothing. The death's id is
/// returned with their indices.
fn epitaph_camp(seed: u64) -> (World, hf_sim::ids::EventId, [usize; 4]) {
    let (mut w, ids) = valley(seed, 4);
    let death = hf_sim::ids::EventId(7_001);
    let ix = [
        idx(&w, ids[0]),
        idx(&w, ids[1]),
        idx(&w, ids[2]),
        idx(&w, ids[3]),
    ];
    let tick = w.meta.tick;
    for &i in &ix {
        w.agents[i].born = tick as i64 - 25 * hf_sim::time::TICKS_PER_YEAR as i64;
    }
    for (k, id) in ids.iter().enumerate() {
        put(&mut w, *id, 60 + k as i32, 60);
    }
    let dead = w.agents[ix[0]].id;
    w.agents[ix[1]]
        .accounts
        .push(account(death, dead, Said::Wounds, How::Saw));
    w.agents[ix[2]].accounts.push(account(
        death,
        dead,
        Said::Marked("Name, who carried the load".into()),
        How::Grave,
    ));
    (w, death, ix)
}

/// `t` and `l` talk for up to `n` ticks, one talk a tick.
fn talk(w: &mut World, t: usize, l: usize, n: u64) {
    for _ in 0..n {
        hf_sim::accounts::on_talk(w, t, l);
        w.meta.tick += 1;
    }
}

#[test]
fn a_third_who_was_told_only_the_epitaph_still_learns_how_from_the_eyewitness() {
    let (mut w, death, [dead, witness, reader, third]) = epitaph_camp(4524);
    // The reader passes the epitaph on; the third has seen no grave.
    talk(&mut w, reader, third, 64);
    let held: Vec<_> = w.agents[third]
        .accounts
        .iter()
        .filter(|a| a.death == death)
        .collect();
    assert_eq!(held.len(), 1, "the epitaph reached them");
    assert!(held[0].said.is_marked());
    // Then the eyewitness talks to them.
    talk(&mut w, witness, third, 128);
    let held: Vec<_> = w.agents[third]
        .accounts
        .iter()
        .filter(|a| a.death == death)
        .collect();
    assert!(
        held.iter()
            .any(|a| a.said == Said::Wounds && a.of == Some(w.agents[dead].id)),
        "the cause came through: {:?}",
        held.iter().map(|a| a.said.clone()).collect::<Vec<_>>()
    );
    assert!(
        held.iter().any(|a| a.said.is_marked()),
        "the epitaph they were told is still theirs"
    );
}

#[test]
fn the_eyewitness_tells_one_who_holds_nothing_or_an_unmarked_grave() {
    // Controls: no grave at all, and a grave read with no words on it.
    let (mut w, death, [_, witness, _, third]) = epitaph_camp(4524);
    talk(&mut w, witness, third, 128);
    assert!(w.agents[third]
        .accounts
        .iter()
        .any(|a| a.death == death && a.said == Said::Wounds));
    let (mut w, death, [dead, witness, _, third]) = epitaph_camp(4524);
    let id = w.agents[dead].id;
    w.agents[third].accounts.push(hf_sim::accounts::Account {
        of: None,
        ..account(death, id, Said::Unknown, How::Grave)
    });
    talk(&mut w, witness, third, 128);
    assert!(
        w.agents[third]
            .accounts
            .iter()
            .any(|a| a.death == death && a.said == Said::Wounds),
        "an unmarked grave names nobody, so it never blocked"
    );
}

#[test]
fn an_epitaph_is_not_passed_to_one_who_already_holds_how_or_an_epitaph() {
    // Controls: the dedupe that was there stays. A third who holds the cause is not told the
    // epitaph, and one who holds an epitaph is not told it twice.
    let (mut w, death, [dead, _, reader, third]) = epitaph_camp(4524);
    let id = w.agents[dead].id;
    w.agents[third]
        .accounts
        .push(account(death, id, Said::Wounds, How::Told));
    talk(&mut w, reader, third, 128);
    assert_eq!(
        w.agents[third]
            .accounts
            .iter()
            .filter(|a| a.death == death)
            .count(),
        1
    );
    let (mut w, death, [dead, _, reader, third]) = epitaph_camp(4524);
    let id = w.agents[dead].id;
    w.agents[third].accounts.push(account(
        death,
        id,
        Said::Marked("Name, who carried the load".into()),
        How::Grave,
    ));
    talk(&mut w, reader, third, 128);
    assert_eq!(
        w.agents[third]
            .accounts
            .iter()
            .filter(|a| a.death == death)
            .count(),
        1
    );
}

/// #1796: one person dies at (60, 60) with another beside them to bury them. `stage` changes the
/// ground round the body (given its tile) first. Returns the world and the body's tile.
fn buried_after(stage: impl FnOnce(&mut World, TilePos)) -> (World, TilePos) {
    let (mut w, ids) = valley(7331, 3);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    put(&mut w, ids[2], 90, 20);
    let body = w.agents[idx(&w, ids[0])].pos;
    let cid = w.agents[idx(&w, ids[1])].community.unwrap();
    for a in w.agents.iter_mut() {
        a.rite = hf_sim::realm::culture::Rite::Bury;
    }
    stage(&mut w, body);
    hf_sim::systems::life::die(&mut w, ids[0], "fell".into());
    assert!(hf_sim::systems::rites::lay_to_rest(
        &mut w,
        ids[0],
        cid,
        Some(ids[1]),
        false
    ));
    (w, body)
}

fn shallow(w: &mut World, at: TilePos) {
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    w.grid.set(
        at,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER),
        },
    );
}

fn deep(w: &mut World, at: TilePos) {
    use hf_sim::world::{Material, Shape, Tile, TileFlags};
    w.grid.set(
        at,
        Tile {
            material: Material::WATER,
            shape: Shape::Floor,
            flags: TileFlags(TileFlags::WATER | TileFlags::DEEP),
        },
    );
}

fn grave_of(w: &World) -> Option<TilePos> {
    w.graves.first().map(|g| g.pos)
}

/// The controls: dry open ground takes the grave where the body lies; a roof over it moves the
/// grave to the nearest open tile.
#[test]
fn a_grave_is_dug_where_the_body_lies_on_dry_ground_and_not_under_a_roof() {
    let (w, body) = buried_after(|_, _| {});
    assert_eq!(grave_of(&w), Some(body));
    let (w, body) = buried_after(|w, at| {
        w.roofs.insert(
            at,
            hf_sim::building::Roof {
                material: hf_sim::world::Material::WOOD,
                quality: 0.7,
                built: 0,
                snow: 0.0,
            },
        );
    });
    let at = grave_of(&w).expect("a grave on the next open tile");
    assert_ne!(at, body);
    assert_eq!(at.dist(body), 1);
}

/// #1796: a body in shallow water, dry land one tile off, is buried on the dry land.
#[test]
fn a_body_in_shallow_water_is_buried_on_the_dry_bank() {
    let (w, body) = buried_after(shallow);
    let at = grave_of(&w).expect("the bank takes the grave");
    assert_ne!(at, body);
    assert!(!w.grid.get(at).is_water(), "not in water at {at:?}");
    assert_eq!(at.dist(body), 1);
}

/// #1796: in deep water with a shallow ring round, the grave is on the dry bank beyond the ring.
#[test]
fn a_body_in_deep_water_is_buried_on_the_bank_beyond_the_shallows() {
    let (w, body) = buried_after(|w, at| {
        deep(w, at);
        for (dx, dy) in [
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 0),
            (1, 0),
            (-1, 1),
            (0, 1),
            (1, 1),
        ] {
            shallow(w, at.offset(dx, dy, 0));
        }
    });
    let at = grave_of(&w).expect("the dry bank takes the grave");
    assert!(!w.grid.get(at).is_water(), "not in water at {at:?}");
    assert_eq!(at.dist(body), 2);
}

/// #1796: a doorway is walked through, not dug in.
#[test]
fn a_body_in_a_doorway_is_buried_beside_it() {
    use hf_sim::world::{Material, Tile, TileFlags};
    let (w, body) = buried_after(|w, at| {
        let mut door = Tile::solid(Material::WOOD);
        door.flags = TileFlags(TileFlags::DOOR);
        w.grid.set(at, door);
    });
    let at = grave_of(&w).expect("a grave beside the door");
    assert_ne!(at, body);
    assert!(!w.grid.get(at).flags.has(TileFlags::DOOR));
    assert_eq!(at.dist(body), 1);
}

/// #1796: with nothing but water within two tiles of the body there is no soil grave to make.
#[test]
fn no_grave_is_made_in_the_water_when_there_is_no_dry_ground_in_range() {
    let (w, _) = buried_after(|w, at| {
        for dy in -2..=2 {
            for dx in -2..=2 {
                shallow(w, at.offset(dx, dy, 0));
            }
        }
    });
    assert!(w.graves.is_empty(), "{:?}", grave_of(&w));
    assert!(!w
        .structures
        .iter()
        .any(|s| s.kind == hf_sim::structures::StructureKind::Grave));
}

/// OST-455: a death seen and told truly as a drowning warns the one who holds it of the place.
#[test]
fn a_drowning_seen_makes_the_place_feared_as_well_as_the_rumour_does() {
    let (mut w, ids) = valley(4522, 3);
    put(&mut w, ids[0], 60, 60);
    put(&mut w, ids[1], 62, 60);
    put(&mut w, ids[2], 95, 95);
    let at = w.agents[idx(&w, ids[0])].pos;
    hf_sim::systems::life::die(&mut w, ids[0], "drowned through the ice".into());
    let now = w.meta.tick;
    for id in [ids[1], ids[2]] {
        let i = idx(&w, id);
        w.agents[i].memories.consolidate(now, false, false);
    }
    let seer = &w.agents[idx(&w, ids[1])];
    assert_eq!(seer.accounts[0].said, Said::Drowned);
    assert!(seer.memories.aversion(at, now, false) > 0.0);
    let far = &w.agents[idx(&w, ids[2])];
    assert_eq!(far.memories.aversion(at, now, false), 0.0);
}
