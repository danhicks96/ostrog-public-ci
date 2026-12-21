use hf_sim::archives::{self, Medium};
use hf_sim::items::{ItemKind, ItemPlace};
use hf_sim::mind::{techniques::Learned, Skill, Technique, Trait};
use hf_sim::save::{self, snapshot::Snapshot};
use hf_sim::setup::WorldSetup;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::vocation::{self, Trade};
use hf_sim::{development, digest::digest, families, World};

fn world(seed: u64, years: u64) -> World {
    let mut s = WorldSetup::new(seed);
    s.realm_years = 0;
    s.history_years = 0;
    s.ancient_years = years;
    s.lifepaths = true;
    World::from_setup(&s)
}
fn adult(w: &mut World) -> usize {
    let i = w.agents.iter().position(families::present).unwrap();
    let a = &mut w.agents[i];
    a.age_scale = 1.;
    a.born = w.meta.tick as i64 - (25 * TICKS_PER_YEAR) as i64;
    a.techniques = Default::default();
    i
}
fn reload(w: &World) -> World {
    save::decode(&save::encode(&Snapshot::capture(w)).unwrap())
        .unwrap()
        .restore()
}
#[test]
fn generations_are_bounded_personal_and_replayable() {
    let mut w = world(7, u64::MAX);
    let h = &w.meta.lives.as_ref().unwrap().archives;
    assert_eq!(h.years, archives::MAX_YEARS);
    assert!(!h.copies.is_empty() && h.copies.len() <= 8);
    assert!(h.copies.values().filter(|&&k| h.works[k].sealed).count() <= 1);
    assert!(h.sources.is_empty());
    assert!(h.eras.iter().any(|e| e.end.is_some()));
    assert!(h.works.iter().any(|b| b.teacher.is_some()));
    for (k, b) in h.works.iter().enumerate() {
        assert!(b.wins >= 6 && b.wins <= b.trials);
        if let Some(n) = b.teacher {
            assert!(n < k && h.works[n].made < b.made);
            assert_eq!(h.works[n].technique, b.technique);
        }
        if let Some(id) = b.item {
            assert_eq!(h.copies[&id], k);
            assert!(w.meta.epoch - b.made < 24000 * TICKS_PER_YEAR);
        }
    }
    assert_eq!(digest(&w), digest(&world(7, archives::MAX_YEARS)));
    assert_ne!(
        archives::page(&w, "archives:0"),
        archives::page(&world(8, archives::MAX_YEARS), "archives:0")
    );
    let mut restored = reload(&w);
    for _ in 0..100 {
        w.step();
        restored.step();
    }
    assert_eq!(digest(&w), digest(&restored));
    assert!(world(7, 0).meta.lives.unwrap().archives.works.is_empty());
}
#[test]
fn a_seal_needs_a_reader_and_cannot_release_twice() {
    let mut w = world(7, 5000);
    let i = adult(&mut w);
    let h = &mut w.meta.lives.as_mut().unwrap().archives;
    let (&id, &k) = h.copies.first_key_value().unwrap();
    let b = &mut h.works[k];
    b.medium = Medium::Crystal;
    b.sealed = true;
    b.technique = Technique::Masonry;
    let ItemPlace::Ground(p) = w.items.iter().find(|it| it.id == id).unwrap().place else {
        panic!()
    };
    w.agents[i].pos = p.offset(5, 0, 0);
    assert_eq!(archives::read(&mut w, i, id), Some(false));
    assert!(w.meta.lives.as_ref().unwrap().archives.readings.is_empty());
    w.agents[i].pos = p;
    w.agents[i].traits.list = vec![Trait::Cautious];
    assert_eq!(archives::read(&mut w, i, id), Some(false));
    assert_eq!(archives::appetite(&w, &w.agents[i], id), 0.);
    w.agents[i].traits.list = vec![Trait::Curious];
    assert_eq!(archives::read(&mut w, i, id), Some(false));
    assert_eq!(
        w.meta.lives.as_ref().unwrap().archives.readings[&w.agents[i].id][&k],
        1
    );
    let n = w.agents.len();
    // Fork after the warning. The same reader with crossing knowledge
    // can retrieve the craft without disturbing the seal.
    let mut safe = reload(&w);
    safe.agents[i]
        .techniques
        .learn(Technique::ThinLore, Learned::Taught, 0.5, safe.meta.tick);
    for _ in 0..8 {
        safe.meta.tick += TICKS_PER_DAY;
        if archives::read(&mut safe, i, id) == Some(true) {
            break;
        }
    }
    assert!(safe.agents[i].techniques.knows(Technique::Masonry));
    assert_eq!(safe.agents.len(), n);
    assert!(safe.meta.lives.as_ref().unwrap().archives.works[k]
        .released
        .is_none());
    assert_eq!(
        safe.meta.lives.as_ref().unwrap().archives.sources[&safe.agents[i].id][&Technique::Masonry],
        k
    );
    for _ in 0..8 {
        w.meta.tick += TICKS_PER_DAY;
        if archives::read(&mut w, i, id) == Some(true) {
            break;
        }
    }
    assert!(w.agents[i].techniques.knows(Technique::Masonry));
    assert_eq!(w.agents.len(), n + 1);
    let mut w = reload(&w);
    assert_eq!(
        w.meta.lives.as_ref().unwrap().archives.works[k].released,
        Some(w.agents[n].id)
    );
    w.agents[i].techniques = Default::default();
    assert_eq!(archives::read(&mut w, i, id), Some(true));
    assert_eq!(w.agents.len(), n + 1);
}
#[test]
fn an_expert_consumes_clay_once_and_a_lost_copy_stops_teaching() {
    let mut w = world(8, 0);
    let i = adult(&mut w);
    w.meta.tick = w.meta.tick / TICKS_PER_DAY * TICKS_PER_DAY + 16 * TICKS_PER_HOUR;
    let a = &mut w.agents[i];
    a.activity = hf_sim::mind::Activity::Idle;
    a.needs.thirst = 1.;
    a.needs.rest = 1.;
    a.needs.hunger = 1.;
    a.techniques
        .learn(Technique::Masonry, Learned::Tried, 0.8, w.meta.tick);
    let p = a.pos;
    let clay = w.create_lone_item(ItemKind::Clay, 2, ItemPlace::Ground(p), 0.5, "test");
    archives::step(&mut w);
    assert!(w.meta.lives.as_ref().unwrap().archives.copies.is_empty());
    w.agents[i].techniques.list[0].wins = 16;
    let key = hf_sim::work::ResKey::Item(clay);
    assert!(w
        .reservations
        .acquire_all(w.agents[i].id, &[key], w.meta.tick + 100));
    archives::step(&mut w);
    assert!(w.meta.lives.as_ref().unwrap().archives.copies.is_empty());
    w.reservations.leases.remove(&key);
    archives::step(&mut w);
    w.meta.tick += TICKS_PER_DAY;
    archives::step(&mut w);
    let h = &w.meta.lives.as_ref().unwrap().archives;
    assert_eq!(h.works.len(), 1);
    assert_eq!(h.works[0].writer, Some(w.agents[i].id));
    assert_eq!(w.items.iter().find(|it| it.id == clay).unwrap().count, 1);
    let copy = h.works[0].item.unwrap();
    assert!(w.consume_item(copy, 1, "lost"));
    w.agents[i].techniques = Default::default();
    assert_ne!(archives::read(&mut w, i, copy), Some(true));
    assert!(archives::page(&w, "archives:0").contains("lost"));
}
#[test]
fn training_and_recovery_do_not_repay_lifetime_milestones() {
    let mut w = world(13, 0);
    let i = adult(&mut w);
    w.agents[i].genome.loci[hf_sim::genetics::locus::CURIOSITY] = 255;
    let dna = w.agents[i].genome.loci;
    let skill = Skill::Construction;
    w.agents[i].skills.practise(skill, 45.);
    for _ in 0..100 {
        vocation::credit(&mut w, i, Trade::Framer);
        vocation::credit(&mut w, i, Trade::Miner);
    }
    let g = w.agents[i].skills.growth.as_ref().unwrap();
    assert!(g.attributes[0].bought > 0);
    assert!(g.earned >= 10 && g.cost() > 20 && g.points < g.earned);
    let earned = g.earned;
    let level = w.agents[i].skills.level(skill);
    w.meta.tick = w.meta.tick / TICKS_PER_DAY * TICKS_PER_DAY;
    for _ in 0..2 * TICKS_PER_YEAR / TICKS_PER_DAY {
        w.meta.tick += TICKS_PER_DAY;
        development::step(&mut w);
    }
    let rusty = w.agents[i].skills.level(skill);
    assert!(rusty < level && rusty > 0.);
    assert!(w.agents[i].skills.growth.as_ref().unwrap().attributes[0].rust > 0.);
    let mut w = reload(&w);
    w.agents[i].skills.practise(skill, 20.);
    w.meta.tick += TICKS_PER_DAY;
    development::step(&mut w);
    assert!(w.agents[i].skills.level(skill) > rusty);
    assert_eq!(w.agents[i].skills.growth.as_ref().unwrap().earned, earned);
    assert_eq!(w.agents[i].genome.loci, dna);
}

#[test]
fn a_specialists_title_survives_dormancy_and_recovery() {
    let mut w = world(13, 0);
    let i = adult(&mut w);
    let a = &mut w.agents[i];
    a.genome.loci.fill(255);
    let s = Skill::Construction;
    let id = a.id;
    a.skills.states[s as usize].level = 4.0;
    for _ in 0..10 {
        vocation::credit(&mut w, i, Trade::Framer);
    }
    let class = w.meta.lives.as_ref().unwrap().careers[&id].class;
    assert!(class.is_some());
    let original = vocation::fit(&w, i, Trade::Framer);
    w.agents[i].skills.growth.as_mut().unwrap().tracks[s as usize].rust = 0.55;
    assert!(w.agents[i].skills.level(s) < 3.);
    let active = w.meta.lives.as_ref().unwrap().careers[&id].potential(&w.agents[i]);
    assert!(active.contains("dormant"));
    assert!(vocation::fit(&w, i, Trade::Framer) < original);
    w.agents[i].skills.practise(s, 50.);
    w.meta.tick = (w.meta.tick / TICKS_PER_DAY + 1) * TICKS_PER_DAY;
    development::step(&mut w);
    let c = &w.meta.lives.as_ref().unwrap().careers[&id];
    assert_eq!(class, c.class);
    assert!(!c.potential(&w.agents[i]).contains("dormant"));
    assert!(vocation::fit(&w, i, Trade::Framer) >= original);
}

// #1772: a bound book is read by eye and by light.

use hf_sim::body::{Part, PartState};
use hf_sim::ids::{ItemId, TilePos};

/// An adult with no craft stands over an unsealed bound book that teaches masonry, in the open.
fn book_at_hand() -> (World, usize, ItemId, TilePos) {
    let mut w = world(7, 5000);
    let i = adult(&mut w);
    w.agents[i].traits.list = vec![Trait::Curious];
    let h = &mut w.meta.lives.as_mut().unwrap().archives;
    let (&id, &k) = h.copies.first_key_value().unwrap();
    let b = &mut h.works[k];
    b.medium = Medium::Book;
    b.sealed = false;
    b.clarity = 100;
    b.technique = Technique::Masonry;
    let it = w.items.iter_mut().find(|it| it.id == id).unwrap();
    if let Some(s) = it.story.as_mut() {
        s.wear = 1.0;
    }
    let ItemPlace::Ground(p) = it.place else {
        panic!()
    };
    w.agents[i].pos = p;
    (w, i, id, p)
}

/// Read once a day for a week; whether any reading taught the craft, and the readings counted.
fn read_for_a_week(w: &mut World, i: usize, id: ItemId) -> (bool, usize) {
    let mut taught = false;
    for _ in 0..8 {
        w.meta.tick += TICKS_PER_DAY;
        if archives::read(w, i, id) == Some(true) {
            taught = true;
            break;
        }
    }
    let counted = w
        .meta
        .lives
        .as_ref()
        .unwrap()
        .archives
        .readings
        .get(&w.agents[i].id)
        .map_or(0, |m| m.values().map(|n| usize::from(*n)).sum());
    (taught, counted)
}

#[test]
fn a_sighted_reader_in_the_open_learns_from_a_book() {
    // Control, and the baseline the other arms are held against.
    let (mut w, i, id, _) = book_at_hand();
    let (taught, counted) = read_for_a_week(&mut w, i, id);
    assert!(taught && counted >= 1);
    assert!(w.agents[i].techniques.knows(Technique::Masonry));
}

#[test]
fn a_reader_with_no_eyes_learns_nothing_from_a_book_and_counts_no_reading() {
    let (mut w, i, id, _) = book_at_hand();
    w.agents[i].body.parts.insert(Part::EYE_L, PartState::Lost);
    w.agents[i].body.parts.insert(Part::EYE_R, PartState::Lost);
    let (taught, counted) = read_for_a_week(&mut w, i, id);
    assert!(!taught, "a page cannot be read without eyes");
    assert_eq!(counted, 0, "no attempt is counted either");
    assert!(!w.agents[i].techniques.knows(Technique::Masonry));
    assert_eq!(
        archives::appetite(&w, &w.agents[i], id),
        0.,
        "and nobody blind goes to a book"
    );
}

#[test]
fn a_reader_with_one_eye_left_still_reads() {
    let (mut w, i, id, _) = book_at_hand();
    w.agents[i].body.parts.insert(Part::EYE_L, PartState::Lost);
    assert!(read_for_a_week(&mut w, i, id).0);
}

#[test]
fn a_book_is_not_read_in_the_dark_and_is_read_once_there_is_light() {
    let (mut w, i, id, p) = book_at_hand();
    // The book and its reader far below the ground, with no light but their own eyes.
    let q = TilePos::new(p.x, p.y, w.grid.ground_z(p.x, p.y) - 2);
    w.items.iter_mut().find(|it| it.id == id).unwrap().place = ItemPlace::Ground(q);
    w.agents[i].pos = q;
    w.lights.clear();
    assert!(hf_sim::underground::dark(&w, q));
    let (taught, counted) = read_for_a_week(&mut w, i, id);
    assert!(!taught, "nobody reads in the dark");
    assert_eq!(counted, 0);
    // A lamp is lit beside them: the same reader, the same book.
    w.lights.push((q, 4., true));
    assert!(!hf_sim::underground::dark(&w, q));
    let (taught, _) = read_for_a_week(&mut w, i, id);
    assert!(taught, "once there is light it teaches");
    assert!(w.agents[i].techniques.knows(Technique::Masonry));
}

#[test]
fn a_crystal_is_not_a_page_and_is_read_without_the_eyes_a_book_wants() {
    // Control for "other media on their own terms": the same blind reader at a crystal.
    let (mut w, i, id, _) = book_at_hand();
    let h = &mut w.meta.lives.as_mut().unwrap().archives;
    let k = h.copies[&id];
    h.works[k].medium = Medium::Crystal;
    h.works[k].clarity = 100;
    w.agents[i].body.parts.insert(Part::EYE_L, PartState::Lost);
    w.agents[i].body.parts.insert(Part::EYE_R, PartState::Lost);
    let (_, counted) = read_for_a_week(&mut w, i, id);
    assert!(counted >= 1, "the crystal is still tried");
}
