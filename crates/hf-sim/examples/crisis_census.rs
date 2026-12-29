//! OST-513: what a siege, a flood or a capture left in people: mood, stress and thoughts before,
//! during and after each one. Read-only: it only looks at the world, draws no random number and
//! changes nothing.
//!
//! One tick is observed as `let pre = pre_tick(&w); w.step(); census.note(&pre, &w, &w.last_events)`.
//! `Captured` is pushed by the `threats` stage, which also moves the captive to
//! `w.overworld.away` in the same tick, and the observers after `flush` then act on the row. So
//! who a captive's kin are (their ids and relations, which of the living, on the map or off it)
//! and each kin's `before` reading are fixed from `pre`. What is read of them later comes from
//! the world after a step, matched to those ids: the `after` reading, and every daily sample
//! from the capture's tick on. The daily samples of the days before the capture were likewise
//! taken after their own steps, and are picked out by the same ids. The set is never revised:
//! someone who becomes kin later is not added, and a kin dead or off the map when a sample is
//! taken is missing from it.
//!
//! A crisis begins with `Besieged`, `Flooded` or `Captured` and ends with `SiegeLifted` or
//! `HostSated` (matched by site name), `Receded`, or `Returned` (matched by person). One already
//! going when first seen is `Onset::Resumed`: what came before is unknown. An end row is paired
//! only when exactly one open crisis can be meant and no tick was passed over since it was
//! entered. Otherwise the crisis is `End::Missing`: no end row (`Unrecorded`), ticks passed over
//! (`Gap`), or more than one it could be (`Ambiguous`). An end row paired with nothing is kept in
//! `unpaired`. After a gap or an ambiguity, whatever the world still holds is entered afresh as
//! resumed, never joined to an earlier entry, though it may be the same one. Nothing unknown is
//! printed as 0: it is "unavailable".
//!
//! Everyone of a community on the map is read for two separate sample paths: on each hour for
//! sieges and floods, once a day at 18:00 for captures' kin. Windows are half open:
//! before = 5 days up to the onset, during = onset to end, last day = the day up to the end,
//! after = 5 days from the end. With no paired end there is no last day or after, and during runs
//! only to the last tick it was known to be going (from first sight, if the onset is unknown).
//! Each window states the hours observed out of its length, and the samples it got out of those
//! it should have. It is whole only if every tick of it was observed (and, for during, it has an
//! onset tick and a paired end row); otherwise it is truncated. A change in median mood or mean stress
//! is given only between two comparable windows: whole, every expected sample taken, someone
//! read in each, and no kin-day missing. Otherwise it is unavailable, which is not a change of 0.
//!
//! Hourly and daily samples of everyone are held for 5 days, as prehistory for what begins
//! next. Beyond that an hourly sample is only in each siege's or flood's window tallies, whose
//! size does not grow with its length; their medians are to the nearest 0.001. A daily sample is
//! only in the evidence of each capture with known kin whose windows it falls in: those kin's
//! readings, each capture holding its own, so medians stay exact. That evidence grows with the
//! days the captive is held. A window reaching back past what was still held when it was filled
//! (a camp first seen long after it was pitched, a row noted late) is short of samples and
//! truncated. An episode that no later sample can fall in is retired: observing no longer visits
//! it, and its figures stay.
//! A siege's people are the grown members of the community nearest the camp at the onset, a
//! flood's are every community's, a capture's are the captive's kin. Overlapping crises are not
//! separated. A routed band has no host-specific end row, so a gone host without a paired
//! siege end is marked unrecorded rather than paired by the band's name alone. Dated thoughts and memories show timing, not what caused them. Reported journeys
//! are caravan formations and recorded solo or caravan departures to the captor's site. These
//! are destinations, not inferred rescue motives.
//!
//! Run: cargo run --release -p hf-sim --example crisis_census -- <seed> <days> [engine]
//! (default 700 days, Steady). The tests (`tests/sieges.rs`) include this file.
#![allow(dead_code)]
use hf_sim::agents::{Agent, Species};
use hf_sim::engine::Engine;
use hf_sim::events::{Event, EventKind};
use hf_sim::expedition::Purpose;
use hf_sim::ids::{AgentId, CommunityId, EventId};
use hf_sim::mind::feelings::FeelingKind;
use hf_sim::mind::ThoughtKind;
use hf_sim::threat::BandState;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::World;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The tick of each day of the daily samples.
pub const SAMPLE_AT: u64 = 18 * TICKS_PER_HOUR;
/// Days in the before and after windows.
pub const WINDOW_DAYS: u64 = 5;
/// As `view::alive`'s `mood_hi` and `mood_clamped`.
pub const MOOD_HIGH: f32 = 0.9;
pub const MOOD_CLAMPED: f32 = 0.995;

#[derive(Clone, Debug, PartialEq)]
pub struct Reading {
    pub mood: f32,
    pub stress: f32,
    /// Each held thought and whom it is about.
    pub thoughts: Vec<(ThoughtKind, Option<AgentId>)>,
    pub feelings: Vec<(FeelingKind, Option<AgentId>)>,
}

impl Reading {
    fn of(a: &Agent) -> Self {
        Reading {
            mood: a.mood,
            stress: a.stress,
            thoughts: a.thoughts.list.iter().map(|t| (t.kind, t.about)).collect(),
            feelings: a.feelings.list.iter().map(|f| (f.kind, f.about)).collect(),
        }
    }

    pub fn thinks_of(&self, who: AgentId) -> bool {
        self.thoughts.iter().any(|t| t.1 == Some(who))
    }

    pub fn feels_about(&self, who: AgentId) -> bool {
        self.feelings.iter().any(|f| f.1 == Some(who))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relation {
    Partner,
    Mother,
    Father,
    Child,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Kin {
    pub id: AgentId,
    pub relation: Relation,
    pub on_map: bool,
    /// Just before the tick of the capture; unavailable for kin off the map, whose minds do
    /// not run.
    pub before: Option<Reading>,
    /// Just after that tick; unavailable for kin then off the map or dead.
    pub after: Option<Reading>,
}

#[derive(Clone, Debug)]
struct Person {
    alive: bool,
    on_map: bool,
    partner: Option<AgentId>,
    mother: Option<AgentId>,
    father: Option<AgentId>,
    children: Vec<AgentId>,
    reading: Reading,
}

/// What must be read before a tick. People are copied only while a host is camped, the one
/// state from which someone can be carried off.
#[derive(Clone, Debug)]
pub struct PreTick {
    tick: u64,
    people: Option<BTreeMap<AgentId, Person>>,
}

pub fn pre_tick(w: &World) -> PreTick {
    let camped = w
        .bands
        .iter()
        .any(|b| b.host && matches!(b.state, BandState::Camped(_)));
    let people = camped.then(|| {
        let on_map = w.agents.iter().map(|a| (a, true));
        let away = w.overworld.away.iter().map(|a| (a, false));
        on_map
            .chain(away)
            .map(|(a, on_map)| {
                let p = Person {
                    alive: a.alive,
                    on_map,
                    partner: a.partner,
                    mother: a.mother,
                    father: a.father,
                    children: a.children.clone(),
                    reading: Reading::of(a),
                };
                (a.id, p)
            })
            .collect()
    });
    PreTick {
        tick: w.meta.tick,
        people,
    }
}

/// The captive's living partner, parents and children from the reading before capture.
/// `None` (unavailable) when `pre` does not hold `who`.
fn kin_before(pre: &PreTick, who: AgentId) -> Option<Vec<Kin>> {
    let people = pre.people.as_ref()?;
    let a = people.get(&who)?;
    let mut near: Vec<(AgentId, Relation)> = Vec::new();
    near.extend(a.partner.map(|k| (k, Relation::Partner)));
    near.extend(a.mother.map(|k| (k, Relation::Mother)));
    near.extend(a.father.map(|k| (k, Relation::Father)));
    near.extend(a.children.iter().map(|k| (*k, Relation::Child)));
    let mut out: Vec<Kin> = Vec::new();
    for (id, relation) in near {
        let Some(p) = people.get(&id).filter(|p| p.alive) else {
            continue;
        };
        if id == who || out.iter().any(|k| k.id == id) {
            continue;
        }
        out.push(Kin {
            id,
            relation,
            on_map: p.on_map,
            before: p.on_map.then(|| p.reading.clone()),
            after: None,
        });
    }
    Some(out)
}

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// `people` is the community whose grown members are counted, if one could be named.
    Siege {
        site: String,
        people: Option<CommunityId>,
    },
    Flood,
    /// `kin` is `None` when unavailable; an empty list means they had none living.
    Capture {
        who: AgentId,
        site: Option<u32>,
        kin: Option<Vec<Kin>>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Onset {
    /// The recorded row that began it.
    Row { event: EventId, tick: u64 },
    /// Already going when first seen, at tick `found`. `since` only where the world's state
    /// holds it.
    Resumed { since: Option<u64>, found: u64 },
}

impl Onset {
    pub fn tick(self) -> Option<u64> {
        match self {
            Onset::Row { tick, .. } => Some(tick),
            Onset::Resumed { since, .. } => since,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// Still going at the last tick observed.
    Open,
    /// The recorded row that ended it.
    Row { event: EventId, tick: u64 },
    /// No end can be paired with it. `last_held` is the observed tick before `noticed`.
    Missing {
        why: Lost,
        last_held: u64,
        noticed: u64,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lost {
    /// The world stopped holding it and no end row was seen.
    Unrecorded,
    /// Ticks were passed over: it may have ended in them and another begun.
    Gap,
    /// An end row, or the hosts still camped, could belong to more than one.
    Ambiguous,
}

/// An end row that was paired with no crisis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Unpaired {
    pub event: EventId,
    pub tick: u64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Crisis {
    pub what: What,
    pub onset: Onset,
    noted_at: u64,
    pub end: End,
    /// A siege's or flood's hourly samples, one tally per `Span`; unused for a capture.
    tallies: [Tally; 4],
    /// For a capture with known kin: each daily sample that falls in one of its windows, with
    /// the readings of those kin in it (perhaps none), in tick order.
    kin_days: Vec<(u64, BTreeMap<AgentId, Reading>)>,
    /// Recorded departures specifically destined for the site that held this captive.
    pub departures: Vec<EventId>,
    /// Caravan IDs actually observed forming for that site during the holding.
    pub formed_caravans: BTreeSet<u32>,
    unknown_departure: bool,
    /// Per `Span`: the newest sample tick already dropped from the prehistory when the window
    /// was filled from it.
    dropped: [Option<u64>; 4],
}

impl Crisis {
    fn new(what: What, onset: Onset, noted_at: u64) -> Self {
        Crisis {
            what,
            onset,
            noted_at,
            end: End::Open,
            tallies: Default::default(),
            kin_days: Vec::new(),
            departures: Vec::new(),
            formed_caravans: BTreeSet::new(),
            unknown_departure: false,
            dropped: [None; 4],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Span {
    Before,
    During,
    LastDay,
    After,
}

const SPANS: [Span; 4] = [Span::Before, Span::During, Span::LastDay, Span::After];

#[derive(Clone, Debug, PartialEq)]
pub struct Stats {
    /// Ticks of the window that were observed, out of its length.
    pub ticks: u64,
    pub length: u64,
    /// Every tick of it was observed, no sample of it had been dropped from the prehistory
    /// before it was filled and, for during, both its ends are known; else truncated.
    pub whole: bool,
    /// Samples taken, out of those the window should hold: hourly for a siege or flood, daily
    /// for a capture.
    pub samples: u64,
    pub expected: u64,
    /// Samples taken in which none of the window's people was read.
    pub empty: u64,
    /// Person-samples read.
    pub readings: usize,
    /// For a capture: kin-days with a sample taken but that kin not in it.
    pub missing: Option<usize>,
    /// Unavailable when there are no readings, as are the other figures.
    pub mood: Option<f32>,
    pub stress: Option<f32>,
    pub mean_stress: Option<f32>,
    /// Distinct people sampled holding a thought or memory dated within the episode,
    /// regardless of what caused it. No date-based count when the onset is unknown.
    pub people_with_dated_mind: Option<usize>,
    pub mood_hi: Option<f32>,
    pub mood_clamped: Option<f32>,
    /// Person-samples holding each kind of thought.
    pub thoughts: BTreeMap<ThoughtKind, usize>,
}

impl Stats {
    /// Whether its figures may be set against another window's.
    pub fn comparable(&self) -> bool {
        self.whole
            && self.expected > 0
            && self.samples == self.expected
            && self.empty == 0
            && self.missing.unwrap_or(0) == 0
    }
}

/// How many readings fell on each thousandth.
#[derive(Clone, Debug, Default, PartialEq)]
struct Bins(BTreeMap<i32, usize>);

impl Bins {
    fn add(&mut self, x: f32) {
        *self.0.entry((x * 1000.0).round() as i32).or_default() += 1;
    }

    /// As `median`, of the binned values.
    fn median(&self) -> Option<f32> {
        let n: usize = self.0.values().sum();
        let nth = |k: usize| {
            let mut below = 0;
            self.0.iter().find_map(|(bin, count)| {
                below += count;
                (below > k).then_some(*bin as f32 / 1000.0)
            })
        };
        if n == 0 {
            return None;
        }
        Some((nth((n - 1) / 2)? + nth(n / 2)?) / 2.0)
    }
}

/// What one window has gathered from its samples.
#[derive(Clone, Debug, Default, PartialEq)]
struct Tally {
    samples: u64,
    empty: u64,
    readings: usize,
    mood: Bins,
    stress: Bins,
    stress_sum: f64,
    dated_people: BTreeSet<AgentId>,
    mood_hi: usize,
    mood_clamped: usize,
    thoughts: BTreeMap<ThoughtKind, usize>,
}

impl Tally {
    /// Add one sample: the readings of the window's people in it, perhaps none.
    fn add<'a>(&mut self, people: impl Iterator<Item = &'a Reading>) {
        self.samples += 1;
        let had = self.readings;
        for r in people {
            self.readings += 1;
            self.mood.add(r.mood);
            self.stress.add(r.stress);
            self.stress_sum += f64::from(r.stress);
            self.mood_hi += usize::from(r.mood >= MOOD_HIGH);
            self.mood_clamped += usize::from(r.mood >= MOOD_CLAMPED);
            let kinds: BTreeSet<ThoughtKind> = r.thoughts.iter().map(|t| t.0).collect();
            for k in kinds {
                *self.thoughts.entry(k).or_default() += 1;
            }
        }
        self.empty += u64::from(self.readings == had);
    }
}

#[derive(Clone, Debug)]
struct Sampled {
    community: Option<CommunityId>,
    banded: bool,
    child: bool,
    reading: Reading,
    mind_dates: Vec<u64>,
}

type People = BTreeMap<AgentId, Sampled>;

/// The samples of everyone from the last `WINDOW_DAYS`, oldest first.
#[derive(Clone, Debug, Default)]
struct Recent {
    held: VecDeque<(u64, People)>,
    /// The newest sample tick no longer held.
    dropped: Option<u64>,
}

impl Recent {
    /// Hold the sample of `tick`, in place of one already held for it, and drop what is more
    /// than `WINDOW_DAYS` older.
    fn keep(&mut self, tick: u64, people: People) {
        if self.held.back().is_some_and(|h| h.0 == tick) {
            self.held.pop_back();
        }
        self.held.push_back((tick, people));
        let span = WINDOW_DAYS * TICKS_PER_DAY;
        while self.held.front().is_some_and(|h| h.0 + span < tick) {
            self.dropped = self.held.pop_front().map(|h| h.0);
        }
    }
}

/// Add to a capture's evidence the daily sample of `tick`, in place of one already there.
fn keep_kin(c: &mut Crisis, tick: u64, sample: &People) {
    let What::Capture { kin: Some(kin), .. } = &c.what else {
        return;
    };
    let theirs: BTreeMap<AgentId, Reading> = sample
        .iter()
        .filter(|(id, _)| kin.iter().any(|k| k.id == **id))
        .map(|(id, s)| (*id, s.reading.clone()))
        .collect();
    if c.kin_days.last().is_some_and(|d| d.0 == tick) {
        c.kin_days.pop();
    }
    c.kin_days.push((tick, theirs));
}

/// How much a census holds as prehistory and bookkeeping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Holding {
    /// Hourly and daily samples of everyone.
    pub hourly: usize,
    pub daily: usize,
    /// Ids of crisis rows already noted.
    pub rows: usize,
    /// Episodes not yet retired.
    pub active: usize,
}

/// Add to a siege's or flood's tally those of one hourly sample who are its people.
fn tally_hour(
    tally: &mut Tally,
    what: &What,
    onset: Option<u64>,
    end: End,
    tick: u64,
    sample: &People,
) {
    let people = sample.iter().filter(|(_, s)| {
        !s.banded
            && match what {
                What::Siege { people, .. } => {
                    people.is_some() && *people == s.community && !s.child
                }
                What::Flood => s.community.is_some(),
                What::Capture { .. } => false,
            }
    });
    tally.add(people.clone().map(|(_, s)| &s.reading));
    if let Some(from) = onset {
        // Only dates already seen at this sample. A short memory dates the record, a long
        // memory dates its formation, and a refreshed thought dates its current holding.
        let to = match end {
            End::Row { tick: end, .. } => end.min(tick + 1),
            _ => tick + 1,
        };
        tally.dated_people.extend(
            people
                .filter(|(_, s)| s.mind_dates.iter().any(|d| (from..to).contains(d)))
                .map(|(id, _)| *id),
        );
    }
}

#[derive(Clone, Debug)]
pub struct Census {
    pub attached: u64,
    pub last: u64,
    /// Ticks passed over between two calls of `note`: rows in them were not seen.
    pub skipped: u64,
    pub crises: Vec<Crisis>,
    pub unpaired: Vec<Unpaired>,
    /// The unbroken runs of observed ticks, each half open.
    runs: Vec<(u64, u64)>,
    /// The recent daily samples, read only for captures.
    daily: Recent,
    /// The recent hourly samples, read only for sieges and floods.
    hourly: Recent,
    /// The crises not yet retired, as ascending indices into `crises`. Every open one is here.
    active: Vec<usize>,
    /// The ids of the crisis rows noted.
    seen: BTreeSet<u32>,
}

impl Census {
    /// Begin watching `w`. Whatever is already going on is entered as resumed.
    pub fn attach(w: &World) -> Self {
        let tick = w.meta.tick;
        let mut c = Census {
            attached: tick,
            last: tick,
            skipped: 0,
            crises: Vec::new(),
            unpaired: Vec::new(),
            runs: vec![(tick, tick + 1)],
            daily: Recent::default(),
            hourly: Recent::default(),
            active: Vec::new(),
            seen: BTreeSet::new(),
        };
        c.resume(w);
        c.sample(w);
        c
    }

    /// Enter as resumed whatever `w` holds that no open crisis stands for.
    fn resume(&mut self, w: &World) {
        let found = w.meta.tick;
        let mut claimed = BTreeSet::new();
        for (what, since) in held(w) {
            let open = self.active.iter().copied().find(|&i| {
                let c = &self.crises[i];
                c.end == End::Open
                    && !claimed.contains(&i)
                    && same(&c.what, &what)
                    // Camps of one name are told apart by when they were pitched.
                    && (!matches!(what, What::Siege { .. }) || c.onset.tick() == since)
            });
            if let Some(i) = open {
                claimed.insert(i);
                continue;
            }
            claimed.insert(self.crises.len());
            self.enter(Crisis::new(what, Onset::Resumed { since, found }, found));
        }
    }

    /// Note a tick's rows against the world right after it, with `pre` read right before it. A
    /// row already noted (by its id) is passed over.
    pub fn note(&mut self, pre: &PreTick, w: &World, events: &[Event]) {
        let now = w.meta.tick;
        let before = self.last;
        let passed = now.saturating_sub(before + 1);
        self.skipped += passed;
        self.last = now;
        match self.runs.last_mut() {
            Some(run) if passed == 0 => run.1 = run.1.max(now + 1),
            _ => self.runs.push((now, now + 1)),
        }
        // Set when continuity is lost, so that what is still held must be entered afresh.
        let mut lost = passed > 0;
        if lost {
            self.lose(|_| true, Lost::Gap, before, now);
        }
        for e in events {
            if matches!(
                e.kind,
                EventKind::WentAway { .. } | EventKind::CaravanLeft { .. }
            ) {
                self.note_departure(w, e);
                continue;
            }
            if !concerns(&e.kind) || !self.seen.insert(e.id.0) {
                continue;
            }
            let onset = Onset::Row {
                event: e.id,
                tick: e.tick,
            };
            let what = match &e.kind {
                EventKind::Besieged { site, .. } => What::Siege {
                    site: site.clone(),
                    people: e.at.and_then(|camp| besieged_community(w, camp)),
                },
                EventKind::Flooded { .. } => What::Flood,
                EventKind::Captured { agent, site } => {
                    // Kin only from a reading taken for this very tick.
                    let fresh = pre.tick == e.tick || pre.tick + 1 == e.tick;
                    let mut kin = if fresh { kin_before(pre, *agent) } else { None };
                    for k in kin.iter_mut().flatten() {
                        k.after = w
                            .agents
                            .iter()
                            .find(|a| a.id == k.id && a.alive)
                            .map(Reading::of);
                    }
                    What::Capture {
                        who: *agent,
                        site: capture_site(w, *agent, site),
                        kin,
                    }
                }
                EventKind::SiegeLifted { site, .. } | EventKind::HostSated { site, .. } => {
                    lost |= self.close(
                        e,
                        before,
                        now,
                        |x| matches!(x, What::Siege { site: s, .. } if s == site),
                    );
                    continue;
                }
                EventKind::Receded => {
                    lost |= self.close(e, before, now, |x| *x == What::Flood);
                    continue;
                }
                EventKind::Returned { agent, .. } => {
                    lost |= self.close(
                        e,
                        before,
                        now,
                        |x| matches!(x, What::Capture { who, .. } if who == agent),
                    );
                    continue;
                }
                _ => continue,
            };
            self.enter(Crisis::new(what, onset, now));
        }
        // What the world no longer holds. With some hosts of a name still camped, but fewer
        // than the sieges of it open, which one went cannot be told.
        let held = held(w);
        let going = self.open(|_| true);
        let gone: Vec<(usize, Lost)> = going
            .iter()
            .filter_map(|&i| {
                let what = &self.crises[i].what;
                let there = held.iter().filter(|h| same(&h.0, what)).count();
                let open = going
                    .iter()
                    .filter(|&&j| same(&self.crises[j].what, what))
                    .count();
                match there {
                    0 => Some((i, Lost::Unrecorded)),
                    n if n < open => Some((i, Lost::Ambiguous)),
                    _ => None,
                }
            })
            .collect();
        for (i, why) in gone {
            lost |= why == Lost::Ambiguous;
            self.crises[i].end = End::Missing {
                why,
                last_held: before,
                noticed: now,
            };
        }
        if lost {
            self.resume(w);
        }
        self.note_formed_caravans(w);
        self.sample(w);
        self.retire(now);
    }

    fn note_departure(&mut self, w: &World, e: &Event) {
        let open = self.open(|x| matches!(x, What::Capture { .. }));
        if open.is_empty() || !self.seen.insert(e.id.0) {
            return;
        }
        let destination = match &e.kind {
            EventKind::WentAway { to, .. } => unique_site(w, to),
            EventKind::CaravanLeft { caravan, .. } => w
                .overworld
                .caravans
                .iter()
                .find_map(|c| (c.id == *caravan).then(|| purpose_site(&c.purpose))),
            _ => unreachable!("only departure rows"),
        };
        for i in open {
            let c = &mut self.crises[i];
            if let What::Capture { site, .. } = c.what {
                match (site, destination) {
                    (Some(captor), Some(target)) if captor == target => c.departures.push(e.id),
                    (_, None) => c.unknown_departure = true,
                    _ => {}
                }
            }
        }
    }

    fn note_formed_caravans(&mut self, w: &World) {
        let open = self.open(|x| matches!(x, What::Capture { site: Some(_), .. }));
        if open.is_empty() {
            return;
        }
        let now = w.meta.tick;
        // A formation has a tick but no ordered event row. Do not assign one on the
        // capture or return tick, where we cannot prove that it falls inside the holding.
        for caravan in w.overworld.caravans.iter().filter(|c| c.formed == now) {
            let target = purpose_site(&caravan.purpose);
            for &i in &open {
                let c = &mut self.crises[i];
                let same_site =
                    matches!(c.what, What::Capture { site: Some(s), .. } if s == target);
                if same_site && c.onset.tick().is_some_and(|start| start < now) {
                    c.formed_caravans.insert(caravan.id);
                }
            }
        }
    }

    /// The open crises that `which` picks.
    fn open(&self, which: impl Fn(&What) -> bool) -> Vec<usize> {
        self.active
            .iter()
            .copied()
            .filter(|&i| self.crises[i].end == End::Open && which(&self.crises[i].what))
            .collect()
    }

    /// Retire what no sample after tick `now` can fall in: a crisis with no paired end once it
    /// is no longer open, an ended one once its after window has passed.
    fn retire(&mut self, now: u64) {
        let crises = &self.crises;
        self.active.retain(|&i| match crises[i].end {
            End::Open => true,
            End::Row { tick, .. } => now + 1 < tick + WINDOW_DAYS * TICKS_PER_DAY,
            End::Missing { .. } => false,
        });
    }

    pub fn holding(&self) -> Holding {
        Holding {
            hourly: self.hourly.held.len(),
            daily: self.daily.held.len(),
            rows: self.seen.len(),
            active: self.active.len(),
        }
    }

    /// How many daily samples are held as evidence for a capture.
    pub fn kin_samples(&self, c: &Crisis) -> usize {
        c.kin_days.len()
    }

    /// Reading of one of this capture's prior kin on a daily sample tick, if present.
    pub fn kin_reading<'a>(&self, c: &'a Crisis, tick: u64, who: AgentId) -> Option<&'a Reading> {
        c.kin_days
            .binary_search_by_key(&tick, |x| x.0)
            .ok()
            .and_then(|i| c.kin_days[i].1.get(&who))
    }

    /// No listed trip implies no trip only when both ends were observed, with no gaps or
    /// unknown destination. Trips to the site say nothing about the traveller's motives.
    pub fn departures_complete(&self, c: &Crisis) -> bool {
        let (Onset::Row { tick: start, .. }, End::Row { tick: end, .. }) = (c.onset, c.end) else {
            return false;
        };
        matches!(c.what, What::Capture { site: Some(_), .. })
            && start == c.noted_at
            && self
                .runs
                .iter()
                .any(|&(from, to)| from <= start && to >= end)
            && !c.unknown_departure
    }

    /// Give up pairing an end with any open crisis that `which` picks.
    fn lose(&mut self, which: impl Fn(&What) -> bool, why: Lost, last_held: u64, noticed: u64) {
        for i in self.open(which) {
            self.crises[i].end = End::Missing {
                why,
                last_held,
                noticed,
            };
        }
    }

    /// Pair an end row with the one open crisis it can mean. With none (its onset was not
    /// seen, or continuity was lost) or several, it stays unpaired; true for several.
    fn close(&mut self, e: &Event, before: u64, now: u64, matches: impl Fn(&What) -> bool) -> bool {
        let open = self.open(&matches);
        if let [i] = open[..] {
            self.crises[i].end = End::Row {
                event: e.id,
                tick: e.tick,
            };
            self.replay(i, [Span::LastDay, Span::After]);
            return false;
        }
        self.unpaired.push(Unpaired {
            event: e.id,
            tick: e.tick,
        });
        self.lose(matches, Lost::Ambiguous, before, now);
        open.len() > 1
    }

    fn enter(&mut self, c: Crisis) {
        let i = self.crises.len();
        self.crises.push(c);
        self.active.push(i);
        self.replay(i, [Span::Before, Span::During]);
        self.recall_kin(i);
    }

    /// Take into the evidence of crisis `i`, if a capture, the daily samples already held from
    /// the start of its before window.
    fn recall_kin(&mut self, i: usize) {
        if !matches!(self.crises[i].what, What::Capture { .. }) {
            return;
        }
        let Some((_, _, from)) = self.bounds(&self.crises[i], Span::Before) else {
            return;
        };
        let c = &mut self.crises[i];
        c.dropped = [self.daily.dropped; 4];
        for (tick, people) in &self.daily.held {
            if *tick >= from {
                keep_kin(c, *tick, people);
            }
        }
    }

    /// Tally into these windows of crisis `i` the hourly samples already held that fall in them.
    fn replay(&mut self, i: usize, spans: [Span; 2]) {
        if matches!(self.crises[i].what, What::Capture { .. }) {
            return;
        }
        for span in spans {
            let Some((_, to, read_from)) = self.bounds(&self.crises[i], span) else {
                continue;
            };
            let c = &mut self.crises[i];
            c.dropped[span as usize] = self.hourly.dropped;
            for (tick, people) in &self.hourly.held {
                if (read_from..to).contains(tick) {
                    tally_hour(
                        &mut c.tallies[span as usize],
                        &c.what,
                        c.onset.tick(),
                        c.end,
                        *tick,
                        people,
                    );
                }
            }
        }
    }

    /// Tally one new hourly sample into every window of an active siege or flood it falls in,
    /// and hold it for windows that later reach back to it.
    fn keep_hour(&mut self, tick: u64, people: People) {
        for n in 0..self.active.len() {
            let i = self.active[n];
            if matches!(self.crises[i].what, What::Capture { .. }) {
                continue;
            }
            for span in SPANS {
                if self.falls_in(i, span, tick) {
                    let c = &mut self.crises[i];
                    tally_hour(
                        &mut c.tallies[span as usize],
                        &c.what,
                        c.onset.tick(),
                        c.end,
                        tick,
                        &people,
                    );
                }
            }
        }
        self.hourly.keep(tick, people);
    }

    /// Add one new daily sample to the evidence of every active capture with a window it falls
    /// in, and hold it for captures that later reach back to it.
    fn keep_day(&mut self, tick: u64, people: People) {
        for n in 0..self.active.len() {
            let i = self.active[n];
            if SPANS.iter().any(|&span| self.falls_in(i, span, tick)) {
                keep_kin(&mut self.crises[i], tick, &people);
            }
        }
        self.daily.keep(tick, people);
    }

    fn falls_in(&self, i: usize, span: Span, tick: u64) -> bool {
        self.bounds(&self.crises[i], span)
            .is_some_and(|(_, to, read_from)| (read_from..to).contains(&tick))
    }

    fn sample(&mut self, w: &World) {
        let tick = w.meta.tick;
        let day =
            tick % TICKS_PER_DAY == SAMPLE_AT && self.daily.held.back().is_none_or(|d| d.0 < tick);
        // A tick noted again is not tallied again.
        let hour = tick.is_multiple_of(TICKS_PER_HOUR)
            && self.hourly.held.back().is_none_or(|h| h.0 < tick);
        if !day && !hour {
            return;
        }
        let people: People = w
            .agents
            .iter()
            .filter(|a| a.alive && a.species == Species::Person && (day || a.community.is_some()))
            .map(|a| {
                let s = Sampled {
                    community: a.community,
                    banded: a.band.is_some(),
                    child: a.is_child(tick),
                    reading: Reading::of(a),
                    mind_dates: if hour {
                        a.thoughts
                            .list
                            .iter()
                            .filter(|t| t.until > tick)
                            .map(|t| t.since)
                            .chain(a.memories.short.iter().map(|r| r.tick))
                            .chain(a.memories.long.iter().map(|m| m.formed))
                            .collect()
                    } else {
                        Vec::new()
                    },
                };
                (a.id, s)
            })
            .collect();
        if day {
            self.keep_day(tick, people.clone());
        }
        if hour {
            self.keep_hour(tick, people);
        }
    }

    /// A window's start and end, and the tick it is read from; `None` when unavailable.
    fn bounds(&self, c: &Crisis, span: Span) -> Option<(u64, u64, u64)> {
        let onset = c.onset.tick();
        // Where the onset is unknown, nothing before first sight is counted as part of it.
        let first = match c.onset {
            Onset::Resumed { since: None, found } => Some(found),
            _ => None,
        };
        let end = match c.end {
            End::Row { tick, .. } => Some(tick),
            _ => None,
        };
        let days = WINDOW_DAYS * TICKS_PER_DAY;
        let (from, to) = match span {
            Span::Before => (onset?.saturating_sub(days), onset?),
            // With no paired end, only as far as it was known to be going.
            Span::During => (
                onset.or(first)?,
                match c.end {
                    End::Open => self.last + 1,
                    End::Row { tick, .. } => tick,
                    End::Missing { last_held, .. } => last_held + 1,
                },
            ),
            Span::LastDay => (
                end?.saturating_sub(TICKS_PER_DAY).max(onset.unwrap_or(0)),
                end?,
            ),
            Span::After => (end?, end? + days),
        };
        let read_from = match span {
            Span::Before => from,
            _ => from.max(first.unwrap_or(0)),
        };
        Some((from, to, read_from))
    }

    /// One window of one crisis; `None` when its bounds or its people are unavailable.
    pub fn window(&self, c: &Crisis, span: Span) -> Option<Stats> {
        let (from, to, read_from) = self.bounds(c, span)?;
        let length = match span {
            Span::Before | Span::After => WINDOW_DAYS * TICKS_PER_DAY,
            _ => to.saturating_sub(from),
        };
        let read_to = to.max(read_from);
        let ticks: u64 = self
            .runs
            .iter()
            .map(|r| r.1.min(read_to).saturating_sub(r.0.max(read_from)))
            .sum();
        let bounded =
            span != Span::During || (c.onset.tick().is_some() && matches!(c.end, End::Row { .. }));
        // How many kin each of a capture's samples should hold.
        let kin: Option<usize> = match &c.what {
            What::Siege { people, .. } => {
                (*people)?;
                None
            }
            What::Flood => None,
            What::Capture { kin, .. } => Some(kin.as_ref()?.len()),
        };
        let (offset, period) = match kin {
            Some(_) => (SAMPLE_AT, TICKS_PER_DAY),
            None => (0, TICKS_PER_HOUR),
        };
        let expected = match span {
            Span::Before | Span::After => WINDOW_DAYS * TICKS_PER_DAY / period,
            _ => samples_below(to, offset, period)
                .saturating_sub(samples_below(from, offset, period)),
        };
        // Whether the first sample to be read for the window had been dropped before filling.
        let first_sample = offset + samples_below(read_from, offset, period) * period;
        let short =
            c.dropped[span as usize].is_some_and(|d| first_sample < to && first_sample <= d);
        let (tally, mood, stress) = match kin {
            Some(_) => {
                let mut tally = Tally::default();
                let mut read: Vec<&Reading> = Vec::new();
                for (tick, theirs) in &c.kin_days {
                    if (read_from..read_to).contains(tick) {
                        tally.add(theirs.values());
                        read.extend(theirs.values());
                    }
                }
                let mood = median(read.iter().map(|r| r.mood).collect());
                let stress = median(read.iter().map(|r| r.stress).collect());
                (tally, mood, stress)
            }
            None => {
                let tally = c.tallies[span as usize].clone();
                let (mood, stress) = (tally.mood.median(), tally.stress.median());
                (tally, mood, stress)
            }
        };
        let share = |n: usize| (tally.readings > 0).then(|| n as f32 / tally.readings as f32);
        let (mood_hi, mood_clamped) = (share(tally.mood_hi), share(tally.mood_clamped));
        Some(Stats {
            ticks,
            length,
            whole: bounded && !short && length > 0 && ticks == length,
            samples: tally.samples,
            expected,
            empty: tally.empty,
            readings: tally.readings,
            missing: kin.map(|k| k * tally.samples as usize - tally.readings),
            mood,
            stress,
            mean_stress: (tally.readings != 0)
                .then(|| (tally.stress_sum / tally.readings as f64) as f32),
            people_with_dated_mind: (kin.is_none()
                && c.onset.tick().is_some()
                && tally.readings != 0)
                .then_some(tally.dated_people.len()),
            mood_hi,
            mood_clamped,
            thoughts: tally.thoughts,
        })
    }

    /// The change in median mood and mean stress from window `base` to window `then`; `None` unless
    /// both are comparable.
    pub fn delta(&self, c: &Crisis, base: Span, then: Span) -> Option<(f32, f32)> {
        let a = self.window(c, base).filter(Stats::comparable)?;
        let b = self.window(c, then).filter(Stats::comparable)?;
        Some((b.mood? - a.mood?, b.mean_stress? - a.mean_stress?))
    }
}

/// The crises `w` holds now, each with when it began where the state says.
fn held(w: &World) -> Vec<(What, Option<u64>)> {
    let mut out = Vec::new();
    for b in w.bands.iter().filter(|b| b.host) {
        if let BandState::Camped(since) = b.state {
            let what = What::Siege {
                site: b.site_name.clone(),
                people: besieged_community(w, b.camp),
            };
            out.push((what, Some(since)));
        }
    }
    if !w.flooded.is_empty() {
        out.push((What::Flood, None));
    }
    for site in &w.overworld.sites {
        for (who, since) in &site.captives {
            let what = What::Capture {
                who: *who,
                site: Some(site.id),
                kin: None,
            };
            out.push((what, Some(*since)));
        }
    }
    out
}

fn purpose_site(purpose: &Purpose) -> u32 {
    match purpose {
        Purpose::Trade { site, .. }
        | Purpose::Scout { site }
        | Purpose::Fetch { site, .. }
        | Purpose::Rescue { site, .. } => *site,
    }
}

fn unique_site(w: &World, name: &str) -> Option<u32> {
    let mut same_name = w.overworld.sites.iter().filter(|s| s.name == name);
    let id = same_name.next()?.id;
    same_name.next().is_none().then_some(id)
}

fn capture_site(w: &World, who: AgentId, name: &str) -> Option<u32> {
    // When names are reused, the current hold—not name order—is the better evidence.
    let mut holds = w
        .overworld
        .sites
        .iter()
        .filter(|s| s.name == name && s.captives.iter().any(|c| c.0 == who));
    if let Some(s) = holds.next() {
        return holds.next().is_none().then_some(s.id);
    }
    unique_site(w, name)
}

/// Whether a row can begin or end a crisis.
fn concerns(k: &EventKind) -> bool {
    matches!(
        k,
        EventKind::Besieged { .. }
            | EventKind::Flooded { .. }
            | EventKind::Captured { .. }
            | EventKind::SiegeLifted { .. }
            | EventKind::HostSated { .. }
            | EventKind::Receded
            | EventKind::Returned { .. }
    )
}

/// Whether two entries go by the same name: a siege's site, a capture's person.
fn same(a: &What, b: &What) -> bool {
    match (a, b) {
        (What::Siege { site: a, .. }, What::Siege { site: b, .. }) => a == b,
        (What::Flood, What::Flood) => true,
        (What::Capture { who: a, .. }, What::Capture { who: b, .. }) => a == b,
        _ => false,
    }
}

fn besieged_community(w: &World, camp: hf_sim::ids::TilePos) -> Option<CommunityId> {
    hf_sim::siege::besieged(w, camp)
        .first()
        .and_then(|&i| w.agents[i].community)
}

/// How many sample ticks (`offset`, then each `period` after it) lie before `tick`.
fn samples_below(tick: u64, offset: u64, period: u64) -> u64 {
    tick.saturating_sub(offset).div_ceil(period)
}

/// The mean of the two middle values for an even count.
fn median(mut v: Vec<f32>) -> Option<f32> {
    v.sort_by(f32::total_cmp);
    let n = v.len();
    (n > 0).then(|| (v[(n - 1) / 2] + v[n / 2]) / 2.0)
}

fn figure(x: Option<f32>) -> String {
    x.map_or_else(|| "unavailable".into(), |x| format!("{x:+.2}"))
}

fn print_census(c: &Census) {
    println!(
        "observed ticks {} to {}, {} skipped, {} crises",
        c.attached,
        c.last,
        c.skipped,
        c.crises.len()
    );
    for x in &c.crises {
        match &x.what {
            What::Siege { site, people } => println!("siege by {site}, community {people:?}"),
            What::Flood => println!("flood"),
            What::Capture { who, site, kin } => {
                println!("capture of #{}, captor site {site:?}", who.0);
                if !x.departures.is_empty() || !x.formed_caravans.is_empty() {
                    println!(
                        "  observed journeys to that site: formed caravans {:?}, departure rows {:?}; motive not inferred",
                        x.formed_caravans, x.departures
                    );
                } else if c.departures_complete(x) {
                    println!("  observed journeys to that site: none in the observed holding");
                } else {
                    println!("  observed journeys to that site: unavailable");
                }
                match kin {
                    None => println!("  kin: unavailable"),
                    Some(kin) => {
                        println!("  living kin: {}", kin.len());
                        for k in kin {
                            let side = |r: &Option<Reading>| {
                                match r {
                                None => "unavailable".to_string(),
                                Some(r) => format!(
                                    "mood {:+.2} stress {:.2} thinks of captive {} has feeling about captive {} thoughts {:?}",
                                    r.mood,
                                    r.stress,
                                    r.thinks_of(*who),
                                    r.feels_about(*who),
                                    r.thoughts.iter().map(|t| t.0).collect::<Vec<_>>()
                                ),
                            }
                            };
                            println!("  #{} {:?}, on map {}", k.id.0, k.relation, k.on_map);
                            println!("    before: {}", side(&k.before));
                            println!("    after: {}", side(&k.after));
                            if let Some(onset) = x.onset.tick() {
                                let first = SAMPLE_AT
                                    + samples_below(onset, SAMPLE_AT, TICKS_PER_DAY)
                                        * TICKS_PER_DAY;
                                for day in 0..WINDOW_DAYS {
                                    let tick = first + day * TICKS_PER_DAY;
                                    let reading = c.kin_reading(x, tick, k.id).cloned();
                                    println!("    day {} tick {tick}: {}", day + 1, side(&reading));
                                }
                            }
                        }
                    }
                }
            }
        }
        match x.onset {
            Onset::Row { .. } => println!("  onset {:?}", x.onset),
            Onset::Resumed { since, found } => println!(
                "  onset resumed: first seen at tick {found}, since {}; prehistory unknown",
                since.map_or_else(|| "unknown".into(), |t| format!("tick {t}"))
            ),
        }
        println!("  end {:?}", x.end);
        let cadence = match x.what {
            What::Capture { .. } => "daily",
            _ => "hourly",
        };
        for span in SPANS {
            let Some(s) = c.window(x, span) else {
                println!("  {span:?}: unavailable");
                continue;
            };
            let missing = s
                .missing
                .map_or_else(String::new, |m| format!(", {m} kin-days missing"));
            let thoughts = if s.readings == 0 {
                "unavailable".to_string()
            } else {
                format!("{:?}", s.thoughts)
            };
            let hours = |t: u64| t as f64 / TICKS_PER_HOUR as f64;
            println!(
                "  {span:?} ({}): {:.2}/{:.2} hours observed ({}/{} ticks), {}/{} {cadence} \
                 samples ({} with no one read), {} readings{missing}; median mood {}, \
                 median stress {}, mean stress {}, mood_hi {}, mood_clamped {}; thoughts {thoughts}; \
                 people with dated thoughts or memories {}",
                if s.whole { "whole" } else { "truncated" },
                hours(s.ticks),
                hours(s.length),
                s.ticks,
                s.length,
                s.samples,
                s.expected,
                s.empty,
                s.readings,
                figure(s.mood),
                figure(s.stress),
                figure(s.mean_stress),
                figure(s.mood_hi),
                figure(s.mood_clamped),
                s.people_with_dated_mind.map_or_else(|| "unavailable".into(), |n| n.to_string()),
            );
        }
        for (base, then) in [
            (Span::Before, Span::During),
            (Span::Before, Span::After),
            (Span::LastDay, Span::After),
        ] {
            let change = c.delta(x, base, then);
            println!(
                "  change {base:?} to {then:?}: median mood {}, mean stress {}",
                figure(change.map(|d| d.0)),
                figure(change.map(|d| d.1)),
            );
        }
    }
    for u in &c.unpaired {
        println!("unpaired end row {} at tick {}", u.event.0, u.tick);
    }
}

/// The opening world of `seed`, paced by `engine`.
pub fn world(seed: u64, engine: Engine) -> World {
    let mut setup = hf_sim::setup::WorldSetup::new(seed);
    setup.engine = engine;
    World::from_setup(&setup)
}

pub fn run(seed: u64, engine: Engine, days: u64) -> Census {
    let mut w = world(seed, engine);
    let mut census = Census::attach(&w);
    for _ in 0..days * TICKS_PER_DAY {
        let pre = pre_tick(&w);
        w.step();
        census.note(&pre, &w, &w.last_events);
    }
    census
}

fn fail(why: &str) -> ! {
    eprintln!("{why}");
    std::process::exit(2);
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let usage = "usage: crisis_census <seed> <days> [steady|relentless|whimsical]";
    let seed: u64 = a
        .first()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| fail(usage));
    let days: u64 = a
        .get(1)
        .map_or(Ok(700), |s| s.parse())
        .unwrap_or_else(|_| fail(usage));
    let engine: Engine = a
        .get(2)
        .map(|s| s.parse())
        .transpose()
        .unwrap_or_else(|e: String| fail(&e))
        .unwrap_or_default();
    println!("seed {seed}: {days} days, engine {engine:?}");
    print_census(&run(seed, engine, days));
}
