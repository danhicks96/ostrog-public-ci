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
use rand::Rng;
use serde::{Deserialize, Serialize};

/// How far a death is seen from, on the same level, in sight.
pub const WITNESS_WITHIN: i32 = 8;
/// How near a grave a person must stand to read it.
pub const READ_WITHIN: i32 = 3;
/// The most accounts a person keeps; the oldest told ones go first.
pub const KEPT: usize = 24;
/// Graves a person remembers having read (OST-165): oldest out.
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
    /// Someone carried off by a host to the named place (#138). Not a death: held only while
    /// they are away, and dropped from every holder when they come home.
    CarriedOff(String),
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
            Said::CarriedOff(site) => format!("{who} was carried off to {site}"),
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

/// A person in the valley or, if carried off, away with their captors (#138).
fn person(w: &World, id: AgentId) -> Option<&crate::agents::Agent> {
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id == id)
}

fn name(w: &World, id: AgentId) -> String {
    w.agents
        .iter()
        .find(|a| a.id == id)
        .map(|a| a.name.clone())
        .unwrap_or_else(|| "someone".into())
}

/// Keep an account, dropping the oldest told one (else the oldest) past `KEPT`. A version of a
/// curse or a taking makes the place an uneasy one to its holder.
fn keep(w: &mut World, i: usize, acc: Account) {
    let tick = w.meta.tick;
    let person_kin_flag = acc
        .of
        .and_then(|of| person(w, of))
        .is_some_and(|d| kin_of(d, &w.agents[i]));
    let a = &mut w.agents[i];
    if acc.said.dark() {
        a.remember(
            tick,
            MemKind::Hardship,
            Subject::Place(acc.at),
            -0.4,
            0.5,
            Some(acc.death),
        );
    }
    // Being told that someone they love was carried off weighs on the one who hears it (#138).
    if let (Said::CarriedOff(_), How::Told, Some(of)) = (&acc.said, acc.how, acc.of) {
        let loved = a.opinion_of(of) >= 0.6;
        let kin = person_kin_flag;
        if loved || kin {
            a.remember(
                tick,
                MemKind::Hardship,
                Subject::Person(of),
                -0.6,
                0.7,
                Some(acc.death),
            );
        }
    }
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

/// Someone was carried off by a host (siege.rs `carry_off`, #138): those awake who saw it, grown,
/// on the same level within `WITNESS_WITHIN` tiles and in sight, hold an account of it. Kin who
/// were not there learn it only from them, in talk (`news_for`, `break_news`), as with a death.
pub fn carried_off(w: &mut World, of: AgentId, at: TilePos, event: EventId, site: &str) {
    let tick = w.meta.tick;
    let mut saw = crate::mind::perception::witnesses(w, at, WITNESS_WITHIN, true);
    saw.retain(|&i| w.agents[i].id != of);
    for i in saw {
        keep(
            w,
            i,
            Account {
                death: event,
                of: Some(of),
                at,
                said: Said::CarriedOff(site.to_string()),
                teller: None,
                how: How::Saw,
                heard: tick,
            },
        );
    }
}

/// The carried-off `who` is home again (or gone): nobody should still pass it on as news.
pub fn came_home(w: &mut World, who: AgentId) {
    for a in w.agents.iter_mut().chain(w.overworld.away.iter_mut()) {
        a.accounts
            .retain(|x| !(x.of == Some(who) && matches!(x.said, Said::CarriedOff(_))));
    }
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
            },
        );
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
    let now = w.meta.tick;
    let listener = &w.agents[l];
    w.agents[t].accounts.iter().find(|x| {
        carried(x)
            && now.saturating_sub(x.heard) < NEWS_WITHIN
            && x.of
                .is_some_and(|of| person(w, of).is_some_and(|d| kin_of(d, listener)))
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
        let Some(d) = acc.of.and_then(|of| person(w, of)) else {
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
    let tick = w.meta.tick;
    if !w.agents[l].old_enough_for(crate::agents::Childhood::Older, tick) {
        return false;
    }
    let Some(acc) = news_of(w, t, l).cloned() else {
        return false;
    };
    let (teller, kin) = (w.agents[t].id, w.agents[l].id);
    let dead = acc.of.unwrap_or(teller);
    let taken = matches!(acc.said, Said::CarriedOff(_));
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
        },
    );
    // The feed's line says the captive "was dead", so a capture is carried without it (#138).
    if !taken {
        let at = w.agents[l].pos;
        w.events.push(
            tick,
            Some(at),
            Severity::Notable,
            EventKind::BrokeTheNews { teller, kin, dead },
        );
    }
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
        },
    );
}

/// Two people talked: each may tell the other a death they have no account of, and it may
/// change in the telling.
pub fn on_talk(w: &mut World, i: usize, j: usize) {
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
        if !r.gen_bool(0.5) {
            continue;
        }
        let dark = w.agents[t]
            .beliefs
            .lean(crate::mind::beliefs::Topic::Strangers)
            > 0.2
            || w.agents[t].traits.has(crate::mind::Trait::Cautious);
        let said = if r.gen_bool(if dark { 0.45 } else { 0.2 }) {
            acc.said.drift()
        } else {
            acc.said.clone()
        };
        let changed = said != acc.said;
        let dead = acc.of.unwrap_or(teller);
        let version = said.telling(&name(w, dead));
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
}

/// Hourly: a grown person standing by a grave of someone they never knew, who came after the
/// death and holds no account of it, reads it.
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if !tick.is_multiple_of(crate::time::TICKS_PER_HOUR) || w.graves.is_empty() {
        return;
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
/// Kella)".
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
