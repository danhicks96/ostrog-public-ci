//! The deity (design-organic.md section 8): the storyteller, with motives and triggers.
//!
//! A deity fires nothing. Once a day it looks at the world: the settlement in the valley at full
//! detail and the places beyond it at the grain of their food stores. When something it cares
//! about is true (plenty grown idle, a hard stretch, a killing, a long quiet, a neighbour starving
//! or fat), it answers by leaning one of the world's own mechanisms for some days: a place's
//! harvest, the cold, dry storms, sickness, the herds, the boldness of wolves. Generators read
//! those leans through `lean()`. A raid still comes from people who are hungry; the deity only
//! made their harvest fail. Every answer is kept with the trigger and day that caused it, and
//! recorded as a Trace event, so History can explain it while the feed never shows it.
//!
//! The three deities are the three old Engine modes, so saves keep their choice:
//! Steady is Aun, who keeps the balance; Relentless is Hask, who tests the strong; Whimsical is
//! Mirre, who is amused.

use crate::engine::Engine;
use crate::events::{EventKind, Severity};
use crate::rng::{purpose, stream};
use crate::time::{Season, TICKS_PER_DAY, TICKS_PER_HOUR};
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
    /// Appended (#43): the valley has come through a crisis and is picking itself up.
    Recovery,
    /// Appended (#85): a grave of a living community's dead has gone a year unvisited by its own.
    UntendedGrave,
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
            Trigger::Recovery => "a recovery",
            Trigger::UntendedGrave => "a grave untended",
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
    /// Appended (OST-168): for each far site Mirre has answered, its id, the tick of that answer
    /// and whether it leaned the harvest up. Mirre turns the other way next time.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mirre_sites: Vec<(u32, u64, bool)>,
    /// Appended (#43): the crisis end already answered as a recovery.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub recovery_seen: u64,
    /// Appended (#85): each grave's dead and the tick their own people last stood by it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tended: Vec<(crate::ids::AgentId, u64)>,
    /// Appended (#85): graves already noticed as untended.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub untended_seen: Vec<crate::ids::AgentId>,
}

fn is_zero(t: &u64) -> bool {
    *t == 0
}

fn never_leaned(last: &[u64; 6]) -> bool {
    last.iter().all(|&t| t == 0)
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
    }
    if tick % TICKS_PER_HOUR == 7 {
        record_tending(w);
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
/// (#85) Note each grave whose own people (kin of the dead) stand within two tiles of it now.
/// A stranger's reading does not count.
fn record_tending(w: &mut World) {
    if w.graves.is_empty() {
        return;
    }
    let tick = w.meta.tick;
    let mut seen: Vec<crate::ids::AgentId> = Vec::new();
    for g in &w.graves {
        let Some(d) = w.agents.iter().find(|a| a.id == g.dead) else {
            continue;
        };
        let near = w.agents.iter().any(|k| {
            k.alive
                && k.id != g.dead
                && k.pos.z == g.pos.z
                && k.pos.dist(g.pos) <= 2
                && crate::accounts::kin_of(d, k)
        });
        if near {
            seen.push(g.dead);
        }
    }
    for id in seen {
        match w.deity_watch.tended.iter_mut().find(|t| t.0 == id) {
            Some(t) => t.1 = tick,
            None => w.deity_watch.tended.push((id, tick)),
        }
    }
}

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
        // (#85) A grave unvisited by its own for twenty days (a year) while the dead's kin live
        // within forty tiles: noticed once per grave.
        let unseen: Vec<crate::ids::AgentId> = w
            .graves
            .iter()
            .filter(|g| !w.deity_watch.untended_seen.contains(&g.dead))
            .filter(|g| {
                let last = w
                    .deity_watch
                    .tended
                    .iter()
                    .find(|t| t.0 == g.dead)
                    .map_or(g.laid, |t| t.1.max(g.laid));
                tick.saturating_sub(last) >= 20 * TICKS_PER_DAY
            })
            .filter(|g| {
                let d = w.agents.iter().find(|a| a.id == g.dead);
                w.agents.iter().any(|k| {
                    k.alive
                        && k.pos.dist(g.pos) <= 40
                        && d.is_some_and(|d| crate::accounts::kin_of(d, k))
                })
            })
            .map(|g| g.dead)
            .collect();
        if let Some(first) = unseen.first() {
            w.deity_watch.untended_seen.push(*first);
            out.push((Trigger::UntendedGrave, Scope::Valley));
        }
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
        // (#43) Once per crisis, the day after it ended.
        let end = w.storyteller.last_crisis_end;
        if end > 0 && end > wt.recovery_seen && tick >= end + TICKS_PER_DAY {
            wt.recovery_seen = end;
            out.push((Trigger::Recovery, Scope::Valley));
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
            | Trigger::Recovery
            | Trigger::UntendedGrave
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
        // (#43) A valley picking itself up. Aun eases it: more herds, and the hungry places
        // beyond fed, so fewer bands come. Hask tests the strong and does not coddle. Mirre
        // may help, or not.
        (Motive::Balance, Trigger::Recovery) => {
            acts.push((Lever::Herds, Scope::Valley, 1.8, 8));
            let hungry: Vec<u32> = w
                .overworld
                .sites
                .iter()
                .filter(|s| s.people > 0 && s.hungry_days >= 1)
                .map(|s| s.id)
                .collect();
            for id in hungry {
                acts.push((Lever::Harvest, Scope::Site(id), 1.5, 10));
            }
        }
        // (#85) The dead's own people let a grave go to weeds. Aun, who keeps the balance, leans
        // the cold on the valley a few days; the others let it be.
        (Motive::Balance, Trigger::UntendedGrave) => {
            acts.push((Lever::Cold, Scope::Valley, -2.0, 3))
        }
        (Motive::Test, Trigger::Recovery) => acts.push((Lever::Sickness, Scope::Valley, 0.7, 5)),
        (Motive::Amusement, Trigger::Recovery) => {
            let days = r.gen_range(2..=7u64);
            match r.gen_range(0..3) {
                0 => acts.push((Lever::Herds, Scope::Valley, 2.0, days)),
                1 => {
                    if let Some(site) = nearest_inhabited(w, r) {
                        acts.push((Lever::Harvest, Scope::Site(site), 1.6, days));
                    }
                }
                _ => {}
            }
        }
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
        // OST-168. Mirre turns a neighbour's luck in turn: it answers a site it has not leaned on
        // for ten days, the other way from last time, so a place fattened one year and starved
        // the next is a pattern its people can notice. No stream is read.
        (Motive::Amusement, Trigger::SiteHunger | Trigger::SiteFat) => {
            if let Scope::Site(id) = scope {
                if let Some(up) = mirre_site_lean(w, id, trigger == Trigger::SiteHunger) {
                    acts.push((Lever::Harvest, scope, if up { 1.4 } else { 0.6 }, 6));
                }
            }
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

/// Which way Mirre leans the harvest of this site now (`true` is up), or `None` if it leaned on it
/// in the last ten days. The other way from its last answer there; the first time, up on a hungry
/// site and down on a fat one. Notes the answer (OST-168).
fn mirre_site_lean(w: &mut World, site: u32, hungry: bool) -> Option<bool> {
    let now = w.meta.tick;
    let seen = w.deity_watch.mirre_sites.iter().position(|s| s.0 == site);
    let up = match seen {
        Some(k) => {
            let (_, at, was_up) = w.deity_watch.mirre_sites[k];
            if now.saturating_sub(at) < 10 * TICKS_PER_DAY {
                return None;
            }
            !was_up
        }
        None => hungry,
    };
    match seen {
        Some(k) => w.deity_watch.mirre_sites[k] = (site, now, up),
        None => w.deity_watch.mirre_sites.push((site, now, up)),
    }
    Some(up)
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
