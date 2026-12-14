use hf_sim::agents::{Childhood, Species};
use hf_sim::save::{self, snapshot::Snapshot};
use hf_sim::setup::WorldSetup;
use hf_sim::time::{TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::vocation::{self, Career, Job, Trade::*, PATHS, TRADES};
use hf_sim::{families, species, World};
use std::collections::BTreeSet;

fn colony() -> (World, usize, usize) {
    let mut s = WorldSetup::new(77);
    s.realm_years = 0;
    s.history_years = 0;
    s.lifepaths = true;
    let mut w = World::from_setup(&s);
    let ids: Vec<_> = w
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| families::present(a))
        .map(|(i, _)| i)
        .collect();
    let (i, j) = (ids[0], ids[1]);
    w.agents[i].partner = Some(w.agents[j].id);
    w.agents[j].partner = Some(w.agents[i].id);
    w.agents[j].community = w.agents[i].community;
    for k in [i, j] {
        let a = &mut w.agents[k];
        a.age_scale = 1.0;
        a.born = w.meta.tick as i64 - (25 * TICKS_PER_YEAR) as i64;
        a.needs.rest = 1.0;
    }
    (w, i, j)
}
fn reload(w: &World) -> World {
    save::decode(&save::encode(&Snapshot::capture(w)).unwrap())
        .unwrap()
        .restore()
}

#[test]
fn every_job_can_be_chosen_and_remembers_its_own_xp() {
    let (w, i, _) = colony();
    let mut seen = BTreeSet::new();
    for job in vocation::jobs() {
        assert!(seen.insert(job.code()));
        let mut c = Career::default();
        for _ in 0..3 {
            for t in [job.first, job.second] {
                c.record(&w.agents[i], w.meta.tick, t);
            }
        }
        assert_eq!(c.job, Some(job));
        assert!(c.xp[&job.code()] > 0);
        assert_eq!(Job::new(job.second, job.first), job);
    }
    assert!(seen.len() > 1000);
    assert_eq!(vocation::rank(12, 4), (3, 0, 16));
}
#[test]
fn every_class_and_branch_requires_both_stats_and_real_work() {
    let (mut w, i, _) = colony();
    let a = &mut w.agents[i];
    for (k, path) in PATHS.iter().enumerate() {
        let focus = *TRADES.iter().find(|t| t.skill() == path.focus).unwrap();
        for (b, (s, _)) in path.branches.iter().enumerate() {
            let side = *TRADES.iter().find(|t| t.skill() == *s).unwrap();
            let mut c = Career::default();
            a.genome.loci.fill(128);
            for st in &mut a.skills.states {
                st.level = 10.0;
            }
            for _ in 0..12 {
                c.record(a, w.meta.tick, focus);
            }
            assert_eq!(c.class, None);
            a.genome.loci.fill(255);
            a.skills.states[path.focus as usize].level = 3.9;
            c.record(a, w.meta.tick, focus);
            assert_eq!(c.class, None);
            a.skills.states[path.focus as usize].level = 4.0;
            for _ in 0..6 {
                c.record(a, w.meta.tick, focus);
            }
            assert_eq!(c.class, Some(k as u8));
            for _ in 0..4 {
                c.record(a, w.meta.tick, side);
            }
            assert_eq!(c.branch, None);
            c.record(a, w.meta.tick, side);
            assert_eq!(c.branch, Some(b as u8));
        }
    }
}
#[test]
fn every_people_has_a_timed_birth_and_a_dependent_child() {
    let (mut w, i, j) = colony();
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    let peoples = (0..species::library().len())
        .map(|x| species::SpeciesId(x as u16))
        .chain((0..w.generated.len()).map(|x| species::SpeciesId(species::GENERATED + x as u16)));
    for sp in peoples {
        for k in [i, j] {
            let id = w.agents[k].id;
            species::give(&mut w, id, sp, None);
            let parent = &mut w.agents[k];
            parent.needs.rest = 1.0;
            parent.born =
                w.meta.tick as i64 - (parent.fertile_years().start * TICKS_PER_YEAR) as i64;
        }
        let prior = w.agents.len();
        assert!(families::conceive(&mut w, a, b), "{sp:?}");
        assert!(!families::conceive(&mut w, b, a));
        let p = w.meta.lives.as_ref().unwrap().expecting[0].clone();
        let [lo, hi] = w.kind(sp).life.litter;
        assert!((lo..=hi).contains(&p.babies));
        w.meta.tick = (p.due - 1) / TICKS_PER_HOUR * TICKS_PER_HOUR;
        families::step(&mut w);
        assert_eq!(w.agents.len(), prior);
        w.meta.tick += TICKS_PER_HOUR;
        families::step(&mut w);
        families::step(&mut w);
        assert_eq!(w.agents.len(), prior + p.babies as usize);
        let baby = &w.agents[prior];
        assert_eq!(baby.species, Species::Person);
        assert_eq!(baby.people, sp);
        assert_eq!(baby.childhood(w.meta.tick), Some(Childhood::Infant));
        let id = baby.id;
        vocation::credit(&mut w, prior, Porter);
        assert!(!w.meta.lives.as_ref().unwrap().careers.contains_key(&id));
        w.agents[prior].needs.social = 0.1;
        families::step(&mut w);
        assert!(w.agents[prior].needs.social > 0.1, "{sp:?}");
        w.agents[prior].needs.social = 0.1;
        for person in &mut w.agents {
            person.needs.rest = 0.2;
        }
        families::step(&mut w);
        assert_eq!(w.agents[prior].needs.social, 0.1);
    }
}
#[test]
fn saves_preserve_work_and_due_date_and_death_prevents_delivery() {
    let (mut w, i, j) = colony();
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    for _ in 0..8 {
        vocation::credit(&mut w, i, Glass);
    }
    assert!(families::conceive(&mut w, a, b));
    let mut copy = reload(&w);
    let p = &w.meta.lives.as_ref().unwrap().expecting[0];
    let l = copy.meta.lives.as_ref().unwrap();
    assert_eq!(l.expecting[0].due, p.due);
    assert_eq!(l.careers[&a].work[&Glass], 8);
    copy.meta.tick = p.due.div_ceil(TICKS_PER_HOUR) * TICKS_PER_HOUR;
    copy.agents
        .iter_mut()
        .find(|x| x.id == p.carrier)
        .unwrap()
        .alive = false;
    families::step(&mut copy);
    assert!(copy.meta.lives.unwrap().expecting.is_empty());
    assert_eq!(copy.agents.len(), w.agents.len());
}

#[test]
fn a_laid_clutch_can_pass_to_the_surviving_partner() {
    let (mut w, i, j) = colony();
    let sp = species::by_key("screeling").unwrap();
    for k in [i, j] {
        let id = w.agents[k].id;
        species::give(&mut w, id, sp, None);
        w.agents[k].born = w.meta.tick as i64 - (10 * TICKS_PER_YEAR) as i64;
    }
    let (a, b) = (w.agents[i].id, w.agents[j].id);
    assert!(families::conceive(&mut w, a, b));
    let p = w.meta.lives.as_ref().unwrap().expecting[0].clone();
    w.meta.tick =
        (p.conceived + (p.due - p.conceived) / 2).div_ceil(TICKS_PER_HOUR) * TICKS_PER_HOUR;
    families::step(&mut w);
    assert!(w.meta.lives.as_ref().unwrap().expecting[0].laid);
    w.agents[i].alive = false;
    let prior = w.agents.len();
    w.meta.tick = p.due.div_ceil(TICKS_PER_HOUR) * TICKS_PER_HOUR;
    families::step(&mut w);
    assert_eq!(w.agents.len(), prior + p.babies as usize);
    assert_eq!(w.agents[prior].pos, w.agents[j].pos);
}
#[test]
fn work_credit_and_selection_survive_a_running_save() {
    let (mut w, i, _) = colony();
    for _ in 0..4 {
        vocation::credit(&mut w, i, Porter);
    }
    let id = w.agents[i].id;
    assert!(w.meta.lives.as_ref().unwrap().careers[&id].work.is_empty());
    let mut copy = reload(&w);
    for world in [&mut w, &mut copy] {
        for _ in 0..14 {
            vocation::credit(world, i, Porter);
        }
        let c = &world.meta.lives.as_ref().unwrap().careers[&id];
        assert_eq!(c.work[&Porter], 3);
        assert_eq!(c.job, Some(Job::new(Porter, Porter)));
    }
    for _ in 0..1600 {
        w.step();
        copy.step();
    }
    assert_eq!(hf_sim::digest::digest(&w), hf_sim::digest::digest(&copy));
}

#[test]
fn exceptional_stat_pairs_are_rare_even_before_training() {
    let (mut w, i, _) = colony();
    let mut rng = hf_sim::rng::stream(42, &[577]);
    let a = &mut w.agents[i];
    let mut eligible = 0;
    for _ in 0..10000 {
        a.genome = hf_sim::genetics::Genome::random(&mut rng);
        if PATHS.iter().any(|p| p.exceptional(a)) {
            eligible += 1;
        }
    }
    println!("{eligible} of 10000 random genomes have specialist potential");
    assert!((200..700).contains(&eligible));
}

#[test]
fn a_specialist_changes_work_fit_and_production_only_in_their_disciplines() {
    let (mut w, i, _) = colony();
    let a = &mut w.agents[i];
    a.genome.loci.fill(255);
    for st in &mut a.skills.states {
        st.level = 6.0;
        st.aptitude = 1.0;
    }
    let mut control = reload(&w);
    let base = vocation::fit(&w, i, Framer);
    let food = vocation::fit(&w, i, Cook);
    for _ in 0..13 {
        vocation::credit(&mut w, i, Framer);
    }
    assert!(vocation::fit(&w, i, Framer) > base);
    assert_eq!(vocation::fit(&w, i, Cook), food);
    let mut produced = [0, 0];
    for (k, world) in [&mut control, &mut w].into_iter().enumerate() {
        for _ in 0..100 {
            produced[k] += vocation::extra(world, i, hf_sim::work::DesignationKind::Chop, 1);
        }
    }
    assert!(produced[1] > produced[0]);
    let before = vocation::fit(&w, i, Potter);
    for _ in 0..5 {
        vocation::credit(&mut w, i, Saw);
    }
    // Pottery shares the branch's skill, even though it isn't part of this job.
    assert!(vocation::fit(&w, i, Potter) > before);
    assert_eq!(vocation::fit(&w, i, Cook), food);
    w.meta.lives = None;
    assert_eq!(vocation::fit(&w, i, Framer), 1.0);
}

#[test]
fn one_credit_can_change_both_occupation_and_specialization() {
    for branch in [false, true] {
        let (mut w, i, _) = colony();
        let id = w.agents[i].id;
        w.agents[i].genome.loci.fill(255);
        for skill in &mut w.agents[i].skills.states {
            skill.level = 10.0;
        }
        let (last, job, title, reason) = if branch {
            // Five off-focus credits, but only the last makes Smith a leading trade.
            for t in [Mason; 8]
                .into_iter()
                .chain([Smith, Smith, Saw, Saw])
                .chain([Mason; 5])
            {
                vocation::credit(&mut w, i, t);
            }
            (Smith, Job::new(Mason, Smith), "Glyph architect", "Crafting")
        } else {
            for t in [Mason; 5].into_iter().chain([Logger, Logger]) {
                vocation::credit(&mut w, i, t);
            }
            (Logger, Job::new(Mason, Logger), "Runewright", "aptitude")
        };
        let before = &w.meta.lives.as_ref().unwrap().careers[&id];
        assert_eq!(before.job, Some(Job::new(Mason, Mason)));
        let prior_xp = before.xp.values().sum::<u64>();
        let mut copy = reload(&w);
        let mut lines = Vec::new();
        for world in [&mut w, &mut copy] {
            world.events.drain();
            vocation::credit(world, i, last);
            let events = world.events.drain();
            assert_eq!(events.len(), 1);
            assert_eq!(events[0].tick, world.meta.tick);
            let line = hf_sim::view::narrate::line(world, &events[0]);
            assert!(line.contains(&job.name()) && line.contains(title), "{line}");
            assert!(line.contains("repeated") && line.contains(reason), "{line}");
            let mut chronicle = hf_sim::chronicle::Chronicle::in_memory().unwrap();
            chronicle.record(&events).unwrap();
            let history = hf_sim::view::history::major(world, &chronicle, 2).unwrap();
            assert_eq!(history.len(), 1);
            assert_eq!(history[0].2, line);
            lines.push(line);
            let c = &world.meta.lives.as_ref().unwrap().careers[&id];
            assert_eq!(c.xp.values().sum::<u64>(), prior_xp + 1);
            let sheet = c.potential(&world.agents[i]);
            assert!(sheet.contains(&job.name()) && sheet.contains(title));
            assert_eq!(
                reload(world).meta.lives.unwrap().careers[&id].describe(),
                c.describe()
            );
            vocation::credit(world, i, last);
            assert!(world.events.pending.is_empty());
        }
        assert_eq!(lines[0], lines[1]);
    }
}

#[test]
fn ordinary_work_and_ineligible_workers_do_not_invent_promotions() {
    let (mut w, i, _) = colony();
    let id = w.agents[i].id;
    w.agents[i].genome.loci.fill(128);
    w.events.drain();
    for _ in 0..8 {
        vocation::credit(&mut w, i, Mason);
    }
    let events = w.events.drain();
    assert_eq!(events.len(), 1);
    let line = hf_sim::view::narrate::line(&w, &events[0]);
    assert!(line.contains("took up the work of a Mason, returned to that work repeatedly"));
    assert!(!line.contains("Runewright"));
    w.agents[i].born = w.meta.tick as i64;
    for _ in 0..3 {
        vocation::credit(&mut w, i, Logger);
    }
    assert!(w.events.pending.is_empty());
    assert!(!w.meta.lives.as_ref().unwrap().careers[&id]
        .work
        .contains_key(&Logger));
    w.agents[i].born -= (25 * TICKS_PER_YEAR) as i64;
    w.meta.lives = None;
    for _ in 0..8 {
        vocation::credit(&mut w, i, Mason);
    }
    assert!(w.events.pending.is_empty());
    assert!(w.meta.lives.is_none());
}
