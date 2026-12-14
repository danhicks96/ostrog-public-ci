//! OST-1508. Daily JSON lines for the job_observations opening.
//! cargo run --release -p hf-sim --example career_census -- 7 30 ordinary
//! Modes: ordinary, shortage, control, silent. Optional fourth argument: reload day.
//! Only staged modes receive a day-three delivery. Shortage also loses loose meals
//! at founding. Neither mode assigns work. Counts are credits, not hours.
use hf_sim::{
    agents::Species,
    crossing::Premise,
    digest::digest,
    ids::AgentId,
    items::{ItemKind, ItemPlace},
    policy::DecisionPolicy,
    save::{self, snapshot::Snapshot},
    setup::WorldSetup,
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    vocation::{trade, Trade},
    work::ResKey,
    World,
};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
struct Day {
    hours: u32,
    hungry: u32,
    without_credit: u32,
    // A posting that passes the initial claim filters is only a possible offer.
    // Visibility, route, skill, supplies and willingness remain unknown.
    postings: BTreeMap<Trade, u32>,
    changes: Vec<(u64, Option<u16>)>,
}

#[derive(Default)]
struct Census {
    people: BTreeSet<AgentId>,
    totals: BTreeMap<AgentId, u64>,
    jobs: BTreeMap<AgentId, Option<u16>>,
    day: BTreeMap<AgentId, Day>,
}

impl Census {
    fn observe(&mut self, w: &World, elapsed: u64) {
        if let Some(lives) = &w.meta.lives {
            for (&id, c) in &lives.careers {
                self.people.insert(id);
                let job = c.job.map(|j| j.code());
                let last = self.jobs.entry(id).or_default();
                if *last != job {
                    self.day
                        .entry(id)
                        .or_default()
                        .changes
                        .push((w.tick(), job));
                    *last = job;
                }
            }
        }
        if !elapsed.is_multiple_of(TICKS_PER_HOUR) {
            return;
        }
        for a in w
            .agents
            .iter()
            .chain(&w.overworld.away)
            .filter(|a| a.species == Species::Person)
        {
            self.people.insert(a.id);
        }
        let prior = std::mem::take(&mut self.totals);
        for a in &w.agents {
            if !a.alive || a.species != Species::Person || a.is_child(w.tick()) {
                continue;
            }
            let row = self.day.entry(a.id).or_default();
            row.hours += 1;
            if let Some(lives) = &w.meta.lives {
                let total = lives
                    .careers
                    .get(&a.id)
                    .map_or(0, |c| c.work.values().sum());
                self.totals.insert(a.id, total);
                let last = prior.get(&a.id).copied();
                row.without_credit += u32::from(last == Some(total));
            }
            row.hungry += u32::from(a.needs.hunger < 0.3);
            let mut offered = BTreeSet::new();
            for d in &w.designations {
                if d.done
                    || d.failures > 12
                    || !w.reservations.is_free_for(ResKey::Designation(d.id), a.id)
                    || (d.community.is_some() && d.community != a.community)
                    || (d.owner.is_some() && d.owner != Some(a.id))
                    || a.work_cooldowns.get(&d.id.0).is_some_and(|t| *t > w.tick())
                {
                    continue;
                }
                offered.insert(trade(d.kind));
            }
            for t in offered {
                *row.postings.entry(t).or_default() += 1;
            }
        }
    }
    fn report(&mut self, w: &World, day: u64) {
        for &id in &self.people {
            let local = w.agents.iter().find(|a| a.id == id);
            let person = local.or_else(|| w.overworld.away.iter().find(|a| a.id == id));
            let status = match person {
                None => "absent",
                Some(a) if !a.alive => "dead",
                Some(_) if local.is_none() => "away",
                Some(a) if a.is_child(w.tick()) => "child",
                Some(_) => "adult",
            };
            let career = w.meta.lives.as_ref().and_then(|l| l.careers.get(&id));
            let row = self.day.remove(&id).unwrap_or_default();
            println!(
                "{}",
                json!({
                    "day":day, "tick":w.tick(), "id":id, "status":status,
                    "community":person.and_then(|a|a.community),
                    "local_adult_hours":row.hours,"hungry_hours":row.hungry,
                    "open_order_hours":(row.hours>0).then_some(row.postings),
                    "hours_without_credit":(row.hours>0 && w.meta.lives.is_some()).then_some(row.without_credit),
                    "job":career.and_then(|c|c.job.map(|j|j.name())),
                    "changes":row.changes,
                    "credits":career.map(|c|&c.work),"xp":career.map(|c|&c.xp),
                    "class":career.and_then(|c|c.class),"branch":career.and_then(|c|c.branch),
                })
            );
        }
    }
}
fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let seed = args.next().unwrap_or("7".into()).parse()?;
    let days: u64 = args.next().unwrap_or("30".into()).parse()?;
    let mode = args.next().unwrap_or("ordinary".into());
    let reload: Option<u64> = args.next().map(|x| x.parse()).transpose()?;
    anyhow::ensure!(matches!(
        mode.as_str(),
        "ordinary" | "control" | "shortage" | "silent"
    ));
    anyhow::ensure!(
        days > 0
            && days <= u64::MAX / TICKS_PER_DAY
            && reload.is_none_or(|n| n > 0 && n <= days)
            && args.next().is_none()
    );
    let mut setup = WorldSetup::new(seed);
    setup.history_years = 0;
    setup.realm_years = 0;
    setup.lifepaths = true;
    setup.premise = Premise::MissingSeven;
    let mut w = World::from_setup(&setup);
    w.policy = DecisionPolicy::enhanced();
    let mut withheld = 0;
    if mode == "shortage" {
        let meals: Vec<_> = w
            .items
            .iter()
            .filter(|x| x.kind == ItemKind::Meal && matches!(x.place, ItemPlace::Ground(_)))
            .map(|x| (x.id, x.count))
            .collect();
        for (id, n) in meals {
            if w.consume_item(id, n, "scenario") {
                withheld += n;
            }
        }
        anyhow::ensure!(withheld > 0, "no loose meals in this opening");
    }
    println!(
        "{}",
        json!({"seed":seed,"days":days,"mode":mode,"reload":reload,"withheld":withheld,"policy":w.policy,"lifepaths":true})
    );
    let mut census = Census::default();
    if mode != "silent" {
        census.observe(&w, 0);
        census.day.clear();
    }
    for day in 1..=days {
        if day == 3 && matches!(mode.as_str(), "control" | "shortage") {
            w.drop_item(ItemKind::Meal, 24, w.meta.founding_site);
        }
        for t in 1..=TICKS_PER_DAY {
            w.step();
            if mode != "silent" {
                census.observe(&w, t);
            }
        }
        if mode != "silent" {
            census.report(&w, day);
        }
        if reload == Some(day) {
            w = save::decode(&save::encode(&Snapshot::capture(&w))?)?.restore();
        }
    }
    println!("{}", json!({"digest":digest(&w)}));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hf_sim::vocation::{credit, Job, Trade::*};

    fn opening(enabled: bool) -> World {
        let mut setup = WorldSetup::new(7);
        setup.history_years = 0;
        setup.realm_years = 0;
        setup.lifepaths = enabled;
        setup.premise = Premise::MissingSeven;
        World::from_setup(&setup)
    }

    #[test]
    fn reporting_retains_the_switch_and_the_return() {
        let mut w = opening(true);
        let id = w.agents[0].id;
        let mut c = Census::default();
        c.observe(&w, 0);
        assert!(!c.jobs.contains_key(&id));
        for t in [Cook, Gatherer].into_iter().cycle().take(6) {
            credit(&mut w, 0, t);
            c.observe(&w, 1);
        }
        assert_eq!(c.jobs[&id], Some(Job::new(Cook, Gatherer).code()));
        for t in [Gatherer, Cook] {
            for _ in 0..32 {
                credit(&mut w, 0, t);
                c.observe(&w, 1);
            }
            assert_eq!(c.jobs[&id], Some(Job::new(t, t).code()));
        }
        let career = &w.meta.lives.as_ref().unwrap().careers[&id];
        assert_eq!(career.xp.values().sum::<u64>(), 70);
        assert!(career.xp[&Job::new(Cook, Gatherer).code()] > 0);
        assert_eq!(career.work[&Gatherer], 35);
        assert_eq!(c.day[&id].changes.len(), 5);
    }

    #[test]
    fn observe_only_awarded_credits_across_a_reload() {
        let mut w = opening(true);
        let id = w.agents[0].id;
        let mut c = Census::default();
        c.observe(&w, 0);
        for _ in 0..5 {
            credit(&mut w, 0, Porter);
        }
        c.observe(&w, TICKS_PER_HOUR);
        assert_eq!(c.day[&id].without_credit, 1);
        w = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
            .unwrap()
            .restore();
        for t in [Porter, Speaker, Speaker] {
            credit(&mut w, 0, t);
        }
        c.observe(&w, 2 * TICKS_PER_HOUR);
        assert_eq!(c.day[&id].without_credit, 1);
        assert_eq!(c.jobs[&id], None);
        assert_eq!(
            w.meta.lives.as_ref().unwrap().careers[&id].work,
            BTreeMap::from([(Porter, 1), (Speaker, 1)])
        );
    }

    #[test]
    fn observation_never_creates_a_career_or_changes_the_world() {
        for enabled in [true, false] {
            let mut w = opening(enabled);
            let mut c = Census::default();
            let mut control = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
                .unwrap()
                .restore();
            for t in 1..=TICKS_PER_HOUR {
                w.step();
                control.step();
                c.observe(&w, t);
            }
            assert_eq!(digest(&w), digest(&control));
            if !enabled {
                assert!(c.jobs.is_empty() && c.totals.is_empty());
            }
        }
    }
}
