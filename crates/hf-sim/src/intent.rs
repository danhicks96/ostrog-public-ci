//! A tactic refers to evidence and stable ids, never to a path, lease or inventory.
//! A suspended tactic can only return by competing as a newly eligible candidate.
use crate::{
    aims::AimKind,
    ids::{AgentId, TilePos},
    time::{TICKS_PER_DAY, TICKS_PER_HOUR},
    World,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Purpose {
    Search,
    Eat,
    Forage,
    Sleep,
    Talk,
    Wander,
    Seek,
    Stock,
    Rest,
    Work,
    Warm,
    Respond,
    Flee,
    Tend,
    Confront,
    Welcome,
    Study,
    Avenge,
    Gather,
    Investigate,
    Revisit,
    Drink,
    Mourn,
    Watch,
    Mend,
    Sweep,
    Tell,
    Observe,
    AnswerCry,
    GiveFood,
    MendTool,
    DiscardFood,
    /// Appended (OST-387): back for one's own treasure.
    Fetch,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub purpose: Purpose,
    pub at: TilePos,
    /// Within the namespace of the purpose (person, item, structure or order).
    pub id: Option<u32>,
}
impl Target {
    pub fn same(self, other: Self) -> bool {
        self.purpose == other.purpose
            && self.id == other.id
            && (self.at == other.at || self.id.is_some())
    }
    pub fn personal(self) -> bool {
        matches!(
            self.purpose,
            Purpose::MendTool
                | Purpose::Mend
                | Purpose::Sweep
                | Purpose::DiscardFood
                | Purpose::Study
                | Purpose::Tend
                | Purpose::Stock
                | Purpose::Investigate
                | Purpose::AnswerCry
                | Purpose::GiveFood
                | Purpose::Fetch
                | Purpose::Observe
                | Purpose::Tell
        )
    }
    fn persistent(self) -> bool {
        matches!(
            self.purpose,
            Purpose::Work
                | Purpose::Study
                | Purpose::MendTool
                | Purpose::Mend
                | Purpose::Sweep
                | Purpose::DiscardFood
                | Purpose::Tend
                | Purpose::Talk
                | Purpose::Stock
                | Purpose::Tell
                | Purpose::Search
        )
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Outcome {
    Started,
    Interrupted,
    Resumed,
    PlanningFailed,
    Busy,
    Missing,
    Blocked,
    Different,
    Completed,
    Expired,
    Superseded,
    ChangedApproach,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tactic {
    pub target: Target,
    pub aim: Option<AimKind>,
    pub since: u64,
    pub last_progress: u64,
    pub expires: u64,
    pub expected: f32,
    pub duration: u32,
    pub risk: f32,
    pub failures: u8,
    pub obstacle: Option<Outcome>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub tick: u64,
    pub target: Target,
    pub aim: Option<AimKind>,
    pub outcome: Outcome,
    pub score: f32,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Intent {
    pub active: Option<Tactic>,
    pub suspended: Vec<Tactic>,
    pub history: Vec<Record>,
}
impl Intent {
    pub fn is_empty(&self) -> bool {
        self.active.is_none() && self.suspended.is_empty() && self.history.is_empty()
    }
    fn record(&mut self, tick: u64, t: Tactic, outcome: Outcome) {
        if self.history.len() >= 24 {
            self.history.remove(0);
        }
        self.history.push(Record {
            tick,
            target: t.target,
            aim: t.aim,
            outcome,
            score: t.expected,
        });
    }
    fn suspend(&mut self, mut t: Tactic, tick: u64, cause: Outcome) {
        self.record(tick, t, cause);
        if !t.target.persistent() || t.expires <= tick || cause == Outcome::Different {
            return;
        }
        if cause != Outcome::Interrupted {
            t.failures = if t.obstacle == Some(cause) {
                t.failures.saturating_add(1)
            } else {
                1
            };
            t.obstacle = Some(cause);
        }
        self.suspended
            .retain(|s| !s.target.same(t.target) && s.expires > tick);
        if self.suspended.len() >= 2 {
            self.suspended.remove(0);
        }
        self.suspended.push(t);
    }
    pub(crate) fn prior(&self, target: Target, tick: u64) -> Option<&Tactic> {
        self.suspended
            .iter()
            .rev()
            .find(|s| s.expires > tick && s.target.same(target))
    }
    pub(crate) fn blocked(&self, target: Target, tick: u64) -> bool {
        self.history
            .iter()
            .rev()
            .take_while(|r| tick.saturating_sub(r.tick) < TICKS_PER_HOUR / 2)
            .find(|r| r.target.same(target))
            .is_some_and(|r| {
                matches!(
                    r.outcome,
                    Outcome::Missing
                        | Outcome::Blocked
                        | Outcome::Busy
                        | Outcome::PlanningFailed
                        | Outcome::Different
                )
            })
    }
}

/// Opt-in aggregate diagnostics, intentionally absent from saves and world digests.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Metrics {
    pub enabled: bool,
    pub decisions: u64,
    pub generated: u64,
    pub eligible: u64,
    pub selected: u64,
    pub committed: u64,
    pub completed: u64,
    pub failed: u64,
    pub interrupted: u64,
    pub resumed: u64,
    pub pursuit: u64,
    pub personal: u64,
    pub switched: u64,
    pub explored: u64,
    pub pivotal: [u64; 6],
    pub terms: [Term; 6],
    #[serde(skip)]
    pub(crate) pending: std::collections::BTreeMap<AgentId, (Target, u8)>,
}
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Term {
    pub generated: u64,
    pub eligible: u64,
    pub won: u64,
    pub committed: u64,
    pub completed: u64,
    pub failed: u64,
}
impl Metrics {
    pub(crate) fn count(&mut self, bits: u8, mut f: impl FnMut(&mut Term)) {
        for (k, term) in self.terms.iter_mut().enumerate() {
            if bits & (1 << k) != 0 {
                f(term)
            }
        }
    }
}
/// Compact scores of the selected opportunity, after all eligibility gates.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Offer {
    pub recall: crate::experience::senses::Influence,
    pub target: Target,
    pub aim: Option<AimKind>,
    pub score: f32,
    pub terms: [f32; 6],
    pub risk: f32,
    pub duration: u32,
}
impl Offer {
    pub fn bits(self) -> u8 {
        self.terms
            .iter()
            .enumerate()
            .fold(0, |b, (i, x)| b | (u8::from(*x != 0.0) << i))
    }
}
pub(crate) fn begin(w: &mut World, i: usize, o: Offer) {
    let now = w.meta.tick;
    let a = &mut w.agents[i];
    let m = &mut w.autonomy_metrics;
    if m.enabled {
        m.selected += 1;
        m.pursuit += u64::from(o.aim.is_some());
        m.personal += u64::from(o.target.personal());
        m.count(o.bits(), |v| v.won += 1);
        if let Some((old, _)) = m.pending.insert(a.id, (o.target, o.bits())) {
            m.interrupted += 1;
            m.switched += u64::from(!old.same(o.target));
        }
    }
    if !w.policy.intentions {
        return;
    }
    let state = &mut a.intent;
    if let Some(previous) = state.active.take() {
        state.suspend(previous, now, Outcome::Interrupted);
    }
    let mut k = 0;
    while k < state.suspended.len() {
        let s = state.suspended[k];
        let done = s.target.purpose == Purpose::Work
            && !w
                .designations
                .iter()
                .any(|d| Some(d.id.0) == s.target.id && !d.done);
        if done || s.expires <= now || s.aim.is_some_and(|aim| !a.aims.holds(aim)) {
            state.suspended.remove(k);
            state.record(
                now,
                s,
                if done {
                    Outcome::Superseded
                } else {
                    Outcome::Expired
                },
            );
        } else {
            k += 1;
        }
    }
    let mut t = Tactic {
        target: o.target,
        aim: o.aim,
        since: now,
        last_progress: now,
        expires: now + TICKS_PER_DAY / 2,
        expected: o.score,
        duration: o.duration,
        risk: o.risk,
        failures: 0,
        obstacle: None,
    };
    let mut outcome = Outcome::Started;
    if let Some(index) = state.suspended.iter().position(|s| s.target.same(o.target)) {
        let old = state.suspended.remove(index);
        t.since = old.since;
        t.expires = old.expires;
        t.failures = old.failures;
        t.obstacle = old.obstacle;
        t.last_progress = old.last_progress;
        outcome = Outcome::Resumed;
        if m.enabled {
            m.resumed += 1;
        }
    } else if let Some(index) = state.suspended.iter().position(|s| {
        s.obstacle.is_some()
            && (s.target.purpose == t.target.purpose || s.aim.is_some() && s.aim == t.aim)
    }) {
        state.suspended.remove(index);
        outcome = Outcome::ChangedApproach;
    }
    state.active = Some(t);
    state.record(now, t, outcome);
}
pub(crate) fn committed(w: &mut World, i: usize) {
    let m = &mut w.autonomy_metrics;
    if m.enabled {
        if let Some(&(_, bits)) = m.pending.get(&w.agents[i].id) {
            m.committed += 1;
            m.count(bits, |v| v.committed += 1);
        }
    }
}
pub fn failed(w: &mut World, i: usize, why: Outcome) {
    let m = &mut w.autonomy_metrics;
    let a = &mut w.agents[i];
    if m.enabled {
        if let Some((_, bits)) = m.pending.remove(&a.id) {
            if why == Outcome::Interrupted {
                m.interrupted += 1;
            } else {
                m.failed += 1;
                m.count(bits, |v| v.failed += 1);
            }
        }
    }
    if let Some(t) = a.intent.active.take() {
        a.intent.suspend(t, w.meta.tick, why);
    }
}
pub fn complete(w: &mut World, i: usize) {
    let m = &mut w.autonomy_metrics;
    let a = &mut w.agents[i];
    if m.enabled {
        if let Some((_, bits)) = m.pending.remove(&a.id) {
            m.completed += 1;
            m.count(bits, |v| v.completed += 1);
        }
    }
    if let Some(t) = a.intent.active.take() {
        if let Some(AimKind::Revisit(at)) = t.aim {
            if a.pos.dist(at) <= 1 {
                if let Some(idx) = a.aims.wants.iter().position(|x| Some(x.kind) == t.aim) {
                    a.aims.end(idx, crate::aims::AimState::Met);
                }
            }
        }
        a.intent.record(w.meta.tick, t, Outcome::Completed);
    }
}
pub fn explain(w: &World, i: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let Some(a) = w.agents.get(i) else {
        return lines;
    };
    let describe = |t: Target| {
        let mut text = format!("{:?}", t.purpose);
        if let Some(id) = t.id {
            if matches!(
                t.purpose,
                Purpose::Talk
                    | Purpose::Tell
                    | Purpose::Tend
                    | Purpose::AnswerCry
                    | Purpose::GiveFood
                    | Purpose::Mourn
            ) {
                if let Some(name) = crate::view::experience::teller_name(w, AgentId(id)) {
                    text.push_str(&format!(" · {name}"));
                }
            } else {
                text.push_str(&format!(" #{id}"));
            }
        }
        format!("{text} at {}", t.at)
    };
    if let Some(t) = a.intent.active {
        lines.push(format!(
            "{} · estimated {} min · risk {:.0}%",
            describe(t.target),
            t.duration / 20,
            t.risk * 100.0
        ));
        if let Some(aim) = t.aim {
            lines.push(format!("Pursuing {}", aim.name().replace('_', " ")));
        }
    }
    for t in &a.intent.suspended {
        if t.expires > w.meta.tick {
            lines.push(format!(
                "Put aside · {} · {} setbacks",
                describe(t.target),
                t.failures
            ));
        }
    }
    for r in a.intent.history.iter().rev().take(10) {
        let tick = r.tick.saturating_sub(w.meta.epoch);
        lines.push(format!(
            "Day {} {:02}:{:02} · {:?} · {}",
            tick / TICKS_PER_DAY + 1,
            tick / TICKS_PER_HOUR % 24,
            tick / 20 % 60,
            r.outcome,
            describe(r.target)
        ));
    }
    lines
}

/// External systems (illness, trips, distress) may replace an activity between
/// ordinary decisions. Never credit their result to an abandoned tactic.
pub(crate) fn reconcile(w: &mut World, i: usize) {
    use crate::mind::Activity as A;
    use Purpose as P;
    let a = &w.agents[i];
    let Some(t) = a.intent.active else { return };
    let target = t.target;
    let current = match &a.activity {
        A::Going { then, .. } => &**then,
        other => other,
    };
    let same = match current {
        A::Working { plan } => match target.purpose {
            P::Work => Some(plan.designation.0) == target.id,
            P::Tend
            | P::MendTool
            | P::Mend
            | P::Sweep
            | P::DiscardFood
            | P::Study
            | P::Avenge
            | P::Respond => true,
            _ => false,
        },
        A::Foraging { plant, .. } => {
            matches!(target.purpose, P::Forage | P::Stock) && *plant == target.at
        }
        A::Giving { to, .. } => target.purpose == P::GiveFood && Some(to.0) == target.id,
        A::Fetching { item } => target.purpose == P::Fetch && Some(item.0) == target.id,
        A::Eating { item, .. } => target.purpose == P::Eat && Some(item.0) == target.id,
        A::Drinking { .. } => target.purpose == P::Drink,
        A::Talking { with, .. } => {
            matches!(target.purpose, P::Tell | P::Talk) && Some(with.0) == target.id
        }
        A::Sleeping { .. } => target.purpose == P::Sleep,
        A::Wandering { to } => target.purpose == P::Wander && *to == target.at,
        A::Mourning { .. } => target.purpose == P::Mourn,
        A::Staying { why, .. } => {
            use crate::mind::Stay;
            matches!(
                (*why, target.purpose),
                (Stay::Searching, P::Search)
                    | (
                        Stay::LookingAbout,
                        P::Seek | P::Revisit | P::Investigate | P::Observe | P::AnswerCry
                    )
                    | (Stay::KeepingWatch, P::Watch)
                    | (Stay::StudyingThin, P::Investigate)
                    | (Stay::CoolingOff, P::Rest)
                    | (Stay::AtHearth, P::Gather)
                    | (Stay::Warming | Stay::TakingCover, P::Warm)
                    | (Stay::Sheltering, P::Flee)
                    | (Stay::Confronting, P::Confront)
                    | (Stay::Parleying, P::Welcome)
                    | (
                        Stay::PlayingAtBuilding
                            | Stay::PlayingAtCooking
                            | Stay::PlayingAtCrafting
                            | Stay::PlayingAtWork,
                        P::Rest
                    )
            )
        }
        // Earlier saves can still have any of these walks ending in Loitering.
        A::Loitering { .. } => matches!(
            target.purpose,
            P::Seek
                | P::Warm
                | P::Revisit
                | P::AnswerCry
                | P::Investigate
                | P::Observe
                | P::Gather
                | P::Rest
                | P::Flee
                | P::Search
                | P::Watch
                | P::Welcome
                | P::Confront
        ),
        _ => false,
    };
    if !same || !a.alive || a.leaving {
        if !matches!(a.activity, A::Working { .. }) && target.purpose == P::Work {
            w.reservations.release_all(a.id);
        }
        failed(w, i, Outcome::Interrupted);
    }
}
