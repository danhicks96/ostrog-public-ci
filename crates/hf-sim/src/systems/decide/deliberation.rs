//! Compare eligible opportunities without taking any leases. Ties keep generation order.
use super::*;
use crate::aims::AimKind;
use crate::intent::{Offer, Purpose, Target, Term};
use crate::mind::needs::{HUNGER_HOURS, REST_HOURS_AWAKE, THIRST_HOURS};

impl Goal {
    /// An observed belief at decision time. Do not backfill missing information
    /// from the target's actual position or from another person's knowledge.
    pub(super) fn evidence(&self, w: &World, i: usize) -> Option<serde_json::Value> {
        let key = match *self {
            Self::EatItem(id, _) | Self::Study(id, _) | Self::Fetch(id, _) => Known::Item(id),
            Self::Chore(ChoreKind::Bring(_, marker), _) => Known::Structure(marker),
            Self::Forage(p) | Self::Stock(p) => Known::FoodPlant(p),
            Self::Drink(_, crate::water::DrinkSource::OpenWater(p)) => Known::Water(p),
            Self::Chore(ChoreKind::Discard(id, _), _) => Known::Item(id),
            Self::Chore(ChoreKind::MendTool(_, id), _) => Known::Structure(id),
            Self::SleepBed(id, _) | Self::Chore(ChoreKind::Mend(id), _) => Known::Structure(id),
            Self::Talk(id, _) | Self::Tell(id, _) | Self::GiveFood(id, ..) | Self::Tend(id, _) => {
                Known::Agent(id)
            }
            Self::Answer(id, _) => {
                let cry = w.agents[i].heard_cry.filter(|c| c.who == id)?;
                return Some(serde_json::json!({"heard":cry.tick,"at":cry.at,"pull":cry.pull}));
            }
            _ => return None,
        };
        let belief = w.agents[i].knowledge.get(key)?;
        Some(serde_json::json!({
            "key":key,"at":belief.pos,"seen":belief.seen_tick,
            "confidence":crate::experience::confidence(w,key,belief),
            "reported_by":crate::experience::source(w,i,key)
        }))
    }
    fn target(&self, here: TilePos, work: Option<&crate::work::Designation>) -> Target {
        use Purpose as P;
        let (purpose, at, id) = match *self {
            Self::Search(id, p) => (P::Search, p, id.map(u32::from)),
            Self::EatItem(id, p) => (P::Eat, p, Some(id.0)),
            Self::Forage(p) => (P::Forage, p, None),
            Self::SleepBed(id, p) => (P::Sleep, p, Some(id.0)),
            Self::SleepUnder(p) => (P::Sleep, p, None),
            Self::SleepHere => (P::Sleep, here, None),
            Self::Talk(id, p) => (P::Talk, p, Some(id.0)),
            Self::Wander(p) => (P::Wander, p, None),
            Self::Seek(p) => (P::Seek, p, None),
            Self::Revisit(p) => (P::Revisit, p, None),
            Self::Investigate(p, crate::experience::Response::Observe) => (P::Observe, p, None),
            Self::Investigate(p, _) => (P::Investigate, p, None),
            Self::Stock(p) => (P::Stock, p, None),
            Self::Loiter => (P::Rest, here, None),
            Self::Work(id) => (P::Work, work.map_or(here, |d| d.pos), Some(id.0)),
            Self::Shade(p) => (P::Rest, p, None),
            Self::Warm(p) => (P::Warm, p, None),
            Self::LightFire(p) => (P::Warm, p, None),
            Self::Respond(p, _) => (P::Respond, p, None),
            Self::Flee(p) => (P::Flee, p, None),
            Self::Tend(id, p) => (P::Tend, p, Some(id.0)),
            Self::Confront(id, p) => (P::Confront, p, Some(id.0)),
            Self::Welcome(id, p) => (P::Welcome, p, Some(id)),
            Self::Study(id, p) => (P::Study, p, Some(id.0)),
            Self::Avenge(id, p) => (P::Avenge, p, Some(id.0)),
            Self::Gather(p) => (P::Gather, p, None),
            Self::StudyThin(p) => (P::Investigate, p, None),
            Self::Drink(p, _) => (P::Drink, p, None),
            Self::VisitGrave(p, id) => (P::Mourn, p, Some(id.0)),
            Self::LookAtGrave(p) => (P::Investigate, p, None),
            Self::Watch(p) => (P::Watch, p, None),
            Self::Chore(ChoreKind::MendTool(id, _), p) => (P::MendTool, p, Some(id.0)),
            Self::Chore(ChoreKind::Mend(id), p) => (P::Mend, p, Some(id.0)),
            Self::Chore(ChoreKind::Discard(id, _), p) => (P::DiscardFood, p, Some(id.0)),
            Self::Chore(ChoreKind::Bring(id, _), p) => (P::BringFood, p, Some(id.0)),
            Self::Chore(ChoreKind::Sweep(_), p) => (P::Sweep, p, None),
            Self::Answer(id, p) => (P::AnswerCry, p, Some(id.0)),
            Self::GiveFood(id, _, p) => (P::GiveFood, p, Some(id.0)),
            Self::Tell(id, p) => (P::Tell, p, Some(id.0)),
            Self::Fetch(id, p) => (P::Fetch, p, Some(id.0)),
        };
        Target { purpose, at, id }
    }
}

fn pressure(a: &crate::agents::Agent) -> bool {
    a.needs.hunger < 0.25 || a.needs.thirst < 0.3 || a.needs.rest < 0.2 || a.needs.warmth < 0.4
}
pub(super) fn protective(g: &Goal) -> bool {
    matches!(
        g,
        Goal::Flee(_)
            | Goal::Respond(..)
            | Goal::Shade(_)
            | Goal::Warm(_)
            | Goal::LightFire(_)
            | Goal::EatItem(..)
            | Goal::Drink(..)
            | Goal::SleepUnder(_)
            | Goal::SleepHere
            | Goal::SleepBed(..)
            | Goal::Forage(_)
            | Goal::Confront(..)
            | Goal::Seek(_)
    )
}
fn relevance(
    w: &World,
    i: usize,
    aim: AimKind,
    g: &Goal,
    work: Option<&crate::work::Designation>,
    a: &crate::agents::Agent,
) -> f32 {
    use AimKind::*;
    match (aim, g) {
        (Revisit(at),Goal::Revisit(p)) if at==*p=>1.0,
        (EarnRole,Goal::Work(_)) if work.is_some_and(|d|crate::duties::kind_of(d.kind).is_some())=>0.35,
        (Carve,Goal::Work(_)) if work.is_some_and(|d|d.kind==DesignationKind::Engrave)=>1.0,
        (GatheringPlace,Goal::Work(_)) if work.is_some_and(|d|matches!(d.kind,DesignationKind::BuildStructure(StructureKind::Hearth,_)))=>0.9,
        (Household,Goal::Work(_)) if work.is_some_and(|d|matches!(d.kind,DesignationKind::BuildRoof(_)|DesignationKind::BuildWall(_)))=>0.65,
        (NearFamily(at),Goal::Work(_)) if work.is_some_and(|d|d.pos.dist(at)<=5 && matches!(d.kind,DesignationKind::BuildStructure(k,_) if k.is_sleeping_place()))=>0.8,
        (OwnBed, Goal::Work(_)) => match work.map(|d| d.kind) {
            Some(DesignationKind::BuildStructure(k, _)) if k.is_sleeping_place() => 1.0,
            Some(DesignationKind::Craft(crate::work::recipes::BED_FRAME)) => 0.8,
            Some(DesignationKind::Craft(crate::work::recipes::PLANK)) if a.rough_nights > 0 => 0.35,
            Some(DesignationKind::Chop | DesignationKind::Haul) if a.rough_nights > 0 => 0.24,
            _ => 0.0,
        },
        (Win(x), Goal::Talk(y, _) | Goal::Tend(y, _))
            if x == *y && a.partner.is_none() && super::suitable(w, i, x) =>
        {
            0.7
        }
        (GetEven(x), Goal::Talk(y, _)) if x == *y && a.opinion_of(x) < 0.0 => -0.85,
        (SecureFood, Goal::Stock(_)) => 0.7,
        (SecureFood, Goal::Work(_))
            if work.is_some_and(|d| {
                matches!(
                    d.kind,
                    DesignationKind::Harvest | DesignationKind::Cook | DesignationKind::Sow
                )
            }) =>
        {
            0.55
        }
        (CareFor(x), Goal::Answer(y, _) | Goal::GiveFood(y, _, _) | Goal::Tend(y, _)) if x == *y => 1.0,
        (Reconcile(x), Goal::Talk(y, _) | Goal::Tend(y, _)) if x == *y => 0.55,
        (Belong, Goal::Gather(_) | Goal::Talk(..)) => 0.55,
        (Train(_), Goal::Talk(y, _))
            if a.cooperation.promise.is_some_and(|p| {
                p.recipient == *y && matches!(p.service, crate::cooperation::Service::Lesson(_))
            }) =>
        {
            0.8
        }
        (Understand(x), Goal::Study(y, _)) if x == *y => 0.9,
        (Finish(x), Goal::Work(y)) if x == *y => 0.85,
        (MakeFine(s) | Master(s), Goal::Work(_))
            if work.is_some_and(|d| crate::systems::work::skill_for(d.kind) == s) =>
        {
            0.9
        }
        (MakeFine(crate::mind::Skill::Crafting), Goal::Study(..)) => 0.6,
        (MakeFine(crate::mind::Skill::Construction), Goal::Chore(ChoreKind::Mend(_), _)) => 0.5,
        _ => 0.0,
    }
}

pub(super) fn evaluate(
    w: &World,
    i: usize,
    g: &Goal,
    raw: f32,
    gate: f32,
    work: Option<&crate::work::Designation>,
    d: crate::mind::Dispositions,
) -> Offer {
    let p = &w.policy;
    let a = &w.agents[i];

    let target = g.target(a.pos, work);
    let mut o = Offer {
        recall: Default::default(),
        target,
        score: raw,
        aim: None,
        terms: [0.; 6],
        risk: 0.,
        duration: 0,
    };
    let ticks = match g {
        Goal::Work(_) => work.map_or(0, |d| d.work_left),
        Goal::Study(..) => crate::work::designation::times::STUDY,
        Goal::Talk(..) | Goal::Tell(..) => 120,
        Goal::Forage(_) | Goal::Stock(_) => 160,
        Goal::EatItem(..) => 300,
        Goal::Drink(..) => 40,
        Goal::Gather(_) => 600,
        Goal::Chore(..) | Goal::Tend(..) => 400,
        _ => 0,
    };
    let walk = (a.pos.dist(target.at) as u32).saturating_mul(crate::time::WALK_TICKS_PER_TILE);
    o.duration = ticks.saturating_add(walk);
    // A zero multiplier remains a hard veto. Survival scores are never reduced by ambition.
    let safe = !pressure(a) && !protective(g) && raw > 0.;

    if safe && p.ambitions {
        for aim in &a.aims.wants {
            if aim.deadline <= w.meta.tick {
                continue;
            }
            let value = relevance(w, i, aim.kind, g, work, a);
            if value != 0.0 {
                o.aim = Some(aim.kind);
                o.terms[0] = value * p.ambition_weight * 0.45 * gate;
                break;
            }
        }
    }
    if safe && p.intentions {
        if let Some(t) = a.intent.prior(target, w.meta.tick) {
            let remaining = (t.expires - w.meta.tick) as f32 / (TICKS_PER_DAY / 2) as f32;
            o.terms[1] = if t.failures >= 2 {
                -raw * 0.75
            } else {
                p.commitment_weight * 0.55 * remaining * (0.6 + d.industry * 0.8)
                    / (1. + t.failures as f32)
                    * gate
            };
        }
    }
    if safe && p.anticipation {
        let hours = o.duration as f32 / TICKS_PER_HOUR as f32;
        let reserve = (a.needs.hunger - 1.3 * hours / HUNGER_HOURS)
            .min(a.needs.thirst - hours / THIRST_HOURS)
            .min(a.needs.rest - hours / REST_HOURS_AWAKE);
        let dusk = (!a.species_def().nocturnal()
            && !a.rest_time_at(w.meta.tick)
            && a.rest_time_at(w.meta.tick + u64::from(o.duration))) as u8;
        let delay = if work.is_some_and(|d| !d.materials_complete()) {
            0.05
        } else {
            0.0
        };
        o.risk = ((0.25 - reserve).max(0.) * 2. + 0.12 * dusk as f32 + delay).min(1.);
        o.terms[2] =
            -raw * (p.risk_weight * o.risk * (0.65 + 0.7 * d.caution) + 0.035 * hours).min(0.85);
    }
    if p.learning
        && raw > 0.0
        && (!protective(g) || matches!(g, Goal::Forage(_) | Goal::EatItem(..)))
        && !matches!(g, Goal::Loiter)
    {
        let mut learned = crate::experience::adjustment(w, i, target.at);
        if let Some(job) = work.filter(|_| p.version >= 3 && safe && learned >= 0.0) {
            learned += crate::experience::familiarity(
                w,
                i,
                job.pos,
                crate::systems::work::skill_for(job.kind),
            );
        }
        o.terms[3] = learned.clamp(-raw * 0.65, raw * 0.35);
    }
    // A cue can tilt an ordinary choice. Never displace an emergency
    // response, or change a decision while needs are critical.
    if p.remembers_senses()
        && !pressure(a)
        && raw > 0.
        && (safe
            || matches!(
                g,
                Goal::SleepBed(..)
                    | Goal::SleepUnder(_)
                    | Goal::SleepHere
                    | Goal::EatItem(..)
                    | Goal::Forage(_)
            ))
    {
        let mut cue =
            crate::experience::senses::recall_for(a, w.meta.tick, target, d, p.version >= 4);
        let before = o.terms[3];
        o.terms[3] = (before + raw * cue.weight).clamp(-raw * 0.65, raw * 0.35);
        cue.weight = o.terms[3] - before;
        o.recall = cue;
    }
    if safe && p.personality {
        let temper = match g {
            Goal::Study(..) | Goal::StudyThin(_) => d.curiosity,
            Goal::Tend(..) | Goal::GiveFood(..) => d.warmth,
            Goal::Tell(..) => d.sociability,
            Goal::Chore(ChoreKind::Mend(_), _) => d.independence,
            Goal::Work(_) if work.is_some_and(|d| d.owner == Some(a.id)) => d.independence,
            Goal::Work(_) if work.is_some_and(|job| job.work_left < job.work_total) => d.industry,
            Goal::Stock(_) => d.order,
            Goal::Gather(_) => d.cheerfulness,
            _ => 0.5,
        };
        o.terms[4] = raw * 0.35 * (temper - 0.5);
    }
    o.score += o.terms[..5].iter().sum::<f32>();
    // Sixth ablation restores the baseline family coefficient (other inputs fixed).
    let (coef, original) = match g {
        Goal::Chore(ChoreKind::Mend(_) | ChoreKind::MendTool(..), _) => (p.repair, 0.25),
        Goal::Chore(ChoreKind::Sweep(_) | ChoreKind::Discard(..) | ChoreKind::Bring(..), _) => {
            (p.sweeping, 0.25)
        }
        Goal::Study(..) => (p.study, 0.25),
        Goal::Loiter if !a.rest_time_at(w.meta.tick) => (p.loiter, 0.2),
        Goal::Wander(_) => (p.wander, 0.35),
        Goal::Work(_) => {
            let priority = work.map_or(0., |d| d.priority as f32);
            (0.5 + priority * p.work_priority, 0.5 + priority * 0.12)
        }
        _ => (1., 1.),
    };
    if coef > 0.0 && coef != original {
        o.terms[5] = raw * (1. - original / coef);
    }
    o
}

#[derive(Clone)]
pub(super) struct Ranked {
    pub goal: Goal,
    pub offer: Offer,
    pub index: usize,
}
#[derive(Default)]
pub(super) struct Ranking {
    pub top: [Option<Ranked>; 4],
    pub generated: usize,
    eligible: u64,
    terms: [Term; 6],
    alternative: [Option<(usize, f32)>; 6],
    pub explored: bool,
}
impl Ranking {
    pub fn consider(&mut self, o: Offer, g: Goal, ok: bool, measure: bool) {
        let index = self.generated;
        self.generated += 1;
        if measure {
            for (k, term) in o.terms.iter().enumerate() {
                if *term != 0.0 {
                    self.terms[k].generated += 1;
                    self.terms[k].eligible += u64::from(ok);
                }
                let score = o.score - term;
                if ok && score > 0. && self.alternative[k].is_none_or(|(_, s)| score > s) {
                    self.alternative[k] = Some((index, score));
                }
            }
        }
        if !ok {
            return;
        }
        self.eligible += 1;
        let mut entry = Ranked {
            goal: g,
            offer: o,
            index,
        };
        for slot in &mut self.top {
            if slot.is_none() {
                *slot = Some(entry);
                break;
            }
            if slot
                .as_ref()
                .is_some_and(|r| entry.offer.score > r.offer.score)
            {
                std::mem::swap(slot.as_mut().unwrap(), &mut entry);
            }
        }
    }
    pub fn pick(&mut self, w: &World, i: usize) {
        let a = &w.agents[i];
        if !w.policy.exploration
            || w.policy.temperature == 0.
            || self.top[1].is_none()
            || pressure(a)
        {
            return;
        }
        let first = self.top[0].as_ref().unwrap();
        if protective(&first.goal)
            || self.top[1].as_ref().unwrap().offer.score < first.offer.score * 0.85
        {
            return;
        }
        let d = a.current_dispositions().unwrap_or_default();
        if w.policy.version >= 4 {
            // Compare only discretionary alternatives. Repeated successful
            // visits to the same workshop or person can prompt a change.
            // Resumed work and needs keep their ranking.
            if !w.policy.intentions
                || !matches!(
                    first.goal,
                    Goal::Work(_)
                        | Goal::Talk(..)
                        | Goal::Study(..)
                        | Goal::Revisit(_)
                        | Goal::Wander(_)
                )
            {
                return;
            }
            let optional = |r: &Ranked| match r.goal {
                Goal::Work(id) => {
                    !crate::systems::moods::is_fey_work(w, id)
                        && w.designations.iter().find(|d| d.id == id).is_some_and(|d| {
                            d.priority < 9
                                && !matches!(
                                    d.kind,
                                    DesignationKind::Douse
                                        | DesignationKind::BeatOut
                                        | DesignationKind::Tend(_)
                                        | DesignationKind::TakeLimb(_)
                                        | DesignationKind::Unbind(_)
                                        | DesignationKind::Hunt(_)
                                )
                        })
                }
                _ => true,
            };
            if !optional(first) {
                return;
            }
            let variety = (w.policy.temperature * (1. + d.curiosity - d.caution)).clamp(0., 0.08);
            let fatigue = |r: &Ranked| {
                let t = r.offer.target;
                let mut repetitions = 0.;
                for h in a.intent.history.iter().rev() {
                    let age = w.meta.tick.saturating_sub(h.tick);
                    let span = 3 * TICKS_PER_HOUR;
                    if age >= span {
                        break;
                    }
                    if h.outcome != Outcome::Completed || h.target.purpose != t.purpose {
                        continue;
                    }
                    let same = match t.purpose {
                        Purpose::Talk | Purpose::Study => t.id == h.target.id,
                        _ => t.at.dist(h.target.at) <= 2,
                    };
                    if same {
                        repetitions += 1. - age as f32 / span as f32;
                    }
                }
                variety * (repetitions - 1.).clamp(0., 2.)
            };
            if first.offer.terms[1] > 0. {
                return;
            }
            let mut best = 1. - fatigue(first);
            let mut chosen = 0;
            for (k, r) in self.top.iter().flatten().enumerate().skip(1) {
                if r.offer.target.purpose != first.offer.target.purpose || !optional(r) {
                    continue;
                }
                let ratio = r.offer.score / first.offer.score;
                let score = ratio - fatigue(r);
                if ratio >= 0.85 && score > best {
                    best = score;
                    chosen = k;
                }
            }
            if chosen > 0 {
                self.top[..=chosen].rotate_right(1);
                self.explored = true;
            }
            return;
        }
        let temperature =
            (w.policy.temperature * (1. + 0.6 * (d.curiosity - d.caution))).max(0.001);
        let mut weights = [0.; 4];
        for (k, r) in self.top.iter().flatten().enumerate() {
            let ratio = r.offer.score / first.offer.score;
            if ratio >= 0.85 && !protective(&r.goal) {
                weights[k] = libm::expf((ratio - 1.) / temperature);
            }
        }
        let mut r = stream(
            w.meta.seed,
            &[purpose::DELIBERATION, u64::from(a.id.0), w.meta.tick],
        );
        let mut remaining = r.gen::<f32>() * weights.iter().sum::<f32>();
        for (k, weight) in weights.iter().enumerate() {
            remaining -= weight;
            if remaining < 0. {
                if k != 0 {
                    self.top[..=k].rotate_right(1);
                    self.explored = true;
                }
                break;
            }
        }
    }
    pub fn report(&self, w: &mut World) {
        let m = &mut w.autonomy_metrics;
        if !m.enabled {
            return;
        }
        m.decisions += 1;
        m.generated += self.generated as u64;
        m.eligible += self.eligible;
        m.explored += self.explored as u64;
        let winner = self
            .top
            .iter()
            .flatten()
            .min_by(|a, b| {
                b.offer
                    .score
                    .total_cmp(&a.offer.score)
                    .then(a.index.cmp(&b.index))
            })
            .map(|r| r.index);
        for k in 0..6 {
            m.pivotal[k] += u64::from(self.alternative[k].map(|(idx, _)| idx) != winner);
            m.terms[k].generated += self.terms[k].generated;
            m.terms[k].eligible += self.terms[k].eligible;
        }
    }
}
