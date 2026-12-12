//! One isolated experiment arm. For paired sweeps see tools/autonomy.py.
//! Each run prints one JSON object. No observer here writes to the simulation.
use anyhow::{ensure, Context, Result};
use hf_sim::agents::Species;
use hf_sim::digest::digest;
use hf_sim::events::{Event, EventKind as E};
use hf_sim::ids::{AgentId, EventId, ItemId};
use hf_sim::policy::DecisionPolicy;
use hf_sim::world::gen::GenParams;
use hf_sim::World;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

#[derive(Clone, Serialize)]
struct Link {
    tick: u64,
    event: EventId,
    kind: &'static str,
    people: Vec<AgentId>,
}

impl Link {
    fn from_event(e: &Event) -> Self {
        Self {
            tick: e.tick,
            event: e.id,
            kind: e.kind_name(),
            people: e.participants(),
        }
    }
}

// A shared actor and chronological order alone are insufficient to infer a cause.
// Keep bounded witnesses linked by explicit prior event, death, or food-stack ID.
#[derive(Default)]
struct Witnesses {
    recent: BTreeMap<EventId, Vec<Link>>,
    food: BTreeMap<ItemId, Vec<Link>>,
    deaths: BTreeMap<AgentId, Link>,
    lessons: BTreeMap<(AgentId, String), Vec<Link>>,
    examples: Vec<Value>,
    participants: BTreeSet<AgentId>,
    longest: usize,
    three_person: u64,
}

fn trim<K: Ord, V>(index: &mut BTreeMap<K, V>) {
    if index.len() > 8192 {
        index.pop_first();
    }
}

impl Witnesses {
    fn observe(&mut self, e: &Event) {
        let cause = hf_sim::view::causes::cause_of(&e.kind);
        let mut path = cause
            .and_then(|id| self.recent.get(&id))
            .cloned()
            .unwrap_or_default();
        path.push(Link::from_event(e));
        if path.len() > 8 {
            path.remove(0);
        }
        if let Some(id) = cause.filter(|_| path.len() > 1) {
            self.record("recorded cause", id.0, &path);
        }
        self.recent.insert(e.id, path);
        trim(&mut self.recent);
        match &e.kind {
            E::Died { agent, .. } => {
                self.deaths.insert(*agent, Link::from_event(e));
                trim(&mut self.deaths);
            }
            E::BrokeTheNews { dead, .. } | E::AccountTold { dead, .. } => {
                if let Some(d) = self.deaths.get(dead) {
                    self.record("death reported", dead.0, &[d.clone(), Link::from_event(e)]);
                }
            }
            E::Taught {
                teacher,
                pupil,
                craft,
            }
            | E::LearnedByWatching {
                from: teacher,
                agent: pupil,
                technique: craft,
            } => {
                let mut links = self
                    .lessons
                    .get(&(*teacher, craft.clone()))
                    .cloned()
                    .unwrap_or_default();
                links.push(Link::from_event(e));
                if links.len() > 8 {
                    links.remove(0);
                }
                if links.len() > 1 {
                    self.record(craft, teacher.0, &links);
                }
                self.lessons.insert((*pupil, craft.clone()), links);
                trim(&mut self.lessons);
            }
            E::Foraged { item, .. } | E::Cooked { item, .. } => {
                self.food.insert(*item, vec![Link::from_event(e)]);
                trim(&mut self.food);
            }
            E::Hauled { item, .. } => {
                if let Some(links) = self.food.get_mut(item) {
                    if links.len() == 7 {
                        links.remove(1);
                    }
                    links.push(Link::from_event(e));
                }
            }
            E::Ate {
                item: Some(item), ..
            } => {
                if let Some(mut links) = self.food.get(item).cloned() {
                    links.push(Link::from_event(e));
                    self.record("food stack", item.0, &links);
                }
            }
            _ => {}
        }
    }

    fn record(&mut self, family: &str, id: u32, links: &[Link]) {
        self.longest = self.longest.max(links.len());
        if links
            .iter()
            .flat_map(|l| &l.people)
            .collect::<BTreeSet<_>>()
            .len()
            >= 3
        {
            self.three_person += 1;
            if self.examples.len() < 5 {
                self.participants
                    .extend(links.iter().flat_map(|l| l.people.iter().copied()));
                self.examples
                    .push(json!({"family":family, "id":id,"links": links}));
            }
        }
    }
}

#[derive(Default, Serialize)]
struct SnapshotStats {
    alive: u64,
    switches: u64,
    hunger_zero: u64,
    skills_xp: f64,
    lessons: usize,
    techniques: usize,
    practiced_wins: u64,
    practiced_losses: u64,
    confirmations: u64,
    contradictions: u64,
    remembered: usize,
    problems_resolved: u64,
    problems_failed: u64,
    accepted: u64,
    refused: u64,
    fulfilled: u64,
    lapsed: u64,
    taught: u64,
    learned: u64,
}

fn stats(w: &World) -> SnapshotStats {
    let mut s = SnapshotStats::default();
    for a in w.agents.iter().filter(|a| a.species == Species::Person) {
        s.switches += u64::from(a.switches);
        s.accepted += u64::from(a.cooperation.accepted);
        s.refused += u64::from(a.cooperation.refused);
        s.fulfilled += u64::from(a.cooperation.fulfilled);
        s.lapsed += u64::from(a.cooperation.lapsed);
        s.taught += u64::from(a.cooperation.taught);
        s.learned += u64::from(a.cooperation.learned);
        if !a.alive {
            continue;
        }
        s.alive += 1;
        s.hunger_zero += u64::from(a.needs.hunger <= 0.0);
        s.skills_xp += a.skills.states.iter().map(|x| f64::from(x.xp)).sum::<f64>();
        s.lessons += a.learning.lessons.len();
        s.techniques += a.techniques.list.len();
        for known in &a.techniques.list {
            s.practiced_wins += u64::from(known.wins);
            s.practiced_losses += u64::from(known.losses);
        }
        for l in &a.learning.lessons {
            s.confirmations += u64::from(l.confirmations);
            s.contradictions += u64::from(l.contradictions);
        }
        s.remembered += a.knowledge.map.len();
        for problem in &a.problems.records {
            use hf_sim::mind::problems::ProblemStatus;
            s.problems_resolved += u64::from(problem.status == ProblemStatus::Resolved);
            s.problems_failed += u64::from(problem.status == ProblemStatus::Failed);
        }
    }
    s
}

fn share(n: u64, d: u64) -> Option<f64> {
    (d > 0).then(|| n as f64 / d as f64)
}

fn choices(w: &World) -> Value {
    let m = &w.autonomy_metrics;
    let k = &w.knowing;
    let unseen =
        [k.talk, k.tend, k.forage, k.eat_item].map(|x| json!({"seen":x.seen,"unseen":x.unseen}));
    json!({
        "decisions":m.decisions, "generated":m.generated, "eligible":m.eligible,
        "selected":m.selected, "committed":m.committed, "completed":m.completed,
        "failed":m.failed, "interrupted":m.interrupted, "resumed":m.resumed,
        "pursuit":m.pursuit, "personal":m.personal, "switched":m.switched, "explored":m.explored,
        "terms":m.terms,"pivotal":m.pivotal, "personal_share":share(m.personal,m.selected),
        "resumed_per_interruption":share(m.resumed,m.interrupted),
        "visibility":{"talk":unseen[0],"tend":unseen[1],"forage":unseen[2],"eat":unseen[3]}
    })
}

#[derive(Default)]
struct Census {
    witnesses: Witnesses,
    ended: BTreeMap<AgentId, Vec<hf_sim::aims::Aim>>,
    met: BTreeMap<&'static str, u64>,
    expired: BTreeMap<&'static str, u64>,
    proposed: u64,
    events: BTreeMap<&'static str, u64>,
    deaths: BTreeMap<String, u64>,
    failures: BTreeMap<String, u64>,
    activity: BTreeMap<&'static str, u64>,
    // Sample both sides of each core disposition at fixed times, regardless of policy.
    by_trait: BTreeMap<&'static str, [BTreeMap<&'static str, u64>; 2]>,
}

impl Census {
    fn observe(&mut self, w: &World) {
        for e in &w.last_events {
            *self.events.entry(e.kind_name()).or_default() += 1;
            self.witnesses.observe(e);
            match &e.kind {
                E::Died { agent, cause }
                    if w.agents
                        .iter()
                        .any(|a| a.id == *agent && a.species == Species::Person) =>
                {
                    *self.deaths.entry(cause.clone()).or_default() += 1;
                }
                E::Chose { what, .. } if what.starts_with("proposed work on ") => {
                    self.proposed += 1;
                }
                E::PlanFailed { reason, .. } => {
                    *self.failures.entry(reason.clone()).or_default() += 1;
                }
                _ => {}
            }
        }
        // Aims close on a single daily pass. Observe the new entries in each
        // bounded history then, so long runs count more than the last eight.
        if w.tick() % hf_sim::time::TICKS_PER_DAY == hf_sim::aims::AT {
            for a in w.agents.iter().filter(|a| !a.aims.done.is_empty()) {
                let previous = self.ended.entry(a.id).or_default();
                for aim in &a.aims.done {
                    if previous.contains(aim) {
                        continue;
                    }
                    let counts = match aim.state {
                        hf_sim::aims::AimState::Met => &mut self.met,
                        hf_sim::aims::AimState::Expired => &mut self.expired,
                        _ => continue,
                    };
                    *counts.entry(aim.kind.name()).or_default() += 1;
                }
                previous.clone_from(&a.aims.done);
            }
        }
        if !w.tick().is_multiple_of(200) {
            return;
        }
        for a in w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person)
        {
            let act = a.activity.name();
            *self.activity.entry(act).or_default() += 1;
            let Some(d) = a.dispositions else { continue };
            for (key, v) in [
                ("industry", d.industry),
                ("sociability", d.sociability),
                ("curiosity", d.curiosity),
                ("caution", d.caution),
                ("warmth", d.warmth),
                ("cheerfulness", d.cheerfulness),
                ("order", d.order),
                ("independence", d.independence),
            ] {
                *self.by_trait.entry(key).or_default()[usize::from(v >= 0.5)]
                    .entry(act)
                    .or_default() += 1;
            }
        }
    }

    fn report(&self, w: &World) -> Value {
        let aims = hf_sim::aims::census(w);
        let names = w
            .agents
            .iter()
            .filter(|a| self.witnesses.participants.contains(&a.id))
            .map(|a| (a.id.0, a.name.as_str()))
            .collect::<BTreeMap<_, _>>();
        let active = w.structures.iter().filter(|s| s.active);
        let places = active
            .clone()
            .filter(|s| s.kind.is_sleeping_place())
            .count();
        let communities: Vec<_> = w.communities.iter().map(|c| json!({
            "id":c.id, "members":c.members.len(), "cohesion":c.cohesion, "houses":c.house_plans.len(),
            "field_tiles":c.field_tiles.len(), "dissolved":c.dissolved
        })).collect();
        json!({
            "events":self.events,"deaths":self.deaths, "failures":self.failures,
            "activities":self.activity, "by_trait":self.by_trait,
            "aims":{"holding":aims.holding,"active":aims.by_kind, "met":self.met,"expired":self.expired},
            "proposed":self.proposed,
            "communities":communities,"sleeping_places":places,"active_structures":active.count(),
            "customs":w.customs.len(), "paths":w.paths.len(),
            "longest_chain": self.witnesses.longest, "three_person_links":self.witnesses.three_person,
            "examples":self.witnesses.examples, "participants":names,
        })
    }
}

fn high_water_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status
        .lines()
        .find_map(|line| line.strip_prefix("VmHWM:"))?
        .split_whitespace()
        .next()?
        .parse()
        .ok()
}

fn configured(base: &str, patch: &str) -> Result<DecisionPolicy> {
    let initial = match base {
        "baseline" => DecisionPolicy::baseline(),
        "previous" => DecisionPolicy::previous(),
        "v3" => DecisionPolicy::v3(),
        "v4" => DecisionPolicy::v4(),
        "enhanced" => DecisionPolicy::enhanced(),
        _ => anyhow::bail!("expected baseline, previous, v3, v4 or enhanced"),
    };
    let mut config = serde_json::to_value(initial)?;
    config["senses"] = json!(initial.senses);
    let changes: serde_json::Map<String, Value> = serde_json::from_str(patch)?;
    for (key, value) in changes {
        ensure!(
            config.get(&key).is_some() && key != "version",
            "unknown or protected field {key}"
        );
        config[key] = value;
    }
    let policy: DecisionPolicy = serde_json::from_value(config)?;
    policy.validate().map_err(anyhow::Error::msg)?;
    Ok(policy)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    ensure!(
        args.len() == 6,
        "usage: autonomy SEED TICKS small|default|opening AGENTS baseline|previous|v3|v4|enhanced JSON_OVERRIDES"
    );
    let seed = args[0].parse::<u64>()?;
    let ticks = args[1].parse::<u64>()?;
    let agents = args[3].parse::<usize>()?;
    let policy = configured(&args[4], &args[5])?;
    ensure!(ticks > 0, "ticks must be positive");
    let mut w = match args[2].as_str() {
        "small" | "default" => {
            ensure!((1..=500).contains(&agents), "expected 1 to 500 agents");
            let mut w = World::generate(
                seed,
                if args[2] == "small" {
                    GenParams::small()
                } else {
                    GenParams::default()
                },
            );
            w.found_party(agents);
            w
        }
        "opening" => {
            ensure!(
                agents == 0,
                "the opening supplies its own party; use 0 for agents"
            );
            World::opening_world(seed)
        }
        _ => anyhow::bail!("unknown map"),
    };
    let initial_digest = digest(&w);
    let starting = stats(&w);
    let start_tick = w.tick();
    start_tick.checked_add(ticks).context("tick overflow")?;
    w.policy = policy;
    let watch = std::env::var_os("OSTROG_TIMING_ONLY").is_none();
    w.autonomy_metrics.enabled = watch;
    let mut census = Census::default();
    let mut ns = 0u128;
    let mut samples = Vec::new();
    let mut window = 0;
    for t in 1..=ticks {
        let start = Instant::now();
        w.step();
        let dt = start.elapsed().as_nanos();
        ns += dt;
        window += dt;
        if t.is_multiple_of(200) || (t == ticks && ticks < 200) {
            samples.push(window as f64 / t.min(200) as f64);
            window = 0;
        }
        if watch {
            census.observe(&w);
        }
    }
    samples.sort_unstable_by(f64::total_cmp);
    let percentile = |p: usize| samples[(p * samples.len()).div_ceil(100) - 1];
    let digest = digest(&w);
    let mut settings = json!(policy);
    settings["senses"] = json!(policy.senses);
    println!(
        "{}",
        json!({
            "seed":seed,"map":args[2],"agents":agents,"ticks":ticks,"start_tick":start_tick,
            "base":args[4],"policy":settings,"threads":hf_sim::par::threads(),
            "initial_digest":initial_digest,"digest":digest,
            "start":starting,"end":stats(&w),
            "ns_per_tick":ns as f64 / ticks as f64,"p50_ns":percentile(50),"p95_ns":percentile(95),
            "windows":samples.len(), "peak_kib":high_water_kib(),
            "choices":watch.then(||choices(&w)), "census":watch.then(||census.report(&w))
        })
    );
    Ok(())
}
