//! The deity (design-organic.md section 8): the storyteller, with motives and triggers.
//!
//! A deity fires nothing. Once a day it looks at the world: the settlement in the valley at full
//! detail and the places beyond it at the grain of their food stores. When something it cares
//! about is true (plenty grown idle, a hard stretch, a killing, a long quiet, rites kept or let
//! lapse, a neighbour starving or fat), it answers by leaning one of the world's own mechanisms
//! for some days: a place's harvest, the cold, dry storms, sickness, the herds, the boldness of
//! wolves. Generators read those leans through `lean()`. A raid still comes from people who are
//! hungry; the deity only made their harvest fail. Every answer is kept with the trigger and day
//! that caused it, and recorded as a Trace event, so History can explain it while the feed never
//! shows it.
//!
//! The three deities are the three old Engine modes, so saves keep their choice:
//! Steady is Aun, who keeps the balance; Relentless is Hask, who tests the strong; Whimsical is
//! Mirre, who is amused.

use crate::engine::Engine;
use crate::events::{EventKind, Severity};
use crate::rng::{purpose, stream};
use crate::time::{Season, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Motive {
    /// Lift what is low, lower what is high.
    Balance,
    /// Press the strong; leave the broken be.
    Test,
    /// Whatever would be interesting.
    Amusement,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Trigger {
    /// The settlement has more than enough and has had for days.
    Plenty,
    /// The settlement is in a hard stretch: hunger, sickness, deaths.
    Hardship,
    /// Someone was killed by another's hand.
    Killing,
    /// Nothing has happened for days.
    LongQuiet,
    /// A place beyond the valley has gone hungry.
    SiteHunger,
    /// A place beyond the valley is fat with stores.
    SiteFat,
    /// A community kept its observance (OST-169).
    Devotion,
    /// A community let its last two called observances lapse, or its shrine fell untended (OST-169).
    Neglect,
}

impl Trigger {
    pub fn label(self) -> &'static str {
        match self {
            Trigger::Plenty => "plenty",
            Trigger::Hardship => "a hard stretch",
            Trigger::Killing => "a killing",
            Trigger::LongQuiet => "a long quiet",
            Trigger::SiteHunger => "hunger",
            Trigger::SiteFat => "full stores",
            Trigger::Devotion => "devotion",
            Trigger::Neglect => "neglect",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize, Deserialize)]
pub enum Lever {
    /// Multiplier on a place's harvest (threat.rs sites_daily).
    Harvest,
    /// Degrees added to the temperature (negative is colder).
    Cold,
    /// Multiplier on dry thunder (hazards.rs).
    DryStorms,
    /// Multiplier on catching a winter sickness (health.rs).
    Sickness,
    /// Multiplier on wild herds breeding (animals.rs).
    Herds,
    /// Above 1, wolves are hungry sooner (animals.rs).
    WolfHunger,
}

impl Lever {
    pub fn label(self) -> &'static str {
        match self {
            Lever::Harvest => "the harvest",
            Lever::Cold => "the cold",
            Lever::DryStorms => "dry storms",
            Lever::Sickness => "sickness",
            Lever::Herds => "the herds",
            Lever::WolfHunger => "the wolves",
        }
    }
    /// Levers that add (degrees) rather than multiply.
    fn additive(self) -> bool {
        self == Lever::Cold
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Scope {
    /// The valley the settlement is in.
    Valley,
    /// A place beyond it (expedition.rs Site id).
    Site(u32),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Answer {
    pub trigger: Trigger,
    pub lever: Lever,
    pub scope: Scope,
    /// Multiplier, or degrees for Cold.
    pub strength: f32,
    pub from: u64,
    pub until: u64,
    /// The Trace event that records it.
    pub event: crate::ids::EventId,
}

/// What the deity has been noticing, day to day.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Watch {
    pub plenty_days: u32,
    pub hard_days: u32,
    pub last_major: u64,
    pub last_killing: u64,
    pub killing_seen: u64,
    /// Who struck the last killing blow, if the record knows (P11).
    #[serde(default)]
    pub last_killer: Option<(crate::ids::AgentId, crate::ids::AgentId)>,
    /// The tick Mirre last leaned each lever over the valley, in `Lever` order; 0 is never
    /// (OST-167). Mirre leans the one the valley has felt least lately.
    #[serde(default, skip_serializing_if = "never_leaned")]
    pub mirre_last: [u64; 6],
    /// Each living community's observances as the deity has seen them (OST-169).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rites: Vec<(crate::ids::CommunityId, RiteWatch)>,
    /// The tick of the last daily observance check, and of the last kept one noticed (OST-169).
    #[serde(default)]
    pub rites_checked: u64,
    #[serde(default)]
    pub devotion_seen: u64,
    /// True in play; false when read from a save from before rites were watched, so restore
    /// seeds `rites` and `devotion_seen` from `Faith::kept` (OST-169).
    #[serde(default)]
    pub rites_init: bool,
}

/// One community's observances as the deity has seen them (OST-169).
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct RiteWatch {
    /// Called observances in a row not kept; cleared when one is kept.
    pub lapses: u32,
    /// The tick of the last `Observance` row seen.
    pub kept: u64,
    /// The tick of the last `ObservanceLapsed` row seen, so the next morning's check of the
    /// season's observance does not count the same lapse twice.
    pub lapsed: u64,
    /// The tick this community's shrine last fell untended.
    pub untended: u64,
    /// The lapse count and untended-shrine tick already answered with `Neglect`, so a streak
    /// is answered once rather than again whenever the cooldown ends.
    pub neglect_answered: u32,
    pub untended_answered: u64,
}

fn never_leaned(last: &[u64; 6]) -> bool {
    last.iter().all(|&t| t == 0)
}

fn rite_watch(wt: &mut Watch, cid: crate::ids::CommunityId) -> &mut RiteWatch {
    let i = match wt.rites.iter().position(|(c, _)| *c == cid) {
        Some(i) => i,
        None => {
            wt.rites.push((cid, RiteWatch::default()));
            wt.rites.len() - 1
        }
    };
    &mut wt.rites[i].1
}

/// Whether `cid` had anyone at the season's noon who could be called to keep its observance
/// (observances.rs `gather` and `leader`; #415 rule 7): a grown member here in the valley,
/// within reach of the shrine or home, with food, drink, stores and wet-weather cover secured.
/// A camp whose grown members are away on a caravan or band, or short of food or drink, is not
/// called, so letting the rite pass is no neglect.
fn rite_called(w: &World, cid: crate::ids::CommunityId) -> bool {
    let Some(c) = w.communities.iter().find(|c| c.id == cid && !c.dissolved) else {
        return false;
    };
    let at = crate::shrines::of(w, cid).unwrap_or_else(|| w.grid.surface(c.home.x, c.home.y));
    let days = crate::systems::settlement::food_days(w, cid);
    w.agents.iter().any(|a| {
        if !(a.alive
            && a.species == crate::agents::Species::Person
            && a.community == Some(cid)
            && a.of_age(w.meta.tick)
            && !crate::heresy::apart(w, cid, a.id)
            && a.band.is_none()
            && a.caravan.is_none()
            && !a.leaving
            && a.pos.z == at.z
            && a.pos.dist(at) <= 45)
        {
            return false;
        }
        // At 04:00 `secured` counts night shelter for anyone without a known bed; the noon
        // call (observances.rs `gather`, at 11:00) asks food, drink, stores and cover from rain.
        let s = crate::systems::decide::secured(w, a, Some(days));
        !s.thirsty
            && !s.hungry
            && !s.short
            && (!w.weather.sky.wet() || crate::systems::decide::rain_cover(w, a.pos))
    })
}

pub struct Deity {
    pub name: &'static str,
    pub title: &'static str,
    pub motive: Motive,
}

pub fn of(engine: Engine) -> Deity {
    match engine {
        Engine::Steady => Deity {
            name: "Aun",
            title: "who keeps the balance",
            motive: Motive::Balance,
        },
        Engine::Relentless => Deity {
            name: "Hask",
            title: "who tests the strong",
            motive: Motive::Test,
        },
        Engine::Whimsical => Deity {
            name: "Mirre",
            title: "who is amused",
            motive: Motive::Amusement,
        },
    }
}

/// What each deity notices and how it answers, for the new-game screen.
pub fn about(engine: Engine) -> &'static str {
    match engine {
        Engine::Steady => {
            "Notices a place grown fat, or one stuck in a long hard stretch, and leans its \
             harvest the other way. Valleys under Aun even out over the years."
        }
        Engine::Relentless => {
            "Notices whoever is doing well, a place well peopled or long untroubled, and \
             answers with dry storms and fever. The strong are tested; the broken are let be."
        }
        Engine::Whimsical => {
            "Notices a place where nothing has happened for too long, and leans on whatever \
             would be interesting, kind or cruel."
        }
    }
}

/// How hard the deity currently leans `lever` over `scope`: the product of active multipliers
/// (1.0 when none), or for Cold the sum of degrees (0.0 when none).
pub fn lean(w: &World, lever: Lever, scope: Scope) -> f32 {
    let now = w.meta.tick;
    let active = w
        .deity_answers
        .iter()
        .filter(|a| a.lever == lever && a.scope == scope && a.from <= now && now < a.until);
    if lever.additive() {
        active.map(|a| a.strength).sum()
    } else {
        active.map(|a| a.strength).product()
    }
}

/// Every tick: notice what happened (cheap). At 04:00: decide.
/// Seed the rite watch from `Faith::kept` when restoring a save from before rites were watched
/// (OST-169), so a rite already kept before the save — including an `Observance` row in
/// `Snapshot::last_events` from the save's own tick — is not answered again after the load.
pub fn seed_rites_on_load(w: &mut World) {
    if w.deity_watch.rites_init {
        return;
    }
    let mut wt = std::mem::take(&mut w.deity_watch);
    for &(cid, t) in &w.faith.kept {
        rite_watch(&mut wt, cid).kept = t;
    }
    wt.devotion_seen = w.faith.kept.iter().map(|&(_, t)| t).max().unwrap_or(0);
    wt.rites_init = true;
    w.deity_watch = wt;
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    for e in &w.last_events {
        if e.severity >= Severity::Major {
            w.deity_watch.last_major = e.tick;
        }
        if let EventKind::Died { cause, agent } = &e.kind {
            if cause.contains("fight") || cause.contains("killed") || cause.contains("stranger") {
                w.deity_watch.last_killing = e.tick;
                // The one whose blow it was, if a wound of the dead names them.
                let by = w
                    .agents
                    .iter()
                    .find(|a| a.id == *agent)
                    .and_then(|a| a.body.wounds.iter().rev().find_map(|wd| wd.by));
                if let Some(by) = by {
                    w.deity_watch.last_killer = Some((by, *agent));
                }
            }
        }
        match &e.kind {
            EventKind::Observance { community, .. } => {
                let rw = rite_watch(&mut w.deity_watch, *community);
                rw.kept = rw.kept.max(e.tick);
                rw.lapses = 0;
                rw.neglect_answered = 0;
            }
            EventKind::ObservanceLapsed { community, .. } => {
                let rw = rite_watch(&mut w.deity_watch, *community);
                rw.lapsed = rw.lapsed.max(e.tick);
                rw.lapses += 1;
            }
            EventKind::ShrineLost { community, why } if why.contains("untended") => {
                let rw = rite_watch(&mut w.deity_watch, *community);
                rw.untended = rw.untended.max(e.tick);
            }
            _ => {}
        }
    }
    if tick % TICKS_PER_DAY != 4 * TICKS_PER_HOUR + 11 || w.since_party() < TICKS_PER_DAY {
        return;
    }
    // Forget answers long over.
    w.deity_answers
        .retain(|a| a.until + 60 * TICKS_PER_DAY > tick);
    let day = tick / TICKS_PER_DAY;
    let mut r = stream(w.meta.seed, &[purpose::DEITY, day]);
    let deity = of(w.meta.engine);
    let noticed = notice(w);
    for (trigger, scope) in noticed {
        answer(w, &deity, trigger, scope, &mut r);
    }
}

/// What is true today that a deity might answer.
fn notice(w: &mut World) -> Vec<(Trigger, Scope)> {
    let tick = w.meta.tick;
    let mut out = Vec::new();
    let people: Vec<&crate::agents::Agent> = w
        .agents
        .iter()
        .filter(|a| a.alive && a.community.is_some())
        .collect();
    if !people.is_empty() {
        let n = people.len() as f32;
        let food: u32 = w
            .items
            .iter()
            .filter(|it| it.kind.is_food())
            .map(|it| it.count)
            .sum();
        let starving = people.iter().filter(|a| a.needs.hunger < 0.15).count();
        let sick = people.iter().filter(|a| a.body.illness.is_some()).count();
        let t = crate::engine::tension(w);
        // Plenty is about food and how people are, not about building still to do.
        let plenty = food as f32 / n >= 6.0
            && crate::engine::strain(w) < 0.3
            && starving * 10 <= people.len()
            && sick == 0;
        let hard = t > 0.5 || starving * 4 >= people.len() || sick * 3 >= people.len();
        // (OST-169) Observances are called at noon on the first day of each season
        // (observances.rs), which at this look is yesterday's noon once the arrival's first day
        // is past. A kept one cleared its lapses when its row was seen; one called and not kept
        // lapses again, whether or not observances.rs told the lapse a second time.
        let rites_due = w.since_arrival() >= 2 * TICKS_PER_DAY && w.calendar().day_of_season == 2;
        let live: Vec<crate::ids::CommunityId> = w
            .communities
            .iter()
            .filter(|c| {
                !c.dissolved
                    && w.agents.iter().any(|a| {
                        a.alive
                            && a.species == crate::agents::Species::Person
                            && a.community == Some(c.id)
                    })
            })
            .map(|c| c.id)
            .collect();
        let called: Vec<crate::ids::CommunityId> = if rites_due {
            live.iter()
                .copied()
                .filter(|&cid| rite_called(w, cid))
                .collect()
        } else {
            Vec::new()
        };
        let wt = &mut w.deity_watch;
        wt.plenty_days = if plenty { wt.plenty_days + 1 } else { 0 };
        wt.hard_days = if hard { wt.hard_days + 1 } else { 0 };
        if wt.plenty_days >= 3 {
            out.push((Trigger::Plenty, Scope::Valley));
        }
        if wt.hard_days >= 2 {
            out.push((Trigger::Hardship, Scope::Valley));
        }
        if wt.last_killing > wt.killing_seen {
            wt.killing_seen = wt.last_killing;
            out.push((Trigger::Killing, Scope::Valley));
        }
        // (OST-131) The quiet counts from the latest party's arrival: the old chapter's
        // last major event belongs to the old chapter, and a new settlement should not
        // wake to a long quiet that was not theirs.
        if tick.saturating_sub(wt.last_major.max(w.meta.epoch).max(w.meta.arrived))
            > 5 * TICKS_PER_DAY
        {
            out.push((Trigger::LongQuiet, Scope::Valley));
        }
        // A community that has dissolved or died out is forgotten, so its lapses or fallen
        // shrine never answer over the living valley.
        wt.rites.retain(|(cid, _)| live.contains(cid));
        let checked = wt.rites_checked;
        if rites_due {
            wt.rites_checked = tick;
            for cid in called {
                let rw = rite_watch(wt, cid);
                if rw.kept <= checked && rw.lapsed <= checked {
                    rw.lapses += 1;
                }
            }
        }
        let mut kept_today = false;
        let mut neglect_due = false;
        let mut neglect_state = false;
        let mut last_kept = wt.devotion_seen;
        for &cid in &live {
            let Some((_, rw)) = wt.rites.iter().find(|(c, _)| *c == cid) else {
                continue;
            };
            kept_today |= rw.kept > checked;
            last_kept = last_kept.max(rw.kept);
            if rw.lapses >= 2 {
                neglect_state = true;
                neglect_due |= rw.neglect_answered < rw.lapses;
            }
            neglect_due |= rw.untended > 0
                && tick.saturating_sub(rw.untended) <= TICKS_PER_YEAR
                && rw.untended_answered < rw.untended;
        }
        // The leans reach the whole valley, so they answer only when the living communities
        // do not split: no valley-wide neglect while a community kept the rite, and no
        // valley-wide devotion while a community is letting its rites lapse.
        if neglect_due && !kept_today {
            out.push((Trigger::Neglect, Scope::Valley));
        }
        let devotion = last_kept > wt.devotion_seen;
        wt.devotion_seen = last_kept;
        if devotion && !neglect_state && !neglect_due {
            out.push((Trigger::Devotion, Scope::Valley));
        }
    }
    for s in &w.overworld.sites {
        if s.people == 0 {
            continue;
        }
        if s.hungry_days >= 3 {
            out.push((Trigger::SiteHunger, Scope::Site(s.id)));
        } else if s.food > s.people as f32 * 25.0 {
            out.push((Trigger::SiteFat, Scope::Site(s.id)));
        }
    }
    out
}

/// Is this trigger already being answered, or was it answered in the last three days (so the
/// deity does not pile on)? Valley triggers are answered over other scopes too (Hask answers
/// the valley's plenty over a neighbour's harvest), so for them any scope counts.
fn answering(w: &World, trigger: Trigger, scope: Scope) -> bool {
    let now = w.meta.tick;
    let valley = matches!(
        trigger,
        Trigger::Plenty
            | Trigger::Hardship
            | Trigger::Killing
            | Trigger::LongQuiet
            | Trigger::Devotion
            | Trigger::Neglect
    );
    w.deity_answers.iter().any(|a| {
        a.trigger == trigger && (valley || a.scope == scope) && now < a.until + 3 * TICKS_PER_DAY
    })
}

fn answer(
    w: &mut World,
    d: &Deity,
    trigger: Trigger,
    scope: Scope,
    r: &mut rand_chacha::ChaCha8Rng,
) {
    if answering(w, trigger, scope) {
        return;
    }
    let winter = w.calendar().season == Season::Winter;
    // (lever, scope, strength, days)
    let mut acts: Vec<(Lever, Scope, f32, u64)> = Vec::new();
    match (d.motive, trigger) {
        // Aun lifts what is low and lowers what is high.
        (Motive::Balance, Trigger::Hardship) => {
            acts.push((Lever::Herds, Scope::Valley, 1.8, 8));
            acts.push((Lever::Sickness, Scope::Valley, 0.5, 6));
        }
        (Motive::Balance, Trigger::Plenty) if w.deity_watch.plenty_days >= 6 => {
            acts.push((Lever::DryStorms, Scope::Valley, 2.0, 4));
        }
        (Motive::Balance, Trigger::SiteHunger) => acts.push((Lever::Harvest, scope, 1.5, 10)),
        (Motive::Balance, Trigger::SiteFat) => acts.push((Lever::Harvest, scope, 0.8, 8)),
        (Motive::Balance, Trigger::Killing) => acts.push((Lever::Cold, Scope::Valley, -3.0, 5)),
        // Aun notices the valley's rites too (OST-169): two called observances let lapse, or an
        // untended shrine fallen within the year, bring a colder, sicker stretch once per
        // streak; a kept observance brings kinder herds. Hask and Mirre do not notice rites here.
        (Motive::Balance, Trigger::Neglect) => {
            let tick = w.meta.tick;
            for (_, rw) in w.deity_watch.rites.iter_mut() {
                rw.neglect_answered = rw.neglect_answered.max(rw.lapses);
                if rw.untended > 0 && tick.saturating_sub(rw.untended) <= TICKS_PER_YEAR {
                    rw.untended_answered = rw.untended;
                }
            }
            acts.push((Lever::Cold, Scope::Valley, -2.0, 4));
            acts.push((Lever::Sickness, Scope::Valley, 1.3, 4));
        }
        (Motive::Balance, Trigger::Devotion) => {
            acts.push((Lever::Herds, Scope::Valley, 1.3, 4));
        }
        // Hask presses the strong: when the valley has plenty, a neighbour's harvest fails (and
        // hungry people come), the cold bites, and in winter the wolves grow bold. When the valley
        // is broken it lets go of everything it was pressing.
        (Motive::Test, Trigger::Plenty) => {
            if let Some(site) = nearest_inhabited(w, r) {
                acts.push((Lever::Harvest, Scope::Site(site), 0.3, 12));
            }
            acts.push((Lever::Cold, Scope::Valley, -4.0, 4));
            if winter {
                acts.push((Lever::WolfHunger, Scope::Valley, 2.0, 5));
            }
        }
        (Motive::Test, Trigger::Hardship) => {
            let now = w.meta.tick;
            for a in w.deity_answers.iter_mut() {
                if a.trigger == Trigger::Plenty && a.until > now {
                    a.until = now;
                }
            }
            acts.push((Lever::Sickness, Scope::Valley, 0.7, 5));
        }
        (Motive::Test, Trigger::Killing) => {
            acts.push((Lever::Cold, Scope::Valley, -5.0, 6));
            acts.push((Lever::WolfHunger, Scope::Valley, 2.0, 6));
            // And the killer is cursed with the Beast-hunger (P11).
            if let Some((by, of)) = w.deity_watch.last_killer.take() {
                let dead = w
                    .agents
                    .iter()
                    .find(|a| a.id == of)
                    .map(|a| a.name.clone())
                    .unwrap_or_default();
                if let Some(i) = w.agents.iter().position(|a| {
                    a.id == by && a.alive && a.species == crate::agents::Species::Person
                }) {
                    crate::conditions::take(
                        w,
                        i,
                        crate::conditions::ConditionKind::BeastHunger,
                        &format!("for the killing of {dead}, by {}'s will", d.name),
                        None,
                    );
                }
            }
        }
        (Motive::Test, Trigger::SiteFat) => acts.push((Lever::Harvest, scope, 0.7, 10)),
        // Mirre likes a long quiet least. It leans what the valley has not felt lately, and
        // answers plenty or a hard stretch once it has been still for five days (OST-167).
        (Motive::Amusement, Trigger::LongQuiet | Trigger::Plenty | Trigger::Hardship)
            if trigger == Trigger::LongQuiet || mirre_still(w) =>
        {
            if let Some(act) = mirre_lever(w) {
                w.deity_watch.mirre_last[act.0 as usize] = w.meta.tick;
                acts.push(act);
            }
        }
        (Motive::Amusement, Trigger::SiteHunger | Trigger::SiteFat) if r.gen_bool(0.3) => {
            acts.push((
                Lever::Harvest,
                scope,
                r.gen_range(0.4..1.6),
                r.gen_range(3..10),
            ));
        }
        _ => {}
    }
    let tick = w.meta.tick;
    for (lever, scope, strength, days) in acts {
        let place = match scope {
            Scope::Valley => "the region".to_string(),
            Scope::Site(id) => w
                .overworld
                .sites
                .iter()
                .find(|s| s.id == id)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| "a far place".into()),
        };
        let event = w.events.push(
            tick,
            None,
            Severity::Trace,
            EventKind::DeityAnswered {
                deity: d.name.to_string(),
                trigger: trigger.label().to_string(),
                lever: lever.label().to_string(),
                place,
                strength,
                days: days as u32,
            },
        );
        w.deity_answers.push(Answer {
            trigger,
            lever,
            scope,
            strength,
            from: tick,
            until: tick + days * TICKS_PER_DAY,
            event,
        });
    }
}

/// Mirre has leaned nothing over the valley for five days (OST-167).
fn mirre_still(w: &World) -> bool {
    let last = w.deity_watch.mirre_last.iter().copied().max().unwrap_or(0);
    w.meta.tick.saturating_sub(last) >= 5 * TICKS_PER_DAY
}

/// What Mirre leans over the valley today, as (lever, scope, strength, days) (OST-167). Of the
/// levers that can bite now (the cold in autumn or winter, dry storms after two dry days,
/// sickness while someone of the valley is ill, the herds while a grazing kind is under half its
/// cap, the harvest of the nearest inhabited place), the one it leaned longest ago, ties by
/// `Lever` order. It leans for 2 days and one more for each day since the last major event, at
/// most 6. None when nothing can bite. No stream is read: the same valley gets the same answer,
/// so Mirre's answers are a pattern people can notice (design-organic.md section 8).
pub fn mirre_lever(w: &World) -> Option<(Lever, Scope, f32, u64)> {
    let tick = w.meta.tick;
    let ill = w
        .agents
        .iter()
        .any(|a| a.alive && a.community.is_some() && a.body.illness.is_some());
    let thin = crate::systems::animals::HERD_KINDS.iter().any(|&s| {
        let n = w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == s)
            .count();
        crate::systems::animals::wild_cap(s).is_some_and(|cap| n * 2 < cap)
    });
    let site = nearest_site(w);
    // (OST-131) Same party-aware base as the notice: the quiet lever's reach describes
    // the new chapter's silence, not the fallow that came before it.
    let quiet = tick.saturating_sub(
        w.deity_watch
            .last_major
            .max(w.meta.epoch)
            .max(w.meta.arrived),
    ) / TICKS_PER_DAY;
    let days = (2 + quiet).min(6);
    let bites = [
        (Lever::Harvest, site.is_some()),
        (
            Lever::Cold,
            matches!(w.calendar().season, Season::Autumn | Season::Winter),
        ),
        (Lever::DryStorms, w.dry_hours >= 48),
        (Lever::Sickness, ill),
        (Lever::Herds, thin),
    ];
    let lever = bites
        .iter()
        .filter(|b| b.1)
        .map(|b| b.0)
        .min_by_key(|&l| (w.deity_watch.mirre_last[l as usize], l))?;
    Some(match lever {
        Lever::Harvest => (Lever::Harvest, Scope::Site(site?), 0.4, days + 4),
        Lever::Cold => (Lever::Cold, Scope::Valley, -6.0, days),
        Lever::DryStorms => (Lever::DryStorms, Scope::Valley, 3.0, days),
        Lever::Sickness => (Lever::Sickness, Scope::Valley, 1.8, days),
        _ => (Lever::Herds, Scope::Valley, 2.0, days),
    })
}

/// The nearest inhabited place beyond the valley (fewest travel days, ties by id), found
/// without a draw (OST-167).
fn nearest_site(w: &World) -> Option<u32> {
    w.overworld
        .sites
        .iter()
        .filter(|s| s.people > 0)
        .min_by_key(|s| (s.days, s.id))
        .map(|s| s.id)
}

/// An inhabited place beyond the valley, nearer ones likelier (fewer travel days).
fn nearest_inhabited(w: &World, r: &mut rand_chacha::ChaCha8Rng) -> Option<u32> {
    let sites: Vec<&crate::expedition::Site> =
        w.overworld.sites.iter().filter(|s| s.people > 0).collect();
    if sites.is_empty() {
        return None;
    }
    let total: f32 = sites.iter().map(|s| 1.0 / s.days.max(1) as f32).sum();
    let mut x = r.gen_range(0.0..total);
    for s in &sites {
        x -= 1.0 / s.days.max(1) as f32;
        if x <= 0.0 {
            return Some(s.id);
        }
    }
    sites.last().map(|s| s.id)
}

impl World {
    pub fn lean(&self, lever: Lever, scope: Scope) -> f32 {
        lean(self, lever, scope)
    }
}
