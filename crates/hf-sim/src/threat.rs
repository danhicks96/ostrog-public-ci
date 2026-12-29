//! Outside pressure (issue #47): trouble that arrives without being asked for, from causes in
//! the world.
//!
//! The places beyond the valley (expedition.rs `Site`) have people and food stores that rise and
//! fall with the seasons and with good and bad years. When a place goes hungry for days, some of
//! its people set out. They come to the valley as a band: real people (agents) who camp near the
//! settlement, raid its stores at night, and leave when they have enough, when they have lost too
//! many, or when they have waited too long. Settlers respond by what they believe: some go out to
//! confront them, some to tell them they may eat, some keep away. Every step is an event, so the
//! feed and the chronicle tell the arc from the hungry place to the aftermath.
//!
//! Nothing here fires an event without a cause in the world: a band exists because a place ran
//! out of food, and it leaves for reasons the feed can name.
use crate::fmath::Det;

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, TilePos};
use crate::items::ItemPlace;
use crate::mind::beliefs::Topic;
use crate::mind::Activity;
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BandState {
    /// Walking in from the edge toward the camp.
    Approaching,
    /// Camped near the settlement since this tick.
    Camped(u64),
    /// Going home.
    Leaving,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Band {
    pub id: u32,
    /// The overworld site they came from.
    pub site: u32,
    pub site_name: String,
    pub members: Vec<AgentId>,
    pub size: u32,
    pub camp: TilePos,
    pub state: BandState,
    pub formed: u64,
    /// Person-days of food they came for, and what they have so far.
    pub want: u32,
    pub taken: u32,
    /// Members hurt badly enough to turn back, or dead.
    pub lost: u32,
    pub sighted: bool,
    /// Someone told them they could eat: they take openly, by day, and leave in peace.
    pub welcomed: bool,
    /// Settlers going after one of them: (settler, raider, since).
    #[serde(default)]
    pub pursuits: Vec<(AgentId, AgentId, u64)>,
    /// Members out raiding: (raider, food item they are going for).
    #[serde(default)]
    pub raiders: Vec<(AgentId, crate::ids::ItemId)>,
    /// The meals the band set out with (`provision`), which are theirs and not the valley's: a
    /// raider carrying one has taken nothing (#1599).
    #[serde(default)]
    pub rations: Vec<crate::ids::ItemId>,
    /// Settlers on their way to the camp to say the band may eat.
    #[serde(default)]
    pub envoys: Vec<AgentId>,
    /// Of what they took, how much they have had to eat here.
    #[serde(default)]
    pub eaten: u32,
    /// The night (or, once welcomed, the day) they are taking in, and how much so far: what
    /// a few people can carry off in one night is limited.
    #[serde(default)]
    pub night: u64,
    #[serde(default)]
    pub night_taken: u32,
    /// They have stood at the graves of their own people's hamlet (lore.rs).
    #[serde(default)]
    pub remembered: bool,
    /// Food they have seen, and where (FIXLOG 2026-10-20 #173, C62: they took from every
    /// stack in the valley, seen or not).
    #[serde(default)]
    pub seen: Vec<(crate::ids::ItemId, TilePos)>,
    /// C76: a host come to lay siege over a grudge, not a hungry band.
    #[serde(default)]
    pub host: bool,
    /// C76: people of the valley this host has carried off.
    #[serde(default)]
    pub captives: Vec<AgentId>,
    /// The valley's renowned things they had heard of when they set out, and where the telling
    /// put them (#173, the maintainer's call: they may come for a treasure whose fame has reached them).
    #[serde(default)]
    pub heard: Vec<(crate::ids::ItemId, TilePos)>,
}

/// How a band's losses came about (#1613): the members lost in a fight with the valley's people
/// (hurt in a pursuit, or dead of a wound one of them struck), and what the rest of the dead died
/// of, by the cause on record. A loss in neither count has no cause on record.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Toll {
    pub band: u32,
    pub fought: u32,
    pub of: Vec<(String, u32)>,
}

/// The valley's renowned things (a name, or spoken of) lying in the open within thirty tiles
/// of its home, and where they lay: everything word of which could reach a band.
pub fn heard_of(w: &World, home: TilePos) -> Vec<(crate::ids::ItemId, TilePos)> {
    w.items
        .iter()
        .filter(|it| {
            it.story
                .as_ref()
                .is_some_and(|s| s.name.is_some() || s.spoken_of)
        })
        .filter_map(|it| match it.place {
            ItemPlace::Ground(p) if p.dist(home) <= 30 => Some((it.id, p)),
            // A figure stays in its maker's hands (OST-385) and is no less renowned for it: the
            // telling puts it where they stand.
            ItemPlace::Held(_) => holder_pos(w, it)
                .filter(|p| p.dist(home) <= 30)
                .map(|p| (it.id, p)),
            _ => None,
        })
        .collect()
}

/// Where a figure held by one of the valley's own is now: their tile. Only figures (a fey
/// mood's work, kept by its maker); anything else in someone's hands is theirs and not heard of.
pub fn holder_pos(w: &World, it: &crate::items::Item) -> Option<TilePos> {
    let ItemPlace::Held(h) = it.place else {
        return None;
    };
    if it.kind != crate::items::ItemKind::Figurine {
        return None;
    }
    w.agents
        .iter()
        .find(|a| a.id == h && a.alive && a.community.is_some() && !a.leaving)
        .map(|a| a.pos)
}

/// How far from where the telling put it a figure's keeper may stand and it still be there
/// (OST-385): a person moves about their own place, so the tile they stood on is not exact.
pub const HELD_NEAR: i32 = 2;

/// Whether a figure in someone's hands is where the telling put it: its keeper stands within
/// `HELD_NEAR` of that tile. Nobody is followed to where they have gone since.
fn held_at(w: &World, it: &crate::items::Item, told: TilePos) -> bool {
    holder_pos(w, it).is_some_and(|p| p.z == told.z && p.dist(told) <= HELD_NEAR)
}

/// How far a thing's fame has travelled, 0 to 1: its name, being spoken of, its deeds and its
/// age in the valley. A new-named figure is a tenth; a year-old one with deeds about a half.
pub fn fame(s: &crate::legend::Story, tick: u64) -> f32 {
    // Not in its first season (#249: a figure stood 28 days before a band carried it off).
    if tick.saturating_sub(s.made) < 30 * crate::time::TICKS_PER_DAY {
        return 0.0;
    }
    let years = tick.saturating_sub(s.made) as f32 / crate::time::TICKS_PER_YEAR as f32;
    let f = 0.1 * u8::from(s.name.is_some()) as f32
        + 0.1 * u8::from(s.spoken_of) as f32
        + 0.08 * s.deeds.len().min(5) as f32
        + 0.25 * years.min(2.0);
    f.min(0.9)
}

/// What word of the valley reached a band before it set out (#232, D34): at most one renowned
/// thing, the one whose fame is widest, and only if its fame carried that far. Before this
/// every band knew every named thing and its tile, and two valleys in four lost all of them
/// by day 300 (docs/history/FIXLOG.md 2026-10-21 C68).
pub fn word_of(
    // scaffold: forces word_of scales (f*few) (good precedent), but fame() has hard 30-day age cutoff.
    w: &World,
    home: TilePos,
    site: u32,
    tick: u64,
) -> Vec<(crate::ids::ItemId, TilePos)> {
    let mut r = stream(w.meta.seed, &[purpose::THREATS, 0xFA3E, site as u64, tick]);
    let mut known: Vec<(f32, crate::ids::ItemId, TilePos)> = heard_of(w, home)
        .into_iter()
        .filter_map(|(id, p)| {
            let it = w.items.iter().find(|it| it.id == id)?;
            Some((fame(it.story.as_ref()?, tick), id, p))
        })
        .collect();
    known.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap().then(a.1.cmp(&b.1)));
    // A hamlet's one or two named things are not famous thirty tiles off (#249: with a band
    // every twenty days, "one a visit" was the whole treasury): word travels in proportion
    // to how much there is to tell of, up to four things.
    let few = known.len().min(4) as f32 / 4.0;
    match known.first() {
        Some(&(f, id, p))
            if crate::check::check(
                w,
                "threat.word_of_renowned",
                None,
                &mut r,
                crate::check::Mode::Bool((f * few) as f64),
            )
            .passed =>
        {
            vec![(id, p)]
        }
        _ => Vec::new(),
    }
}

/// Members note the food in their sight (a band's own knowledge; at most 48 places).
fn look_about(w: &mut World, k: usize, home: TilePos) {
    let eyes: Vec<TilePos> = w.bands[k]
        .members
        .iter()
        .filter_map(|m| idx(w, *m))
        .filter(|&i| crate::mind::perception::has_sight(&w.agents[i]))
        .map(|i| w.agents[i].pos)
        .collect();
    let r = crate::mind::perception::SIGHT_RADIUS;
    let mut seen = std::mem::take(&mut w.bands[k].seen);
    for it in &w.items {
        let ItemPlace::Ground(p) = it.place else {
            continue;
        };
        if !it.kind.is_food() || p.dist(home) > 30 {
            continue;
        }
        let in_sight = eyes.iter().any(|e| {
            e.z == p.z
                && (e.x - p.x).abs().max((e.y - p.y).abs()) <= r
                && crate::mind::perception::can_see(&w.grid, *e, p)
        });
        if !in_sight {
            continue;
        }
        // Seen before and since carried elsewhere: where it lies now (C71: a band's whole
        // list went stale once the hauls moved its food into the pile, and it camped ten days
        // without a raid, looking at nothing).
        if let Some(s) = seen.iter_mut().find(|s| s.0 == it.id) {
            s.1 = p;
        } else {
            seen.push((it.id, p));
        }
    }
    if seen.len() > 48 {
        seen.drain(..seen.len() - 48);
    }
    w.bands[k].seen = seen;
}

/// The least a band must have taken to have cost the valley anything (D184): portions of food.
/// An armful is up to four.
pub const RAID_FLOOR: u32 = 3;
/// And it must be at least one part in this much of what the valley held before they took it.
pub const RAID_SHARE: u32 = 20;

/// Whether a band that has taken `taken` portions of food has taken a real loss (D184): at least
/// `RAID_FLOOR` of them, and at least one part in `RAID_SHARE` of what the valley held before
/// (what is held now, on the ground of a settlement's own reach and in hands that are not the
/// band's, and what they took). What a raid costs is read against the store; a band that took
/// one berry cost nothing. Food lying outside every standing settlement's reach is nobody's
/// store and does not stand in for one (#1781).
pub fn raid_weighs(w: &World, taken: u32) -> bool {
    if taken < RAID_FLOOR {
        return false;
    }
    let band_carried = |id: AgentId| w.agents.iter().any(|a| a.id == id && a.band.is_some());
    let reaches: Vec<crate::systems::settlement::Here> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| crate::systems::settlement::Here::of(w, c.id, c.home))
        .collect();
    let held: u32 = w
        .items
        .iter()
        .filter(|it| it.kind.is_food())
        .filter(|it| match it.place {
            ItemPlace::Carried(id) | ItemPlace::Held(id) => !band_carried(id),
            ItemPlace::Ground(p) => reaches.iter().any(|h| h.holds(p)),
        })
        .map(|it| it.count)
        .sum();
    taken.saturating_mul(RAID_SHARE) >= held.saturating_add(taken)
}

pub const BAND_STEP: u64 = 50;
/// After going after a band, a settler does not choose to again for this long.
pub const CONFRONT_REST: u64 = 10 * TICKS_PER_HOUR;

/// work_cooldowns key for "has gone after this band lately".
pub fn confront_key(band: u32) -> u32 {
    // The 0x5 block also holds the lamp, proposal and item timers.
    // Keep all bands in a separate block. Old timers expire in place.
    0x8000_0000 | (band & 0x0fff_ffff)
}

#[test]
fn band_timers_do_not_delay_lighting_or_proposals() {
    let mut keys = std::collections::BTreeSet::from([
        crate::systems::work::LIGHT_KEY,
        crate::initiative::PROPOSED,
    ]);
    assert_eq!(keys.len(), 2);
    for band in [0, 1, 2, 3, 0x0700_0000, 0x0fff_ffff] {
        let key = confront_key(band);
        assert!(keys.insert(key));
        assert_eq!(key >> 28, 8);
    }
}

/// How far from the settlement a band camps.
const CAMP_DIST: i32 = 24;
const WATCH_RETRY: u64 = 15 * TICKS_PER_MINUTE;

fn watch_call_due(tick: u64) -> bool {
    let hour = (tick % TICKS_PER_DAY) / TICKS_PER_HOUR;
    !(6..21).contains(&hour) && tick % WATCH_RETRY == 29
}

pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    observe_deaths(w);
    if tick % TICKS_PER_DAY == 5 * TICKS_PER_HOUR + 17 {
        sites_daily(w);
    }
    if tick % BAND_STEP == 13 {
        bands_step(w);
    }
    crate::thefts::hourly(w);
    if watch_call_due(tick) {
        let hour = (tick % TICKS_PER_DAY) / TICKS_PER_HOUR;
        let shift_change = tick % TICKS_PER_HOUR == 29 && matches!(hour, 21 | 2);
        set_watch(w, hour, shift_change);
    }
}

/// Where the stores lie for a community: its nearest stockpile, else its home.
fn stores_of(w: &World, home: TilePos) -> TilePos {
    w.structures
        .iter()
        .filter(|s| s.kind == crate::structures::StructureKind::Stockpile && s.pos.dist(home) <= 40)
        .min_by_key(|s| s.pos.dist(home))
        .map(|s| s.pos)
        .unwrap_or(home)
}

/// OST-539: at nightfall (21:00) and again at 02:00, a community with strangers camped near
/// names one of its own to watch the stores: a grown, healthy, fed member who has watched
/// least lately. Retry a vacant shift as people recover, without replacing an active watch.
fn set_watch(w: &mut World, hour: u64, shift_change: bool) {
    let tick = w.meta.tick;
    for c in 0..w.communities.len() {
        if w.communities[c].dissolved {
            continue;
        }
        let home = w.communities[c].home;
        let cid = w.communities[c].id;
        let strangers = w.bands.iter().any(|b| {
            matches!(b.state, BandState::Camped(_)) && b.camp.dist(home) <= 40 && !b.welcomed
        });
        if !strangers {
            w.communities[c].watch = None;
            continue;
        }
        // Keep an active watch, but not one held by someone asleep or below the bar `decide`
        // asks for the post: pass that shift on at this retry rather than leave it unwatched.
        if !shift_change
            && w.communities[c].watch.is_some_and(|(who, until)| {
                tick < until
                    && w.agents.iter().any(|a| {
                        a.id == who
                            && a.alive
                            && a.community == Some(cid)
                            && !a.activity.is_asleep()
                            && able_to_watch(w, a)
                    })
            })
        {
            continue;
        }
        let until = tick - (tick % TICKS_PER_DAY)
            + if hour >= 21 {
                (24 + 2) * TICKS_PER_HOUR
            } else if hour < 2 {
                2 * TICKS_PER_HOUR
            } else {
                6 * TICKS_PER_HOUR
            };
        let prev = w.communities[c].watch.map(|x| x.0);
        let pick = watch_candidates(w, cid, hour, prev).first().copied();
        let Some(id) = pick else { continue };
        let com = &mut w.communities[c];
        com.watch = Some((id, until));
        com.watched.retain(|x| x.0 != id);
        com.watched.push((id, tick));
        tell_why(w, home, id);
    }
}

/// Who could be named to the watch at a call in `hour`, best first: grown, healthy, fed and
/// rested members who can reach the stores, other than `prev` (the one coming off), the one who
/// watched least lately first. `set_watch` names the first; tests read the pool's size to tell a
/// night with a choice from a night with one fit person (OST-313 review).
pub fn watch_candidates(
    w: &World,
    cid: crate::ids::CommunityId,
    hour: u64,
    prev: Option<AgentId>,
) -> Vec<AgentId> {
    let tick = w.meta.tick;
    let Some(c) = w.communities.iter().find(|c| c.id == cid) else {
        return Vec::new();
    };
    // At nightfall nearly everyone is already tired (rest 0.17-0.36 at 21:00 in a fed
    // valley), so the bar a rested person clears at 02:00 named nobody and the old
    // watcher stayed on (OST-1314). The one named stays up five hours and `decide`
    // still sends them to bed if they run down to exhaustion.
    let rest_bar = if !(2..6).contains(&hour) { 0.15 } else { 0.3 };
    let post = stores_of(w, c.home);
    let last = |id: AgentId| c.watched.iter().find(|x| x.0 == id).map(|x| x.1);
    let mut pool: Vec<_> = w
        .agents
        .iter()
        .filter(|a| {
            a.alive
                && a.species == crate::agents::Species::Person
                && a.community == Some(cid)
                && a.band.is_none()
                && !a.is_child(tick)
                && !a.body.needs_care()
                && a.needs.hunger > 0.4
                && a.needs.rest > rest_bar
                && a.needs.thirst > 0.3
                && (a.pos == post || w.nav.as_ref().is_some_and(|nav| nav.reach(a.pos, post)))
                && Some(a.id) != prev
                // The same question `decide` asks of a named watcher, once they have been told
                // why: not named if they would only leave the post (W578).
                && (able_to_watch(w, a)
                    || word_of_strangers(w, a, c.home)
                        .is_some_and(|word| weigh_watch(w, a, word.3) > 0.0))
        })
        .map(|a| (last(a.id).unwrap_or(0), a.id.0, a.id))
        .collect();
    pool.sort_unstable_by_key(|x| (x.0, x.1));
    pool.into_iter().map(|x| x.2).collect()
}

/// What taking the post is worth to this person, against what it costs them (W578, S2-8). The
/// watch is a duty a person accepted, so it is weighed like any other choice rather than forced
/// by two bars. For it: the duty itself, their fear of the strangers they know of, the thefts they
/// know of, and how much they think of the people they would be watching over. Against it: how
/// tired, thirsty, hungry and cold they feel. An ordinary evening's tiredness makes nobody leave;
/// being worn out does, and so do small wants together when there is little to fear.
// scaffold: forces feel constants on the watch, the same for everyone: what duty, fear, a known theft and care for one's neighbours are worth, and what tiredness, thirst, hunger and cold cost.
const WATCH_DUTY: f32 = 0.5;
const WATCH_FEAR: f32 = 0.6;
/// The most that knowing of thefts from the stores adds to fear (`thefts::Known::worry`).
const WATCH_RAIDED: f32 = 0.6;
const WATCH_CARE: f32 = 0.2;
const WATCH_TIRED: f32 = 1.0;
const WATCH_THIRST: f32 = 0.7;
const WATCH_HUNGER: f32 = 0.4;
const WATCH_COLD: f32 = 0.4;
/// Strangers further from home than this are no fear for it (the same reach as naming a watch).
const WATCH_FEAR_RANGE: f32 = 40.0;

/// How hard a need presses, 0 to 1: little while it is only half met, hard once it is nearly
/// gone.
fn presses(met: f32) -> f32 {
    let lack = (1.0 - met).clamp(0.0, 1.0);
    lack * lack
}

/// How hard tiredness presses, 0 to 1. Everyone's rest has run down to 0.17-0.36 by nine on an
/// ordinary evening (OST-1314), which nobody leaves a duty for, so it presses later than the
/// other needs and is felt in full only by someone who is worn out.
fn tiredness(rest: f32) -> f32 {
    let late = presses(rest);
    late * late
}

/// How near home someone takes one of the strangers to be, 1 at its door and 0 at
/// `WATCH_FEAR_RANGE`, times how sure of it they are.
fn danger(home: TilePos, at: TilePos, sure: f32) -> f32 {
    (1.0 - at.dist(home) as f32 / WATCH_FEAR_RANGE).clamp(0.0, 1.0) * sure.clamp(0.0, 1.0)
}

/// The strangers camped near `home` who have not been told they may eat, one entry a member.
fn camped_near(w: &World, home: TilePos) -> impl Iterator<Item = AgentId> + '_ {
    w.bands
        .iter()
        .filter(move |b| {
            matches!(b.state, BandState::Camped(_)) && !b.welcomed && b.camp.dist(home) <= 40
        })
        .flat_map(|b| b.members.iter().copied())
}

/// The nearest danger to `home` this person knows of themselves: a stranger they saw, or were
/// told of, where they last had them. Nothing for someone who has neither seen nor heard.
fn known_danger(w: &World, a: &crate::agents::Agent, home: TilePos) -> f32 {
    camped_near(w, home)
        .filter_map(|m| a.knowledge.get(crate::mind::Known::Agent(m)))
        .map(|b| danger(home, b.pos, b.confidence))
        .fold(0.0, f32::max)
}

/// The worst that anyone near enough to say it could tell `a` of the strangers, when that is
/// more than `a` knows already: who tells it, which stranger, what they saw, and how great a
/// danger it would be to `a`. Being asked to watch is being told why.
fn word_of_strangers(
    w: &World,
    a: &crate::agents::Agent,
    home: TilePos,
) -> Option<(usize, AgentId, crate::mind::knowledge::Belief, f32)> {
    let mut worst = known_danger(w, a, home);
    let mut word = None;
    let near = w.agents.iter().enumerate().filter(|(_, o)| {
        o.alive
            && o.id != a.id
            && o.community == a.community
            && !o.activity.is_asleep()
            && crate::systems::perceive::hears_call(&w.grid, o.pos, a, WORD_REACH)
    });
    for (k, o) in near {
        for m in camped_near(w, home) {
            let key = crate::mind::Known::Agent(m);
            let Some(b) = o.knowledge.get(key) else {
                continue;
            };
            // What `a` has seen of that stranger since stands.
            if a.knowledge
                .get(key)
                .is_some_and(|own| own.seen_tick >= b.seen_tick)
            {
                continue;
            }
            let d = danger(home, b.pos, crate::experience::hearsay(w, o.id, a, key, b));
            if d > worst {
                worst = d;
                word = Some((k, m, *b, d));
            }
        }
    }
    word
}

/// Whoever is named asks why, and someone near who knows more of the strangers tells them.
fn tell_why(w: &mut World, home: TilePos, named: AgentId) {
    let Some(i) = idx(w, named) else { return };
    if let Some((teller, m, b, _)) = word_of_strangers(w, &w.agents[i], home) {
        crate::experience::tell(w, teller, i, crate::mind::Known::Agent(m), b);
    }
}

/// The post weighed by someone who knows of `danger` (0 to 1) to their home.
fn weigh_watch(w: &World, a: &crate::agents::Agent, danger: f32) -> f32 {
    // Someone who holds that strangers bring harm fears the same camp more than someone who
    // holds that they are welcome.
    let fear = WATCH_FEAR
        * danger
        * a.beliefs
            .weight(crate::mind::beliefs::Topic::Strangers, 1.0)
        // They came for the stores before: this person saw it, found the food gone or was told.
        + WATCH_RAIDED * a.known_thefts.worry(w.meta.tick);
    // What they themselves think of their neighbours. What the neighbours think of them is
    // nobody's to know.
    let (sum, n) = w
        .agents
        .iter()
        .filter(|o| o.alive && o.id != a.id && a.community.is_some() && o.community == a.community)
        .fold((0.0, 0u32), |(s, n), o| (s + a.opinion_of(o.id), n + 1));
    let care = WATCH_CARE * (sum / n.max(1) as f32).clamp(-1.0, 1.0);
    let need = &a.needs;
    let cost = WATCH_TIRED * tiredness(need.rest)
        + WATCH_THIRST * presses(need.thirst)
        + WATCH_HUNGER * presses(need.hunger)
        + WATCH_COLD * presses(need.warmth);
    WATCH_DUTY + fear + care - cost
}

/// Positive when the person weighs the post worth keeping, negative when they would rather
/// leave it. Reads only; no rolls.
pub fn watch_pull(w: &World, a: &crate::agents::Agent) -> f32 {
    let danger = a
        .community
        .and_then(|cid| w.communities.iter().find(|c| c.id == cid))
        .map_or(0.0, |c| known_danger(w, a, c.home));
    weigh_watch(w, a, danger)
}

pub(crate) fn able_to_watch(w: &World, a: &crate::agents::Agent) -> bool {
    watch_pull(w, a) > 0.0
}

/// A fit sleeper has a reason to wake when they are named, before choosing the watch post.
pub(crate) fn just_named_for_watch(w: &World, a: &crate::agents::Agent, tick: u64) -> bool {
    watch_call_due(tick)
        && w.communities.iter().any(|c| {
            !c.dissolved
                && a.community == Some(c.id)
                && c.watched.last() == Some(&(a.id, tick))
                && c.watch
                    .is_some_and(|(who, until)| who == a.id && tick < until)
        })
}

/// The post a watcher keeps, if this person is named and the watch is on (OST-539).
pub fn watch_post(w: &World, a: &crate::agents::Agent, now: u64) -> Option<TilePos> {
    let c = w.communities.iter().find(|c| Some(c.id) == a.community)?;
    let (who, until) = c.watch?;
    (who == a.id && now < until).then(|| stores_of(w, c.home))
}

/// How far a watcher's call carries in the open, in tiles: it wakes the sleepers who hear it (#2026).
const ALARM_REACH: i32 = 15;
/// How far a raider's step among the houses carries in the open, in tiles (#2026).
const STEP_REACH: i32 = 4;
/// How far someone telling another why they are asked to watch is heard, in tiles (W578).
const WORD_REACH: i32 = 8;

/// A watcher near a raider calls out: sleepers wake, the raider drops what they carry and runs.
fn alarm(w: &mut World, k: usize) {
    // Permission takes effect immediately, even while an earlier watch is still on duty.
    if w.bands[k].welcomed {
        return;
    }
    let tick = w.meta.tick;
    let band_id = w.bands[k].id;
    let camp = w.bands[k].camp;
    let raiders: Vec<(AgentId, crate::ids::ItemId)> = w.bands[k].raiders.clone();
    for (r, item) in raiders {
        let Some(ri) = idx(w, r) else { continue };
        let rp = w.agents[ri].pos;
        let watcher = w
            .communities
            .iter()
            .filter(|c| !c.dissolved)
            .filter_map(|c| c.watch.filter(|x| tick < x.1).map(|x| x.0))
            .find_map(|id| {
                w.agents
                    .iter()
                    .find(|o| {
                        o.id == id
                            && o.alive
                            && !o.activity.is_asleep()
                            && o.pos.z == rp.z
                            && o.pos.dist(rp) <= 8
                    })
                    .map(|o| (id, o.pos))
            });
        // The call is heard from where the watcher stands, not from the raider's tile: a raider
        // inside a store does not put the store's walls between the watcher and the sleepers.
        let Some((by, call)) = watcher else { continue };
        w.events.push(
            tick,
            Some(rp),
            Severity::Notable,
            EventKind::RaisedAlarm {
                by,
                at: rp,
                what: "a stranger".to_string(),
            },
        );
        let mut know = vec![by];
        let grid = &w.grid;
        for o in w.agents.iter_mut() {
            if o.alive
                && o.community.is_some()
                && o.activity.is_asleep()
                && crate::systems::perceive::hears_call(grid, call, o, ALARM_REACH)
            {
                know.push(o.id);
                o.activity = Activity::Idle;
                o.activity_ticks = 0;
                o.idle_ticks = 0;
            }
        }
        let held = w
            .items
            .iter()
            .filter(|it| it.place == ItemPlace::Carried(r));
        let held = held.map(|it| it.count).sum();
        crate::thefts::caught(w, &know, held);
        // The raid fails: what they held is put down where they stand, and they go back.
        for it in w.items.iter_mut() {
            if it.place == ItemPlace::Carried(r) {
                crate::legend::lay_down(it, rp, tick);
            }
        }
        w.bands[k].raiders.retain(|x| x.0 != r);
        let _ = (item, band_id);
        let members = w.bands[k].members.clone();
        crate::raid_nerve::shouted_off(w, &members, r, (rp, call), ALARM_REACH);
        go(w, ri, camp);
        pursue(w, by, r);
    }
}

/// What the valley must have done to a place's people before it sends a host (C76, D47).
pub const GRUDGE_HOST: u32 = 4;

/// OST-119 (#36): hosts beaten within a year after which a place sets its grudge aside, and
/// for how many days.
pub const BEATEN_SET_ASIDE: usize = 3;
pub const GRUDGE_SET_ASIDE_DAYS: u64 = 40;

/// The settlement a band or host comes for: the first that has not dissolved, whose home every
/// camp is placed about (#1617).
pub fn target(w: &World) -> Option<&crate::society::Community> {
    w.communities.iter().find(|c| !c.dissolved)
}

fn home(w: &World) -> Option<TilePos> {
    target(w).map(|c| c.home)
}

/// The places beyond the valley eat and grow. A hungry place may send people.
fn sites_daily(w: &mut World) {
    // scaffold: forces s.hungry_days >= 2 hard gate before raid check.
    // scaffold: forces since last_band > 8 * TICKS_PER_DAY (8-day band cooldown).
    // scaffold: forces w.since_party() >= 4 * TICKS_PER_DAY (4-day post-arrival grace).
    // scaffold: forces BEATEN_SET_ASIDE = 3 in 1 yr -> GRUDGE_SET_ASIDE_DAYS = 40 truce & zeroes grudge.
    // scaffold: forces day.is_multiple_of(20) -> grudge -= 1.
    // scaffold: forces GRUDGE_HOST = 4 hard step from 0% to 25% host dispatch.
    // scaffold: forces s.hungry_days >= 2 && ... && r.gen_bool(0.35) (dispatch hungry raid band).
    // scaffold: forces s.grudge >= GRUDGE_HOST && ... && r.gen_bool(0.25) (dispatch punitive host).
    let tick = w.meta.tick;
    let day = tick / TICKS_PER_DAY;
    let seed = w.meta.seed;
    let cal = w.calendar();
    let year = cal.year;
    let season = cal.season;
    let Some(home) = home(w) else { return };
    let settled = w.since_party() >= 4 * TICKS_PER_DAY;
    let mut demands: Vec<u32> = Vec::new();
    let mut set_out: Vec<(u32, bool)> = Vec::new();
    // What the deity is doing to each place's harvest (deity.rs).
    let harvest: Vec<f32> = w
        .overworld
        .sites
        .iter()
        .map(|s| {
            w.lean(
                crate::deity::Lever::Harvest,
                crate::deity::Scope::Site(s.id),
            )
        })
        .collect();
    // The places are taken out while the daily rolls are made, so that each roll can be a
    // shared check that reads the world.
    let mut sites = std::mem::take(&mut w.overworld.sites);
    for (k, s) in sites.iter_mut().enumerate() {
        if s.people == 0 {
            continue;
        }
        let mut asking = false;
        let mut r = stream(seed, &[purpose::THREATS, s.id as u64, day]);
        if s.food == 0.0 && s.hungry_days == 0 && s.last_band == 0 {
            // First look at them: a store that lasts a good while, more or less.
            s.food = s.people as f32 * r.gen_range(4.0..20.0);
        }
        // A good or bad year for this place, the same all year.
        let mut ry = stream(seed, &[purpose::THREATS, 0x1EA2, s.id as u64, year]);
        let luck: f32 = ry.gen_range(0.55..1.35);
        let grow = match season {
            crate::time::Season::Spring => 0.85,
            crate::time::Season::Summer => 1.25,
            crate::time::Season::Autumn => 1.6,
            crate::time::Season::Winter => 0.25,
        };
        s.food += s.people as f32 * (grow * luck * harvest[k] - 1.0);
        // A failing harvest is blight and rot: it takes from what is stored too.
        if harvest[k] < 1.0 && s.food > 0.0 {
            s.food -= s.food * (1.0 - harvest[k]) * 0.12;
        }
        s.food = s.food.max(-(s.people as f32) * 8.0);
        // C77 soaks: a grudge fades, a point every twenty days (sieges came 9 to 21 times in
        // 600 days when it never did).
        if day.is_multiple_of(20) {
            s.grudge = s.grudge.saturating_sub(1);
        }
        // OST-119 (#36): three hosts beaten in a year and they have had enough, for now: the
        // grudge is set aside for forty days, and does not rise or send a host meanwhile.
        s.beaten
            .retain(|&t| tick.saturating_sub(t) < crate::time::TICKS_PER_YEAR);
        if s.beaten.len() >= BEATEN_SET_ASIDE
            && tick >= s.grudge_set_aside_until
            && stream(seed, &[purpose::THREATS, 0x7B1B, s.id as u64, day]).gen_range(0.0..1.0)
                < crate::tribute::send_chance(s)
        {
            // Beaten three times, a place may instead send word asking a price to let it go
            // (#37): the valley's leader answers below, after the loop. A check with modifiers
            // (how badly beaten, how hungry, how long the grudge): see `tribute::send_chance`.
            s.beaten.clear();
            demands.push(s.id);
            asking = true;
        } else if s.beaten.len() >= BEATEN_SET_ASIDE && tick >= s.grudge_set_aside_until {
            s.grudge = 0;
            s.grudge_set_aside_until = tick + GRUDGE_SET_ASIDE_DAYS * TICKS_PER_DAY;
            s.beaten.clear();
            w.events.push(
                tick,
                None,
                Severity::Major,
                EventKind::GrudgeSetAside {
                    site: s.name.clone(),
                },
            );
        }
        let set_aside = tick < s.grudge_set_aside_until;
        // A place waiting for an answer to its demand sends no band meanwhile.
        let asking = asking || w.heralds.iter().any(|h| h.site == s.id);
        if s.food < 0.0 {
            s.hungry_days += 1;
        } else {
            s.hungry_days = 0;
        }
        if s.hungry_days == 1 {
            w.events.push(
                tick,
                None,
                Severity::Trace,
                EventKind::SiteHungry {
                    site: s.name.clone(),
                },
            );
        }
        let busy = w.bands.iter().any(|b| b.site == s.id);
        let rested = tick.saturating_sub(s.last_band) > 8 * TICKS_PER_DAY || s.last_band == 0;
        // (Not in the first days after the portal: nobody out there knows of the valley yet.)
        if s.grudge >= GRUDGE_HOST
            && !set_aside
            && !busy
            && !asking
            && rested
            && settled
            && crate::check::check(
                w,
                "threat.grudge_sends_host",
                None,
                &mut r,
                crate::check::Mode::Bool(0.25),
            )
            .passed
        {
            // C76: a grudge sends a host, fed or hungry.
            set_out.push((s.id, true));
        } else if s.hungry_days >= 2
            && !busy
            && !asking
            && rested
            && settled
            && crate::check::check(
                w,
                "threat.hunger_sends_band",
                None,
                &mut r,
                crate::check::Mode::Bool(0.35),
            )
            .passed
        {
            set_out.push((s.id, false));
        }
    }
    w.overworld.sites = sites;
    for id in demands {
        crate::tribute::send(w, id);
    }
    // #1282: Hask ("the strong are tested; the broken are let be") does not press a valley
    // that is already failing or collapsed (fate.rs stage >= 2) with more bands. A hungry or
    // aggrieved site still keeps its hunger or grudge and tries again once the valley recovers.
    let home_broken = w.meta.engine == crate::engine::Engine::Relentless
        && w.communities.iter().any(|c| !c.dissolved && c.fate >= 2);
    for (id, host) in set_out {
        if home_broken {
            continue;
        }
        // Only a band that actually sets out starts the wait before the next.
        if spawn_band(w, id, home, host) {
            if let Some(s) = w.overworld.sites.iter_mut().find(|s| s.id == id) {
                s.last_band = tick;
                if host {
                    s.grudge = 0;
                }
            }
        }
    }
    crate::siege::daily(w);
}

/// Person-days of food a settlement gives each member of a band it sends out (#1599).
// scaffold: three person-days for every member, whatever the road or the settlement; the
// settlement should size the ration by what it expects the band to need and can spare (#1599).
pub const RATION_DAYS: f32 = 3.0;
/// Meals in a person-day (a meal feeds six hours of the day's twenty-four).
const MEALS_PER_DAY: f32 = 4.0;

/// A settlement with food to spare sends its band out with rations in hand, as real meals,
/// taken from its stock at `RATION_DAYS` person-days a member. One that cannot spare so much
/// sends less, down to nothing, and never goes into debt for it: the food in hand is not what
/// the band takes from the valley (`taken` is unchanged).
fn provision(w: &mut World, site: u32, members: &[AgentId]) -> Vec<crate::ids::ItemId> {
    let Some(st) = w.overworld.sites.iter_mut().find(|s| s.id == site) else {
        return Vec::new();
    };
    let n = members.len() as f32;
    if n == 0.0 || st.food <= 0.0 {
        return Vec::new();
    }
    let days = RATION_DAYS.min(st.food / n);
    let meals = (days * MEALS_PER_DAY).floor() as u32;
    if meals == 0 {
        return Vec::new();
    }
    st.food -= meals as f32 / MEALS_PER_DAY * n;
    members
        .iter()
        .map(|m| {
            w.create_item(
                crate::items::ItemKind::Meal,
                meals,
                crate::items::ItemPlace::Carried(*m),
                0.5,
                "rations for the road",
            )
        })
        .collect()
}

fn spawn_band(w: &mut World, site: u32, home: TilePos, host: bool) -> bool {
    use crate::expedition::Edge;
    let tick = w.meta.tick;
    let Some(s) = w.overworld.sites.iter().find(|s| s.id == site).cloned() else {
        return false;
    };
    w.ensure_nav();
    // In from their own side of the valley if there is a way in there, else the nearest side
    // that has one.
    let edge = [s.edge, Edge::North, Edge::East, Edge::South, Edge::West]
        .into_iter()
        .find_map(|e| crate::systems::expedition::edge_tile(w, e, home));
    let Some(edge) = edge else {
        return false;
    };
    let mut r = stream(w.meta.seed, &[purpose::THREATS, 0xBA2D, site as u64, tick]);
    // C76: a host sent over a grudge is bigger than a hungry band.
    let size = if host {
        (s.people / 5).clamp(4, 10)
    } else {
        (s.people / 10).clamp(2, 5)
    };
    // The camp: on the way in, about CAMP_DIST from home, somewhere they can stand and can walk
    // to from where they come in (#1873): open ground shut off from the entry is no camp, and
    // the band would try for it for ever.
    let mut camp = edge;
    for k in 0..20 {
        let t = (CAMP_DIST + k) as f32 / edge.dist(home).max(1) as f32;
        let x = home.x + ((edge.x - home.x) as f32 * t.min(1.0)) as i32 + r.gen_range(-3..=3);
        let y = home.y + ((edge.y - home.y) as f32 * t.min(1.0)) as i32 + r.gen_range(-3..=3);
        let p = w
            .grid
            .surface(x.clamp(2, w.grid.width - 3), y.clamp(2, w.grid.height - 3));
        if camp_ok(w, p) && connected(w, edge, p) {
            camp = p;
            break;
        }
    }
    let id = w.next_band_id;
    w.next_band_id += 1;
    let mut members = Vec::new();
    for k in 0..size as i32 {
        let p = w.grid.surface(
            (edge.x + k % 3 - 1).clamp(2, w.grid.width - 3),
            (edge.y + k / 3).clamp(2, w.grid.height - 3),
        );
        let a = w.spawn_agent(crate::agents::Species::Person, p);
        // Of their settlement's people and species (P3).
        if let Some((sp, people)) = crate::species::of_site(w, site) {
            crate::species::give(w, a, sp, Some(people));
        }
        if let Some(c) = crate::species::culture_of_site(w, site) {
            crate::species::raise_in(w, a, c);
        }
        if let Some(ag) = w.agents.iter_mut().find(|x| x.id == a) {
            ag.band = Some(id);
            ag.needs.hunger = r.gen_range(0.55..0.8);
            // Desperation makes some of them ready to fight for it, and some not.
            let violent = r.gen_range(-0.6..0.8);
            ag.beliefs.hold(
                Topic::Violence,
                violent,
                0.6,
                crate::mind::beliefs::Source::Event(crate::ids::EventId(0)),
                tick,
            );
        }
        members.push(a);
    }
    let rations = provision(w, site, &members);
    // What their people remember of the valley: a hamlet whose last people came to them.
    let kin = w
        .history
        .sites
        .iter()
        .find(|h| {
            h.ended
                .as_ref()
                .is_some_and(|(_, why)| why == &format!("the last of them went to {}", s.name))
        })
        .map(|h| h.id);
    if let Some(k) = kin {
        for m in &members {
            if let Some(ag) = w.agents.iter_mut().find(|x| x.id == *m) {
                ag.tales.push(crate::lore::Tale {
                    site: k,
                    claim: crate::lore::Claim::MovedTo(s.name.clone()),
                    teller: None,
                    how: format!("their family's memory in {}", s.name),
                    heard: tick,
                });
            }
        }
    }
    let eid = w.events.push(
        tick,
        Some(edge),
        Severity::Trace,
        EventKind::BandSetOut {
            band: id,
            site: s.name.clone(),
            size,
        },
    );
    // Fix the placeholder source now the event exists.
    for m in &members {
        if let Some(ag) = w.agents.iter_mut().find(|x| x.id == *m) {
            if let Some(b) = ag
                .beliefs
                .list
                .iter_mut()
                .find(|b| b.topic == Topic::Violence)
            {
                b.sources = vec![crate::mind::beliefs::Source::Event(eid)];
            }
        }
    }
    // A rival of this place comes with them (nemesis.rs).
    crate::nemesis::joins_band(w, site, &members);
    w.bands.push(Band {
        id,
        site,
        site_name: s.name.clone(),
        members,
        size,
        camp,
        state: BandState::Approaching,
        formed: tick,
        want: size * if host { 8 } else { 6 },
        taken: 0,
        lost: 0,
        sighted: false,
        welcomed: false,
        pursuits: Vec::new(),
        raiders: Vec::new(),
        rations,
        envoys: Vec::new(),
        eaten: 0,
        night: 0,
        night_taken: 0,
        remembered: false,
        seen: Vec::new(),
        heard: word_of(w, home, site, tick),
        host,
        captives: Vec::new(),
    });
    true
}

/// One of the band, not already busy with a raid, goes to look about the houses, a place at
/// a time (a point within eight tiles of home), unless one is on the way already.
fn scout(w: &mut World, k: usize, home: TilePos) {
    let tick = w.meta.tick;
    let looking = w.bands[k].members.iter().any(|m| {
        idx(w, *m).is_some_and(
            |i| matches!(w.agents[i].activity, Activity::Going { to, .. } if to.dist(home) <= 10),
        )
    });
    if looking {
        return;
    }
    let busy: Vec<AgentId> = w.bands[k].raiders.iter().map(|x| x.0).collect();
    let mut r = stream(
        w.meta.seed,
        &[purpose::THREATS, 0x5C07, w.bands[k].id as u64, tick],
    );
    let p = w.grid.surface(
        (home.x + r.gen_range(-8..=8)).clamp(2, w.grid.width - 3),
        (home.y + r.gen_range(-8..=8)).clamp(2, w.grid.height - 3),
    );
    if let Some(i) = w.bands[k]
        .members
        .iter()
        .filter(|m| !busy.contains(m))
        .find_map(|m| idx(w, *m).filter(|i| !w.agents[*i].body.needs_care()))
    {
        go(w, i, p);
    }
}

/// Open ground for a camp: somewhere to stand, not under a roof, no wall within three tiles
/// and nothing the settlement built within four.
fn camp_ok(w: &World, p: TilePos) -> bool {
    if !w.grid.walkable(p) || crate::systems::hazards::indoors(w, p) {
        return false;
    }
    for dy in -3..=3 {
        for dx in -3..=3 {
            let q = p.offset(dx, dy, 0);
            if q.x < 0 || q.y < 0 || q.x >= w.grid.width || q.y >= w.grid.height {
                continue;
            }
            let t = w.grid.get(q);
            use crate::world::Material as M;
            if t.shape == crate::world::Shape::Wall
                && matches!(t.material, M::WOOD | M::STONE_BLOCK | M::THATCH)
            {
                return false;
            }
        }
    }
    !w.structures
        .iter()
        .any(|st| st.pos.z == p.z && st.pos.dist(p) <= 4)
}

/// Whether the world's own map has a walk from `a` to `b`. Before the map of what connects to what
/// is built nothing is ruled out.
fn connected(w: &World, a: TilePos, b: TilePos) -> bool {
    w.nav.as_ref().is_none_or(|n| n.reach(a, b))
}

/// The settlement built up around a camp: move it to open ground near by.
fn shift_camp(w: &mut World, k: usize) {
    let c = w.bands[k].camp;
    if camp_ok(w, c) {
        return;
    }
    let mut r = stream(
        w.meta.seed,
        &[purpose::THREATS, 0xCA4F, k as u64, w.meta.tick],
    );
    for _ in 0..30 {
        let x = (c.x + r.gen_range(-10..=10)).clamp(2, w.grid.width - 3);
        let y = (c.y + r.gen_range(-10..=10)).clamp(2, w.grid.height - 3);
        let p = w.grid.surface(x, y);
        if camp_ok(w, p) && connected(w, c, p) {
            w.bands[k].camp = p;
            return;
        }
    }
}

/// The toll of band `id`, started if it has none yet.
fn toll_of(w: &mut World, id: u32) -> &mut Toll {
    let at = match w.band_tolls.iter().position(|t| t.band == id) {
        Some(at) => at,
        None => {
            w.band_tolls.push(Toll {
                band: id,
                ..Toll::default()
            });
            w.band_tolls.len() - 1
        }
    };
    &mut w.band_tolls[at]
}

/// Each death of the last tick among a band's members is entered in its toll (#1613): a fight if
/// the death came of a wound struck by one of the valley's people, else by the cause on record.
fn observe_deaths(w: &mut World) {
    let died: Vec<(AgentId, String)> = w
        .last_events
        .iter()
        .filter_map(|e| match &e.kind {
            EventKind::Died { agent, cause } => Some((*agent, cause.clone())),
            _ => None,
        })
        .collect();
    for (who, cause) in died {
        let Some(k) = w
            .bands
            .iter()
            .position(|b| !matches!(b.state, BandState::Leaving) && b.members.contains(&who))
        else {
            continue;
        };
        let fought = felled_by_the_valley(w, who, &cause, &w.bands[k]);
        let id = w.bands[k].id;
        let toll = toll_of(w, id);
        if fought {
            toll.fought += 1;
        } else {
            match toll.of.iter_mut().find(|x| x.0 == cause) {
                Some(x) => x.1 += 1,
                None => toll.of.push((cause, 1)),
            }
        }
    }
}

/// Whether `who` died of a wound one of the valley's people struck (#1613): bleeding out, the
/// wound that bleeds most; a fever of a wound gone bad, the foulest. Any other cause, thirst or
/// cold or a fever from elsewhere, is not a fight whatever else was once struck.
fn felled_by_the_valley(w: &World, who: AgentId, cause: &str, band: &Band) -> bool {
    let Some(a) = w.agents.iter().find(|a| a.id == who) else {
        return false;
    };
    let wd = match cause {
        "bled out" => a
            .body
            .wounds
            .iter()
            .filter(|wd| wd.bleeding > 0.0)
            .max_by(|x, y| x.bleeding.total_cmp(&y.bleeding)),
        "fever"
            if a.body.illness.as_ref().map(|i| i.kind)
                == Some(crate::body::IllnessKind::WoundRot) =>
        {
            a.body
                .wounds
                .iter()
                .filter(|wd| wd.infected)
                .max_by(|x, y| x.severity.total_cmp(&y.severity))
        }
        _ => None,
    };
    wd.and_then(|wd| wd.by).is_some_and(|by| {
        !band.members.contains(&by)
            && w.agents
                .iter()
                .any(|o| o.id == by && o.species == crate::agents::Species::Person)
    })
}

/// The toll of band `b`: those lost in a fight, and the dead by cause that were not (#1613).
fn toll_for(w: &World, b: &Band) -> (u32, Vec<(String, u32)>) {
    w.band_tolls
        .iter()
        .find(|t| t.band == b.id)
        .map_or((0, Vec::new()), |t| (t.fought, t.of.clone()))
}

/// How many of the band's losses are not put down to a cause other than a fight (#1613): the
/// fights, and any with no cause on record. A loss is counted here unless its cause is known
/// and is not a fight, so a band whose losses carry no record is judged as it was before.
fn unexplained(w: &World, b: &Band) -> u32 {
    let (_, of) = toll_for(w, b);
    b.lost.saturating_sub(of.iter().map(|x| x.1).sum())
}

/// Whether the valley's own hand broke the band (#1613): the losses not put down to something
/// else would by themselves have been half of it. A band that dwindled of thirst, cold or a
/// fever went home as well, and nobody beat it.
fn driven_off(w: &World, b: &Band) -> bool {
    unexplained(w, b) * 2 >= b.size.max(1)
}

pub(crate) fn idx(w: &World, id: AgentId) -> Option<usize> {
    w.agents.iter().position(|a| a.id == id && a.alive)
}

/// Whether `a` is drinking or eating, or walking to do it: what they chose to do for a need.
fn on_need_errand(a: &crate::agents::Agent) -> bool {
    match &a.activity {
        Activity::Drinking { .. } | Activity::Eating { .. } => true,
        Activity::Going { then, .. } => {
            matches!(**then, Activity::Drinking { .. } | Activity::Eating { .. })
        }
        _ => false,
    }
}

/// Set them walking to `to`; false when there is no way there (#197 case 12: callers that
/// must get somewhere need to know).
pub(crate) fn go(w: &mut World, i: usize, to: TilePos) -> bool {
    if w.agents[i].pos == to {
        return true;
    }
    if w.grid.walkable(to) && w.path_agent_to(i, to) {
        w.agents[i].activity = Activity::Going {
            to,
            then: Box::new(Activity::Staying {
                why: crate::mind::Stay::Waiting,
                ticks_left: 60,
            }),
        };
        w.agents[i].activity_ticks = 0;
        return true;
    }
    false
}

fn bands_step(w: &mut World) {
    let tick = w.meta.tick;
    let hour = (tick % TICKS_PER_DAY) / TICKS_PER_HOUR;
    // Fog covers them as the dark does (#279).
    let night = !(5..22).contains(&hour) || w.weather.sky == crate::systems::weather::Sky::Fog;
    let Some(home) = home(w) else { return };
    w.ensure_nav();
    let n = w.bands.len();
    // From the last: a band that leaves is removed without shifting the ones still to step
    // (#177: removing it shifted the next into its place, and a `return` skipped the rest).
    for k in (0..n).rev() {
        if k >= w.bands.len() {
            break;
        }
        let band = w.bands[k].clone();
        let mut alive: Vec<AgentId> = band
            .members
            .iter()
            .copied()
            .filter(|m| idx(w, *m).is_some())
            .collect();
        let lost_now = band.size - alive.len() as u32;
        // (While leaving, those who have walked off the map are not lost.)
        if band.state != BandState::Leaving && lost_now > w.bands[k].lost {
            w.bands[k].lost = lost_now;
        }
        if alive.is_empty() {
            w.bands[k].state = BandState::Leaving;
        }
        // Pursuits: a settler who reaches a raider has it out with them.
        resolve_pursuits(w, k);
        // Do not send a newly held captive back out with a routed band.
        if band.members.len() != w.bands[k].members.len() {
            alive.retain(|id| w.bands[k].members.contains(id));
        }
        let band = w.bands[k].clone();
        match band.state {
            BandState::Approaching => {
                let mut there = 0;
                for m in &alive {
                    let Some(i) = idx(w, *m) else { continue };
                    if w.agents[i].pos.dist(band.camp) <= 4 {
                        there += 1;
                    } else if !matches!(w.agents[i].activity, Activity::Going { to, .. } if to.dist(band.camp) <= 3)
                    {
                        let c = band.camp;
                        go(w, i, c);
                    }
                }
                if there * 2 >= alive.len().max(1) {
                    w.bands[k].state = BandState::Camped(tick);
                    if w.bands[k].host {
                        let (site, size, camp) = (
                            w.bands[k].site_name.clone(),
                            w.bands[k].size,
                            w.bands[k].camp,
                        );
                        w.events.push(
                            tick,
                            Some(camp),
                            Severity::Major,
                            EventKind::Besieged { site, size },
                        );
                    }
                }
            }
            BandState::Camped(since) => {
                let (mem, site_id) = (w.bands[k].members.clone(), w.bands[k].site);
                crate::nemesis::seek(w, &mem, site_id);
                shift_camp(w, k);
                sightings(w, k);
                envoys(w, k);
                share_out(w, k);
                raids(w, k, night, home);
                if w.bands[k].host {
                    crate::siege::besiege(w, k, since);
                    crate::siege::batter(w, k, since);
                    crate::siege::endure(w, k);
                }
                let band = &w.bands[k];
                let fed = band.taken >= band.want;
                let broken = band.lost * 2 >= band.size;
                let tired =
                    tick.saturating_sub(since) > if band.host { 10 } else { 6 } * TICKS_PER_DAY;
                // C76: a host lifts its siege when the wall holds and the stores stay out of
                // reach: three days camped with less than half of what it came for.
                let lifted = band.host && crate::siege::lifts(w, k, since);
                // A host with nothing left to share whose members are starving withdraws before
                // the deaths, not after them (#1599).
                let starved = !fed
                    && if band.host {
                        out_of_food(w, k)
                    } else {
                        had_enough(w, k)
                    };
                if fed || broken || tired || lifted || starved {
                    if w.bands[k].host {
                        // How it ended, on record (#402): sated before driven off before the
                        // wall before tired.
                        use crate::siege::Ending;
                        let how = if fed {
                            Ending::Sated
                        } else if broken && driven_off(w, &w.bands[k]) {
                            beaten(w, k);
                            Ending::DrivenOff
                        } else if broken {
                            Ending::Dwindled
                        } else if lifted {
                            Ending::WallHeld
                        } else if starved {
                            Ending::Starved
                        } else {
                            Ending::Tired
                        };
                        crate::siege::ended(w, k, since, how);
                    }
                    w.bands[k].state = BandState::Leaving;
                    // Whatever is in their hands goes with them; only what a raider was
                    // carrying off counts as taken from the stores (the rest they foraged).
                    let mine: Vec<AgentId> = w.bands[k].members.clone();
                    let raiders: Vec<AgentId> = w.bands[k].raiders.iter().map(|x| x.0).collect();
                    let rations = w.bands[k].rations.clone();
                    let in_hand: Vec<(crate::ids::ItemId, u32, bool)> = w
                        .items
                        .iter()
                        .filter(|it| it.kind.is_food() || it.story.is_some())
                        .filter_map(|it| match it.place {
                            ItemPlace::Carried(c) if mine.contains(&c) => Some((
                                it.id,
                                it.count,
                                // The band's own provisions in a raider's hands are not taken
                                // from the stores.
                                raiders.contains(&c)
                                    && it.kind.is_food()
                                    && !rations.contains(&it.id),
                            )),
                            _ => None,
                        })
                        .collect();
                    for (item, n, raided) in in_hand {
                        if raided {
                            w.bands[k].taken += n;
                        }
                        w.consume_item(item, n, if raided { "raided" } else { "carried off" });
                    }
                }
            }
            BandState::Leaving => {
                let site = w
                    .overworld
                    .sites
                    .iter()
                    .find(|s| s.id == band.site)
                    .cloned();
                let edge = site
                    .as_ref()
                    .and_then(|s| crate::systems::expedition::edge_tile(w, s.edge, band.camp));
                let mut gone = Vec::new();
                for m in &alive {
                    let Some(i) = idx(w, *m) else { continue };
                    // One on the way to drink or eat, or at it, goes on with it: the walk home is
                    // for those with nothing they need to do first, and a parched leaver sent on
                    // to the edge every step never reached water (W1455 seed 2).
                    if on_need_errand(&w.agents[i]) {
                        continue;
                    }
                    match edge {
                        Some(e) if w.agents[i].pos.dist(e) > 2 => {
                            // One with no way to the edge (walled in, the way dug out) goes as
                            // one with no edge does, off the map from where they stand; else
                            // they stood forever, the band was never removed, and `busy` kept its
                            // site from sending another (#197 case 12, FIXLOG 2026-11-12).
                            if !matches!(w.agents[i].activity, Activity::Going { to, .. } if to == e)
                            {
                                if !go(w, i, e) {
                                    gone.push(*m);
                                } else if let Some(s) = site.as_ref() {
                                    // Whoever sees them set off sees which way they go.
                                    let captures: Vec<_> = s
                                        .captives
                                        .iter()
                                        .copied()
                                        .filter(|(id, _)| band.captives.contains(id))
                                        .collect();
                                    let at = w.agents[i].pos;
                                    crate::accounts::observe_capture_heading(
                                        w, *m, at, s.edge, &captures,
                                    );
                                }
                            }
                        }
                        _ => gone.push(*m),
                    }
                }
                // Off the map and home: out of the world, with whatever is in their hands.
                for m in gone {
                    if let Some(i) = idx(w, m) {
                        let pos = w.agents[i].pos;
                        if let (Some(e), Some(s)) = (edge, site.as_ref()) {
                            if pos.dist(e) <= 2 {
                                let captures: Vec<_> = s
                                    .captives
                                    .iter()
                                    .copied()
                                    .filter(|(id, _)| band.captives.contains(id))
                                    .collect();
                                crate::accounts::observe_capture_departure(
                                    w, m, pos, s.edge, &captures,
                                );
                            }
                        }
                        crate::systems::society::leave_valley(w, i);
                    }
                }
                let still: usize = band
                    .members
                    .iter()
                    .filter(|m| idx(w, **m).is_some())
                    .count();
                if still == 0 {
                    let b = w.bands.remove(k);
                    let unexplained = unexplained(w, &b);
                    w.band_tolls.retain(|t| t.band != b.id);
                    if let Some(s) = w.overworld.sites.iter_mut().find(|s| s.id == b.site) {
                        s.food += b.taken.saturating_sub(b.eaten) as f32;
                    }
                    // Who walked off the map: a stranger's record flips to not-alive with no
                    // death on it (`leave_valley`); a death has its own `Died` (#2023).
                    let members: Vec<AgentId> = b
                        .members
                        .iter()
                        .copied()
                        .filter(|m| {
                            w.agents
                                .iter()
                                .any(|a| a.id == *m && !a.alive && a.death.is_none())
                        })
                        .collect();
                    w.events.push(
                        tick,
                        Some(b.camp),
                        Severity::Notable,
                        EventKind::BandLeft {
                            band: b.id,
                            site: b.site_name.clone(),
                            took: b.taken,
                            lost: b.lost,
                            // A welcome stands when every member lost is put down to something other
                            // than a fight: those who died of a fever did not make the stay a
                            // harm (#1613).
                            peaceful: b.welcomed && unexplained == 0,
                            members,
                        },
                    );
                    continue;
                }
            }
        }
    }
}

/// Whether a camped band has no ration left to share and half or more of its living members
/// are starving (#1599).
// scaffold: "half or more starving" is a fixed share (#1599); each member's own hunger and
// standing should decide whether the band stays.
fn out_of_food(w: &World, k: usize) -> bool {
    let b = &w.bands[k];
    if b.taken > b.eaten {
        return false;
    }
    let alive: Vec<&crate::agents::Agent> = b
        .members
        .iter()
        .filter_map(|m| w.agents.iter().find(|a| a.id == *m && a.alive))
        .collect();
    !alive.is_empty() && alive.iter().filter(|a| a.needs.starving()).count() * 2 >= alive.len()
}

/// Whether a camped band that is no host has had enough of going without (#1599). Each member
/// weighs how near they are to dying of hunger or thirst, which they feel, against what keeps
/// them: what they came for, how ready they are to take it by force, and the food they know of,
/// which is worth less to them the more they dread going for it. The band goes when the first
/// outweighs the second over all of them.
pub fn had_enough(w: &World, k: usize) -> bool {
    let b = &w.bands[k];
    let here: Vec<&crate::agents::Agent> = b
        .members
        .iter()
        .filter_map(|m| idx(w, *m).map(|i| &w.agents[i]))
        .collect();
    let near_death = |a: &crate::agents::Agent| {
        let starved = a.starving_ticks as f32 / crate::systems::life::starves_in(a);
        let parched = a.needs.parched_ticks as f32
            / (TICKS_PER_DAY as f32 * crate::mind::needs::PARCHED_DAYS);
        starved.max(parched).min(1.0)
    };
    if here.iter().all(|a| near_death(a) <= 0.0) {
        return false;
    }
    let known: Vec<(TilePos, f32)> = b
        .seen
        .iter()
        .filter_map(|(id, p)| {
            w.items
                .iter()
                .find(|it| it.id == *id && it.place == ItemPlace::Ground(*p))
                .map(|it| (*p, it.count as f32))
        })
        .collect();
    let in_camp = b.taken.saturating_sub(b.eaten) as f32;
    let still = 1.0 - (b.taken as f32 / b.want.max(1) as f32).min(1.0);
    let (go, stay) = here.iter().fold((0.0, 0.0), |(go, stay), a| {
        let worth = known.iter().fold(in_camp, |n, (p, count)| {
            n + count * (1.0 - crate::raid_nerve::dread(a, *p, w.meta.tick).min(1.0))
        });
        // Four portions each is plenty to hope for.
        let hope = (worth / here.len() as f32 / 4.0).min(1.0);
        let bold = (a.beliefs.lean(Topic::Violence) + 1.0) / 2.0;
        // scaffold: the shares of what they came for, boldness and hope are feel constants, for the maintainer to set.
        (
            go + near_death(a),
            stay + 0.2 * still + 0.2 * bold + 0.4 * hope,
        )
    });
    go > stay
}

/// A member at the camp who is going hungry eats from what the band has taken.
fn share_out(w: &mut World, k: usize) {
    let camp = w.bands[k].camp;
    let members = w.bands[k].members.clone();
    let unit = 2.0 / crate::mind::needs::HUNGER_HOURS;
    for m in members {
        let Some(i) = idx(w, m) else { continue };
        if w.agents[i].pos.dist(camp) > 5 {
            continue;
        }
        while w.agents[i].needs.hunger < 0.35 && w.bands[k].taken > w.bands[k].eaten {
            w.bands[k].eaten += 1;
            w.agents[i].needs.hunger = (w.agents[i].needs.hunger + unit).min(1.0);
            w.agents[i].last_meal = Some(w.meta.tick);
        }
    }
}

/// Anyone of the settlement who is awake and within twelve tiles of a camped band sees them.
fn sightings(w: &mut World, k: usize) {
    if w.bands[k].sighted {
        return;
    }
    let tick = w.meta.tick;
    let members = w.bands[k].members.clone();
    for m in &members {
        let Some(i) = idx(w, *m) else { continue };
        let p = w.agents[i].pos;
        let seer = w
            .agents
            .iter()
            .find(|o| {
                o.alive
                    && o.community.is_some()
                    && o.band.is_none()
                    && o.pos.z == p.z
                    && o.pos.dist(p) <= 12
                    && !o.activity.is_asleep()
            })
            .map(|o| (o.id, o.community));
        if let Some((s, seen_by)) = seer {
            w.bands[k].sighted = true;
            // The community of the one who saw them is alerted, beside the nearest to the band
            // (#1719).
            crate::systems::arms::threatened_in(w, seen_by, p);
            let (id, size) = (w.bands[k].id, w.bands[k].size);
            w.events.push(
                tick,
                Some(p),
                Severity::Major,
                EventKind::StrangersSighted {
                    agent: s,
                    band: id,
                    size,
                    at: p,
                },
            );
            return;
        }
    }
}

/// At night (or openly by day once welcomed), up to two of them go for food in the stores and
/// carry it back to the camp.
fn raids(w: &mut World, k: usize, night: bool, home: TilePos) {
    let tick = w.meta.tick;
    // By day and by night they keep their eyes open.
    look_about(w, k, home);
    let band = w.bands[k].clone();
    let open = band.welcomed;
    // Raiders who have reached their food take it; those back at camp with food hand it over.
    let mut still_out = Vec::new();
    for (r, item) in band.raiders.iter().copied() {
        let Some(i) = idx(w, r) else { continue };
        // What they carry is loot unless it is the band's own rations (#1599): only food picked
        // up on the raid is taken, so nothing is counted as stolen or recorded as a raid for
        // meals they brought.
        let carrying = w.items.iter().position(|it| {
            it.place == ItemPlace::Carried(r)
                && (it.kind.is_food() || it.story.is_some())
                && !band.rations.contains(&it.id)
        });
        if let Some(ci) = carrying {
            if w.agents[i].pos.dist(band.camp) <= 3 {
                let it = w.items[ci].clone();
                // Into the band's stores and out of the valley's: through the ledger.
                w.consume_item(it.id, it.count, "raided");
                if !it.kind.is_food() {
                    // A treasure carried off is a loss the valley names (#173).
                    let what = it
                        .story
                        .as_ref()
                        .and_then(|s| s.name.clone())
                        .unwrap_or_else(|| crate::legend::noun(it.kind, it.material));
                    w.events.push(
                        tick,
                        Some(band.camp),
                        Severity::Major,
                        EventKind::Raided {
                            band: band.id,
                            what,
                            count: it.count,
                            open: band.welcomed,
                        },
                    );
                    continue;
                }
                w.bands[k].taken += it.count;
                // The raided settlement is the one whose home the band is at (#1719), beside
                // the community nearest the camp.
                let raided = w
                    .communities
                    .iter()
                    .find(|c| !c.dissolved && c.home == home)
                    .map(|c| c.id);
                crate::systems::arms::threatened_in(w, raided, band.camp);
                let first = w.bands[k].night_taken == 0;
                w.bands[k].night_taken += it.count;
                // Recorded where it was taken (#210): the hardship falls on the community
                // whose store it was, not the one nearest the strangers' camp.
                let taken_at = w.agents[i].pos;
                w.events.push(
                    tick,
                    Some(taken_at),
                    if first {
                        Severity::Notable
                    } else {
                        Severity::Minor
                    },
                    EventKind::Raided {
                        band: band.id,
                        what: it.kind.label().to_string(),
                        count: it.count,
                        open: band.welcomed,
                    },
                );
                continue;
            }
            still_out.push((r, item));
            if !matches!(w.agents[i].activity, Activity::Going { to, .. } if to == band.camp) {
                go(w, i, band.camp);
            }
            continue;
        }
        // Not carrying yet: at the food, take up to four. A treasure they came for is looked
        // for where the telling put it; if it is not there, they do not know where it is.
        if let Some(&(_, told)) = band.heard.iter().find(|h| h.0 == item) {
            // Where the telling put it (OST-385): a figure in someone's hands is there only
            // while they still stand on that tile. Nobody follows its maker about.
            let there = w.items.iter().any(|it| {
                it.id == item && (it.place == ItemPlace::Ground(told) || held_at(w, it, told))
            });
            if !there {
                if w.agents[i].pos.dist(told) <= 1 {
                    w.bands[k].heard.retain(|h| h.0 != item);
                    continue;
                }
                if !matches!(w.agents[i].activity, Activity::Going { to, .. } if to == told) {
                    go(w, i, told);
                }
                still_out.push((r, item));
                continue;
            }
        }
        let target = w.items.iter().position(|it| it.id == item);
        if let Some(ti) = target {
            {
                let held_by = match w.items[ti].place {
                    ItemPlace::Held(h) => Some(h),
                    _ => None,
                };
                // A held figure is taken only where the telling put it, and only if its keeper
                // still stands there (the check above) and within the raider's reach (below);
                // it is never followed.
                let told_at = band.heard.iter().find(|h| h.0 == item).map(|h| h.1);
                let Some(p) = (match w.items[ti].place {
                    ItemPlace::Ground(p) => Some(p),
                    ItemPlace::Held(_) => told_at.filter(|t| held_at(w, &w.items[ti], *t)),
                    _ => None,
                }) else {
                    continue;
                };
                // A figure in someone's hands is taken from them, so the raider must stand next
                // to them and not merely next to where the telling put it (#1662). Having come to
                // the telling, a keeper a step or two off is walked to only if the raider can see
                // them; one behind stone is not found, and their place is not given away.
                let (rp, keeper) = (
                    w.agents[i].pos,
                    held_by.and_then(|_| holder_pos(w, &w.items[ti])),
                );
                let mut walk_to = p;
                let in_hand = match keeper {
                    Some(kp) => kp.dist(rp) <= 1,
                    None => rp.dist(p) <= 1,
                };
                if let (false, Some(kp)) = (in_hand, keeper) {
                    let closing =
                        matches!(w.agents[i].activity, Activity::Going { to, .. } if to == kp);
                    if closing {
                        walk_to = kp;
                    } else if rp.dist(p) <= 1 {
                        if !crate::mind::perception::can_see(&w.grid, rp, kp) {
                            w.bands[k].heard.retain(|h| h.0 != item);
                            continue;
                        }
                        walk_to = kp;
                    }
                }
                if in_hand {
                    let take = w.items[ti].count.min(4);
                    let (food, own) = (
                        w.items[ti].kind.is_food(),
                        band.rations.contains(&w.items[ti].id),
                    );
                    let left = w.items[ti].count - take;
                    if take == w.items[ti].count {
                        // Taken from the hands that held it, who feel the loss.
                        if let (Some(h), Some(s)) = (held_by, w.items[ti].story.clone()) {
                            if let Some(hi) = idx(w, h) {
                                crate::legend::lost_treasure(w, hi, &s);
                            }
                        }
                        w.items[ti].place = ItemPlace::Carried(r);
                        w.bands[k].heard.retain(|h| h.0 != item);
                    } else {
                        // What they split off is what the stack was (#173: it became plain
                        // food of middling quality).
                        w.items[ti].count -= take;
                        let mut part = w.items[ti].clone();
                        part.id = w.alloc_item_id();
                        part.count = take;
                        part.place = ItemPlace::Carried(r);
                        part.story = None;
                        w.items.push(part);
                    }
                    if food && !open && !own {
                        crate::thefts::took(w, p, take, left);
                    }
                    let c = band.camp;
                    go(w, i, c);
                    still_out.push((r, item));
                } else {
                    if !matches!(w.agents[i].activity, Activity::Going { to, .. } if to == walk_to)
                    {
                        go(w, i, walk_to);
                    }
                    still_out.push((r, item));
                }
            }
        }
    }
    w.bands[k].raiders = still_out;
    alarm(w, k);
    crate::raid_nerve::tell_the_camp(w, &band.members);
    // A raider moving among the houses at night may wake someone.
    let mut rw = stream(
        w.meta.seed,
        &[purpose::THREATS, 0x3A4E, band.id as u64, tick],
    );
    let out: Vec<TilePos> = w.bands[k]
        .raiders
        .iter()
        .filter_map(|(r, _)| idx(w, *r).map(|i| w.agents[i].pos))
        .collect();
    for p in out {
        let woken = w.agents.iter().position(|o| {
            o.alive
                && o.community.is_some()
                && o.activity.is_asleep()
                && o.pos.z == p.z
                && o.pos.dist(p) <= STEP_REACH
                && crate::systems::perceive::hears_call(&w.grid, p, o, STEP_REACH)
        });
        if let Some(j) = woken {
            if crate::check::check(
                w,
                "threat.raider_wakes_sleeper",
                Some(w.agents[j].id),
                &mut rw,
                crate::check::Mode::Bool(0.25),
            )
            .passed
            {
                w.agents[j].activity = Activity::Idle;
                w.agents[j].activity_ticks = 0;
                w.agents[j].idle_ticks = 0;
            }
        }
    }
    // Send more out when it is the time for it, until they have what they can carry off.
    let key = (tick + 2 * TICKS_PER_HOUR) / TICKS_PER_DAY;
    if w.bands[k].night != key {
        w.bands[k].night = key;
        w.bands[k].night_taken = 0;
    }
    let in_hand = 4 * w.bands[k].raiders.len() as u32;
    // By day, a band whose seen places have all gone empty sends one of its own to look about
    // the houses (C71: the hauls move the food into the pile beside home within a day, and a
    // band that looked only by night, in the dark, camped ten days without a raid).
    let known_valid = w.bands[k].seen.iter().any(|(id, p)| {
        w.items
            .iter()
            .any(|it| it.id == *id && it.place == ItemPlace::Ground(*p))
    });
    if !night && !open && !known_valid {
        scout(w, k, home);
    }
    // Somebody shouted off is out until they are back: nobody takes their place before then.
    let coming_back: Vec<AgentId> = band
        .members
        .iter()
        .copied()
        .filter(|&m| {
            let Some(a) = idx(w, m).map(|i| &w.agents[i]) else {
                return false;
            };
            a.pos.dist(band.camp) > 3
                && !w.bands[k].raiders.iter().any(|x| x.0 == a.id)
                && matches!(a.activity, Activity::Going { to, .. } if to == band.camp)
        })
        .collect();
    if !(night || open)
        || w.bands[k].raiders.len() + coming_back.len() >= 2
        || w.bands[k].night_taken + in_hand >= 3 * w.bands[k].size
    {
        return;
    }
    let busy: Vec<AgentId> = w.bands[k].raiders.iter().map(|x| x.0).collect();
    let going_for: Vec<crate::ids::ItemId> = w.bands[k].raiders.iter().map(|x| x.1).collect();
    // What they know of (#173): food they have seen still where they saw it, not leased, not
    // behind a shelter's barred door (C58); and first, a treasure they heard of.
    let free = |w: &World, id: crate::ids::ItemId| {
        w.reservations
            .holder(crate::work::ResKey::Item(id))
            .is_none()
    };
    // A treasure they heard of (#232): never by guests who were told they may eat, and not
    // behind a shelter's barred door, the same rule as the food.
    let mut targets: Vec<(crate::ids::ItemId, TilePos)> = w.bands[k]
        .heard
        .iter()
        .copied()
        .filter(|(id, p)| {
            !open
                && !going_for.contains(id)
                && free(w, *id)
                && !crate::systems::settlement::in_shelter(w, *p)
                && (!night || !crate::systems::settlement::in_walls(w, *p))
        })
        .collect();
    let food: Vec<(crate::ids::ItemId, TilePos)> = w.bands[k]
        .seen
        .iter()
        .copied()
        .filter(|(id, p)| {
            !going_for.contains(id)
                && free(w, *id)
                && !crate::systems::settlement::in_shelter(w, *p)
                // Behind a wall that stands whole, with its gate barred at night (C73).
                && (!night || !crate::systems::settlement::in_walls(w, *p))
                && w.items
                    .iter()
                    .any(|it| it.id == *id && it.place == ItemPlace::Ground(*p))
        })
        .collect();
    targets.truncate(1);
    if targets.is_empty() && food.is_empty() {
        // Nothing known: one of them goes to look about the houses, a place at a time.
        scout(w, k, home);
        return;
    }
    let members = w.bands[k].members.clone();
    for m in members {
        if w.bands[k].raiders.len() + coming_back.len() >= 2 {
            break;
        }
        // Nor does anybody shouted off turn round on the way.
        if busy.contains(&m) || coming_back.contains(&m) {
            continue;
        }
        let Some(i) = idx(w, m) else { continue };
        if w.agents[i].body.needs_care() {
            continue;
        }
        let me = w.agents[i].pos;
        let taken: Vec<crate::ids::ItemId> = w.bands[k].raiders.iter().map(|x| x.1).collect();
        let pick = targets
            .iter()
            .find(|(id, p)| !taken.contains(id) && (open || crate::raid_nerve::goes(w, k, i, *p)))
            .or_else(|| {
                food.iter()
                    .filter(|(id, p)| {
                        !taken.contains(id) && (open || crate::raid_nerve::goes(w, k, i, *p))
                    })
                    .min_by_key(|(_, p)| p.dist(me))
            });
        let Some(&(item, p)) = pick else {
            continue;
        };
        go(w, i, p);
        w.bands[k].raiders.push((m, item));
    }
}

/// A settler who has caught up with a raider: they have it out. Whether it comes to blows
/// depends on what each of them holds about force; a raider who will not fight runs, and a
/// raider who is hurt turns back for home.
fn resolve_pursuits(w: &mut World, k: usize) {
    let tick = w.meta.tick;
    let pursuits = std::mem::take(&mut w.bands[k].pursuits);
    let mut keep = Vec::new();
    for (s, r, since) in pursuits {
        // A previous pursuer may already have driven this person off or
        // taken them in. They can still be alive and on the map.
        if !w.bands[k].members.contains(&r) {
            continue;
        }
        let (Some(si), Some(ri)) = (idx(w, s), idx(w, r)) else {
            continue;
        };
        if tick.saturating_sub(since) > 2 * TICKS_PER_HOUR {
            continue; // lost them
        }
        let (sp, rp) = (w.agents[si].pos, w.agents[ri].pos);
        let key = confront_key(w.bands[k].id);
        w.agents[si]
            .work_cooldowns
            .insert(key, tick + CONFRONT_REST);
        if sp.dist(rp) > 1 {
            // Chase what the settler knows (#1866): the raider where they see them now, else
            // the place they last had for them. A raider out of sight is not at a tile the
            // settler can read off, and a search that has reached the last known place with
            // nobody in view is over.
            let seen = crate::mind::perception::can_see(&w.grid, sp, rp);
            let last = w.agents[si]
                .knowledge
                .get(crate::mind::knowledge::Known::Agent(r))
                .map(|b| b.pos);
            match (seen, last) {
                (true, _) => {
                    go(w, si, rp);
                    keep.push((s, r, since));
                }
                (false, Some(at)) if sp.dist(at) > 1 => {
                    // Already walking there: keep the walk they chose.
                    let walking = matches!(
                        &w.agents[si].activity,
                        Activity::Going { to, .. } if *to == at
                    );
                    if !walking {
                        go(w, si, at);
                    }
                    keep.push((s, r, since));
                }
                _ => {}
            }
            continue;
        }
        let mut rng = stream(
            w.meta.seed,
            &[purpose::THREATS, 0xF167, s.0 as u64, r.0 as u64, tick],
        );
        let raider_fights = w.agents[ri].beliefs.lean(Topic::Violence) > -0.2
            && crate::check::check(
                w,
                "threat.caught_raider_fights",
                Some(r),
                &mut rng,
                crate::check::Mode::Bool(0.7),
            )
            .passed;
        // Food in a raider's hands is dropped where they stand.
        for it in w.items.iter_mut() {
            if it.place == ItemPlace::Carried(r) {
                crate::legend::lay_down(it, rp, tick);
            }
        }
        w.bands[k].raiders.retain(|x| x.0 != r);
        if raider_fights {
            // The settler's own community fought them, wherever it was (#1719).
            let fighter = w.agents[si].community;
            crate::systems::arms::threatened_in(w, fighter, sp);
            w.agents[si].fought_at = tick;
            w.agents[ri].fought_at = tick;
            // `y` strikes at `x` (systems/combat.rs: a spear lands more often and cuts deeper,
            // armour turns some blows and blunts the rest).
            for (x, y) in [(si, ri), (ri, si)] {
                let other = w.agents[y].id;
                w.agents[x].relate(other, -0.5, 0.2, tick);
                crate::systems::combat::blow(w, y, x, &mut rng, "in a fight with a stranger");
            }
            // C75: neighbours with the nerve for it come to the fight and strike too.
            let helpers: Vec<usize> = (0..w.agents.len())
                .filter(|&k| {
                    k != si
                        && w.agents[k].community.is_some()
                        && w.agents[k].community == w.agents[si].community
                        && w.agents[k].pos.z == rp.z
                        && w.agents[k].pos.dist(rp) <= 8
                        && crate::systems::combat::can_stand(w, k)
                        && crate::systems::combat::nerve(w, k) >= 0.5
                })
                .collect();
            for k in helpers {
                if !w.agents[ri].alive || w.agents[ri].body.needs_care() {
                    break;
                }
                w.agents[k].fought_at = tick;
                w.agents[k].relate(r, -0.5, 0.2, tick);
                crate::systems::combat::blow(w, k, ri, &mut rng, "in a fight with a stranger");
            }
            w.events.push(
                tick,
                Some(rp),
                Severity::Major,
                EventKind::Fought { a: s, b: r },
            );
            // A stranger who fought and lives may come back for them (nemesis.rs).
            let site_id = w.bands[k].site;
            crate::nemesis::fought(w, si, ri, site_id);
        }
        // Either way the raider goes back to camp; a hurt one heads home.
        let hurt = w.agents[ri].body.needs_care();
        if hurt {
            // C76: their people will remember it.
            let site_id = w.bands[k].site;
            if let Some(st) = w.overworld.sites.iter_mut().find(|x| x.id == site_id) {
                st.aggrieve(tick);
            }
            // Lost in a fight with the valley's people, kept or sent home (#1613).
            let band_id = w.bands[k].id;
            toll_of(w, band_id).fought += 1;
            if crate::siege::keep(w, k, si, ri, &mut rng) {
                continue;
            }
        }
        if hurt {
            w.bands[k].lost += 1;
            w.bands[k].members.retain(|m| *m != r);
            w.agents[ri].band = None;
            // Leaving on their own now: society::leavers takes them off the map at the edge,
            // and nobody judges a leaver as a newcomer on the way.
            w.agents[ri].leaving = true;
            // Gone back the way they came.
            let site_edge = w
                .overworld
                .sites
                .iter()
                .find(|x| x.id == w.bands[k].site)
                .map(|x| x.edge);
            if let Some(e) = site_edge.and_then(|e| crate::systems::expedition::edge_tile(w, e, rp))
            {
                go(w, ri, e);
            }
        } else {
            let c = w.bands[k].camp;
            go(w, ri, c);
        }
    }
    keep.retain(|(_, r, _)| w.bands[k].members.contains(r));
    w.bands[k].pursuits.extend(keep);
    rout(w, k);
}

/// C75: a band that has lost half its number to hurts loses its nerve and goes home, all of
/// it, whatever it came for.
fn rout(w: &mut World, k: usize) {
    let b = &w.bands[k];
    if matches!(b.state, BandState::Leaving) || b.lost == 0 || b.lost * 2 < b.size.max(1) {
        return;
    }
    let (site, lost, tick) = (b.site_name.clone(), b.lost, w.meta.tick);
    let at = b.camp;
    let credit = driven_off(w, b);
    let (fought, causes) = toll_for(w, b);
    // A camped host that breaks has ended its siege, and that goes on record as any other end
    // does (#159): the people under it are relieved, and remember the camp, by the siege's end.
    // This step is the last that sees it camped: `bands_step` settles a rout before it looks at
    // how a camped host fares.
    if let (true, BandState::Camped(since)) = (b.host, b.state) {
        use crate::siege::Ending;
        let how = if credit {
            Ending::DrivenOff
        } else {
            Ending::Dwindled
        };
        crate::siege::ended(w, k, since, how);
    }
    w.bands[k].state = BandState::Leaving;
    w.bands[k].pursuits.clear();
    w.bands[k].raiders.clear();
    let (site_id, host) = (w.bands[k].site, w.bands[k].host);
    // The valley is credited with a rout, and its people with a grudge against it, only when its
    // own hand broke the band (#1613): a band that dwindled of something else goes home as well,
    // and no one beat it.
    if credit {
        if let Some(st) = w.overworld.sites.iter_mut().find(|x| x.id == site_id) {
            st.aggrieve(tick);
        }
        if host {
            beaten(w, k);
        }
    }
    w.events.push(
        tick,
        Some(at),
        Severity::Major,
        EventKind::Routed {
            site,
            lost,
            fought,
            causes,
        },
    );
}

/// OST-119: the valley routed or drove off this host; its people remember when.
fn beaten(w: &mut World, k: usize) {
    let (site_id, tick) = (w.bands[k].site, w.meta.tick);
    if let Some(st) = w.overworld.sites.iter_mut().find(|x| x.id == site_id) {
        st.beaten.push(tick);
    }
}

/// A settler sets out after one of a band (decide.rs Confront).
pub fn pursue(w: &mut World, settler: AgentId, raider: AgentId) {
    let tick = w.meta.tick;
    let Some(b) = w
        .agents
        .iter()
        .find(|a| a.id == raider)
        .and_then(|a| a.band)
    else {
        return;
    };
    if let Some(band) = w.bands.iter_mut().find(|x| x.id == b) {
        if !band.pursuits.iter().any(|p| p.0 == settler) {
            band.pursuits.push((settler, raider, tick));
        }
    }
}

/// A settler sets out for the camp to tell them they may eat (decide.rs Welcome).
pub fn send_envoy(w: &mut World, settler: AgentId, band: u32) {
    if let Some(b) = w.bands.iter_mut().find(|x| x.id == band) {
        if !b.envoys.contains(&settler) {
            b.envoys.push(settler);
        }
    }
}

/// How near the camp a band member must be to hear an envoy's welcome (#1663).
const ENVOY_HEARD: i32 = 12;

/// An envoy who reaches the camp says it.
fn envoys(w: &mut World, k: usize) {
    let camp = w.bands[k].camp;
    let id = w.bands[k].id;
    let list = w.bands[k].envoys.clone();
    let mut keep = Vec::new();
    for e in list {
        let Some(i) = idx(w, e) else { continue };
        // Someone has to be there to be welcomed (#1663): the envoy awake at the camp, and members
        // on the camp's level within a call of it. An empty camp, or an envoy asleep, says nothing.
        let present: Vec<AgentId> = w.bands[k]
            .members
            .iter()
            .copied()
            .filter(|m| {
                idx(w, *m).is_some_and(|j| {
                    w.agents[j].alive
                        && w.agents[j].pos.z == camp.z
                        && w.agents[j].pos.dist(camp) <= ENVOY_HEARD
                })
            })
            .collect();
        if w.agents[i].pos.dist(camp) <= 4
            && w.agents[i].pos.z == camp.z
            && !w.agents[i].activity.is_asleep()
            && !present.is_empty()
        {
            welcome(w, e, id);
            // Those who are welcomed think better of the one who came.
            let members = present;
            let tick = w.meta.tick;
            for m in members {
                if let Some(j) = idx(w, m) {
                    w.agents[j].relate(e, 0.4, 0.3, tick);
                    w.agents[i].relate(m, 0.2, 0.2, tick);
                    // Talk at the fire: what each side knows of the old valley may pass.
                    crate::lore::on_talk(w, i, j);
                }
            }
        } else if matches!(w.agents[i].activity, crate::mind::Activity::Going { to, .. } if to.dist(camp) <= 4)
            // Pulled off the walk by a drink, a meal or a word, they still mean to go: the
            // errand stands until they no longer think the strangers should be welcomed, or
            // the band is welcomed or gone (W1399). Resuming it is not choosing it afresh.
            || (w.agents[i].alive
                && !w.bands[k].welcomed
                && w.agents[i].beliefs.lean(crate::mind::beliefs::Topic::Strangers) < -0.1)
        {
            keep.push(e);
        }
    }
    w.bands[k].envoys = keep;
}

/// A settler tells the band they may eat.
pub fn welcome(w: &mut World, settler: AgentId, band: u32) {
    let tick = w.meta.tick;
    if let Some(b) = w.bands.iter_mut().find(|x| x.id == band) {
        if b.welcomed {
            return;
        }
        b.welcomed = true;
        let at = b.camp;
        w.events.push(
            tick,
            Some(at),
            Severity::Major,
            EventKind::Welcomed {
                agent: settler,
                band,
            },
        );
    }
}

/// Is this agent one of a band that is still here?
pub fn band_of(w: &World, id: AgentId) -> Option<&Band> {
    let b = w.agents.iter().find(|a| a.id == id)?.band?;
    w.bands.iter().find(|x| x.id == b)
}

/// Which way `to` lies from `from`, as people say it ("north-east").
pub fn compass(from: TilePos, to: TilePos) -> &'static str {
    let (dx, dy) = ((to.x - from.x) as f32, (from.y - to.y) as f32);
    if dx.abs() < 1.0 && dy.abs() < 1.0 {
        return "here";
    }
    let a = dy.d_atan2(dx).to_degrees().rem_euclid(360.0);
    const NAMES: [&str; 8] = [
        "east",
        "north-east",
        "north",
        "north-west",
        "west",
        "south-west",
        "south",
        "south-east",
    ];
    NAMES[(((a + 22.5) / 45.0) as usize) % 8]
}

/// One line for the screen while a band is a known problem (sighted), else None.
pub fn status_line(w: &World, b: &Band) -> Option<String> {
    if !b.sighted {
        return None;
    }
    let here = b.members.iter().filter(|m| idx(w, **m).is_some()).count();
    let dir = home(w).map(|h| compass(h, b.camp)).unwrap_or("near");
    Some(match b.state {
        BandState::Leaving => format!("The strangers from {} are leaving.", b.site_name),
        _ => {
            let mut s = format!(
                "Strangers from {} are camped to the {dir}, {here} of them",
                b.site_name
            );
            if b.welcomed {
                s.push_str(", told they may eat");
            } else if b.taken > 0 {
                s.push_str(&format!(", and have taken {} from the stores", b.taken));
            }
            s.push('.');
            s
        }
    })
}
