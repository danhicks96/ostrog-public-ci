//! Things with a life (issue #49): who made a tool, of what and when, what it did, who held
//! it, how worn it is, and how it ended.
//!
//! A tool or garment that is made, or taken up for the first time, gets a story. A held tool
//! wears with use and breaks, and the feed tells its history as it goes. Use by one pair of
//! hands makes it cherished: losing it is a grief. Work worth remembering (the walls of houses,
//! the trees for them, the way down to the cellar, other tools made with it) becomes its deeds.
//! A piece made exceptionally well is named when it is made; a cherished tool with deeds enough
//! earns a name; a named tool with many deeds is spoken of. When its keeper dies, a cherished
//! or named tool passes to their kin as an heirloom; anything else stays where they fell.

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, ItemId, TilePos};
use crate::items::{ItemKind, ItemPlace};
use crate::rng::{purpose, stream};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Story {
    pub maker: Option<AgentId>,
    /// "Halgar", or how it came to be here ("brought through the portal").
    pub maker_name: String,
    pub made: u64,
    pub uses: u32,
    /// 1 new .. 0 broken.
    pub wear: f32,
    pub name: Option<String>,
    /// Who holds it now, and everyone who has: (who, name, since).
    pub owners: Vec<(AgentId, String, u64)>,
    /// Uses by the present keeper.
    pub keeper_uses: u32,
    pub cherished: bool,
    pub heirloom: bool,
    pub spoken_of: bool,
    /// Who it was cherished by before the present heir took it up, and their name, when an
    /// heirloom kept its sentiment because the heir was the keeper's kin (#1121).
    #[serde(default)]
    pub keepsake_of: Option<(AgentId, String)>,
    /// Counts behind the deeds.
    pub walls: u32,
    pub trees: u32,
    pub stone: u32,
    pub roofs: u32,
    pub made_things: u32,
    /// What it is remembered for, oldest first: (tick, words).
    pub deeds: Vec<(u64, String)>,
    /// How it came to lie where it was found (deep.rs: "left at Ashton when ..."), or "".
    #[serde(default)]
    pub origin: String,
    /// What someone could learn by studying it (C13), if anything.
    #[serde(default)]
    pub teaches: Option<crate::mind::techniques::Technique>,
    /// The tick a living keeper's treasure was last laid on the ground (`set_down`), so the
    /// haul ban on it (`kept_treasure`) can lapse. 0 for anything never laid down by a keeper,
    /// and for saves that predate it: the ban then counts from the keeper's taking it up.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub set_down: u64,
    /// A weapon's blows struck at strangers, armour's blows taken (C33).
    #[serde(default)]
    pub fights: u32,
    /// Game a weapon brought down (C33).
    #[serde(default)]
    pub hunts: u32,
    /// Repairs belong to the object across owners. They do not earn legendary deeds.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub repairs: Vec<(u64, AgentId, String)>,
}

fn is_zero(n: &u64) -> bool {
    *n == 0
}

/// Kinds that get a story.
pub fn storied(k: ItemKind) -> bool {
    matches!(
        k,
        ItemKind::Tool
            | ItemKind::Saw
            | ItemKind::Hammer
            | ItemKind::SledgeHammer
            | ItemKind::Chisel
            | ItemKind::Needle
            | ItemKind::Bucket
            | ItemKind::Clothes
            | ItemKind::Record
            | ItemKind::Weapon
            | ItemKind::Armour
            | ItemKind::Jewel
            | ItemKind::Figurine
    )
}

/// Uses by one keeper before a tool is cherished. Measured (C12): the busiest keeper reaches
/// 47 to 59 uses by day five and plateaus at 67 to 89 by day twenty, so seventy is a tool
/// cherished somewhere in the second or third week, on most seeds.
pub const CHERISH_USES: u32 = 70;
/// Deeds before a cherished tool earns a name, and before a named one is spoken of.
pub const NAME_DEEDS: usize = 3;
// Three families of deeds, not five (#233: with five, nothing was spoken of in 1,500 soak
// days; tools break before they do five kinds of work).
pub const LEGEND_DEEDS: usize = 3;
/// Days a tool must have been in this territory before people speak of it.
pub const LEGEND_DAYS: u64 = 10;
/// Quality at which a piece is named when it is made.
pub const FINE: f32 = 0.85;

pub fn when(w: &World, tick: u64) -> String {
    let c = crate::time::Calendar::from_tick(tick.saturating_sub(w.meta.epoch));
    // People count years from the arrival, starting at one (as the HUD does).
    format!("{:?} of year {}", c.season, c.year + 1).to_lowercase()
}

/// The words for what it is: "copper tool", "hammer", "clothes".
pub fn noun(k: ItemKind, m: crate::world::Material) -> String {
    use crate::world::Material as M;
    match k {
        // Worlds saved before C32 made tools of the ore's material; newer ones of the metal or
        // the stone itself.
        ItemKind::Tool => match m {
            M::IRON_ORE | M::IRON => "iron tool".into(),
            M::COPPER_ORE | M::COPPER => "copper tool".into(),
            M::BRONZE => "bronze tool".into(),
            M::GRANITE
            | M::LIMESTONE
            | M::SANDSTONE
            | M::SLATE
            | M::BASALT
            | M::GABBRO
            | M::GNEISS
            | M::MARBLE => "stone tool".into(),
            _ => "tool".into(),
        },
        ItemKind::SledgeHammer => "sledgehammer".into(),
        ItemKind::Weapon => format!("{} spear", metal(m)),
        ItemKind::Jewel => format!("{} ring", metal(m)),
        ItemKind::Figurine => {
            let name = crate::world::MaterialTable::default().get(m).name.clone();
            if m == crate::world::Material::AIR {
                "carved figure".into()
            } else {
                format!("{name} figure")
            }
        }
        ItemKind::Armour => match m {
            M::BRONZE => "bronze scale coat".into(),
            _ => format!("coat of {} mail", metal(m)),
        },
        // Kinds whose label is plural stay so (#233: "took up Saewen's clothe").
        ItemKind::Clothes => "clothes".to_string(),
        other => other.label().trim_end_matches('s').to_string(),
    }
}

/// A metal's plain name for a thing's words ("iron"); "metal" for one with none recorded.
fn metal(m: crate::world::Material) -> &'static str {
    use crate::world::Material as M;
    match m {
        M::IRON | M::IRON_ORE => "iron",
        M::COPPER | M::COPPER_ORE => "copper",
        M::BRONZE => "bronze",
        M::TIN => "tin",
        M::SILVER => "silver",
        M::GOLD => "gold",
        _ => "metal",
    }
}

/// A name of the kind people give a tool they are proud of, not one the territory has given
/// already (#227: two oak figures by one maker were both "Ironmourner"; the pool is fifty a
/// kind, so by the sixth a repeat was likelier than not).
pub fn tool_name(seed: u64, id: ItemId, k: ItemKind, taken: &[String]) -> String {
    let mut r = stream(seed, &[purpose::LEGEND, id.0 as u64]);
    let a = [
        "Stone", "Oak", "Iron", "Long", "True", "Old", "Bright", "Grey", "Red", "Black",
    ];
    let b: &[&str] = match k {
        ItemKind::Hammer | ItemKind::SledgeHammer => &["biter", "song", "fist", "heart", "knock"],
        ItemKind::Saw | ItemKind::Chisel => &["tooth", "edge", "bite", "line", "grain"],
        ItemKind::Needle => &["thread", "eye", "stitch", "point"],
        ItemKind::Clothes => &["cloak", "weave", "warden", "mantle"],
        ItemKind::Weapon => &["thorn", "sting", "reach", "fang", "warden"],
        ItemKind::Armour => &["shell", "ward", "hide", "wall", "keeper"],
        ItemKind::Jewel => &["star", "promise", "ember", "tear", "vow"],
        ItemKind::Figurine => &["watcher", "sleeper", "keeper", "mourner", "dreamer"],
        _ => &["biter", "edge", "hand", "heart", "tooth", "wright"],
    };
    let mut name = String::new();
    for _ in 0..(a.len() * b.len()) {
        name = format!(
            "{}{}",
            a[r.gen_range(0..a.len())],
            b[r.gen_range(0..b.len())]
        );
        if !taken.iter().any(|t| t == &name) {
            return name;
        }
    }
    // Every pair given: the younger of the two.
    format!("{name} the younger")
}

/// The names the territory's things already carry.
pub fn names_given(w: &World) -> Vec<String> {
    w.items
        .iter()
        .filter_map(|it| it.story.as_ref().and_then(|s| s.name.clone()))
        .collect()
}

/// Give an item a story if it should have one and does not.
pub fn ensure(w: &mut World, id: ItemId, maker: Option<usize>, how: &str) {
    let tick = w.meta.tick;
    let (maker_id, maker_name) = match maker {
        Some(i) => (Some(w.agents[i].id), w.agents[i].name.clone()),
        None => (None, how.to_string()),
    };
    if let Some(it) = w.items.iter_mut().find(|it| it.id == id) {
        if it.story.is_none() && storied(it.kind) {
            it.story = Some(Box::new(Story {
                maker: maker_id,
                maker_name,
                made: tick,
                wear: 1.0,
                ..Default::default()
            }));
        }
    }
}

/// A storied piece was just made by agent `i`: a fine one is named, and the feed says so.
pub fn made(w: &mut World, id: ItemId, i: usize) {
    ensure(w, id, Some(i), "");
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let taken = names_given(w);
    let Some(it) = w.items.iter_mut().find(|it| it.id == id) else {
        return;
    };
    if it.quality < FINE {
        return;
    }
    let name = tool_name(seed, id, it.kind, &taken);
    let what = noun(it.kind, it.material);
    if let Some(s) = it.story.as_mut() {
        s.name = Some(name.clone());
    }
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::ItemNamed {
            agent: who,
            name,
            what,
            because: "made".into(),
        },
    );
}

/// Agent `i` takes up item `id` (a tool from the store, or an heirloom).
///
/// FIXLOG 2026-11-15 #1121: an heirloom passed to kin or a partner stays cherished; it is dear
/// for whose it was, not for how long the heir has used it. A stranger picking up an ordinary
/// tool still starts it fresh.
pub fn take_up(w: &mut World, i: usize, id: ItemId) {
    ensure(w, id, None, "of unknown make");
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let name = w.agents[i].name.clone();
    let agent = &w.agents[i];
    let mut kin: Vec<AgentId> = agent.children.clone();
    kin.extend(agent.partner);
    kin.extend(agent.mother);
    kin.extend(agent.father);
    let mut cherish_news: Option<EventKind> = None;
    if let Some(it) = w.items.iter_mut().find(|it| it.id == id) {
        it.place = ItemPlace::Held(who);
        let fine = it.quality >= FINE;
        let noun_of = noun(it.kind, it.material);
        if let Some(s) = it.story.as_mut() {
            // OST-384: one's own fine work is dear from the day it is taken up.
            if s.owners.last().map(|o| o.0) != Some(who) {
                let keepsake = s
                    .heirloom
                    .then(|| s.owners.last().cloned())
                    .flatten()
                    .filter(|o| kin.contains(&o.0));
                s.owners.push((who, name, tick));
                s.keeper_uses = 0;
                if let Some((pid, pname, _)) = keepsake {
                    // Stays cherished: the heir's own hands didn't earn this, but their kinship
                    // to the last keeper did.
                    s.keepsake_of = Some((pid, pname));
                } else {
                    s.cherished = false;
                    s.keepsake_of = None;
                }
            }
            // OST-384: one's own fine work is dear from the day it is taken up.
            if fine && !s.cherished && s.maker == Some(who) {
                s.cherished = true;
                cherish_news = Some(EventKind::Cherished {
                    agent: who,
                    what: noun_of,
                    name: s.name.clone(),
                });
            }
        }
    }
    if let Some(k) = cherish_news {
        let at = w.agents[i].pos;
        w.events.push(tick, Some(at), Severity::Notable, k);
    }
    w.agents[i].tool = Some(id);
}

/// OST-387: whose treasure a thing is: its last keeper, when it is dear to them (cherished by
/// their own use, or a keepsake of someone before them). None for anything else.
pub fn treasure_of(it: &crate::items::Item) -> Option<AgentId> {
    let s = it.story.as_ref()?;
    if !(s.cherished || s.keepsake_of.is_some()) {
        return None;
    }
    s.owners.last().map(|o| o.0)
}

/// How many days a living keeper's treasure lying on the ground is held back from haulers
/// before it goes to the store like any stock (D169): long enough to be fetched in a day or two
/// of ordinary pressing needs, short enough that a thing nobody goes back for is not shelved
/// forever.
pub const TREASURE_HOLD_DAYS: u64 = 3;

/// What a keeper goes back for, and so what the haul ban covers: a tool, a jewel or a figure.
/// Clothes left to someone are put on from where they lie (OST-383, life.rs), so they are
/// neither fetched nor held back.
pub fn treasure_kind(k: ItemKind) -> bool {
    matches!(k, ItemKind::Tool | ItemKind::Jewel | ItemKind::Figurine)
}

/// OST-387: whether `a` could take their treasure `it` back from where it lies, but for
/// distance: it lies on the ground, is theirs, is of a kind they fetch, and, for a tool, their
/// hand is empty.
pub fn fetchable(a: &crate::agents::Agent, it: &crate::items::Item) -> bool {
    matches!(it.place, ItemPlace::Ground(_))
        && treasure_of(it) == Some(a.id)
        && match it.kind {
            ItemKind::Tool => a.tool.is_none(),
            ItemKind::Jewel | ItemKind::Figurine => true,
            _ => false,
        }
}

/// Lay `it` on the ground at `at` (OST-387): a thing with a story notes the tick, so the haul
/// ban on a keeper's treasure (`kept_treasure`) runs from now however it came to be set down:
/// by its keeper leaving on a journey or a caravan, by a break, by an heir taking up another tool.
pub fn lay_down(it: &mut crate::items::Item, at: TilePos, tick: u64) {
    it.place = ItemPlace::Ground(at);
    if let Some(s) = it.story.as_mut() {
        s.set_down = tick;
    }
}

/// When a keeper's treasure was last laid on the ground, or when they took it up if that was
/// later: the start of its haul ban. A stamp from an earlier keeper (`set_down` older than the
/// present keeper's taking it up) is not the new keeper's clock, so a thing that comes to a new
/// keeper by any road starts its ban afresh.
fn held_back_since(it: &crate::items::Item) -> u64 {
    let Some(s) = it.story.as_ref() else {
        return 0;
    };
    s.set_down.max(s.owners.last().map_or(0, |o| o.2))
}

/// OST-387: a treasure lying on the ground that its living keeper can go back for is theirs to
/// fetch: haulers (and anyone else taking a tool from the ground) leave it where it lies.
/// That holds only for what `fetchable` says they can take back, within `FETCH_RANGE` of where
/// they stand and known to them, and only for `TREASURE_HOLD_DAYS` after it was laid down:
/// a tool when their hand is full, a treasure of clothes, one lying far off or one nobody goes
/// back for goes to the store like anything else, as does the treasure of the dead, an exile
/// or one who has left. A keeper off on a trip and coming back keeps it held back for the same
/// days.
pub fn kept_treasure(w: &World, it: &crate::items::Item) -> bool {
    let Some(k) = treasure_of(it) else {
        return false;
    };
    if !matches!(it.place, ItemPlace::Ground(_)) {
        return false;
    }
    if !treasure_kind(it.kind)
        || w.meta.tick.saturating_sub(held_back_since(it))
            >= TREASURE_HOLD_DAYS * crate::time::TICKS_PER_DAY
    {
        return false;
    }
    if w.overworld
        .away
        .iter()
        .any(|a| a.id == k && a.alive && a.community.is_some())
    {
        return true;
    }
    w.agents.iter().any(|a| {
        if !(a.id == k && a.alive && !a.leaving && a.community.is_some() && fetchable(a, it)) {
            return false;
        }
        // Where they last saw it, as `decide::fetch_treasure` has it: in range and walkable.
        let Some(seen) = a.knowledge.get(crate::mind::knowledge::Known::Item(it.id)) else {
            return false;
        };
        a.pos.dist(seen.pos) <= crate::systems::decide::FETCH_RANGE
            && w.nav.as_ref().is_some_and(|n| n.reach(a.pos, seen.pos))
    })
}

/// OST-387: agent `i` takes back their treasure `id` lying beside them (`fetchable`). True when
/// it is in their hand.
pub fn fetch(w: &mut World, i: usize, id: ItemId) -> bool {
    let here = w.agents[i].pos;
    let Some(it) = w.items.iter().find(|it| it.id == id) else {
        return false;
    };
    let beside = matches!(it.place, ItemPlace::Ground(p) if p.dist(here) <= 1);
    if !beside || !fetchable(&w.agents[i], it) {
        return false;
    }
    let (kind, quality) = (it.kind, it.quality);
    let wear = it.story.as_ref().map_or(1.0, |s| s.wear);
    let who = w.agents[i].id;
    if kind == ItemKind::Tool {
        take_up(w, i, id);
        w.agents[i].tool_quality = quality.max(0.05);
        w.agents[i].tool_wear = wear;
    } else if let Some(it) = w.items.iter_mut().find(|it| it.id == id) {
        it.place = ItemPlace::Held(who);
    }
    true
}

/// OST-386: losing something dear weighs by whose it was. A keepsake of someone passed on
/// weighs most (and wakes grief for them if they are dead), then a gift, then one's own
/// fine work, then any other cherished thing.
pub fn lost_treasure(w: &mut World, i: usize, s: &Story) {
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let factor = if s.keepsake_of.is_some() {
        1.6
    } else if s.deeds.iter().any(|d| d.1.starts_with("was given")) {
        1.3
    } else if s.maker == Some(who) {
        1.2
    } else {
        1.0
    };
    w.agents[i].thoughts.add_shaped(
        crate::mind::ThoughtKind::LostTreasure,
        -0.35 * factor,
        4.0 * factor,
        tick,
    );
    if let Some((dead, _)) = &s.keepsake_of {
        if !w.agents.iter().any(|a| a.id == *dead && a.alive) {
            w.agents[i].feelings.feel(
                crate::mind::feelings::FeelingKind::Grief,
                Some(*dead),
                0.4,
                tick,
                None,
            );
        }
    }
}

/// One piece of work done by agent `i` with the tool in hand.
pub fn used(w: &mut World, i: usize, kind: crate::work::DesignationKind) {
    let taken = names_given(w);
    use crate::work::DesignationKind as K;
    let Some(id) = w.agents[i].tool else { return };
    let tick = w.meta.tick;
    let seed = w.meta.seed;
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    let mut news: Vec<EventKind> = Vec::new();
    let half_the_walls = format!("raised half the walls {}", w.within_land());
    let most_roofs = format!("roofed most of {}", w.land());
    let tools_of_the_land = format!("made {}'s tools", w.land());
    {
        let Some(it) = w.items.iter_mut().find(|it| it.id == id) else {
            w.agents[i].tool = None;
            return;
        };
        let what = noun(it.kind, it.material);
        let item_kind = it.kind;
        let Some(s) = it.story.as_mut() else { return };
        s.uses += 1;
        s.keeper_uses += 1;
        let deed = |n: u32, steps: [u32; 3], words: [&str; 3]| -> Option<String> {
            steps
                .iter()
                .position(|x| *x == n)
                .map(|k| words[k].to_string())
        };
        let new_deed = match kind {
            K::BuildWall(_) | K::BuildDoor => {
                s.walls += 1;
                deed(
                    s.walls,
                    [22, 66, 150],
                    [
                        "raised the walls of a house",
                        "raised the walls of three houses",
                        &half_the_walls,
                    ],
                )
            }
            K::BuildRoof(_) => {
                s.roofs += 1;
                deed(
                    s.roofs,
                    [20, 60, 140],
                    ["roofed a house", "roofed three houses", &most_roofs],
                )
            }
            K::Chop => {
                s.trees += 1;
                deed(
                    s.trees,
                    [15, 50, 120],
                    [
                        "felled the timber for a house",
                        "felled a stand of trees",
                        "felled a forest's worth",
                    ],
                )
            }
            K::Mine | K::DigStairs => {
                s.stone += 1;
                if matches!(kind, K::DigStairs) && !s.deeds.iter().any(|d| d.1.contains("way down"))
                {
                    Some("dug the way down".to_string())
                } else {
                    deed(
                        s.stone,
                        [20, 60, 150],
                        [
                            "cut a cellar",
                            "cut halls in the rock",
                            "cut deep into the hill",
                        ],
                    )
                }
            }
            K::Craft(_) => {
                s.made_things += 1;
                deed(
                    s.made_things,
                    [10, 40, 100],
                    [
                        "made a store of goods",
                        &tools_of_the_land,
                        "made more than anyone remembers",
                    ],
                )
            }
            _ => None,
        };
        if let Some(d) = new_deed {
            // A greater deed of the same kind replaces the lesser ("three houses" for "a house").
            let family: String = d.split_whitespace().take(2).collect::<Vec<_>>().join(" ");
            s.deeds.retain(|x| !x.1.starts_with(&family));
            s.deeds.push((tick, d));
        }
        if !s.cherished && s.keeper_uses >= CHERISH_USES {
            s.cherished = true;
            news.push(EventKind::Cherished {
                agent: who,
                what: what.clone(),
                name: s.name.clone(),
            });
        }
        if s.name.is_none() && s.cherished && s.deeds.len() >= NAME_DEEDS {
            let n = tool_name(seed, id, item_kind, &taken);
            s.name = Some(n.clone());
            news.push(EventKind::ItemNamed {
                agent: who,
                name: n,
                what: what.clone(),
                because: s
                    .deeds
                    .last()
                    .map(|d| d.1.clone())
                    .unwrap_or_else(|| "has done much".into()),
            });
        }
        if !s.spoken_of
            && s.name.is_some()
            && s.deeds.len() >= LEGEND_DEEDS
            && tick.saturating_sub(s.made) >= LEGEND_DAYS * crate::time::TICKS_PER_DAY
        {
            s.spoken_of = true;
            news.push(EventKind::SpokenOf {
                name: s.name.clone().unwrap_or_default(),
                what,
                deeds: s.deeds.iter().map(|d| d.1.clone()).collect(),
            });
        }
    }
    for k in news {
        let sev = if matches!(k, EventKind::SpokenOf { .. }) {
            Severity::Major
        } else {
            Severity::Notable
        };
        w.events.push(tick, Some(at), sev, k);
    }
}

/// Check the held item itself. A cached wear value cannot identify the object.
pub(crate) fn can_mend(w: &World, a: &crate::agents::Agent, id: ItemId) -> bool {
    a.tool == Some(id)
        && w.items.iter().any(|it| {
            it.id == id
                && it.kind == ItemKind::Tool
                && it.place == ItemPlace::Held(a.id)
                && it
                    .story
                    .as_ref()
                    .is_some_and(|s| s.wear > 0. && s.wear < 0.35 && s.repairs.len() < 3)
        })
}
pub(crate) fn mend(w: &mut World, i: usize, id: ItemId) {
    let a = &mut w.agents[i];
    let Some(s) = w
        .items
        .iter_mut()
        .find(|it| it.id == id)
        .and_then(|it| it.story.as_mut())
    else {
        return;
    };
    s.wear = (s.wear + 0.4).min(0.9);
    s.repairs.push((w.meta.tick, a.id, a.name.clone()));
    a.tool_wear = s.wear;
}

/// The tool in agent `i`'s hand wears by `by`; returns false if it broke.
pub fn wear(w: &mut World, i: usize, by: f32) -> bool {
    let Some(id) = w.agents[i].tool else {
        return true;
    };
    let tick = w.meta.tick;
    let Some(ix) = w.items.iter().position(|it| it.id == id) else {
        w.agents[i].tool = None;
        return true;
    };
    let left = {
        let s = w.items[ix].story.get_or_insert_with(|| {
            Box::new(Story {
                wear: 1.0,
                maker_name: "of unknown make".into(),
                made: tick,
                ..Default::default()
            })
        });
        s.wear -= by;
        s.wear
    };
    w.agents[i].tool_wear = left.max(0.0);
    if left > 0.0 {
        return true;
    }
    // Broken: the feed tells what it was.
    let it = w.items[ix].clone();
    let s = it.story.clone().unwrap_or_default();
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    w.consume_item(id, 1, "worn out");
    w.agents[i].tool = None;
    w.agents[i].tool_quality = 0.0;
    w.agents[i].tool_wear = 0.0;
    if s.cherished || s.name.is_some() {
        lost_treasure(w, i, &s);
    }
    w.events.push(
        tick,
        Some(at),
        if s.cherished || s.name.is_some() {
            Severity::Notable
        } else {
            Severity::Minor
        },
        EventKind::ToolBroke {
            agent: who,
            tier: ItemKind::tier(it.quality),
            what: s.name.clone().unwrap_or_else(|| noun(it.kind, it.material)),
            history: history(w, &it.kind, &s),
        },
    );
    false
}

/// An item's history for the feed (": Halgar made it ..."), or "" without a story.
pub fn history_of(w: &World, it: &crate::items::Item) -> String {
    it.story
        .as_ref()
        .map(|s| history(w, &it.kind, s))
        .unwrap_or_default()
}

/// ": Halgar made it in spring of year 1, and it raised the walls of a house" (or "").
fn history(w: &World, _k: &ItemKind, s: &Story) -> String {
    let made = match s.maker {
        Some(_) => format!("{} made it in {}", s.maker_name, when(w, s.made)),
        None => String::new(),
    };
    let mut deeds: Vec<&str> = s.deeds.iter().map(|d| d.1.as_str()).collect();
    let repairs: Vec<_> = s
        .repairs
        .iter()
        .map(|(tick, _, name)| format!("was mended by {name} in {}", when(w, *tick)))
        .collect();
    deeds.extend(repairs.iter().map(String::as_str));
    let did = match deeds.len() {
        0 => String::new(),
        1 => format!("it {}", deeds[0]),
        n => format!("it {} and {}", deeds[..n - 1].join(", "), deeds[n - 1]),
    };
    match (made.is_empty(), did.is_empty()) {
        (true, true) => String::new(),
        (false, true) => format!(": {made}"),
        (true, false) => format!(": {did}"),
        (false, false) => format!(": {made}, and {did}"),
    }
}

/// A garment with a story worn through (life.rs): its name or "clothes", and its history for
/// the feed (": Halgar made it in spring of year 1", or who made it and how it came here).
pub fn worn_through(w: &World, it: &crate::items::Item, s: &Story) -> (String, String) {
    let what = s.name.clone().unwrap_or_else(|| "clothes".into());
    let mut h = history(w, &it.kind, s);
    if s.maker.is_none() && !s.origin.is_empty() {
        let from = format!("made by {}, {}", s.maker_name, s.origin);
        h = match h.strip_prefix(": ") {
            Some(rest) => format!(": {from}; {rest}"),
            None => format!(": {from}"),
        };
    }
    (what, h)
}

/// One line about a storied item, for inspect and hover.
pub fn describe(w: &World, id: ItemId) -> Option<String> {
    let it = w.items.iter().find(|it| it.id == id)?;
    describe_item(w, it, "cherished")
}

/// The panel already has the item. Share its history without looking it up
/// again or replacing words that may occur in its name, origin or deeds.
pub(crate) fn describe_item(
    w: &World,
    it: &crate::items::Item,
    cherished_label: &str,
) -> Option<String> {
    let s = it.story.as_ref()?;
    let what = noun(it.kind, it.material);
    let head = match &s.name {
        Some(n) => format!("{n}, {}", crate::view::narrate::a_or_an(&what)),
        None => crate::view::narrate::a_or_an(&what),
    };
    let maker = match s.maker {
        // A trophy says how it was taken, not who made it.
        _ if it.kind == ItemKind::Hide => String::new(),
        Some(_) => format!(" {} made in {}", s.maker_name, when(w, s.made)),
        // Found from the territory's past: who made it, and roughly when.
        None if !s.origin.is_empty() => format!(
            " made by {}, {}",
            s.maker_name,
            crate::deep::ago(w.meta.epoch.saturating_sub(s.made) / crate::time::TICKS_PER_YEAR)
        ),
        None => format!(", {}", s.maker_name),
    };
    let worn = match s.wear {
        x if x > 0.8 => "nearly new",
        x if x > 0.5 => "well used",
        x if x > 0.2 => "worn",
        _ => "nearly worn through",
    };
    let mut out = format!("{head}{maker}; {worn}");
    if !s.origin.is_empty() {
        out.push_str(&format!("; {}", s.origin));
    }
    if s.heirloom {
        if let Some((_, pname)) = &s.keepsake_of {
            out.push_str(&format!("; an heirloom, {}'s", pname));
        } else if let Some(first) = s.owners.first() {
            out.push_str(&format!("; an heirloom, once {}'s", first.1));
        }
    }
    if s.cherished {
        out.push_str("; ");
        out.push_str(cherished_label);
    }
    if !s.deeds.is_empty() {
        let d: Vec<&str> = s.deeds.iter().map(|d| d.1.as_str()).collect();
        out.push_str(&format!("; it {}", d.join(", ")));
    }
    out.push('.');
    Some(out)
}

/// A storied item lying at `p`, for hover: "Here lies Stonebiter, a hammer ...".
pub fn ground_note(w: &World, p: TilePos) -> Option<String> {
    let it = w.items.iter().find(|it| {
        it.place == ItemPlace::Ground(p)
            && it.story.is_some()
            && crate::view::known::item_told(w, it)
    })?;
    describe(w, it.id).map(|d| format!("Lying here: {d}"))
}

/// Every tick: whoever died this tick leaves their tool. A cherished or named one goes to their
/// kin as an heirloom; anything else stays where they fell.
pub fn step(w: &mut World) {
    let dead: Vec<(AgentId, Option<TilePos>)> = w
        .last_events
        .iter()
        .filter_map(|e| match e.kind {
            EventKind::Died { agent, .. } => Some((agent, e.at)),
            _ => None,
        })
        .collect();
    for (who, at) in &dead {
        pieces_of_the_dead(w, *who, *at);
    }
    for (who, at) in dead {
        let Some(di) = w.agents.iter().position(|a| a.id == who) else {
            continue;
        };
        let Some(id) = w.agents[di].tool.take() else {
            continue;
        };
        let pos = at.unwrap_or(w.agents[di].pos);
        let keep = w
            .items
            .iter()
            .find(|it| it.id == id)
            .and_then(|it| it.story.as_ref())
            .map(|s| s.cherished || s.name.is_some())
            .unwrap_or(false);
        let a = &w.agents[di];
        let mut kin: Vec<AgentId> = a.children.clone();
        kin.extend(a.partner);
        kin.extend(a.mother);
        kin.extend(a.father);
        let heir = if keep {
            kin.into_iter().find(|k| {
                w.agents
                    .iter()
                    .any(|x| x.id == *k && x.alive && x.community.is_some())
            })
        } else {
            None
        };
        match heir {
            Some(h) => {
                let hi = w.agents.iter().position(|x| x.id == h).unwrap();
                // Whatever the heir held goes back on the ground beside them.
                if let Some(old) = w.agents[hi].tool.take() {
                    let hp = w.agents[hi].pos;
                    let tick = w.meta.tick;
                    if let Some(it) = w.items.iter_mut().find(|it| it.id == old) {
                        lay_down(it, hp, tick);
                    }
                }
                if let Some(s) = w
                    .items
                    .iter_mut()
                    .find(|it| it.id == id)
                    .and_then(|it| it.story.as_mut())
                {
                    s.heirloom = true;
                }
                take_up(w, hi, id);
                let q = w
                    .items
                    .iter()
                    .find(|it| it.id == id)
                    .map(|it| it.quality)
                    .unwrap_or(0.5);
                w.agents[hi].tool_quality = q.max(0.05);
                let wear = w
                    .items
                    .iter()
                    .find(|it| it.id == id)
                    .and_then(|it| it.story.as_ref())
                    .map(|s| s.wear)
                    .unwrap_or(1.0);
                w.agents[hi].tool_wear = wear;
                let what = w
                    .items
                    .iter()
                    .find(|it| it.id == id)
                    .map(|it| {
                        it.story
                            .as_ref()
                            .and_then(|s| s.name.clone())
                            .unwrap_or_else(|| noun(it.kind, it.material))
                    })
                    .unwrap_or_default();
                let tick = w.meta.tick;
                let hp = w.agents[hi].pos;
                w.events.push(
                    tick,
                    Some(hp),
                    Severity::Notable,
                    EventKind::Inherited {
                        agent: h,
                        from: who,
                        what,
                    },
                );
            }
            None => {
                let tick = w.meta.tick;
                if let Some(it) = w.items.iter_mut().find(|it| it.id == id) {
                    lay_down(it, pos, tick);
                }
            }
        }
        w.agents[di].tool_quality = 0.0;
    }
}

/// OST-383: a set of clothes left to `who` by their dead partner or parent, theirs to put on
/// where it lies, or from afar if there is nothing else to wear (life.rs). Anyone else may take
/// it up, and then it is no keepsake of theirs.
pub fn clothes_left_to(it: &crate::items::Item, who: AgentId) -> bool {
    it.kind == ItemKind::Clothes
        && it
            .story
            .as_ref()
            .is_some_and(|s| s.keepsake_of.is_some() && s.owners.last().is_some_and(|o| o.0 == who))
}

/// What the dead wore that has a story (a ring given at a pairing, clothes with a name) goes to
/// their nearest living kin as an heirloom, a ring on the hand, clothes set down beside them; with
/// no kin it is left where they fell. The tool is `step`'s, weapons and armour arms.rs's.
/// Clothes left to a partner or child are marked as theirs to put on (OST-383, life.rs).
/// FIXLOG 2026-10-20 #168, C62: such pieces stayed held by the dead for good, out of reach.
fn pieces_of_the_dead(w: &mut World, who: AgentId, at: Option<TilePos>) {
    let Some(di) = w.agents.iter().position(|a| a.id == who) else {
        return;
    };
    let a = &w.agents[di];
    let pos = at.unwrap_or(a.pos);
    let others = [a.tool, a.weapon, a.armour];
    let pieces: Vec<ItemId> = w
        .items
        .iter()
        .filter(|it| {
            it.place == ItemPlace::Held(who) && it.story.is_some() && !others.contains(&Some(it.id))
        })
        .map(|it| it.id)
        .collect();
    if pieces.is_empty() {
        return;
    }
    let mut kin: Vec<AgentId> = a.children.clone();
    kin.extend(a.partner);
    // Partner and children: the kin who would put the clothes on.
    let close = kin.clone();
    let dead_name = a.name.clone();
    kin.extend(a.mother);
    kin.extend(a.father);
    let heir = kin.into_iter().find_map(|k| {
        w.agents
            .iter()
            .position(|x| x.id == k && x.alive && x.community.is_some())
    });
    let tick = w.meta.tick;
    for id in pieces {
        let Some(it) = w.items.iter_mut().find(|it| it.id == id) else {
            continue;
        };
        let Some(hi) = heir else {
            lay_down(it, pos, tick);
            continue;
        };
        let (h, hname, hpos) = (w.agents[hi].id, w.agents[hi].name.clone(), w.agents[hi].pos);
        if it.kind == ItemKind::Jewel {
            it.place = ItemPlace::Held(h);
        } else {
            // Set down beside the heir: a new hold on it, not the old keeper's (OST-387).
            lay_down(it, hpos, tick);
        }
        let what = it
            .story
            .as_ref()
            .and_then(|s| s.name.clone())
            .unwrap_or_else(|| noun(it.kind, it.material));
        if let Some(s) = it.story.as_mut() {
            s.heirloom = true;
            s.owners.push((h, hname, tick));
            if it.kind == ItemKind::Clothes {
                s.keepsake_of = close.contains(&h).then(|| (who, dead_name.clone()));
            }
        }
        w.events.push(
            tick,
            Some(hpos),
            Severity::Notable,
            EventKind::Inherited {
                agent: h,
                from: who,
                what,
            },
        );
    }
}
