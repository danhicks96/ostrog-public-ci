//! Read the previous tick before counting this tick's outcomes. Either
//! participant can finish a conversation, so event order cannot identify
//! the person who went looking for company.

use hf_sim::agents::Species;
use hf_sim::events::EventKind;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::World;
use std::collections::BTreeMap;
use std::fmt::Write;

#[derive(Default)]
pub struct Person {
    sociability: Option<f32>,
    ticks: u64,
    pub talking: u64,
    pub started: u64,
    pub joined: u64,
    pub failed: u64,
}

#[derive(Clone, Copy)]
struct Approach {
    with: AgentId,
    since: u64,
    talking: bool,
    resident: bool,
    initial: Option<(TilePos, &'static str)>,
}

#[derive(Default)]
pub struct Census {
    pub people: BTreeMap<AgentId, Person>,
    active: BTreeMap<AgentId, Approach>,
    next: BTreeMap<AgentId, Approach>,
    pub completed: u64,
    pub unresolved: u64,
    pub failures: BTreeMap<&'static str, u64>,
    at_failure: BTreeMap<&'static str, u64>,
}

fn partner(act: &Activity) -> Option<AgentId> {
    match act {
        Activity::Talking { with, .. } => Some(*with),
        Activity::Going { then, .. } => match then.as_ref() {
            Activity::Talking { with, .. } => Some(*with),
            _ => None,
        },
        _ => None,
    }
}

impl Census {
    fn finish(&mut self, a: AgentId, b: AgentId) {
        self.completed += 1;
        let start = |who, with| {
            self.active
                .get(&who)
                .filter(|s| s.with == with && s.talking)
                .map(|s| s.since)
        };
        let (starter, listener) = match (start(a, b), start(b, a)) {
            (Some(t), Some(u)) if t == u => {
                self.unresolved += 1;
                return;
            }
            (Some(t), Some(u)) if t > u => (b, a),
            (None, Some(_)) => (b, a),
            (Some(_), _) => (a, b),
            (None, None) => {
                self.unresolved += 1;
                return;
            }
        };
        if self.active[&starter].resident {
            self.people.get_mut(&starter).unwrap().started += 1;
        }
        // A completed exchange can have an occupied listener. Only count a
        // join if the listener also took part in the talk.
        if self
            .active
            .get(&listener)
            .is_some_and(|s| s.with == starter && s.talking && s.resident)
        {
            self.people.get_mut(&listener).unwrap().joined += 1;
        }
    }

    fn miss(&mut self, w: &World, who: AgentId) {
        let attempt = self.active.get(&who).filter(|s| s.talking);
        if attempt.is_some_and(|s| s.resident) {
            self.people.get_mut(&who).unwrap().failed += 1;
        }
        let target = attempt.and_then(|s| w.agents.iter().find(|a| a.id == s.with));
        let activity = match target {
            None => "missing",
            Some(a) if !a.alive => "dead",
            Some(a) => a.activity.name(),
        };
        *self.at_failure.entry(activity).or_default() += 1;
        // These are changes between two observations, not a claim that
        // the final activity caused the failure. Keep ambiguous cases.
        let change = match (attempt.and_then(|a| a.initial), target) {
            (Some((_, was)), Some(a)) if a.alive && was != "working" && activity == "working" => {
                "began work"
            }
            (Some((_, was)), Some(a)) if a.alive && was != "sleeping" && a.activity.is_asleep() => {
                "fell asleep"
            }
            (Some((pos, _)), Some(a))
                if a.alive
                    && pos != a.pos
                    && w.agents
                        .iter()
                        .any(|x| x.id == who && x.pos.dist(a.pos) > 2) =>
            {
                "moved away"
            }
            (None, _) | (_, None) => "missing observation",
            _ => "other",
        };
        *self.failures.entry(change).or_default() += 1;
    }

    pub fn observe(&mut self, w: &World) {
        for e in &w.last_events {
            match &e.kind {
                EventKind::Talked { a, b, .. } => self.finish(*a, *b),
                EventKind::PlanFailed {
                    agent,
                    goal,
                    reason,
                } if goal == "talking" && reason == "they left" => self.miss(w, *agent),
                _ => {}
            }
        }
        self.next.clear();
        for a in w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person)
        {
            if a.community.is_some() {
                let p = self.people.entry(a.id).or_default();
                p.sociability = p
                    .sociability
                    .or_else(|| a.dispositions.map(|d| d.sociability));
                p.ticks += 1;
                p.talking += u64::from(matches!(a.activity, Activity::Talking { .. }));
            }
            if let Some(with) = partner(&a.activity) {
                let (since, initial) = self
                    .active
                    .get(&a.id)
                    .filter(|s| s.with == with)
                    .map(|s| (s.since, s.initial))
                    .unwrap_or_else(|| {
                        (
                            w.meta.tick,
                            w.agents
                                .iter()
                                .find(|b| b.id == with)
                                .map(|b| (b.pos, b.activity.name())),
                        )
                    });
                self.next.insert(
                    a.id,
                    Approach {
                        with,
                        since,
                        initial,
                        talking: matches!(a.activity, Activity::Talking { .. }),
                        resident: a.community.is_some(),
                    },
                );
            }
        }
        std::mem::swap(&mut self.active, &mut self.next);
    }

    /// Rank residents by base sociability within this world, breaking ties
    /// by ID. Keep raw exposure so separate worlds can be pooled by time.
    pub fn report(&self) -> String {
        let mut rows: Vec<_> = self
            .people
            .iter()
            .filter_map(|(id, p)| Some((p.sociability?, id, p)))
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(b.1)));
        let mut out = format!(
            "completed {} unresolved {} missing_sociability {}\n",
            self.completed,
            self.unresolved,
            self.people.len() - rows.len()
        );
        for (label, counts) in [("change", &self.failures), ("partner", &self.at_failure)] {
            for (key, n) in counts {
                writeln!(&mut out, "{label}\t{key}\t{n}").unwrap();
            }
        }
        writeln!(
            &mut out,
            "quartile\tsociability\tperson\tresident_ticks\ttalking_ticks\tstarted\tjoined\tfailed"
        )
        .unwrap();
        for (index, (social, id, p)) in rows.iter().enumerate() {
            writeln!(
                &mut out,
                "{}\t{social}\t{}\t{}\t{}\t{}\t{}\t{}",
                index * 4 / rows.len() + 1,
                id.0,
                p.ticks,
                p.talking,
                p.started,
                p.joined,
                p.failed
            )
            .unwrap();
        }
        out
    }
}
