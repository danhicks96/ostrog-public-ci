//! Before the annual chronicles, simulate schools of learning at generational
//! resolution. The catalog is observer history. Only physical copies teach.
use crate::agents::{Agent, Species};
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, ItemId, TilePos};
use crate::items::{ItemKind, ItemPlace};
use crate::mind::{
    techniques::{Learned, CRAFTS},
    Skill, Technique, Trait,
};
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write;

pub const MAX_YEARS: u64 = 100_000;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Medium {
    Book,
    Tablet,
    Crystal,
    Terminal,
}
impl Medium {
    fn name(self) -> &'static str {
        match self {
            Self::Book => "bound book",
            Self::Tablet => "clay tablet",
            Self::Crystal => "memory crystal",
            Self::Terminal => "machine archive",
        }
    }
    fn difficulty(self) -> u16 {
        match self {
            Self::Book => 2,
            Self::Tablet => 3,
            Self::Crystal => 5,
            Self::Terminal => 6,
        }
    }
    fn endurance(self) -> u64 {
        match self {
            Self::Book => 1200,
            Self::Tablet => 4500,
            Self::Crystal => 24000,
            Self::Terminal => 8500,
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Era {
    pub name: String,
    pub region: usize,
    pub start: u64,
    pub end: Option<(u64, String)>,
    pub science: u16,
    pub arcana: u16,
    pub losses: u16,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Work {
    pub author: String,
    pub writer: Option<AgentId>,
    pub teacher: Option<usize>,
    pub era: Option<usize>,
    pub medium: Medium,
    pub technique: Technique,
    pub made: u64,
    pub trials: u32,
    pub wins: u32,
    pub clarity: u8,
    pub item: Option<ItemId>,
    pub sealed: bool,
    pub released: Option<AgentId>,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Archives {
    pub years: u64,
    pub eras: Vec<Era>,
    pub works: Vec<Work>,
    pub copies: BTreeMap<ItemId, usize>,
    pub readings: BTreeMap<AgentId, BTreeMap<usize, u16>>,
    pub sources: BTreeMap<AgentId, BTreeMap<Technique, usize>>,
}
impl Work {
    fn title(&self) -> String {
        format!(
            "{} on {} · {}",
            self.author,
            self.technique.name(),
            self.medium.name()
        )
    }
    fn account(&self) -> String {
        format!(
            "{} successful trials in {} attempts. {}",
            self.wins,
            self.trials,
            if self.clarity < 40 {
                "Several steps are missing."
            } else if self.clarity < 70 {
                "The notes assume prior training."
            } else {
                "The steps are carefully illustrated."
            }
        )
    }
}
fn place(w: &mut World, book: &mut Work, p: TilePos, origin: String) {
    let id = w.create_lone_item(
        ItemKind::Record,
        1,
        ItemPlace::Ground(p),
        book.clarity as f32 / 100.0,
        "archive",
    );
    book.item = Some(id);
    let age = w.meta.tick.saturating_sub(book.made) / TICKS_PER_YEAR;
    let wear = 1.0 - (age as f32 / book.medium.endurance() as f32 * 0.8).min(0.9);
    w.items.last_mut().unwrap().story = Some(Box::new(crate::legend::Story {
        name: Some(book.title()),
        maker: book.writer,
        maker_name: book.author.clone(),
        made: book.made,
        teaches: Some(book.technique),
        wear,
        origin: format!("{origin}. {}", book.account()),
        ..Default::default()
    }));
}

pub fn generate(w: &mut World, years: u64) {
    generate_observed(w, years, &mut |_, _| {});
}

pub(crate) fn generate_observed(w: &mut World, years: u64, observe: &mut dyn FnMut(usize, usize)) {
    if years == 0 || w.meta.lives.is_none() {
        return;
    }
    let years = years.min(MAX_YEARS);
    let mut history = Archives {
        years,
        ..Default::default()
    };
    let setup = w.meta.setup.as_ref().unwrap();
    let recent = setup.realm_years.max(setup.history_years);
    let local = setup.region.unwrap_or_default();
    let mut lands = vec![local];
    for p in &w.realm.peoples {
        if !lands.contains(&p.homeland) && lands.len() < 9 {
            lands.push(p.homeland);
        }
    }
    // Academic traditions inherit surviving work. Science and arcana can
    // advance at different rates and regress when a generation is lost.
    let total = lands.len();
    for (i, region) in lands.into_iter().enumerate() {
        let mut r = stream(w.meta.seed, &[purpose::HISTORY, 0xa11ce, region as u64]);
        let mut previous = BTreeMap::<Technique, usize>::new();
        let mut founding = true;
        let mut supply = 0i32;
        let mut leaning = 0;
        for ago in (1..=years / 25).rev().map(|x| x * 25 + recent) {
            if founding {
                if r.gen_ratio(1, 4) {
                    continue;
                }
                let id = history.eras.len() as u32;
                history.eras.push(Era {
                    name: crate::names::community_name(w.meta.seed ^ 0xd1ce, id),
                    region,
                    start: ago,
                    end: None,
                    science: 0,
                    arcana: 0,
                    losses: 0,
                });
                supply = r.gen_range(16..=50);
                leaning = r.gen_range(10..=90);
                founding = false;
            }
            let id = history.eras.len() - 1;
            let era = &mut history.eras[id];
            let tech = if era.arcana >= 3 && r.gen_ratio(1, 5) {
                Technique::ThinLore
            } else {
                CRAFTS[r.gen_range(0..CRAFTS.len())]
            };
            let made = w.meta.epoch.saturating_sub(ago * TICKS_PER_YEAR);
            let teacher = previous.get(&tech).copied().filter(|&n| {
                let b = &history.works[n];
                made.saturating_sub(b.made) / TICKS_PER_YEAR < b.medium.endurance()
            });
            let curiosity = r.gen_range(1..=10);
            let trials = curiosity + 4 + if teacher.is_some() { 5 } else { 0 };
            let mut wins = 0;
            for _ in 0..trials {
                if r.gen_range(0..20)
                    < 7 + curiosity / 2 + wins.min(6) + if teacher.is_some() { 3 } else { 0 }
                {
                    wins += 1;
                }
            }
            if wins >= 6 {
                if r.gen_range(0..100) < leaning {
                    era.science += 1;
                } else {
                    era.arcana += 1;
                }
                // Private discoveries can disappear with their author.
                if r.gen_range(0..10) < 7 {
                    let medium = if era.science >= 6 && era.science >= era.arcana {
                        Medium::Terminal
                    } else if era.arcana >= 5 {
                        Medium::Crystal
                    } else if r.gen_bool(0.5) {
                        Medium::Book
                    } else {
                        Medium::Tablet
                    };
                    let clarity = (wins * 80 / trials + r.gen_range(0..=20)) as u8;
                    let author =
                        crate::names::person_name(w.meta.seed ^ 0xade, history.works.len() as u32);
                    let book = Work {
                        author,
                        writer: None,
                        teacher,
                        era: Some(id),
                        medium,
                        technique: tech,
                        made,
                        trials,
                        wins,
                        clarity,
                        item: None,
                        sealed: false,
                        released: None,
                    };
                    previous.insert(tech, history.works.len());
                    history.works.push(book);
                }
            } else if r.gen_ratio(1, 3) {
                era.losses += 1;
                if r.gen_bool(0.5) {
                    era.science = era.science.saturating_sub(1);
                } else {
                    era.arcana = era.arcana.saturating_sub(1);
                }
            }
            supply += r.gen_range(-7..=7) - i32::from(era.science / 4);
            let breach = era.arcana >= 5 && wins < 6 && r.gen_ratio(1, 3);
            let end = if breach {
                Some("a failed crossing")
            } else if supply <= 0 {
                Some(if era.science >= 6 {
                    "infrastructure exhausted its resources"
                } else {
                    "a succession of failed harvests"
                })
            } else if r.gen_ratio(1, 75) {
                Some("earthquake")
            } else {
                None
            };
            if let Some(cause) = end {
                era.end = Some((ago, cause.into()));
                if breach {
                    if let Some(work) = history
                        .works
                        .iter_mut()
                        .rev()
                        .take_while(|b| b.era == Some(id))
                        .find(|b| b.medium == Medium::Crystal)
                    {
                        work.sealed = true;
                    }
                }
                founding = true;
            }
        }
        observe(i + 1, total);
    }
    // Preserve a bounded set of local finds. Older works can endure through
    // descendants even when the original item is no longer readable.
    let mut r = stream(w.meta.seed, &[purpose::HISTORY, 0xc0de, local as u64]);
    let mut remains = Vec::new();
    for (index, b) in history.works.iter().enumerate() {
        let era = &history.eras[b.era.unwrap()];
        if era.region != local {
            continue;
        }
        let age = w.meta.epoch.saturating_sub(b.made) / TICKS_PER_YEAR;
        if r.gen_range(0..b.medium.endurance()) >= age {
            remains.push((!b.sealed, r.gen::<u32>(), index));
        }
    }
    remains.sort_unstable();
    let home = w.meta.founding_site;
    let mut found_seal = false;
    for (_, _, index) in remains {
        if history.copies.len() == 8 {
            break;
        }
        if found_seal && history.works[index].sealed {
            continue;
        }
        let b = &mut history.works[index];
        let era = &history.eras[b.era.unwrap()];
        let centre = w
            .history
            .sites
            .iter()
            .filter(|s| s.ended.is_some())
            .nth(history.copies.len())
            .map_or(home, |s| s.centre);
        let spot = (0..48).find_map(|_| {
            let p = w.grid.surface(
                centre.x + r.gen_range(-12..=12),
                centre.y + r.gen_range(-12..=12),
            );
            (w.grid.in_bounds(p)
                && w.grid.walkable(p)
                && p.dist(home) >= 3
                && !w.items.iter().any(|it| it.place == ItemPlace::Ground(p)))
            .then_some(p)
        });
        if let Some(p) = spot {
            found_seal |= b.sealed;
            place(w, b, p, format!("From the archives of {}", era.name));
            history.copies.insert(b.item.unwrap(), index);
        }
    }
    w.meta.lives.as_mut().unwrap().archives = history;
}

pub fn appetite(w: &World, a: &Agent, id: ItemId) -> f32 {
    let Some(l) = &w.meta.lives else { return 1.0 };
    let h = &l.archives;
    let Some(&k) = h.copies.get(&id) else {
        return 1.0;
    };
    // One with no eyes to read with does not go to a book (#1772).
    if h.works[k].medium == Medium::Book && !has_eyes_to_read(a) {
        return 0.0;
    }
    let attempts = h
        .readings
        .get(&a.id)
        .and_then(|m| m.get(&k))
        .copied()
        .unwrap_or(0);
    if attempts > 0
        && h.works[k].sealed
        && h.works[k].released.is_none()
        && a.traits.has(Trait::Cautious)
        && !a.techniques.knows(Technique::ThinLore)
    {
        return 0.0;
    }
    if attempts > 0 {
        1.6
    } else {
        1.0
    }
}

/// Whether `a` has eyes to read with (#1772): a people that sees, with at least one eye left.
fn has_eyes_to_read(a: &Agent) -> bool {
    use crate::body::Part;
    a.species_def().sight_radius(1.0) > 0 && a.body.sensory_share([Part::EYE_L, Part::EYE_R]) > 0.0
}

// Called only at the completion of a real, reserved study action.
pub fn read(w: &mut World, i: usize, item: ItemId) -> Option<bool> {
    // A bound book is read by eye, and by light enough to see by (#1772). The other media are
    // read on their own terms.
    let by_eye = {
        let h = &w.meta.lives.as_ref()?.archives;
        let &index = h.copies.get(&item)?;
        h.works[index].medium == Medium::Book
    };
    let sees = !by_eye
        || (has_eyes_to_read(&w.agents[i]) && !crate::underground::dark(w, w.agents[i].pos));
    let h = &mut w.meta.lives.as_mut()?.archives;
    let &index = h.copies.get(&item)?;
    let b = &mut h.works[index];
    let a = &mut w.agents[i];
    let who = a.id;
    let tick = w.meta.tick;
    let Some(it) = w.items.iter().find(|it| it.id == item && it.count > 0) else {
        return Some(false);
    };
    let present = match it.place {
        ItemPlace::Ground(p) => {
            p.dist(a.pos) <= 1 && crate::mind::perception::can_see(&w.grid, a.pos, p)
        }
        ItemPlace::Held(id) | ItemPlace::Carried(id) => id == who,
    };
    let key = 0x5700_0000 | (item.0 & 0x00ff_ffff);
    // Nothing is learned from a page one cannot see: no attempt is counted, and they leave it for
    // some hours (as one who failed does) rather than try again at once.
    if present && !sees && a.alive && !a.is_child(tick) {
        a.work_cooldowns.insert(key, tick + 6 * TICKS_PER_HOUR);
        return Some(false);
    }
    if !present
        || a.work_cooldowns
            .get(&key)
            .is_some_and(|until| *until > tick)
        || !a.alive
        || a.is_child(tick)
        || a.techniques.knows(b.technique)
        || !w
            .reservations
            .is_free_for(crate::work::ResKey::Item(item), who)
    {
        return Some(false);
    }
    let attempts = h.readings.entry(who).or_default().entry(index).or_default();
    *attempts = attempts.saturating_add(1);
    let skill = a.skills.level(Skill::Crafting);
    let difficulty = b.medium.difficulty()
        + u16::from(b.clarity < 50)
        + u16::from(it.story.as_ref().is_some_and(|s| s.wear < 0.5));
    let understanding =
        (*attempts).saturating_add((skill / 4.0) as u16 + u16::from(a.traits.has(Trait::Curious)));
    let danger = b.sealed && b.released.is_none() && !a.techniques.knows(Technique::ThinLore);
    let declines = danger && a.traits.has(Trait::Cautious);
    let success = understanding >= difficulty && !declines && (!danger || *attempts > 1);
    let at = a.pos;
    let what = b.title();
    let site = b
        .era
        .map(|e| h.eras[e].name.clone())
        .unwrap_or_else(|| "the settlement".into());
    let origin = format!("{} of {site}", what);
    if success {
        a.techniques.learn_from(
            b.technique,
            Learned::Studied,
            b.clarity as f32 * 0.004,
            tick,
            &origin,
        );
        h.sources.entry(who).or_default().insert(b.technique, index);
    } else {
        a.work_cooldowns.insert(key, tick + 6 * TICKS_PER_HOUR);
    }
    w.events.push(
        tick,
        Some(at),
        if success {
            Severity::Notable
        } else {
            Severity::Minor
        },
        EventKind::Studied {
            agent: who,
            what,
            site,
            learned: b.technique.name().to_owned(),
            success,
        },
    );
    if danger && *attempts == 1 {
        w.events.push(
            tick,
            Some(at),
            Severity::Notable,
            EventKind::Chose {
                agent: who,
                what: "paused at a warning seal".into(),
                because: "the crystal answered from within".into(),
            },
        );
    }
    if success && danger {
        let name = format!("The Echo of {}", b.author);
        let pos = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(x, y)| at.offset(x, y, 0))
            .find(|&p| {
                w.grid.in_bounds(p)
                    && w.grid.walkable(p)
                    && !w.agents.iter().any(|o| o.alive && o.pos == p)
            });
        if let Some(p) = pos {
            let id = w.spawn_agent(Species::Crawler, p);
            w.agents.last_mut().unwrap().name = name.clone();
            w.meta.lives.as_mut().unwrap().archives.works[index].released = Some(id);
            w.events.push(
                tick,
                Some(p),
                Severity::Notable,
                EventKind::Chose {
                    agent: who,
                    what: format!("released {name}"),
                    because:
                        "finished deciphering a sealed crystal without understanding the crossing"
                            .into(),
                },
            );
        }
    }
    Some(success)
}

pub fn step(w: &mut World) {
    let now = w.meta.tick;
    if w.meta.lives.is_none() || now % TICKS_PER_DAY != 16 * TICKS_PER_HOUR {
        return;
    }
    for i in 0..w.agents.len() {
        let a = &w.agents[i];
        if !crate::families::present(a)
            || a.is_child(now)
            || !a.activity.is_free_to_walk_off()
            || a.needs.thirst < 0.4
            || a.needs.rest < 0.4
            || a.needs.hunger < 0.45
        {
            continue;
        }
        let h = &w.meta.lives.as_ref().unwrap().archives;
        let Some(know) = a
            .techniques
            .list
            .iter()
            .filter(|k| {
                k.wins >= 6
                    && k.skill >= 0.5
                    && !h
                        .works
                        .iter()
                        .rev()
                        .take_while(|b| b.writer.is_some())
                        .any(|b| b.writer == Some(a.id) && b.technique == k.technique)
            })
            .max_by_key(|k| k.wins)
        else {
            continue;
        };
        let who = a.id;
        let eager =
            a.traits.has(Trait::Curious) || a.traits.has(Trait::Sociable) || !a.children.is_empty();
        if !eager && know.wins < 15 {
            continue;
        }
        let at = a.pos;
        let Some(clay) = w
            .items
            .iter()
            .find(|it| {
                it.kind == ItemKind::Clay
                    && it.count > 0
                    && it.kept_by.is_none()
                    && matches!(it.place,ItemPlace::Ground(p) if p.dist(at)<=1 && crate::mind::perception::can_see(&w.grid,at,p))
                    && w.reservations.holder(crate::work::ResKey::Item(it.id)).is_none()
            })
            .map(|it| it.id)
        else {
            continue;
        };
        let mut book = Work {
            author: a.name.clone(),
            writer: Some(who),
            teacher: h
                .sources
                .get(&who)
                .and_then(|s| s.get(&know.technique))
                .copied(),
            era: None,
            medium: Medium::Tablet,
            technique: know.technique,
            made: now,
            trials: u32::from(know.wins) + u32::from(know.losses),
            wins: know.wins.into(),
            clarity: (know.skill * 80.0 + a.skills.level(Skill::Social)) as u8,
            item: None,
            sealed: false,
            released: None,
        };
        if !w.consume_item(clay, 1, "tablet") {
            continue;
        }
        w.agents[i].needs.rest -= 0.05;
        place(w, &mut book, at, "Recorded from personal practice".into());
        w.events.push(
            now,
            Some(at),
            Severity::Notable,
            EventKind::Chose {
                agent: who,
                what: format!("inscribed {}", book.title()),
                because: format!("wanted to preserve {} successful trials", book.wins),
            },
        );
        let h = &mut w.meta.lives.as_mut().unwrap().archives;
        h.copies.insert(book.item.unwrap(), h.works.len());
        h.works.push(book);
    }
}

pub fn page(w: &World, target: &str) -> String {
    let Some(l) = &w.meta.lives else {
        return String::new();
    };
    let h = &l.archives;
    let mut text = format!(
        "[b]Earlier ages[/b]   ·   {} years   ·   {} recorded works\n\n",
        h.years,
        h.works.len()
    );
    if let Some(b) = target
        .strip_prefix("work:")
        .and_then(|n| n.parse::<usize>().ok())
        .and_then(|n| h.works.get(n))
    {
        let _ = writeln!(
            text,
            "[b]{}[/b]\n{}\n{}",
            b.title(),
            b.account(),
            b.era
                .map(|n| format!(
                    "{} · {} years before arrival",
                    h.eras[n].name,
                    w.meta.epoch.saturating_sub(b.made) / TICKS_PER_YEAR
                ))
                .unwrap_or_else(|| "Written since arrival".into())
        );
        if let Some(k) = b.teacher {
            let _ = writeln!(text, "Based on [url=work:{k}]{}[/url]", h.works[k].title());
        }
        text += if b.released.is_some() {
            "The seal is open."
        } else if b.sealed {
            "The author left a warning seal."
        } else {
            ""
        };
        return text;
    }
    text+="The observer can read this history. Inhabitants must find and study each surviving copy.\n\n[b]Local collection[/b]\n";
    for (item, &k) in &h.copies {
        let b = &h.works[k];
        let state = if w.items.iter().any(|it| it.id == *item && it.count > 0) {
            "survives"
        } else {
            "lost"
        };
        let _ = writeln!(text, "[url=work:{k}]{}[/url] · {state}", b.title());
    }
    text += "\n[b]Earlier societies[/b]   ·   years before arrival\n";
    let start = target
        .strip_prefix("archives:")
        .and_then(|n| n.parse::<usize>().ok())
        .unwrap_or(0)
        .min(h.eras.len());
    for e in h.eras.iter().skip(start).take(32) {
        let end = e
            .end
            .as_ref()
            .map(|(year, cause)| format!("{year} · {cause}"))
            .unwrap_or_else(|| "survived into the annual record".into());
        let _ = writeln!(
            text,
            "[b]{}[/b] · region {} · {} to {end}\nScience {} · Arcana {} · {} setbacks",
            e.name, e.region, e.start, e.science, e.arcana, e.losses
        );
    }
    if start + 32 < h.eras.len() {
        let _ = writeln!(text, "[url=archives:{}]More societies[/url]", start + 32);
    }
    text
}
