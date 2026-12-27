//! A trade is backed by a real activity. A combined job keeps the two
//! competencies its holder actually practises. No catalog of pairs in a save.
use crate::agents::{Agent, Species};
use crate::events::{EventKind, Severity};
use crate::genetics::locus as L;
use crate::ids::AgentId;
use crate::mind::Skill;
use crate::structures::StructureKind as S;
use crate::work::{recipes as R, DesignationKind as K};
use crate::World;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

macro_rules! trades {
    ($($id:ident, $name:literal, $skill:ident, $cost:literal;)*) => {
        // Append only. Numeric codes are used in the stable job key.
        #[derive(Clone,Copy,Debug,PartialEq,Eq,PartialOrd,Ord,Serialize,Deserialize)]
        #[repr(u8)]
        pub enum Trade {$($id,)*}
        pub const TRADES: &[Trade] = &[$(Trade::$id,)*];
        impl Trade {
            pub fn name(self)-> &'static str {match self {$(Self::$id => $name,)*}}
            pub fn skill(self)-> Skill {match self {$(Self::$id => Skill::$skill,)*}}
            pub fn cost(self)-> u64 {match self {$(Self::$id => $cost,)*}}
        }
    }
}
trades! {
    Mason,"Mason",Construction,5;
    Framer,"Framer",Construction,4;
    Joiner,"Joiner",Construction,4;
    Paver,"Paver",Construction,3;
    Roofer,"Roofer",Construction,5;
    Stairwright,"Stairwright",Construction,6;
    Snow,"Roof clearer",Construction,3;
    Well,"Well builder",Construction,6;
    Shoring,"Tunnel shorer",Construction,6;
    Hearth,"Hearth setter",Construction,4;
    Shelter,"Shelter builder",Construction,4;
    Millwright,"Workshop builder",Construction,6;
    Fitter,"Furnisher",Construction,4;
    Shrine,"Shrine builder",Construction,6;
    Logger,"Forester",Construction,4;
    Miner,"Miner",Mining,4;
    Shaft,"Shaft sinker",Mining,6;
    Excavator,"Earthworker",Mining,3;
    Canal,"Canal digger",Mining,5;
    Seeder,"Sower",Farming,3;
    Reaper,"Reaper",Farming,3;
    Weeder,"Crop tender",Farming,3;
    Porter,"Porter",Hauling,4;
    Cook,"Cook",Cooking,4;
    Hunter,"Tracker",Animals,6;
    Medic,"Field medic",Cooking,6;
    Brigade,"Fire tender",Hauling,5;
    Water,"Water carrier",Hauling,3;
    Engraver,"Engraver",Construction,6;
    Fisher,"Fisher",Animals,4;
    Keeper,"Animal keeper",Animals,5;
    Repair,"Repairer",Construction,5;
    Steward,"Housekeeper",Hauling,3;
    Scholar,"Researcher",Construction,7;
    Saw,"Sawyer",Crafting,3;
    Smelter,"Smelter",Crafting,5;
    Smith,"Smith",Crafting,6;
    Weaver,"Weaver",Crafting,4;
    Tailor,"Tailor",Crafting,4;
    Herbalist,"Apothecary",Cooking,6;
    Founder,"Alloy caster",Crafting,7;
    Potter,"Potter",Crafting,5;
    Glass,"Glassworker",Crafting,6;
    Tanner,"Tanner",Crafting,5;
    Leather,"Leatherworker",Crafting,5;
    Brewer,"Brewer",Cooking,5;
    Vintner,"Vintner",Cooking,5;
    Jeweler,"Jeweler",Crafting,7;
    Carver,"Carver",Crafting,5;
    Cutter,"Stonecutter",Construction,4;
    Cabinet,"Cabinetmaker",Crafting,5;
    Thatch,"Thatch maker",Construction,3;
    Dyer,"Dyer",Crafting,5;
    Gatherer,"Gatherer",Foraging,4;
    Speaker,"Conversationalist",Social,8;
}

pub fn trade(kind: K) -> Trade {
    use Trade::*;
    match kind {
        K::BuildWall(crate::world::Material::STONE_BLOCK) => Mason,
        K::BuildWall(_) => Framer,
        K::BuildDoor => Joiner,
        K::BuildFloor(_) => Paver,
        K::BuildRoof(_) => Roofer,
        K::Study(_) => Scholar,
        K::ClearRoof => Snow,
        K::BuildStructure(s, _) => match s {
            S::Well => Well,
            S::Support => Shoring,
            S::Hearth | S::CookingPot => Hearth,
            S::Tent | S::LeanTo | S::BarkShelter | S::Nest => Shelter,
            S::Shrine | S::WardStone => Shrine,
            S::Workbench
            | S::Loom
            | S::Anvil
            | S::CarpenterBench
            | S::Kiln
            | S::Furnace
            | S::Smelter => Millwright,
            _ => Fitter,
        },
        K::Chop => Logger,
        K::Mine => Miner,
        K::DigStairs => Shaft,
        K::Sow => Seeder,
        K::Harvest => Reaper,
        K::Haul | K::FuelHearth(_) | K::FuelLamp(_) => Porter,
        K::Cook => Cook,
        K::Hunt(_) | K::Snare => Hunter,
        K::Tend(_) | K::TakeLimb(_) | K::Unbind(_) => Medic,
        K::TakeUp(_) => Porter,
        K::Douse | K::BeatOut => Brigade,
        K::DigEarth => Excavator,
        K::Engrave => Engraver,
        K::Fish => Fisher,
        K::Tame(_) => Keeper,
        K::FetchWater => Water,
        K::BuildStairs(_) => Stairwright,
        K::DigChannel => Canal,
        K::Uproot => Weeder,
        K::Mend(_) | K::MendTool(_) => Repair,
        K::Sweep(_) => Steward,
        K::Craft(r) => match r {
            R::PLANK | R::SPLIT_FIREWOOD => Saw,
            R::COPPER_BAR | R::IRON_BAR | R::TIN_BAR | R::SILVER_BAR | R::GOLD_BAR => Smelter,
            R::CLOTH => Weaver,
            R::CLOTHES => Tailor,
            R::POULTICE => Herbalist,
            R::BRONZE => Founder,
            R::POT => Potter,
            R::GLASS => Glass,
            R::LEATHER => Tanner,
            R::LEATHER_CLOTHES => Leather,
            R::ALE => Brewer,
            R::WINE => Vintner,
            R::SILVER_RING | R::GOLD_RING => Jeweler,
            R::FEY_FIGURE | R::FEY_CARVING => Carver,
            R::DRESS_STONE => Cutter,
            R::DOOR => Cabinet,
            R::BED_FRAME | R::TABLE | R::STOOL | R::CHEST => Cabinet,
            R::THATCH => Thatch,
            R::DYED_CLOTHES => Dyer,
            _ => Smith,
        },
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub first: Trade,
    pub second: Trade,
}
impl Job {
    pub fn new(a: Trade, b: Trade) -> Self {
        Self {
            first: a.min(b),
            second: a.max(b),
        }
    }
    pub fn code(self) -> u16 {
        (self.first as u16) << 8 | self.second as u16
    }
    pub fn cost(self) -> u64 {
        self.first.cost()
            + if self.first == self.second {
                0
            } else {
                self.second.cost()
            }
    }
    pub fn name(self) -> String {
        if self.first == self.second {
            self.first.name().into()
        } else {
            format!("{} / {}", self.first.name(), self.second.name())
        }
    }
    pub fn uses(self, t: Trade) -> bool {
        t == self.first || t == self.second
    }
}
pub fn jobs() -> impl Iterator<Item = Job> {
    TRADES
        .iter()
        .enumerate()
        .flat_map(|(i, &a)| TRADES[i..].iter().map(move |&b| Job::new(a, b)))
}

// Exponentially increasing costs using exact integer units of finished work.
pub fn rank(mut xp: u64, base: u64) -> (u32, u64, u64) {
    let (mut level, mut cost) = (1, base.max(1));
    while xp >= cost {
        xp -= cost;
        level += 1;
        cost = cost.saturating_mul(2);
    }
    (level, xp, cost)
}

pub struct Path {
    pub name: &'static str,
    pub focus: Skill,
    exceptional: [usize; 2],
    pub branches: [(Skill, &'static str); 2],
}
use Skill::*;
macro_rules! path {
    ($n:literal,$s:ident,$a:ident,$b:ident,$t:ident,$x:literal,$u:ident,$y:literal) => {
        Path {
            name: $n,
            focus: $s,
            exceptional: [L::$a, L::$b],
            branches: [($t, $x), ($u, $y)],
        }
    };
}
pub const PATHS: &[Path] = &[
    path!(
        "Runewright",
        Construction,
        APT_CRAFT,
        DRIVE,
        Crafting,
        "Glyph architect",
        Mining,
        "Deep warder"
    ),
    path!(
        "Geomancer",
        Mining,
        APT_CRAFT,
        HARDINESS,
        Construction,
        "Stone shaper",
        Foraging,
        "Vein reader"
    ),
    path!(
        "Artificer",
        Crafting,
        APT_CRAFT,
        CURIOSITY,
        Construction,
        "Automatist",
        Cooking,
        "Alchemist"
    ),
    path!(
        "Lifebinder",
        Cooking,
        APT_HEARTH,
        CALM,
        Foraging,
        "Green healer",
        Crafting,
        "Biochemist"
    ),
    path!(
        "Verdant sage",
        Farming,
        APT_FIELD,
        DRIVE,
        Animals,
        "Grove keeper",
        Crafting,
        "Seed engineer"
    ),
    path!(
        "Beast whisperer",
        Animals,
        APT_FIELD,
        CALM,
        Social,
        "Pack envoy",
        Farming,
        "Beast tender"
    ),
    path!(
        "Wayfinder",
        Foraging,
        APT_FIELD,
        CURIOSITY,
        Mining,
        "Surveyor",
        Animals,
        "Trail warden"
    ),
    path!(
        "Flux runner",
        Hauling,
        APT_HEARTH,
        HARDINESS,
        Construction,
        "Rig engineer",
        Social,
        "Relay officer"
    ),
    path!(
        "Psion",
        Social,
        APT_SOCIAL,
        SOCIABILITY,
        Cooking,
        "Empath",
        Crafting,
        "Mindweaver"
    ),
];

impl Path {
    pub fn exceptional(&self, a: &Agent) -> bool {
        a.genome.loci[self.exceptional[0]] >= 244 && a.genome.loci[self.exceptional[1]] >= 224
    }
}
#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Career {
    pub work: BTreeMap<Trade, u64>,
    recent: Vec<Trade>,
    pub job: Option<Job>,
    last_conversation: Option<u64>,
    #[serde(default)]
    deliveries: u8,
    pub xp: BTreeMap<u16, u64>,
    pub class: Option<u8>,
    pub class_xp: u64,
    pub branch: Option<u8>,
    pub branch_xp: u64,
    // Credit the fractional extra work without rounding every small advantage up.
    progress: u32,
}
impl Career {
    fn practice(&self, s: Skill) -> u64 {
        self.work
            .iter()
            .filter(|(t, _)| t.skill() == s)
            .map(|(_, n)| *n)
            .sum()
    }
    fn preferred(&self, a: &Agent) -> Option<Job> {
        let mut counts = BTreeMap::<Trade, u32>::new();
        for &t in &self.recent {
            *counts.entry(t).or_default() += 1;
        }
        let mut choices: Vec<_> = counts.into_iter().filter(|(_, n)| *n >= 3).collect();
        choices.sort_by(|(t, n), (u, m)| {
            m.cmp(n)
                .then_with(|| {
                    a.skills
                        .level(u.skill())
                        .total_cmp(&a.skills.level(t.skill()))
                })
                .then_with(|| t.cmp(u))
        });
        let first = choices.first()?.0;
        Some(Job::new(first, choices.get(1).map_or(first, |x| x.0)))
    }
    pub fn record(&mut self, a: &Agent, now: u64, t: Trade) -> Option<(String, String)> {
        if !a.alive || a.species != Species::Person || a.is_child(now) {
            return None;
        }
        *self.work.entry(t).or_default() += 1;
        if self.recent.len() >= 32 {
            self.recent.remove(0);
        }
        self.recent.push(t);
        let prior = self.job;
        self.job = self.preferred(a);
        let applied = self.job.filter(|j| j.uses(t)).unwrap_or(Job::new(t, t));
        *self.xp.entry(applied.code()).or_default() += 1;
        let new_job = self.job.filter(|job| Some(*job) != prior);
        let mut promotion = None;
        if self.class.is_none() {
            // The inhabitant's own history breaks ties between eligible paths.
            let best = PATHS
                .iter()
                .enumerate()
                .filter(|(_, p)| {
                    p.exceptional(a)
                        && self.practice(p.focus) >= 8
                        && a.skills.level(p.focus) >= 4.0
                })
                .max_by_key(|(_, p)| self.practice(p.focus));
            if let Some((i, p)) = best {
                self.class = Some(i as u8);
                promotion = Some((
                    format!("became a {}", p.name),
                    format!(
                        "exceptional aptitude and sustained practice in {:?}",
                        p.focus
                    ),
                ));
            }
        }
        if let Some(path) = self.class.and_then(|k| PATHS.get(k as usize)) {
            if t.skill() == path.focus {
                self.class_xp += 1;
            }
            if self.branch.is_none() && self.class_xp >= 6 {
                if let Some((k, (skill, name))) = path
                    .branches
                    .iter()
                    .enumerate()
                    .filter(|(_, (s, _))| self.practice(*s) >= 5 && a.skills.level(*s) >= 3.0)
                    .max_by_key(|(_, (s, _))| self.practice(*s))
                {
                    self.branch = Some(k as u8);
                    promotion = Some((
                        format!("specialized as a {name}"),
                        format!("combined {:?} with {skill:?}", path.focus),
                    ));
                }
            }
            if self
                .branch
                .and_then(|b| path.branches.get(b as usize))
                .is_some_and(|(s, _)| *s == t.skill())
            {
                self.branch_xp += 1;
            }
        }
        // One contribution can cross both thresholds. Keep one event (and one
        // credit), but preserve the occupation alongside the specialist reason.
        match (new_job, promotion) {
            (None, change) => change,
            (Some(job), None) => Some((
                format!("took up the work of a {}", job.name()),
                "returned to that work repeatedly".to_string(),
            )),
            (Some(job), Some((what, because))) => Some((
                format!("took up {} through repeated work and {what}", job.name()),
                because,
            )),
        }
    }

    fn bonus(&self, a: &Agent, t: Trade) -> u32 {
        let mut points = 0;
        if let Some(j) = self.job.filter(|j| j.uses(t)) {
            points += 5 + rank(*self.xp.get(&j.code()).unwrap_or(&0), j.cost())
                .0
                .min(10);
        }
        if let Some(p) = self.class.and_then(|k| PATHS.get(k as usize)) {
            if a.skills.level(p.focus) < 3.0 {
                return points;
            }
            if p.focus == t.skill() {
                points += 8 + rank(self.class_xp, 12).0.min(10);
            }
            if self
                .branch
                .and_then(|b| p.branches.get(b as usize))
                .is_some_and(|(s, _)| *s == t.skill())
            {
                points += 6 + rank(self.branch_xp, 8).0.min(10);
            }
        }
        points
    }
    pub fn describe(&self) -> String {
        let mut s = String::new();
        if let Some(j) = self.job {
            let (l, x, b) = rank(*self.xp.get(&j.code()).unwrap_or(&0), j.cost());
            s += &format!("{}   ·   Lv {l}   ·   {x}/{b} XP", j.name());
        } else {
            s += "Exploring trades";
        }
        if let Some(c) = self.class.and_then(|k| PATHS.get(k as usize)) {
            s += &format!(
                "\n{}   ·   Lv {}   ·   {} XP",
                c.name,
                rank(self.class_xp, 12).0,
                self.class_xp
            );
            if let Some((_, name)) = self.branch.and_then(|b| c.branches.get(b as usize)) {
                s += &format!("   /   {name}   ·   Lv {}", rank(self.branch_xp, 8).0);
            }
        }
        s
    }
    pub fn potential(&self, a: &Agent) -> String {
        let mut s = self.describe();
        if let Some(p) = self.class.and_then(|id| PATHS.get(id as usize)) {
            if a.skills.level(p.focus) < 3.0 {
                s += " · dormant";
            }
            if self.branch.is_none() {
                for (skill, name) in p.branches {
                    s += &format!(
                        "\n{name} · {skill:?} {:.1}/3 · {} of 5 tasks",
                        a.skills.level(skill),
                        self.practice(skill).min(5)
                    );
                }
            }
        } else {
            for p in PATHS.iter().filter(|p| p.exceptional(a)) {
                s += &format!(
                    "\n{} potential · {:?} {:.1}/4 · {} of 8 tasks",
                    p.name,
                    p.focus,
                    a.skills.level(p.focus),
                    self.practice(p.focus).min(8)
                );
            }
        }
        s
    }
}

#[derive(Clone, Default, Debug, Serialize, Deserialize)]
pub struct Lives {
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub lineage: BTreeMap<AgentId, crate::lineage::Lineage>,
    /// One record per skill observed in childhood. Learned, never transmitted at birth.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub observations: BTreeMap<AgentId, BTreeMap<Skill, crate::systems::childhood::Practice>>,
    pub careers: BTreeMap<AgentId, Career>,
    #[serde(default)]
    pub archives: crate::archives::Archives,
    pub expecting: Vec<crate::families::Pregnancy>,
}
pub fn credit(w: &mut World, i: usize, t: Trade) {
    let Some(lives) = &mut w.meta.lives else {
        return;
    };
    let a = &w.agents[i];
    if a.species != Species::Person || !a.alive || a.is_child(w.meta.tick) {
        return;
    }
    // Hauling practises for 0.02 hours per pickup. Group six successful
    // drops (0.12 hours) into about one gathering session (8/60 hours).
    // A partial delivery round persists across job changes and saves.
    if t == Trade::Porter {
        let c = lives.careers.entry(a.id).or_default();
        c.deliveries = c.deliveries.saturating_add(1);
        if c.deliveries < 6 {
            return;
        }
        c.deliveries = 0;
    }
    // Rapid back-and-forth conversation should not drown out a day's work.
    if t == Trade::Speaker {
        let c = lives.careers.entry(a.id).or_default();
        if c.last_conversation
            .is_some_and(|last| w.meta.tick.saturating_sub(last) < crate::time::TICKS_PER_DAY)
        {
            return;
        }
        c.last_conversation = Some(w.meta.tick);
    }
    let id = a.id;
    let c = lives.careers.entry(id).or_default();
    let change = c.record(a, w.meta.tick, t);
    crate::development::credit(&mut w.agents[i], c, w.meta.tick, t);
    let a = &w.agents[i];
    if let Some((what, because)) = change {
        w.events.push(
            w.meta.tick,
            Some(a.pos),
            Severity::Notable,
            EventKind::Chose {
                agent: a.id,
                what,
                because,
            },
        );
    }
}
fn capability(a: &Agent, t: Trade) -> u32 {
    // Innate aptitude changes the rate even before a specialist emerges.
    ((a.skills.get(t.skill()).aptitude - 0.6).clamp(0.0, 0.8) * 15.0) as u32
}
pub fn fit(w: &World, i: usize, t: Trade) -> f32 {
    let Some(l) = &w.meta.lives else { return 1.0 };
    let a = &w.agents[i];
    let points = capability(a, t) + l.careers.get(&a.id).map_or(0, |c| c.bonus(a, t));
    1.0 + points as f32 / 100.0
}
pub fn extra(w: &mut World, i: usize, k: K, base: u32) -> u32 {
    let Some(l) = &mut w.meta.lives else { return 0 };
    let a = &w.agents[i];
    if a.is_child(w.meta.tick) {
        return 0;
    }
    let t = trade(k);
    let c = l.careers.entry(a.id).or_default();
    c.progress += base * (capability(a, t) + c.bonus(a, t));
    let gain = c.progress / 100;
    c.progress %= 100;
    gain
}
