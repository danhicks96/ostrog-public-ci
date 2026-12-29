//! Accounts of the colony's own deaths (#452, docs/design-stories.md): what happened, what
//! people say happened, and what a later person reads from a grave.
//!
//! The `Died` row is the record and nothing here changes it. Those who saw the death hold an
//! account of it with the true cause. An account passes in talk, with its teller, and may change
//! in the telling by the old valley's rule (lore.rs): a teller who holds that strangers bring
//! harm, or is cautious, tells it darker, so a fever becomes a curse and a fall a killing. One
//! who is buried where they lay gets a grave; a grown person who never knew them and came after
//! reads it, and can only say someone lies there, or, if afraid, that a curse did it. An account
//! of a curse or a taking makes its holder uneasy at the place, and only its holder.

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, EventId, TilePos};
use crate::mind::{MemKind, Subject};
use crate::rng::{purpose, stream};
use crate::world_state::World;
use serde::{Deserialize, Serialize};

/// How far a death is seen from, on the same level, in sight.
pub const WITNESS_WITHIN: i32 = 8;
/// How near a grave a person must stand to read it.
pub const READ_WITHIN: i32 = 3;
/// The most accounts a person keeps; the oldest told ones go first.
pub const KEPT: usize = 24;
/// Graves a person remembers: those they have read (OST-165), oldest out, and those they know
/// something of (#1819), where the ones of people they mourn go last (`learn`).
pub const GRAVES_KEPT: usize = 64;
/// How long after a death one who saw it still goes to find its kin and tell them (OST-228):
/// half a year. By then the news has reached them in talk, or it is no longer news.
pub const NEWS_WITHIN: u64 = 10 * crate::time::TICKS_PER_DAY;

/// What is said of how someone died: the record's cause in a person's words, or what it drifted
/// into, or what a grave lets someone guess.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Said {
    Sickness,
    Poison,
    Hunger,
    Thirst,
    Cold,
    Wounds,
    Beast,
    Fell,
    Drowned,
    Rock,
    Lost,
    Age,
    /// The record's own words, for a death of no common kind.
    Other(String),
    // What a telling drifts into.
    Cursed,
    Killed,
    Taken,
    /// A grave read by someone who cannot tell how.
    Unknown,
    /// Words carried on a marked grave (#1743): read back exactly as written, not reworded by
    /// `who`.
    Marked(String),
}

impl Said {
    /// The record's cause, as someone who saw it would say it.
    pub fn of_cause(cause: &str) -> Said {
        let c = cause;
        if c == "old age" {
            Said::Age
        } else if c.contains("starv") {
            Said::Hunger
        } else if c.contains("thirst") {
            Said::Thirst
        } else if c.contains("froze") || c.contains("cold") {
            Said::Cold
        } else if c.contains("poison") {
            Said::Poison
        } else if c.contains("fever") || c.contains("sick") || c.contains("fester") {
            Said::Sickness
        } else if c.contains("bled") || c.contains("wound") || c.starts_with("killed by") {
            Said::Wounds
        } else if c.contains("torn") || c.contains("beast") {
            Said::Beast
        } else if c.contains("drown") {
            Said::Drowned
        } else if c.contains("fallen rock") {
            Said::Rock
        } else if c == "fell" {
            Said::Fell
        } else if c.starts_with("lost") {
            Said::Lost
        } else {
            Said::Other(c.to_string())
        }
    }

    /// What it becomes told by someone afraid: an illness or a hunger is a curse, a fall or a
    /// fight a killing, a beast, the water, the rock or the road a taking.
    pub fn drift(&self) -> Said {
        match self {
            Said::Sickness | Said::Hunger | Said::Thirst => Said::Cursed,
            Said::Poison | Said::Wounds | Said::Fell => Said::Killed,
            Said::Beast | Said::Drowned | Said::Rock | Said::Lost => Said::Taken,
            s => s.clone(),
        }
    }

    /// A version that makes the place feared.
    pub fn dark(&self) -> bool {
        matches!(self, Said::Cursed | Said::Taken)
    }

    /// Whether this came off a marked grave, read back exactly as the burier wrote it.
    pub fn is_marked(&self) -> bool {
        matches!(self, Said::Marked(_))
    }

    /// Whether this says anything of how they died: not words on a marker, which name the dead
    /// and what they were known for, nor a grave read by someone who cannot tell how (#1766).
    pub fn carries_cause(&self) -> bool {
        !matches!(self, Said::Marked(_) | Said::Unknown)
    }

    /// The telling, of `who`.
    pub fn telling(&self, who: &str) -> String {
        match self {
            Said::Sickness => format!("{who} died of a sickness"),
            Said::Poison => format!("{who} died of something they ate"),
            Said::Hunger => format!("{who} starved"),
            Said::Thirst => format!("{who} died of thirst"),
            Said::Cold => format!("{who} froze"),
            Said::Wounds => format!("{who} died of their wounds"),
            Said::Beast => format!("a beast killed {who}"),
            Said::Fell => format!("{who} fell to their death"),
            Said::Drowned => format!("{who} drowned"),
            Said::Rock => format!("the rock came down on {who}"),
            Said::Lost => format!("{who} was lost"),
            Said::Age => format!("{who} died old"),
            Said::Other(c) => format!("{who} died: {c}"),
            Said::Cursed => format!("{who} was cursed"),
            Said::Killed => format!("someone killed {who}"),
            Said::Taken => format!("something took {who}"),
            Said::Unknown => format!("{who} was put in the ground here, nobody can say how"),
            Said::Marked(words) => words.clone(),
        }
    }
}

/// How someone came by an account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum How {
    Saw,
    Told,
    /// Read from a grave: the account's place is the grave.
    Grave,
}

/// One person's account of a death.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Account {
    /// The record's row of the death.
    pub death: EventId,
    /// Whose death, if they know; a grave read does not say.
    pub of: Option<AgentId>,
    /// Where it happened, or the grave read.
    pub at: TilePos,
    pub said: Said,
    pub teller: Option<AgentId>,
    pub how: How,
    pub heard: u64,
    /// A real captured-person account, distinct from a death story that drifts into Taken.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub capture: Option<CaptureClue>,
}

/// Clues are what someone actually observed or was told, not the site's hidden capture ledger.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CaptureClue {
    pub captured_at: u64,
    /// Identifiable host members personally seen at the capture. A told copy has none.
    pub seen_members: Vec<AgentId>,
    /// Lower bound on the group, not its hidden total size.
    pub seen_count: u32,
    pub direction: Option<crate::expedition::Edge>,
    pub direct_direction: bool,
    pub confidence: f32,
    /// Sites this person actually visited and failed to find the captive at.
    pub tried_sites: Vec<u32>,
    /// W1373-C: what they have been told of whether the captive lives: below 0, that they died
    /// (how far believed); above 0, that they were alive when last seen; 0, nothing known. Not
    /// written while 0.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub news: f32,
    /// W1373-M: how far they have been told the captive married into the place that holds them,
    /// believed as far as the way is, or have seen for themselves that the captive has a life
    /// there and stays. Not written while 0.
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub wed: f32,
    /// When whoever brought `news` and `wed` heard it or saw it for themselves: later word is
    /// news to somebody who holds earlier. Not written while 0.
    #[serde(default, skip_serializing_if = "is_zero_u64")]
    pub news_at: u64,
    /// W1373-P: they have let go of the hope of having them back: their own act, kept in their
    /// own account. Not written while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub let_go: bool,
}

fn is_zero_f32(v: &f32) -> bool {
    *v == 0.0
}

fn is_zero_u64(v: &u64) -> bool {
    *v == 0
}

impl CaptureClue {
    fn witnessed(tick: u64, members: Vec<AgentId>) -> Self {
        Self {
            captured_at: tick,
            seen_count: members.len() as u32,
            seen_members: members,
            direction: None,
            direct_direction: false,
            confidence: 1.0,
            tried_sites: Vec::new(),
            news: 0.0,
            wed: 0.0,
            news_at: 0,
            let_go: false,
        }
    }
}

impl CaptureClue {
    /// Told at `at` that the one taken lives (above 0) or died (below 0), and how far that they
    /// married there, each as far as it is believed: word that agrees with what they held is
    /// believed more, word against it leaves both in doubt. Later word of a death is not against
    /// having heard before that they lived.
    pub fn hear(&mut self, news: f32, wed: f32, at: u64) {
        self.news = if news < 0.0 && self.news > 0.0 && at > self.news_at {
            news
        } else if self.news * news >= 0.0 {
            (self.news + news * (1.0 - self.news.abs())).clamp(-1.0, 1.0)
        } else {
            (self.news + news).clamp(-1.0, 1.0)
        };
        self.wed = self.wed.max(wed);
        self.news_at = self.news_at.max(at);
    }
}

fn relayed_capture(
    acc: &Account,
    listener: &crate::agents::Agent,
    teller: AgentId,
) -> Option<CaptureClue> {
    let mut clue = acc.capture.clone()?;
    clue.seen_members.clear();
    clue.tried_sites.clear();
    clue.direct_direction = false;
    let trust = crate::mind::telling::trust(listener, teller).clamp(0.0, 1.0);
    clue.confidence *= trust;
    clue.news *= trust;
    clue.wed *= trust;
    // Having let go of the hope is the teller's own.
    clue.let_go = false;
    Some(clue)
}
/// Whether `new` says something later than `old` holds of what became of the one taken.
fn later_word(old: &Account, new: &CaptureClue) -> bool {
    old.capture
        .as_ref()
        .is_some_and(|had| new.news_at > had.news_at)
}

fn improves_capture(old: &Account, new: &CaptureClue) -> bool {
    let Some(had) = &old.capture else {
        return false;
    };
    new.direction.is_some()
        && (had.direction.is_none() || (!had.direct_direction && new.confidence > had.confidence))
}

/// A grave dug by the colony's people (systems/rites.rs, `Rite::Bury`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grave {
    pub pos: TilePos,
    pub dead: AgentId,
    /// The `Died` row and the `LaidToRest` row.
    pub death: EventId,
    pub rite: EventId,
    pub laid: u64,
    /// The dead's name and what the burier marked them as known for (#1743): `None` for a
    /// grave dug with no one to write it (burial `in_absence`, which makes no grave at all
    /// today — see `systems/rites.rs::lay_to_rest`).
    #[serde(default)]
    pub words: Option<String>,
}

/// How it first came to be known whose grave it is (#1819).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KnewBy {
    Dug,
    SawBurial,
    Read,
}

/// What someone knows of a grave beyond that one stands there (#1819).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KnownGrave {
    pub at: TilePos,
    /// Who lies there; `None` for a marker they stood by that has no words they could use.
    pub of: Option<AgentId>,
    /// How it was first known, by them or, when they were told, by whoever knew it first hand.
    pub how: KnewBy,
    /// Who told them; `None` when they know it first hand.
    pub teller: Option<AgentId>,
}

/// The burier's words for a short "known for" phrase, from the dead's own strongest skill
/// (#1201's fuller reputation record does not exist yet; this is the simple stand-in the
/// issue asked for). `None` below a skill's practice floor, so an untrained person still just
/// gets their name.
fn known_for(w: &World, dead: AgentId) -> Option<&'static str> {
    let d = w.agents.iter().find(|a| a.id == dead)?;
    let best = crate::mind::skills::ALL
        .iter()
        .copied()
        .map(|s| (s, d.skills.level(s)))
        .max_by(|a, b| a.1.partial_cmp(&b.1).unwrap())?;
    if best.1 <= 0.0 {
        return None;
    }
    use crate::mind::skills::Skill::*;
    Some(match best.0 {
        Foraging => "who gathered the region's food",
        Farming => "who tended the fields",
        Cooking => "who fed the table",
        Construction => "who raised the walls",
        Mining => "who dug the stone",
        Crafting => "who made things last",
        Social => "who kept the people together",
        Hauling => "who carried the load",
        Animals => "who minded the animals",
    })
}

fn name(w: &World, id: AgentId) -> String {
    // Someone carried off is off the map and still has their name.
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == id)
        .map(|a| a.name.clone())
        .unwrap_or_else(|| "someone".into())
}

/// Keep an account, dropping the oldest told one (else the oldest) past `KEPT`. A version of a
/// curse or a taking makes the place an uneasy one to its holder.
fn keep(w: &mut World, i: usize, acc: Account) {
    if let Some(clue) = &acc.capture {
        if let Some(old) = w.agents[i]
            .accounts
            .iter_mut()
            .find(|x| x.death == acc.death && x.capture.is_some())
        {
            let (way, word) = (improves_capture(old, clue), later_word(old, clue));
            let had = old.capture.as_mut().unwrap();
            if way {
                had.direction = clue.direction;
                had.direct_direction = clue.direct_direction;
                had.confidence = clue.confidence;
            }
            if word {
                had.hear(clue.news, clue.wed, clue.news_at);
            }
            return;
        }
    }
    let tick = w.meta.tick;
    let a = &mut w.agents[i];
    // A death told truly as a drowning warns as well as the rumour does (OST-455).
    if acc.said.dark() || acc.said == Said::Drowned {
        a.remember(
            tick,
            MemKind::Hardship,
            Subject::Place(acc.at),
            -0.4,
            0.5,
            Some(acc.death),
        );
    }
    // W765: someone carried off is not dead, so there is hope, but what it costs comes from who
    // they are to the one who hears: how they think of them, and kin. It lasts as a memory about
    // that person.
    // scaffold: forces fixed weights on liking and kinship, the same for everyone who hears.
    if acc.said == Said::Taken && acc.how != How::Grave {
        if let Some(of) = acc.of {
            let kin = w
                .agents
                .iter()
                .chain(w.overworld.away.iter())
                .find(|d| d.id == of)
                .is_some_and(|d| kin_of(d, &w.agents[i]));
            let a = &w.agents[i];
            let bond = a.opinion_of(of).max(0.0) + if kin { 0.4 } else { 0.0 };
            let v = -(0.1 + 0.5 * bond) * 0.7;
            let tick = w.meta.tick;
            w.agents[i].remember(
                tick,
                MemKind::Company,
                Subject::Person(of),
                v,
                0.3 + 0.5 * bond.min(1.0),
                Some(acc.death),
            );
        }
    }
    let a = &mut w.agents[i];
    a.accounts.push(acc);
    if a.accounts.len() > KEPT {
        let k = a
            .accounts
            .iter()
            .position(|x| x.how != How::Saw)
            .unwrap_or(0);
        a.accounts.remove(k);
    }
}

/// An invited searcher hears the leader's actual account, not a hidden destination.
pub(crate) fn share_capture_route(
    w: &mut World,
    teller: AgentId,
    listener: AgentId,
    event: EventId,
) {
    let Some(t) = w.agents.iter().position(|a| a.id == teller) else {
        return;
    };
    let Some(l) = w.agents.iter().position(|a| a.id == listener) else {
        return;
    };
    if t == l {
        return;
    }
    let Some(acc) = w.agents[t]
        .accounts
        .iter()
        .find(|a| a.death == event && a.capture.is_some())
        .cloned()
    else {
        return;
    };
    let capture = relayed_capture(&acc, &w.agents[l], teller);
    let now = w.meta.tick;
    keep(
        w,
        l,
        Account {
            death: acc.death,
            of: acc.of,
            at: acc.at,
            said: acc.said,
            teller: Some(teller),
            how: How::Told,
            heard: now,
            capture,
        },
    );
}

/// A person has died (systems/life.rs `die`): those awake who saw it, grown, on the same level
/// within `WITNESS_WITHIN` tiles and in sight, hold an account of it with the true cause.
pub fn witnessed(w: &mut World, dead: usize, death: EventId, cause: &str) {
    let tick = w.meta.tick;
    if w.agents[dead].species != crate::agents::Species::Person {
        return;
    }
    let (of, at) = (w.agents[dead].id, w.agents[dead].pos);
    let said = Said::of_cause(cause);
    let mut saw = crate::mind::perception::witnesses(w, at, WITNESS_WITHIN, true);
    saw.retain(|&i| w.agents[i].id != of);
    for i in saw {
        keep(
            w,
            i,
            Account {
                death,
                of: Some(of),
                at,
                said: said.clone(),
                teller: None,
                how: How::Saw,
                heard: tick,
                capture: None,
            },
        );
    }
}

/// W765: `captive` was carried off by a host (siege.rs `carry_off`, already moved away): those
/// who saw it, grown, in sight, hold an account of it (`Said::Taken`) and, like a death seen,
/// carry it to the captive's kin (`news_for`) and tell it in talk.
pub fn saw_carried_off(w: &mut World, captive: AgentId, at: TilePos, event: EventId) {
    saw_carried_off_by(w, captive, at, event, &[]);
}

pub fn saw_carried_off_by(
    w: &mut World,
    captive: AgentId,
    at: TilePos,
    event: EventId,
    members: &[AgentId],
) {
    let tick = w.meta.tick;
    let mut saw = crate::mind::perception::witnesses(w, at, WITNESS_WITHIN, true);
    saw.retain(|&i| {
        w.agents[i].id != captive && !members.contains(&w.agents[i].id) && sees(w, &w.agents[i], at)
    });
    for i in saw {
        let mut visible: Vec<_> = w
            .agents
            .iter()
            .filter(|a| a.alive && members.contains(&a.id) && sees(w, &w.agents[i], a.pos))
            .map(|a| a.id)
            .collect();
        visible.sort();
        visible.dedup();
        keep(
            w,
            i,
            Account {
                death: event,
                of: Some(captive),
                at,
                said: Said::Taken,
                teller: None,
                how: How::Saw,
                heard: tick,
                capture: Some(CaptureClue::witnessed(tick, visible)),
            },
        );
    }
}

/// Only someone who saw an identifiable member at the capture and actually sees them
/// reach a map edge learns a withdrawal direction. Failed path removal is not evidence.
pub(crate) fn observe_capture_departure(
    w: &mut World,
    member: AgentId,
    at: TilePos,
    direction: crate::expedition::Edge,
    captures: &[(AgentId, u64)],
) {
    let witnesses = crate::mind::perception::witnesses(w, at, WITNESS_WITHIN, true);
    for i in witnesses {
        if w.agents[i].id == member || !sees(w, &w.agents[i], at) {
            continue;
        }
        for acc in &mut w.agents[i].accounts {
            let Some(clue) = &mut acc.capture else {
                continue;
            };
            if clue.seen_members.contains(&member)
                && acc
                    .of
                    .is_some_and(|of| captures.contains(&(of, clue.captured_at)))
            {
                clue.direction = Some(direction);
                clue.confidence = 1.0;
                clue.direct_direction = true;
            }
        }
    }
}

/// Someone who saw an identifiable member of the host set off from the camp saw which way they
/// went, though not where they came to. Held less firmly than word of one seen to reach the edge
/// (W1373): a heading seen from near holds better than one seen from afar. Scaffold: 0.5 at the
/// edge of sight, 1.0 beside them.
pub(crate) fn observe_capture_heading(
    w: &mut World,
    member: AgentId,
    at: TilePos,
    direction: crate::expedition::Edge,
    captures: &[(AgentId, u64)],
) {
    let witnesses = crate::mind::perception::witnesses(w, at, WITNESS_WITHIN, true);
    for i in witnesses {
        if w.agents[i].id == member || !sees(w, &w.agents[i], at) {
            continue;
        }
        let near = (w.agents[i].pos.dist(at) as f32 / WITNESS_WITHIN as f32).min(1.0);
        // scaffold: forces a heading seen from the edge of sight to hold at 0.5 and one beside them at 1.0, whoever looked.
        let firm = 1.0 - 0.5 * near;
        for acc in &mut w.agents[i].accounts {
            let Some(clue) = &mut acc.capture else {
                continue;
            };
            if clue.seen_members.contains(&member)
                && acc
                    .of
                    .is_some_and(|of| captures.contains(&(of, clue.captured_at)))
                && !clue.direct_direction
                && (clue.direction.is_none() || firm > clue.confidence)
            {
                clue.direction = Some(direction);
                clue.confidence = firm;
            }
        }
    }
}

/// Whether `k` is kin of the dead `d` (OST-228): their partner, a parent, a child, a brother or
/// a sister, as `feuds::kin` counts kin. A death frees the partner's own `partner`, so a partner
/// is also one who lost `d` to death (`former`).
pub(crate) fn kin_of(d: &crate::agents::Agent, k: &crate::agents::Agent) -> bool {
    d.partner == Some(k.id)
        || k.partner == Some(d.id)
        || k.former
            .iter()
            .any(|(p, _, how)| *p == d.id && *how == crate::agents::Parted::Died)
        || d.mother == Some(k.id)
        || d.father == Some(k.id)
        || d.children.contains(&k.id)
        || k.mother == Some(d.id)
        || k.father == Some(d.id)
        || (d.mother.is_some() && k.mother == d.mother)
        || (d.father.is_some() && k.father == d.father)
}

/// Whether an account is one its holder carries to the dead's kin (OST-228): what they saw, or
/// what they came to know by laying the dead to rest (`laid`), not what they were told in talk.
fn carried(x: &Account) -> bool {
    x.how == How::Saw || (x.how == How::Told && x.teller.is_none())
}

/// Whether `a` knows that `o` has lost someone they themselves mourn (OST-251): `a` grieves a
/// person whose death they saw or were told of (an account of it, however it came to them), and
/// `o` was that person's kin, as `a` can know it: `o` told them of the death, or they live in the
/// same community, where who is whose kin is common knowledge. What `a` knows is the death and who
/// the dead's own people were, not what `o` feels, so a neighbour who also grieves but whose loss
/// `a` never heard of is not known to share it, and nor is a stranger to the valley, whose tie to
/// the dead `a` has no way to have learned.
pub fn knows_fellow_mourner(w: &World, a: &crate::agents::Agent, o: AgentId) -> bool {
    let Some(other) = w.agents.iter().find(|x| x.id == o) else {
        return false;
    };
    let neighbours = a.community.is_some() && a.community == other.community;
    a.accounts.iter().any(|x| {
        matches!(x.how, How::Saw | How::Told)
            && x.of.is_some_and(|dead| {
                a.feelings
                    .toward(crate::mind::feelings::FeelingKind::Grief, dead)
                    > 0.0
                    && w.agents
                        .iter()
                        .find(|d| d.id == dead)
                        .is_some_and(|d| kin_of(d, other))
                    && (neighbours
                        || a.accounts
                            .iter()
                            .any(|y| y.of == Some(dead) && y.teller == Some(o)))
            })
    })
}

/// The account of a death `t` saw within `NEWS_WITHIN` that `l`, kin of the dead, has not
/// heard (OST-228).
fn news_of(w: &World, t: usize, l: usize) -> Option<&Account> {
    // scaffold: forces NEWS_WITHIN = 10 * TICKS_PER_DAY (comment says 'half a year', value is 10 days).
    let now = w.meta.tick;
    let listener = &w.agents[l];
    w.agents[t].accounts.iter().find(|x| {
        carried(x)
            && now.saturating_sub(x.heard) < NEWS_WITHIN
            && x.of.is_some_and(|of| {
                w.agents
                    .iter()
                    .chain(w.overworld.away.iter())
                    .find(|d| d.id == of)
                    .is_some_and(|d| kin_of(d, listener))
            })
            && !listener
                .accounts
                .iter()
                .any(|y| y.death == x.death && y.of.is_some())
    })
}

/// On the way to talk with `who`, or talking with them.
fn bringing(a: &crate::agents::Agent, who: AgentId) -> bool {
    let act = match &a.activity {
        crate::mind::Activity::Going { then, .. } => &**then,
        other => other,
    };
    matches!(act, crate::mind::Activity::Talking { with, .. } if *with == who)
}

/// The news `i` has to bring (OST-228, D123): kin of someone whose death `i` saw within
/// `NEWS_WITHIN`, among `i`'s own people, awake and old enough to be told, who hold no account
/// of it and whom nobody else who saw it is already on the way to tell. Their indices, in
/// index order; empty for almost everyone, at the cost of a look through their own accounts.
pub fn news_for(w: &World, i: usize) -> Vec<usize> {
    // scaffold: forces repeats the news window for target discovery and imposes developmental eligibility.
    let now = w.meta.tick;
    let a = &w.agents[i];
    let mut out = Vec::new();
    let Some(cid) = a.community else {
        return out;
    };
    for acc in a
        .accounts
        .iter()
        .filter(|x| carried(x) && now.saturating_sub(x.heard) < NEWS_WITHIN)
    {
        let Some(d) = acc.of.and_then(|of| {
            w.agents
                .iter()
                .chain(w.overworld.away.iter())
                .find(|d| d.id == of)
        }) else {
            continue;
        };
        for (k, o) in w.agents.iter().enumerate() {
            if k == i
                || !o.alive
                || o.species != crate::agents::Species::Person
                || o.community != Some(cid)
                || ((!w.policy.cooperation || w.policy.version < 3) && o.activity.is_asleep())
                || !o.old_enough_for(crate::agents::Childhood::Older, now)
                || !kin_of(d, o)
                || out.contains(&k)
                || o.accounts
                    .iter()
                    .any(|y| y.death == acc.death && y.of.is_some())
            {
                continue;
            }
            let on_the_way = w.agents.iter().enumerate().any(|(m, t)| {
                m != i
                    && t.alive
                    && bringing(t, o.id)
                    && t.accounts
                        .iter()
                        .any(|y| y.death == acc.death && carried(y))
            });
            if !on_the_way {
                out.push(k);
            }
        }
    }
    out
}

/// `t` and `l` talked (OST-228): if `t` saw a death of `l`'s kin that `l` has not heard of,
/// `t` tells them, surely and as it was seen, before anything else is said or the talk sours.
/// On record as `BrokeTheNews`. Whether it was told.
pub fn break_news(w: &mut World, t: usize, l: usize) -> bool {
    // scaffold: forces older-child floor to receive death news.
    let tick = w.meta.tick;
    if !w.agents[l].old_enough_for(crate::agents::Childhood::Older, tick) {
        return false;
    }
    let Some(acc) = news_of(w, t, l).cloned() else {
        return false;
    };
    let (teller, kin) = (w.agents[t].id, w.agents[l].id);
    let dead = acc.of.unwrap_or(teller);
    // A captive is off the map, alive as far as anyone knows: word of them is not of a death.
    let taken = acc.said == Said::Taken && w.overworld.away.iter().any(|d| d.id == dead);
    let capture = relayed_capture(&acc, &w.agents[l], teller);
    keep(
        w,
        l,
        Account {
            death: acc.death,
            of: acc.of,
            at: acc.at,
            said: acc.said,
            teller: Some(teller),
            how: How::Told,
            heard: tick,
            capture,
        },
    );
    let at = w.agents[l].pos;
    w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::BrokeTheNews {
            teller,
            kin,
            dead,
            taken,
        },
    );
    true
}

/// The dead were laid to rest by `by` (systems/rites.rs, OST-228): at the body, they have seen
/// it; in absence, they mourn a death their people know of. Either way they now hold an account
/// of it, if they held none, and are one to carry it to the dead's kin (`news_for`). Nobody
/// saw most deaths of the lone and the far, so before this their partners never heard.
pub fn laid(w: &mut World, by: AgentId, dead: AgentId, death: EventId, in_absence: bool) {
    let Some(i) = w.agents.iter().position(|a| a.id == by && a.alive) else {
        return;
    };
    let Some(d) = w.agents.iter().find(|a| a.id == dead) else {
        return;
    };
    if d.species != crate::agents::Species::Person
        || w.agents[i]
            .accounts
            .iter()
            .any(|y| y.death == death && y.of.is_some())
    {
        return;
    }
    let (at, said) = (d.pos, Said::of_cause(d.death.as_deref().unwrap_or("")));
    let tick = w.meta.tick;
    keep(
        w,
        i,
        Account {
            death,
            of: Some(dead),
            at,
            said,
            teller: None,
            how: if in_absence { How::Told } else { How::Saw },
            heard: tick,
            capture: None,
        },
    );
}

/// Two people talked: each may tell the other a death they have no account of, and it may
/// change in the telling.
pub fn on_talk(w: &mut World, i: usize, j: usize) {
    // scaffold: forces older-child floor again in conversation.
    // scaffold: forces r.gen_bool(if dark { 0.45 } else { 0.2 }) (dark = Strangers>0.2 // Cautious; death account drift).
    // scaffold: forces if !r.gen_bool(0.5) { continue; } (pass death account during talk).
    let tick = w.meta.tick;
    for (t, l) in [(i, j), (j, i)] {
        let listener = w.agents[l].id;
        // OST-512: a small child is not told of a death.
        if !w.agents[l].old_enough_for(crate::agents::Childhood::Older, tick) {
            continue;
        }
        // What the teller holds that the listener does not: a death they hold no named account
        // of. One who was only told a name-only epitaph (not one who read the grave, whose
        // reading stands) is still told how, when the teller's account says how (#1766); the
        // account that says how is told before one that only names them.
        let Some(acc) = w.agents[t]
            .accounts
            .iter()
            .filter(|x| {
                x.of.is_some()
                    && x.of != Some(listener)
                    && !w.agents[l].accounts.iter().any(|y| {
                        y.death == x.death
                            && y.of.is_some()
                            && !(y.how == How::Told
                                && !y.said.carries_cause()
                                && x.said.carries_cause())
                            && !relayed_capture(x, &w.agents[l], w.agents[t].id).is_some_and(
                                |clue| improves_capture(y, &clue) || later_word(y, &clue),
                            )
                    })
            })
            .min_by_key(|x| !x.said.carries_cause())
            .cloned()
        else {
            continue;
        };
        let teller = w.agents[t].id;
        let mut r = stream(
            w.meta.seed,
            &[purpose::ACCOUNTS, teller.0 as u64, listener.0 as u64, tick],
        );
        if !crate::check::check(
            w,
            "accounts.on_talk",
            None,
            &mut r,
            crate::check::Mode::Bool(0.5),
        )
        .passed
        {
            continue;
        }
        let dark = w.agents[t]
            .beliefs
            .lean(crate::mind::beliefs::Topic::Strangers)
            > 0.2
            || w.agents[t].traits.has(crate::mind::Trait::Cautious);
        let said = if crate::check::check(
            w,
            "accounts.on_talk.2",
            None,
            &mut r,
            crate::check::Mode::Bool(if dark { 0.45 } else { 0.2 }),
        )
        .passed
        {
            acc.said.drift()
        } else {
            acc.said.clone()
        };
        let changed = said != acc.said;
        let dead = acc.of.unwrap_or(teller);
        let version = said.telling(&name(w, dead));
        let capture = relayed_capture(&acc, &w.agents[l], teller);
        keep(
            w,
            l,
            Account {
                death: acc.death,
                of: acc.of,
                at: acc.at,
                said,
                teller: Some(teller),
                how: How::Told,
                heard: tick,
                capture,
            },
        );
        let at = w.agents[l].pos;
        w.events.push(
            tick,
            Some(at),
            if changed {
                Severity::Notable
            } else {
                Severity::Minor
            },
            EventKind::AccountTold {
                teller,
                listener,
                dead,
                version,
                changed,
            },
        );
    }
}

/// The dead were buried where they lay (systems/rites.rs): a grave on that tile if it is dry open
/// ground with nothing standing on it, no roof over it and no door in it, else on the nearest
/// such tile within two; none if there is none (#1796).
pub fn buried(w: &mut World, dead: AgentId, death: EventId, rite: EventId, by: Option<AgentId>) {
    let tick = w.meta.tick;
    let Some(d) = w.agents.iter().find(|a| a.id == dead) else {
        return;
    };
    let pos = d.pos;
    // Marked by whoever buries them (#1743, FIXLOG 2026-11-16): their name, and the strongest
    // skill they held, or the name alone if they held none. Nothing is written when there is
    // no one to write it.
    let words = by.map(|_| match known_for(w, dead) {
        Some(phrase) => format!("{}, {phrase}", name(w, dead)),
        None => name(w, dead),
    });
    // Walkable is not ground to dig in: a grave is not dug in water, nor in a doorway.
    let open = |q: TilePos| {
        let t = w.grid.get(q);
        w.grid.walkable(q)
            && !t.is_water()
            && !w.grid.get(q.offset(0, 0, -1)).is_water()
            && !t.flags.has(crate::world::TileFlags::DOOR)
            && !w.roofs.contains_key(&q)
            && !w.structures.iter().any(|s| s.pos == q)
            && !w.graves.iter().any(|g| g.pos == q)
    };
    let mut best: Option<(i32, TilePos)> = None;
    for dy in -2..=2 {
        for dx in -2..=2 {
            let q = pos.offset(dx, dy, 0);
            let d = q.dist(pos);
            if open(q) && best.is_none_or(|(bd, bq)| (d, q) < (bd, bq)) {
                best = Some((d, q));
            }
        }
    }
    let Some((_, at)) = best else { return };
    let sid = w.alloc_structure_id();
    w.structures.push(crate::structures::Structure {
        id: sid,
        kind: crate::structures::StructureKind::Grave,
        pos: at,
        material: crate::world::Material::SOIL,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    w.graves.push(Grave {
        pos: at,
        dead,
        death,
        rite,
        laid: tick,
        words,
    });
    // Whoever dug the grave or could see it dug knows where it lies, and whose it is (#1819).
    let saw: Vec<(usize, KnewBy)> = w
        .agents
        .iter()
        .enumerate()
        .filter(|(_, a)| {
            a.alive && a.species == crate::agents::Species::Person && !a.activity.is_asleep()
        })
        .filter_map(|(i, a)| {
            if Some(a.id) == by {
                return Some((i, KnewBy::Dug));
            }
            sees(w, a, at).then_some((i, KnewBy::SawBurial))
        })
        .collect();
    for (i, how) in saw {
        w.agents[i].knowledge.note(
            crate::mind::knowledge::Known::Structure(sid),
            at,
            tick,
            crate::structures::StructureKind::Grave as u16,
        );
        learn(
            &mut w.agents[i],
            KnownGrave {
                at,
                of: Some(dead),
                how,
                teller: None,
            },
        );
    }
}

/// A fall of rock has taken what stood on `at` (underground.rs `collapse`, #2009): a grave
/// there goes from the record with its structure. A grave is the two together, and a row left
/// behind is read to newcomers and keeps the tile from the next burial, for a grave that is no
/// longer there.
pub fn graves_taken(w: &mut World, at: TilePos) {
    w.graves.retain(|g| g.pos != at);
}

/// Whether `a` sees the tile `at` with their own eyes as they are just now.
fn sees(w: &World, a: &crate::agents::Agent, at: TilePos) -> bool {
    let sight = crate::systems::perceive::sight_radius(w, a, w.meta.tick);
    sight > 0
        && (a.pos.x - at.x).abs().max((a.pos.y - at.y).abs()) <= sight
        && crate::mind::perception::can_see(&w.grid, a.pos, at)
}

/// Keep what someone came to know of a grave (#1819). What they already know of whose it is
/// stands, unless someone else lies there now: a tile whose grave a cave-in took
/// (`graves_taken`) can be dug again. A name fills in a marker that told them nothing. Past
/// `GRAVES_KEPT` they forget a marker with no words first, then a grave of someone they do not
/// mourn, the oldest of each first. One just learned goes only before the graves of those they
/// mourn: forgetting a marker the moment they had looked at it would send them straight back.
fn learn(a: &mut crate::agents::Agent, g: KnownGrave) {
    if let Some(k) = a.graves_known.iter().position(|x| x.at == g.at) {
        let had = a.graves_known[k].of;
        if g.of.is_none() || had == g.of {
            return;
        }
        a.graves_known.remove(k);
    }
    a.graves_known.push(g);
    if a.graves_known.len() > GRAVES_KEPT {
        let last = a.graves_known.len() - 1;
        let out = (0..=last).min_by_key(|&k| {
            let of = a.graves_known[k].of;
            let mourned = of.is_some_and(|d| a.bereaved.iter().any(|b| b.who == d));
            (mourned, k == last, of.is_some(), k)
        });
        if let Some(k) = out {
            a.graves_known.remove(k);
        }
    }
}

/// How `a` knows that `dead` lies in the grave at `at`, if they do (#1819): they dug it, saw it
/// dug, read its marker or were told. The words of a marker held as an account name the place
/// too; an account of the death alone does not.
pub fn knows_whose(a: &crate::agents::Agent, dead: AgentId, at: TilePos) -> Option<KnownGrave> {
    a.graves_known
        .iter()
        .find(|g| g.at == at && g.of == Some(dead))
        .copied()
        .or_else(|| {
            a.accounts
                .iter()
                .find(|x| {
                    x.of == Some(dead) && x.at == at && (x.how == How::Grave || x.said.is_marked())
                })
                .map(|x| KnownGrave {
                    at,
                    of: Some(dead),
                    how: KnewBy::Read,
                    teller: x.teller,
                })
        })
}

/// The grave `a` knows `dead` to lie in, and how they know (#1819).
pub fn knows_grave_of(w: &World, a: &crate::agents::Agent, dead: AgentId) -> Option<KnownGrave> {
    w.graves
        .iter()
        .filter(|g| g.dead == dead)
        .find_map(|g| knows_whose(a, dead, g.pos))
}

/// Whether `a` knows whose grave the one at `at` is.
pub fn knows_occupant(a: &crate::agents::Agent, at: TilePos) -> bool {
    a.graves_known.iter().any(|g| g.at == at && g.of.is_some())
        || a.accounts
            .iter()
            .any(|x| x.at == at && x.of.is_some() && (x.how == How::Grave || x.said.is_marked()))
}

/// Whether the grave at `at` holds nothing more for `a` to find out by looking (#1819): they
/// know whose it is, or have stood by it and found no words.
pub fn looked_into(a: &crate::agents::Agent, at: TilePos) -> bool {
    a.graves_known.iter().any(|g| g.at == at) || knows_occupant(a, at)
}

/// Whether `a` can read a marker they stand by: grown, and with eyes that see just now.
pub fn can_read(w: &World, a: &crate::agents::Agent) -> bool {
    // scaffold: a fixed age stands in for being able to read, until reading is something a
    // person has or learns.
    !a.is_child(w.meta.tick) && crate::systems::perceive::sight_radius(w, a, w.meta.tick) > 0
}

/// Where every grave marker stands.
pub fn markers(w: &World) -> Vec<TilePos> {
    w.structures
        .iter()
        .filter(|s| s.kind == crate::structures::StructureKind::Grave)
        .map(|s| s.pos)
        .collect()
}

/// Who the marker at `at` says lies there; `None` if it has no words or no one marked it.
fn named(w: &World, at: TilePos) -> Option<AgentId> {
    w.graves
        .iter()
        .find(|g| g.pos == at && g.words.is_some())
        .map(|g| g.dead)
}

/// Person `i` reads what those of `markers` within `READ_WITHIN` of them say of whose graves they
/// are (#1819), those they have not looked into yet and those that name someone other than whom
/// they knew to lie there. A marker with no words tells them nothing, and they know that much; so
/// does a grave dug before anyone here came.
pub fn read_markers(w: &mut World, i: usize, markers: &[TilePos]) {
    let a = &w.agents[i];
    if !a.alive || a.species != crate::agents::Species::Person || a.activity.is_asleep() {
        return;
    }
    let near: Vec<TilePos> = markers
        .iter()
        .copied()
        .filter(|at| at.z == a.pos.z && a.pos.dist(*at) <= READ_WITHIN)
        .filter(|at| match named(w, *at) {
            Some(dead) => knows_whose(a, dead, *at).is_none(),
            None => !looked_into(a, *at),
        })
        .collect();
    if near.is_empty() || !can_read(w, a) {
        return;
    }
    for at in near {
        if !sees(w, &w.agents[i], at) {
            continue;
        }
        let of = named(w, at);
        learn(
            &mut w.agents[i],
            KnownGrave {
                at,
                of,
                how: KnewBy::Read,
                teller: None,
            },
        );
    }
}

/// `t` tells `l`, who mourns someone, whose grave it is that `t` knows them to lie in, if `l`
/// does not know (#1819): with who told them and how that was first known. Whether it was told.
pub fn tell_whose(w: &mut World, t: usize, l: usize, within: i32) -> bool {
    let (teller, listener) = (&w.agents[t], &w.agents[l]);
    let told = listener
        .bereaved
        .iter()
        .filter(|b| knows_grave_of(w, listener, b.who).is_none())
        .find_map(|b| {
            knows_grave_of(w, teller, b.who).filter(|g| g.at.dist(listener.pos) <= within)
        });
    let Some(g) = told else {
        return false;
    };
    let teller = teller.id;
    learn(
        &mut w.agents[l],
        KnownGrave {
            teller: Some(teller),
            ..g
        },
    );
    true
}

/// W765-F: days over which the hope that a carried-off one lives fades.
// scaffold: forces hope to fade at one pace for everyone, whatever they are like or have seen.
const HOPE_DAYS: f32 = 60.0;
/// W765-F: kin and friends of someone carried off cannot settle their grief while there is no
/// word of the end: each day, whoever holds an account of the capture and cares for the captive
/// (bond: liking, kin) either hopes or dreads, drawn against a hope that fades as the days
/// pass without word. It lasts as a memory about the captive; it stops when they are back or
/// known gone.
// scaffold: forces a fixed bar on the bond for caring at all, and fixed weights on hope and dread.
fn unsettled(w: &mut World) {
    let tick = w.meta.tick;
    if !tick.is_multiple_of(crate::time::TICKS_PER_DAY) {
        return;
    }
    let mut out = Vec::new();
    for (i, a) in w.agents.iter().enumerate() {
        if !a.alive {
            continue;
        }
        for x in a.accounts.iter().filter(|x| x.said == Said::Taken) {
            let Some(of) = x.of else { continue };
            // Still held since the capture this account is of. Someone who came home and is away
            // on a journey of their own is not a captive.
            // One who has left the held roll for a life there has not come home either, and
            // nobody here has heard of it.
            let gone = crate::systems::captive_rescue::taken_since(w, of)
                .is_some_and(|(since, _)| x.heard >= since);
            if !gone {
                continue;
            }
            let Some(c) = w.overworld.away.iter().find(|c| c.id == of && c.alive) else {
                continue;
            };
            let bond = a.opinion_of(of).max(0.0) + if kin_of(c, a) { 0.4 } else { 0.0 };
            if bond < 0.3 {
                continue;
            }
            let days = tick.saturating_sub(x.heard) / crate::time::TICKS_PER_DAY;
            let hope = crate::fmath::Det::d_exp(-(days as f32) / HOPE_DAYS);
            let mut r = stream(
                w.meta.seed,
                &[
                    purpose::AGENT_SOCIAL,
                    0x765F,
                    a.id.0 as u64,
                    of.0 as u64,
                    tick,
                ],
            );
            let v = if crate::check::check(
                w,
                "accounts.unsettled",
                Some(a.id),
                &mut r,
                crate::check::Mode::Float32(hope),
            )
            .passed
            {
                0.1 * bond
            } else {
                -(0.3 + 0.4 * bond.min(1.0)) * 0.7
            };
            out.push((i, of, v, 0.3 + 0.4 * bond.min(1.0)));
        }
    }
    for (i, of, v, sal) in out {
        w.agents[i].remember(tick, MemKind::Company, Subject::Person(of), v, sal, None);
    }
}

/// W1342: how much `a` still hopes that the carried-off `c` lives, from their own account `x`
/// of the taking: the hope fades with the days without word, a little less if they saw it than
/// if they were told, more for the cheerful and for love, less for the worn (stress). 0..1.
/// scaffold: the weights.
pub fn hope_of(a: &crate::agents::Agent, x: &Account, of: AgentId, now: u64) -> f32 {
    let days = now.saturating_sub(x.heard) as f32 / crate::time::TICKS_PER_DAY as f32;
    let fade = crate::fmath::Det::d_exp(-days / HOPE_DAYS);
    let seen = if x.how == How::Saw { 1.0 } else { 0.8 };
    let cheer = a.current_dispositions().map_or(0.5, |d| d.cheerfulness);
    let bond = a.opinion_of(of).clamp(0.0, 1.0);
    // What they were told since (W1373-C, W1373-M): word that the captive lives holds the hope
    // up as far as the way is believed, word of a death cuts it, word that they married into
    // the place that holds them leaves them alive but harder to hope to have back.
    let (news, wed) = x.capture.as_ref().map_or((0.0, 0.0), |c| (c.news, c.wed));
    let fade = if news >= 0.0 {
        fade + (1.0 - fade) * news
    } else {
        fade * (1.0 + news)
    };
    (fade * seen * (0.6 + 0.8 * cheer) * (1.0 - 0.3 * wed) + 0.25 * bond
        - 0.3 * a.stress.clamp(0.0, 1.0))
    .clamp(0.0, 1.0)
}

/// W1342: two who both care about the same carried-off person and whose hope for them lies far
/// apart (the least a quarter of the way across) may speak of it when they talk. How it ends is
/// weighed, not rolled: how fond they are of each other and how warm, against how stubborn and
/// how worn they are. Closer: each thinks better of the other (the less hopeful is eased and
/// the one who hopes is no longer alone in it). Otherwise it leaves a sore place. Once a day
/// for each of them about the same person. Nobody else (a stranger, or two who agree) is
/// touched. scaffold: the weights.
pub fn disagree_on_hope(w: &mut World, i: usize, j: usize) {
    let tick = w.meta.tick;
    let (ai, aj) = (w.agents[i].id, w.agents[j].id);
    let mut found = None;
    for x in w.agents[i]
        .accounts
        .iter()
        .filter(|x| x.said == Said::Taken)
    {
        let Some(of) = x.of else { continue };
        let Some(y) = w.agents[j]
            .accounts
            .iter()
            .find(|y| y.said == Said::Taken && y.of == Some(of))
        else {
            continue;
        };
        let Some(c) = w.overworld.away.iter().find(|c| c.id == of && c.alive) else {
            continue;
        };
        // Someone who came home and is off on a journey of their own is nobody to hope for.
        if crate::systems::captive_rescue::taken_since(w, of).is_none() {
            continue;
        }
        let cares = |a: &crate::agents::Agent| {
            a.opinion_of(of).max(0.0) + if kin_of(c, a) { 0.4 } else { 0.0 } >= 0.3
        };
        if !cares(&w.agents[i]) || !cares(&w.agents[j]) {
            continue;
        }
        let (hi, hj) = (
            hope_of(&w.agents[i], x, of, tick),
            hope_of(&w.agents[j], y, of, tick),
        );
        if (hi - hj).abs() >= 0.25 {
            found = Some((of, hi, hj, c.name.clone()));
            break;
        }
    }
    let Some((of, hi, hj, name)) = found else {
        return;
    };
    let key = 0xC000_0000 | (of.0 & 0x0FFF_FFFF);
    if [i, j].iter().any(|&k| {
        w.agents[k]
            .work_cooldowns
            .get(&key)
            .is_some_and(|&t| t > tick)
    }) {
        return;
    }
    for k in [i, j] {
        w.agents[k]
            .work_cooldowns
            .insert(key, tick + crate::time::TICKS_PER_DAY);
    }
    let gap = (hi - hj).abs();
    let dis = |k: usize| w.agents[k].current_dispositions().unwrap_or_default();
    let (di, dj) = (dis(i), dis(j));
    let fond = (w.agents[i].opinion_of(aj) + w.agents[j].opinion_of(ai)) / 2.0;
    let warm = di.warmth.min(dj.warmth);
    let stubborn = (di.independence + dj.independence) / 2.0;
    let worn = (w.agents[i].stress + w.agents[j].stress).clamp(0.0, 2.0) / 2.0;
    let score = 0.6 * fond + 0.3 * warm - 0.4 * stubborn - 0.3 * worn;
    let closer = score > 0.0;
    let delta = if closer {
        0.06 + 0.1 * gap
    } else {
        -(0.05 + 0.1 * gap)
    };
    w.agents[i].relate(aj, delta, 0.02, tick);
    w.agents[j].relate(ai, delta, 0.02, tick);
    if closer {
        // The one who hopes less is eased; both are less alone in it.
        let (low, high) = if hi < hj { (i, j) } else { (j, i) };
        w.agents[low].remember(tick, MemKind::Company, Subject::Person(of), 0.1, 0.3, None);
        w.agents[high].remember(tick, MemKind::Company, Subject::Person(of), 0.05, 0.3, None);
    }
    let (who, other) = if hi >= hj { (ai, aj) } else { (aj, ai) };
    w.events.push(
        tick,
        Some(w.agents[i].pos),
        Severity::Minor,
        EventKind::Chose {
            agent: who,
            what: format!(
                "spoke with {} of whether {name} lives",
                w.agents[w.agents.iter().position(|a| a.id == other).unwrap_or(i)].name
            ),
            because: if closer {
                "one still hopes and one has given up, and it drew them closer".into()
            } else {
                "one still hopes and one has given up, and it left a sore place".into()
            },
        },
    );
}

/// Hourly: a grown person standing by a grave of someone they never knew, who came after the
/// death and holds no account of it, reads it. Anyone grown standing by a marker takes in whose
/// it is (`read_markers`).
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    unsettled(w);
    if !tick.is_multiple_of(crate::time::TICKS_PER_HOUR) || w.graves.is_empty() {
        return;
    }
    let marked = markers(w);
    for i in 0..w.agents.len() {
        read_markers(w, i, &marked);
    }
    let mut news = Vec::new();
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        if !a.alive
            || a.species != crate::agents::Species::Person
            || a.community.is_none()
            || a.band.is_some()
            || a.activity.is_asleep()
            || a.is_child(tick)
        {
            continue;
        }
        for g in &w.graves {
            if a.pos.z != g.pos.z
                || a.pos.dist(g.pos) > READ_WITHIN
                || a.came <= g.laid
                || a.relationships.contains_key(&g.dead)
                || a.accounts.iter().any(|x| x.death == g.death)
                || a.graves_read.contains(&g.death)
            {
                continue;
            }
            // A marked grave (#1743) tells a newcomer who lies there; an unmarked one only
            // lets them guess, darker if they are fearful of death.
            let (said, of) = match &g.words {
                Some(words) => (Said::Marked(words.clone()), Some(g.dead)),
                None => {
                    let fearful = a.traits.has(crate::mind::Trait::Cautious)
                        || a.beliefs.lean(crate::mind::beliefs::Topic::Death) > 0.3;
                    (if fearful { Said::Cursed } else { Said::Unknown }, None)
                }
            };
            news.push((i, g.death, g.pos, said, of));
        }
    }
    for (i, death, at, said, of) in news {
        let guess = said.telling("someone");
        keep(
            w,
            i,
            Account {
                death,
                of,
                at,
                said,
                teller: None,
                how: How::Grave,
                heard: tick,
                capture: None,
            },
        );
        let a = &mut w.agents[i];
        a.graves_read.push(death);
        if a.graves_read.len() > GRAVES_KEPT {
            a.graves_read.remove(0);
        }
        let who = a.id;
        w.events.push(
            tick,
            Some(at),
            Severity::Notable,
            EventKind::GraveRead {
                agent: who,
                at,
                guess,
            },
        );
    }
}

/// What someone holds of the colony's own dead, for inspect: "Halgar was cursed (told by
/// Kella)", and where they know one of them to lie.
pub fn heard(w: &World, a: &crate::agents::Agent) -> Vec<String> {
    a.accounts
        .iter()
        .map(|x| {
            let who = x.of.map(|o| name(w, o)).unwrap_or_else(|| "someone".into());
            let how = match (x.how, x.teller) {
                (How::Saw, _) => "saw it".to_string(),
                (How::Told, Some(t)) => format!("told by {}", name(w, t)),
                (How::Told, None) => "told".to_string(),
                (How::Grave, _) => "read from a grave".to_string(),
            };
            format!("{} ({how})", x.said.telling(&who))
        })
        .chain(a.graves_known.iter().filter_map(|g| {
            let first = match g.how {
                KnewBy::Dug => "dug the grave",
                KnewBy::SawBurial => "saw the burial",
                KnewBy::Read => "read the marker",
            };
            let how = match g.teller {
                Some(t) => format!("told by {}; first known by one who {first}", name(w, t)),
                None => first.to_string(),
            };
            Some(format!("{} lies at {} ({how})", name(w, g.of?), g.at))
        }))
        .collect()
}

/// The hover of a grave the colony dug: what the record says, then what is said of it, by
/// whom. The record is the viewer's; the sayings are the people's, and marked as theirs.
pub fn note(w: &World, p: TilePos) -> Option<String> {
    let g = w.graves.iter().find(|g| g.pos == p)?;
    let who = name(w, g.dead);
    let cause = w
        .agents
        .iter()
        .find(|a| a.id == g.dead)
        .and_then(|a| a.death.clone())
        .unwrap_or_default();
    let mut out = format!(
        "The grave of {who}, day {}. The record: {cause}.",
        g.laid / crate::time::TICKS_PER_DAY
    );
    let mut said: Vec<(String, Vec<String>)> = Vec::new();
    for a in w.agents.iter().filter(|a| a.alive) {
        for x in a.accounts.iter().filter(|x| x.death == g.death) {
            let words = x
                .said
                .telling(if x.of.is_some() { &who } else { "someone" });
            match said.iter_mut().find(|(s, _)| *s == words) {
                Some((_, v)) => v.push(a.name.clone()),
                None => said.push((words, vec![a.name.clone()])),
            }
        }
    }
    for (words, by) in said {
        let n = by.len();
        let by = if n > 3 {
            format!("{} and {} more", by[..3].join(", "), n - 3)
        } else {
            by.join(", ")
        };
        out.push_str(&format!(" Said: {words} ({by})."));
    }
    Some(out)
}

#[cfg(test)]
mod capture_evidence_tests {
    use super::*;
    use crate::expedition::Edge;
    use crate::mind::Activity;
    use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
    use crate::world::gen::GenParams;

    #[test]
    fn only_an_identifiable_member_seen_at_both_events_supplies_the_current_capture_route() {
        let mut w = World::generate(7654, GenParams::default());
        w.flatten(2, 2, 120, 120, 1);
        w.plants.clear();
        w.meta.founding_site = TilePos::new(60, 60, 2);
        w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
        w.rebuild_caches();
        let ids = w.found_party(5);
        let (captive, witness, member, unseen, remote) = (ids[0], ids[1], ids[2], ids[3], ids[4]);
        for (id, x, y) in [
            (captive, 60, 60),
            (witness, 61, 60),
            (member, 62, 60),
            (unseen, 100, 100),
            (remote, 100, 101),
        ] {
            let pos = w.grid.surface(x, y);
            let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
            a.pos = pos;
            a.activity = Activity::Idle;
        }
        let at = w.grid.surface(60, 60);
        let now = w.meta.tick;
        saw_carried_off_by(&mut w, captive, at, EventId(100), &[member, unseen]);
        let clue = |w: &World| {
            w.agents
                .iter()
                .find(|a| a.id == witness)
                .unwrap()
                .accounts
                .iter()
                .find(|a| a.of == Some(captive))
                .unwrap()
                .capture
                .clone()
                .unwrap()
        };
        assert_eq!(clue(&w).seen_members, vec![member]);
        assert_eq!(clue(&w).seen_count, 1);
        assert_eq!(clue(&w).direction, None);
        assert!(w
            .agents
            .iter()
            .find(|a| a.id == remote)
            .unwrap()
            .accounts
            .is_empty());
        let edge = w.grid.surface(110, 60);
        observe_capture_departure(&mut w, member, edge, Edge::East, &[(captive, now)]);
        assert_eq!(
            clue(&w).direction,
            None,
            "remote withdrawal is not observed"
        );
        let near = w.grid.surface(109, 60);
        w.agents.iter_mut().find(|a| a.id == witness).unwrap().pos = near;
        observe_capture_departure(&mut w, unseen, edge, Edge::East, &[(captive, now)]);
        assert_eq!(
            clue(&w).direction,
            None,
            "unrecognized member proves nothing"
        );
        observe_capture_departure(&mut w, member, edge, Edge::East, &[(captive, now - 1)]);
        assert_eq!(
            clue(&w).direction,
            None,
            "different capture episode proves nothing"
        );
        observe_capture_departure(&mut w, member, edge, Edge::East, &[(captive, now)]);
        let got = clue(&w);
        assert_eq!(got.direction, Some(Edge::East));
        assert!(got.direct_direction);
        assert_eq!(got.confidence, 1.0);
    }

    #[test]
    fn whoever_sees_a_member_set_off_learns_the_way_held_firmer_the_nearer_they_were() {
        let mut w = World::generate(7655, GenParams::default());
        w.flatten(2, 2, 120, 120, 1);
        w.plants.clear();
        w.meta.founding_site = TilePos::new(60, 60, 2);
        w.meta.tick = TICKS_PER_DAY * 30 + TICKS_PER_HOUR * 10;
        w.rebuild_caches();
        let ids = w.found_party(5);
        let (captive, near, member, far, unseen) = (ids[0], ids[1], ids[2], ids[3], ids[4]);
        for (id, x, y) in [
            (captive, 60, 60),
            (near, 63, 60),
            (member, 62, 60),
            (far, 67, 60),
            (unseen, 100, 100),
        ] {
            let pos = w.grid.surface(x, y);
            let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
            a.pos = pos;
            a.activity = Activity::Idle;
        }
        let at = w.grid.surface(60, 60);
        let now = w.meta.tick;
        saw_carried_off_by(&mut w, captive, at, EventId(100), &[member]);
        let from = w.grid.surface(62, 60);
        observe_capture_heading(&mut w, member, from, Edge::East, &[(captive, now)]);
        let clue = |w: &World, who: AgentId| {
            w.agents
                .iter()
                .find(|a| a.id == who)
                .unwrap()
                .accounts
                .iter()
                .find(|a| a.of == Some(captive))
                .and_then(|a| a.capture.clone())
        };
        let n = clue(&w, near).unwrap();
        let f = clue(&w, far).unwrap();
        assert_eq!(n.direction, Some(Edge::East));
        assert_eq!(f.direction, Some(Edge::East));
        assert!(
            !n.direct_direction && !f.direct_direction,
            "a heading is not the edge"
        );
        assert!(
            n.confidence > f.confidence,
            "{} vs {}",
            n.confidence,
            f.confidence
        );
        assert!(f.confidence >= crate::mind::telling::BELIEVE);
        assert!(
            clue(&w, unseen).is_none(),
            "one who was not there knows nothing"
        );
        // One who then sees them reach the edge holds the firmer word, and a later heading
        // does not undo it.
        observe_capture_departure(&mut w, member, from, Edge::East, &[(captive, now)]);
        observe_capture_heading(&mut w, member, from, Edge::North, &[(captive, now)]);
        let n = clue(&w, near).unwrap();
        assert!(n.direct_direction);
        assert_eq!(n.direction, Some(Edge::East));
    }
}
