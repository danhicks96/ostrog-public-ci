//! Family and settlement histories under paired policies. See docs/GENERATIONS.md.
use anyhow::{ensure, Context, Result};
use hf_sim::{
    agents::Species,
    digest::digest,
    events::EventKind as E,
    ids::{AgentId, EventId},
    items::ItemKind,
    policy::DecisionPolicy,
    time::{TICKS_PER_DAY, TICKS_PER_YEAR},
    world::gen::GenParams,
    World,
};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

const SPEED: u64 = 80;

fn setup(seed: u64, cohort: bool) -> Result<World> {
    let mut w = World::generate(seed, GenParams::small());
    if !cohort {
        w.found_party(12);
        return Ok(w);
    }

    // Compress the life cycle. There are no interventions during stepping.
    w.meta.life_speed = SPEED as f32;
    let now = w.tick();
    let born = |years: u64| now as i64 - (years * TICKS_PER_YEAR / SPEED) as i64;
    let founders = w.found_party(8);
    ensure!(founders.len() == 8, "incomplete party");
    for (i, pair) in founders.chunks_exact(2).enumerate() {
        for (id, partner) in [(pair[0], pair[1]), (pair[1], pair[0])] {
            let a = w
                .agents
                .iter_mut()
                .find(|a| a.id == id)
                .context("missing founder")?;
            a.partner = Some(partner);
            a.born = born(38 + i as u64);
            a.relate(partner, 0.6, 0.6, now);
        }
        let id = w.give_birth(pair[0], pair[1]).context("missing parent")?;
        let a = w
            .agents
            .iter_mut()
            .find(|a| a.id == id)
            .context("missing child")?;
        a.born = born(8 + 2 * i as u64);
    }
    w.drop_item(ItemKind::Meal, 72, w.meta.founding_site);
    Ok(w)
}

#[derive(Default)]
struct History {
    // Initial children are registered separately from births during the run.
    initial: BTreeMap<AgentId, Vec<AgentId>>,
    parents: BTreeMap<AgentId, Vec<AgentId>>,
    generation: BTreeMap<AgentId, usize>,
    births: Vec<Value>,
    deaths: BTreeSet<AgentId>,
    roles: BTreeMap<(AgentId, String), EventId>,
    teachers: BTreeMap<(AgentId, String), (AgentId, EventId)>,
    counts: BTreeMap<&'static str, usize>,
    traditions: Vec<Value>,
    examples: BTreeMap<&'static str, Vec<Value>>,
}

impl History {
    fn start(w: &World) -> Self {
        let mut h = Self::default();
        for a in w.agents.iter().filter(|a| a.species == Species::Person) {
            let parents: Vec<_> = a.mother.into_iter().chain(a.father).collect();
            if !parents.is_empty() {
                h.generation.insert(a.id, 1);
                h.parents.insert(a.id, parents.clone());
            }
            h.initial.insert(a.id, parents);
        }
        h
    }

    fn count(&mut self, key: &'static str) {
        *self.counts.entry(key).or_default() += 1;
    }

    fn witness(&mut self, key: &'static str, example: Value) {
        self.count(key);
        let samples = self.examples.entry(key).or_default();
        if samples.len() < 8 {
            samples.push(example);
        }
    }

    fn observe(&mut self, w: &World) {
        for e in &w.last_events {
            match &e.kind {
                E::Born {
                    agent,
                    mother,
                    father,
                } if !self.initial.contains_key(agent) => {
                    let parents: Vec<_> = std::iter::once(*mother).chain(*father).collect();
                    let depth = 1 + parents
                        .iter()
                        .filter_map(|id| self.generation.get(id))
                        .copied()
                        .max()
                        .unwrap_or(0);
                    self.generation.insert(*agent, depth);
                    self.births.push(json!({
                        "child": agent, "parents": parents, "depth": depth,
                        "tick": e.tick, "event": e.id
                    }));
                    self.parents.insert(*agent, parents);
                }
                E::Died { agent, .. }
                    if w.agents
                        .iter()
                        .any(|a| a.id == *agent && a.species == Species::Person) =>
                {
                    self.deaths.insert(*agent);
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
                    self.count(e.kind_name());
                    if self.parents.get(pupil).is_some_and(|p| p.contains(teacher)) {
                        self.witness(
                            "from_parent",
                            json!({"event":e.id,"tick":e.tick,"method":e.kind_name(),
                            "teacher":teacher,"pupil":pupil,"craft":craft}),
                        );
                    }
                    if let Some(&(first, earlier)) = self.teachers.get(&(*teacher, craft.clone())) {
                        if first != *pupil && first != *teacher && teacher != pupil {
                            self.witness(
                                "relay",
                                json!({
                                    "events": [earlier, e.id],
                                    "people": [first, teacher, pupil], "craft": craft
                                }),
                            );
                        }
                    }
                    self.teachers
                        .entry((*pupil, craft.clone()))
                        .or_insert((*teacher, e.id));
                }
                E::RoleTaken { agent, role } => {
                    if let Some(parents) = self.parents.get(agent).cloned() {
                        for parent in parents {
                            if let Some(&prior) = self.roles.get(&(parent, role.clone())) {
                                let key = if self.deaths.contains(&parent) {
                                    "same_role_after_parent_death"
                                } else {
                                    "same_role_as_parent"
                                };
                                self.witness(
                                    key,
                                    json!({
                                        "parent": parent, "child": agent, "role": role,
                                        "events": [prior, e.id]
                                    }),
                                );
                            }
                        }
                    }
                    self.roles.insert((*agent, role.clone()), e.id);
                }
                E::Inherited { agent, from, what } => self.witness(
                    "inherited",
                    json!({"event":e.id,"from":from,"agent":agent,"what":what}),
                ),
                E::CustomFormed { custom, .. }
                | E::CustomLapsed { custom, .. }
                | E::CustomAdopted { custom, .. } => {
                    self.count(e.kind_name());
                    if w.policy.traditions() {
                        if let Some(c) = w
                            .customs
                            .iter()
                            .find(|c| c.id.0 == *custom && hf_sim::traditions::social(&c.kind))
                        {
                            let records: Vec<_> = c
                                .adopted_by
                                .iter()
                                .filter_map(|id| {
                                    let a = w.agents.iter().find(|a| a.id == *id)?;
                                    let visits: Vec<_> =
                                        hf_sim::traditions::evidence(a, &c.kind, e.tick).collect();
                                    Some(json!({"id":id,"name":a.name,"visits":visits}))
                                })
                                .collect();
                            self.traditions.push(json!({"tick":e.tick,"kind":e.kind_name(),"custom":custom,
                                "label":c.label(),"origin":c.origin,"story":c.narrative,"holders":records}));
                        }
                    }
                }
                E::Paired { .. }
                | E::Talked { .. }
                | E::Quarrelled { .. }
                | E::FeudInherited { .. } => self.count(e.kind_name()),
                _ => {}
            }
        }
    }

    fn census(&self, w: &World, day: u64) -> Value {
        let people: Vec<_> = w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person)
            .collect();
        let mut roles = BTreeMap::new();
        for a in &people {
            if let Some(role) = a.role {
                *roles.entry(format!("{role:?}")).or_insert(0usize) += 1;
            }
        }
        let adults: Vec<_> = people
            .iter()
            .filter(|a| self.parents.contains_key(&a.id) && a.of_age(w.tick()))
            .collect();
        let communities: Vec<_> = w
            .communities
            .iter()
            .filter(|c| !c.dissolved)
            .map(|c| {
                json!({
                    "id": c.id, "cohesion": c.cohesion, "house_plans": c.house_plans.len()
                })
            })
            .collect();
        json!({
            "day": day, "people": people.len(),
            "initial_remaining": people.iter().filter(|a| self.initial.contains_key(&a.id)).count(),
            "adult_descendants": adults.len(),
            "adult_born_in_run": adults.iter().filter(|a| !self.initial.contains_key(&a.id)).count(),
            "roles": roles, "births": self.births.len(), "deaths": self.deaths.len(),
            "customs_active": w.customs.iter().filter(|c| !c.lapsed).count(),
            "paths": w.paths.len(), "communities": communities
        })
    }

    fn survival(&self, w: &World) -> Value {
        let live: BTreeMap<_, _> = w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person)
            .map(|a| (a.id, a))
            .collect();
        let retained: Vec<_> = self
            .teachers
            .iter()
            .filter_map(|((pupil, craft), (teacher, event))| {
                let a = live.get(pupil)?;
                (self.deaths.contains(teacher)
                    && a.techniques
                        .list
                        .iter()
                        .any(|k| k.technique.name() == craft.as_str()))
                .then(|| json!({"event":event,"teacher":teacher,"pupil":pupil,"craft":craft}))
            })
            .collect();
        let mut customs = Vec::new();
        for c in w.customs.iter().filter(|c| !c.lapsed) {
            let holders: Vec<_> = c
                .adopted_by
                .iter()
                .filter(|&id| {
                    live.get(id)
                        .is_some_and(|a| a.community == Some(c.community))
                })
                .copied()
                .collect();
            let shared: Vec<_> = holders
                .iter()
                .filter(|&id| {
                    self.parents
                        .get(id)
                        .is_some_and(|parents| parents.iter().any(|p| c.adopted_by.contains(p)))
                })
                .collect();
            customs.push(json!({
                "id": c.id.0, "community": c.community, "origin": c.origin, "formed": c.formed,
                "label": c.label(), "intensity": c.intensity,
                "holders": holders, "also_adopted_by_parent": shared
            }));
        }
        json!({"retained_after_teacher_death":retained,"active_customs":customs})
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    ensure!(
        args.len() == 4,
        "usage: autonomy_generations natural|cohort DAYS SEEDS POLICIES"
    );
    let mode = args[0].as_str();
    ensure!(matches!(mode, "natural" | "cohort"), "unknown mode {mode}");
    let days = args[1].parse::<u64>()?;
    ensure!(
        days > 0 && days <= u64::MAX / TICKS_PER_DAY,
        "invalid day count"
    );
    let seeds = args[2]
        .split(',')
        .map(str::parse::<u64>)
        .collect::<Result<Vec<_>, _>>()?;
    let policies = args[3]
        .split(',')
        .map(|name| {
            Ok((
                name,
                match name {
                    "baseline" => DecisionPolicy::baseline(),
                    "previous" => DecisionPolicy::previous(),
                    "v3" => DecisionPolicy::v3(),
                    "v4" => DecisionPolicy::v4(),
                    "enhanced" => DecisionPolicy::enhanced(),
                    _ => anyhow::bail!("unknown policy {name}"),
                },
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    for seed in seeds {
        let start = setup(seed, mode == "cohort")?;
        let initial_digest = digest(&start);
        for (name, policy) in &policies {
            let mut w = start.clone();
            w.policy = *policy;
            let mut h = History::start(&w);
            let mut samples = vec![h.census(&w, 0)];
            for day in 1..=days {
                for _ in 0..TICKS_PER_DAY {
                    w.step();
                    h.observe(&w);
                }
                if days <= 100 || day.is_multiple_of(20) || day == days {
                    samples.push(h.census(&w, day));
                }
            }
            let mut result = json!({"seed":seed,"policy":name,"mode":mode,"days":days,
                "steps":days*TICKS_PER_DAY,"life_speed":w.meta.life_speed,
                "initial_digest":initial_digest,"final_digest":digest(&w),
                "initial_people":h.initial,"births":h.births,"deaths":h.deaths,
                "counts":h.counts,"examples":h.examples,"census":samples,"survival":h.survival(&w)});
            if w.policy.traditions() {
                result["traditions"] = json!(h.traditions);
                for (key, kind) in [
                    ("hearth", hf_sim::culture::CustomKind::HearthNight),
                    ("lessons", hf_sim::culture::CustomKind::Apprenticeship),
                ] {
                    let encounters: Vec<_> = w
                        .agents
                        .iter()
                        .flat_map(|a| {
                            hf_sim::traditions::evidence(a, &kind, w.tick())
                                .map(move |r| json!({"person":a.id,"visit":r}))
                        })
                        .collect();
                    result[key] = json!(encounters);
                }
            }
            println!("{result}");
        }
    }
    Ok(())
}
