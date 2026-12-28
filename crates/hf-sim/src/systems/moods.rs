//! Fey moods (C35): DF's strange mood, kept to what is recorded. An artisan is taken by a work
//! only for a cause in their own past that the record holds: the craft a master taught them
//! before the portal, a child, a sibling or a parent lost before it, or kin who died here in the
//! valley. Taken, they claim a bench and the finest material in the store and make one piece:
//! a figure of the one they lost, or the best thing their craft can make. The piece is the
//! finest they will ever make; it gets a name, and its story says why it was made. If the work
//! is not done in ten days the mood passes and leaves them low. Runs once a game day.

use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, EventId, TilePos};
use crate::items::{ItemKind, ItemPlace};
use crate::rng::{purpose, stream};
use crate::structures::StructureKind;
use crate::time::TICKS_PER_DAY;
use crate::work::{recipes, DesignationId, DesignationKind};
use crate::world::Material;
use crate::world_state::World;

/// A mood in progress.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Fey {
    pub since: u64,
    /// The record it comes from: a past event (Lived) or a death in the valley.
    pub cause: EventId,
    /// "remembering Ada, her daughter, who died of fever", "as Brannoc the smith taught her".
    pub about: String,
    /// Whose figure it is, for a figure ("Ada"), or "".
    pub of: String,
    /// The remembered person's id, when they were one of the valley's own (kin who died
    /// here); a name from a recorded past before the portal has no id to give.
    #[serde(default)]
    pub of_agent: Option<AgentId>,
    pub work: DesignationId,
}

/// Days a mood lasts before it passes undone.
pub const FEY_DAYS: u64 = 10;
/// Chance a day that someone with a cause is taken.
const CHANCE: f64 = 1.0 / 240.0;

/// What could take agent `i`: the record's id, the words, whose figure (if a loss), their id
/// when they were one of the valley's own, and whether it is the smith's craft (a blade)
/// rather than a figure.
fn causes(w: &World, i: usize) -> Vec<(EventId, String, String, Option<AgentId>, bool)> {
    use crate::past::Formative as F;
    let a = &w.agents[i];
    let mut out = Vec::new();
    for (eid, f) in crate::opening::formatives(w, a.id) {
        match f {
            F::Apprenticed { craft, master } => out.push((
                eid,
                format!("as {master}, {craft}, taught them"),
                String::new(),
                None,
                craft.contains("smith"),
            )),
            F::ChildDied { child } => out.push((
                eid,
                format!("remembering {child}, their child"),
                child,
                None,
                false,
            )),
            F::SiblingDied { sibling, cause } => out.push((
                eid,
                format!("remembering {sibling}, who died of {cause}"),
                sibling,
                None,
                false,
            )),
            F::ParentDied { parent, cause } => out.push((
                eid,
                format!("remembering {parent}, who died of {cause}"),
                parent,
                None,
                false,
            )),
            _ => {}
        }
    }
    // Kin who died here, in the last two years, and whose death they know of (#1835): the partner
    // they lost to death counts though the pairing is over, and a death nobody told them of is
    // not one they remember. What they say of how it came is what they learned: the record's own
    // cause only if they saw it, else no cause at all.
    let kin: Vec<AgentId> = a
        .children
        .iter()
        .copied()
        .chain(a.partner)
        .chain(a.mother)
        .chain(a.father)
        .chain(
            a.former
                .iter()
                .filter(|f| f.2 == crate::agents::Parted::Died)
                .map(|f| f.0),
        )
        .collect();
    for (id, tick, kind) in &w.culture_log {
        if let EventKind::Died { agent, cause } = kind {
            if kin.contains(agent) && w.meta.tick.saturating_sub(*tick) < 40 * TICKS_PER_DAY {
                let Some(held) = a
                    .accounts
                    .iter()
                    .find(|x| x.death == *id && x.of == Some(*agent))
                else {
                    continue;
                };
                let name = w
                    .agents
                    .iter()
                    .find(|x| x.id == *agent)
                    .map(|x| x.name.clone())
                    .unwrap_or_default();
                // The exact cause is for one who saw it (#1905): a report, however true, says
                // only what the teller said, a category, and the record's own words (a fever, a
                // festering wound) are nobody's to know from it.
                let about = if held.how == crate::accounts::How::Saw
                    && held.said == crate::accounts::Said::of_cause(cause)
                {
                    format!("remembering {name}, who died of {cause}")
                } else {
                    format!("remembering {name}, who died here")
                };
                out.push((*id, about, name, Some(*agent), false));
            }
        }
    }
    out
}

/// The finest material lying within reach of home that agent `i` knows of, for the work:
/// the recipe, the material and the station's tile. (Only what they know: people fetch only
/// what they have seen or been told of, and a work they cannot gather for was dropped at once.)
fn materials(w: &World, i: usize, home: TilePos, blade: bool) -> Option<(u8, Material, TilePos)> {
    let a = &w.agents[i];
    // The nearest finished station the artisan can walk up to (#1646), not the first one
    // listed: the work planner turns away a bench no route reaches, and the mood with it.
    let station = |k: StructureKind| {
        let can_reach = |p: TilePos| {
            w.nav.as_ref().is_none_or(|n| {
                [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .any(|(dx, dy)| {
                        let q = p.offset(*dx, *dy, 0);
                        w.grid.walkable(q) && n.reach(a.pos, q)
                    })
            })
        };
        w.structures
            .iter()
            .filter(|s| s.kind == k && s.progress >= 1.0 && s.pos.dist(home) <= 45)
            .filter(|s| can_reach(s.pos))
            .min_by_key(|s| (s.pos.dist(home), s.pos.x, s.pos.y, s.pos.z))
            .map(|s| s.pos)
    };
    let have = |k: ItemKind, m: Material| -> bool {
        w.items
            .iter()
            .filter(|it| {
                it.kind == k
                    && it.material == m
                    && matches!(it.place, ItemPlace::Ground(p) if p.dist(home) <= 45)
                    && a.knowledge
                        .get(crate::mind::knowledge::Known::Item(it.id))
                        .is_some()
            })
            .map(|it| it.count)
            .sum::<u32>()
            >= 2
    };
    if blade {
        let at = station(StructureKind::Anvil)?;
        for m in [Material::GOLD, Material::SILVER, Material::BRONZE] {
            if have(ItemKind::Bar, m) {
                return Some((recipes::FEY_BLADE, m, at));
            }
        }
        if have(ItemKind::IronBar, Material::IRON) {
            return Some((recipes::FEY_IRON_BLADE, Material::IRON, at));
        }
        return None;
    }
    let at = station(StructureKind::Workbench)?;
    for m in [
        Material::MARBLE,
        Material::GRANITE,
        Material::BASALT,
        Material::GABBRO,
        Material::GNEISS,
        Material::SLATE,
        Material::LIMESTONE,
        Material::SANDSTONE,
    ] {
        if have(ItemKind::StoneBlock, m) {
            return Some((recipes::FEY_FIGURE, m, at));
        }
    }
    for m in [
        Material::OAK,
        Material::BIRCH,
        Material::PINE,
        Material::FUNGUS_WOOD,
    ] {
        if have(ItemKind::Log, m) {
            return Some((recipes::FEY_CARVING, m, at));
        }
    }
    None
}

/// Dawns of good mood and no strain needed in a row, and the craft skill that can use them.
pub const GOOD_DAYS: u8 = 5;
pub const INSPIRED_SKILL: f32 = 8.0;
/// How much faster an inspired maker's hands work.
pub const INSPIRED_SPEED: f32 = 1.3;

/// OST-545: each dawn a person whose mood holds at 0.6 or better, free of strain, adds a good
/// day; any other dawn starts the count again. On the fifth, one with the skill to use it
/// (making or building at level 8) is inspired for a day.
fn inspire(w: &mut World) {
    // scaffold: forces 05:00+13 schedule; FEY_DAYS = 10; 40d kin-death window; GOOD_DAYS = 5 consecutive dawns -> Inspired.
    let tick = w.meta.tick;
    for a in w.agents.iter_mut() {
        if !a.alive || a.species != crate::agents::Species::Person || !a.of_age(tick) {
            continue;
        }
        if a.mood >= 0.6 && a.stress <= 0.2 {
            a.good_days = a.good_days.saturating_add(1);
        } else {
            a.good_days = 0;
        }
        if a.good_days >= GOOD_DAYS {
            a.good_days = 0;
            let skill = a
                .skills
                .level(crate::mind::Skill::Crafting)
                .max(a.skills.level(crate::mind::Skill::Construction));
            if skill >= INSPIRED_SKILL {
                a.thoughts
                    .add(crate::mind::ThoughtKind::Inspired, tick, None);
            }
        }
    }
}

/// Work speed an inspired maker gets on making or building work.
pub fn inspired_factor(a: &crate::agents::Agent, skill: crate::mind::Skill) -> f32 {
    if matches!(
        skill,
        crate::mind::Skill::Crafting | crate::mind::Skill::Construction
    ) && a.thoughts.has(crate::mind::ThoughtKind::Inspired)
    {
        INSPIRED_SPEED
    } else {
        1.0
    }
}

pub fn step(w: &mut World) {
    // scaffold: forces mood>=0.6 && stress<=0.2; INSPIRED_SKILL=8.0; fey skill<3.0 hard cliffs.
    // scaffold: forces CHANCE = 1/240 daily at 05:00+13, scaled only by Craftsmanship lean.
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != 5 * crate::time::TICKS_PER_HOUR + 13 {
        return;
    }
    let day = tick / TICKS_PER_DAY;
    inspire(w);
    for i in 0..w.agents.len() {
        // A mood in progress. A finished work clears it in the craft (`fulfilled`), so a mood
        // still here whose work is gone, or that has run its days, has passed undone.
        if let Some(f) = w.agents[i].fey.clone() {
            let still = w.designations.iter().any(|d| d.id == f.work && !d.done);
            if !still || tick.saturating_sub(f.since) > FEY_DAYS * TICKS_PER_DAY {
                let gone = crate::work::split_off(&mut w.designations, |d| d.id != f.work);
                w.give_back(gone);
                w.agents[i].fey = None;
                w.agents[i]
                    .thoughts
                    .add(crate::mind::ThoughtKind::FeyLost, tick, None);
            }
            continue;
        }
        let a = &w.agents[i];
        if !a.alive
            || a.species != crate::agents::Species::Person
            || !a.of_age(tick)
            || a.band.is_some()
        {
            continue;
        }
        if a.community.is_none() {
            continue;
        }
        let skill = a
            .skills
            .level(crate::mind::Skill::Crafting)
            .max(a.skills.level(crate::mind::Skill::Construction));
        if skill < 3.0 {
            continue;
        }
        let mut r = stream(
            w.meta.seed,
            &[purpose::AGENT_WORK, a.id.0 as u64, day, 0xFE7],
        );
        // A thing well made is worth the making (Craftsmanship, P7): those who hold it are
        // taken more often, those who scorn it less.
        let craft = w.agents[i]
            .beliefs
            .lean(crate::mind::beliefs::Topic::Craftsmanship);
        if !crate::check::check(
            w,
            "moods.step",
            None,
            &mut r,
            crate::check::Mode::Bool((CHANCE * (1.0 + craft as f64)).clamp(0.0, 1.0)),
        )
        .passed
        {
            continue;
        }
        let pick = r.gen::<u32>() as usize;
        take(w, i, pick);
    }
}

/// Agent `i` is taken by a work if there is a cause in their record and the material and a
/// bench for it; `pick` chooses among several causes. False (and nothing changed) otherwise.
pub fn take(w: &mut World, i: usize, pick: usize) -> bool {
    let tick = w.meta.tick;
    let Some(cid) = w.agents[i].community else {
        return false;
    };
    let causes = causes(w, i);
    if causes.is_empty() {
        return false;
    }
    let (cause, about, of, of_agent, blade) = causes[pick % causes.len()].clone();
    let Some(home) = w.communities.iter().find(|c| c.id == cid).map(|c| c.home) else {
        return false;
    };
    let Some((recipe, m, at)) = materials(w, i, home, blade) else {
        return false;
    };
    let who = w.agents[i].id;
    let mut d = crate::systems::settlement::make(w, DesignationKind::Craft(recipe), at, 9);
    d.community = Some(cid);
    d.owner = Some(who);
    if let Some(q) = d.requirements.first_mut() {
        q.want = Some(m);
    }
    let work = d.id;
    w.designations.push(d);
    w.agents[i].fey = Some(Fey {
        since: tick,
        cause,
        about: about.clone(),
        of,
        of_agent,
        work,
    });
    let pos = w.agents[i].pos;
    w.events.push(
        tick,
        Some(pos),
        Severity::Notable,
        EventKind::Possessed {
            agent: who,
            because: about,
            cause,
        },
    );
    true
}

/// The piece agent `i` made in a mood: the finest work, and its story says why. Called from
/// the craft when the work done was the mood's.
pub fn fulfilled(w: &mut World, i: usize, item: crate::ids::ItemId) {
    let Some(f) = w.agents[i].fey.take() else {
        return;
    };
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let kind = w.items.iter().find(|it| it.id == item).map(|it| it.kind);
    if let Some(it) = w.items.iter_mut().find(|it| it.id == item) {
        it.quality = 1.0;
        if let Some(s) = it.story.as_mut() {
            s.origin = if f.of.is_empty() {
                format!("made in a fey mood, {}", f.about)
            } else {
                format!("a figure of {}, made in a fey mood, {}", f.of, f.about)
            };
        }
    }
    // OST-385: a figure of a remembered person stays with its maker, cherished, not in the
    // store like any stock. Whose figure it is lies in its origin line and the mood's `of_agent`;
    // it is no keepsake left to its maker (`keepsake_of` is what a dead keeper passed on), so it
    // is not told as an heirloom of the one it shows. (Fey recipes make figures and blades only;
    // a blade lies where it was made for the arms system.)
    if !f.of.is_empty() || kind == Some(ItemKind::Figurine) {
        let name = w.agents[i].name.clone();
        let mut cherish = None;
        if let Some(it) = w.items.iter_mut().find(|it| it.id == item) {
            it.place = ItemPlace::Held(who);
            if let Some(s) = it.story.as_mut() {
                if s.owners.last().map(|o| o.0) != Some(who) {
                    s.owners.push((who, name, tick));
                }
                if !s.cherished {
                    s.cherished = true;
                    cherish = Some(EventKind::Cherished {
                        agent: who,
                        what: crate::legend::noun(it.kind, it.material),
                        name: s.name.clone(),
                    });
                }
            }
        }
        if let Some(k) = cherish {
            let at = w.agents[i].pos;
            w.events.push(tick, Some(at), Severity::Notable, k);
        }
    }
    w.agents[i]
        .thoughts
        .add(crate::mind::ThoughtKind::Masterwork, tick, None);
}

/// Whether this order is someone's work in a fey mood: the mood, not a failed plan or the
/// planner's count of failures, decides when it ends.
pub fn is_fey_work(w: &World, d: crate::work::DesignationId) -> bool {
    w.agents
        .iter()
        .any(|a| a.fey.as_ref().is_some_and(|f| f.work == d))
}
