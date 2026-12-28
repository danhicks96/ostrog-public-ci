//! Leadership and justice (C77, backlog 6.7 and 8.5; issues #298, #360, #281, #322).
//!
//! Leadership is granted, not held (docs/design-leadership.md): someone who sees a person do a
//! valued deed credits them with deference in that deed's domain, and it fades. A community
//! follows, in each domain, whoever its people defer to most, once that is enough to matter.
//! Different people can lead in different domains, and a crisis's deeds swap who is followed.
//!
//! Justice: a fight or a tantrum is an offence. Someone who saw it, or was hurt by it, accuses
//! the offender; an offence nobody saw is laid at the door of whoever the finder likes least
//! nearby, which can be wrong. Each evening the one followed in the social domain (or the
//! eldest) judges: a first offence by someone liked is pardoned, else amends are made; a third
//! fight within forty days by one the judge does not like is exile, and so is any of the gravest
//! offences (setting a fire, letting the deep's people up; #404, #322). The exiled go to a place
//! beyond the valley, which holds it against the valley. A wrong verdict costs the judge the
//! following of the wronged one's friends. Two families set against each other by the judging
//! twice within sixty days, or one of them exiled on the other's word, are in a feud (feuds.rs,
//! #404). A killing or a maiming in a fight is the gravest of all: the families are in a feud
//! at once, and the one who struck is judged for it (`struck_down`).

use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId, TilePos};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::World;
use serde::{Deserialize, Serialize};

/// The four domains a person can be followed in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Domain {
    Provision = 0,
    Protection = 1,
    Spirit = 2,
    Social = 3,
}

impl Domain {
    pub fn word(self) -> &'static str {
        match self {
            Domain::Provision => "in feeding and housing them",
            Domain::Protection => "in keeping them safe",
            Domain::Spirit => "in the rites and the unseen",
            Domain::Social => "in settling what is between people",
        }
    }
}

const ALL: [Domain; 4] = [
    Domain::Provision,
    Domain::Protection,
    Domain::Spirit,
    Domain::Social,
];

/// Deference enough, summed over a community, to be followed.
pub const FOLLOWED_AT: f32 = 1.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Accusation {
    pub by: AgentId,
    pub of: AgentId,
    /// Who really did it (the record knows; the accuser may not).
    pub truly: AgentId,
    pub what: String,
    pub at: u64,
    /// Brought in the name of a kin who is away on a journey and knows nothing of it yet
    /// (#1837): it waits for them (`judge_all`) and is on record as theirs when they are back.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waiting: bool,
    /// Evenings the accused kept away from the hearing (#204): the second is judged in absence.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub evenings: u8,
    /// Evenings nobody but the accuser could sit in judgement (#204): after the second the case
    /// lapses. Its own count, so an evening the accused came to is never held against them.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub unsat: u8,
}

fn is_zero(n: &u8) -> bool {
    *n == 0
}

/// How long a case waits for the kin who is away before it is brought anyway: a journey is days,
/// not seasons.
const WAITS_FOR_KIN: u64 = 60 * TICKS_PER_DAY;

/// Food found short in a household's chest with nobody watching (#1796): what the chest's
/// keeper has yet to find out. The record knows who really took it (`truly`); the household
/// does not, until a member comes within reach of the chest (`find_missing_food`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MissingFood {
    pub units: u32,
    pub truly: AgentId,
    pub at: TilePos,
    pub tick: u64,
}

fn idx(w: &World, id: AgentId) -> Option<usize> {
    w.agents.iter().position(|a| a.id == id && a.alive)
}

/// `who` credits `to` with deference in `d`.
pub fn credit(w: &mut World, who: usize, to: AgentId, d: Domain, amount: f32) {
    if w.agents[who].id == to {
        return;
    }
    note_repute(w, who, to, d, amount);
    let defers = &mut w.agents[who].defers;
    match defers.iter_mut().find(|x| x.0 == to) {
        Some(x) => x.1[d as usize] = (x.1[d as usize] + amount).min(3.0),
        None => {
            let mut v = [0.0; 4];
            v[d as usize] = amount;
            defers.push((to, v));
            if defers.len() > 8 {
                // Forget the one they think least of.
                let k = defers
                    .iter()
                    .enumerate()
                    .min_by(|a, b| {
                        let (sa, sb) = (a.1 .1.iter().sum::<f32>(), b.1 .1.iter().sum::<f32>());
                        sa.total_cmp(&sb)
                    })
                    .map(|x| x.0)
                    .unwrap();
                defers.remove(k);
            }
        }
    }
}

/// Most entries a person holds of what others are known for (OST-835).
pub const REPUTE_CAP: usize = 12;
/// Below this a faded entry is forgotten.
pub const REPUTE_FAINT: f32 = 0.05;

/// `who` saw `to` do something in domain `d`: they hold it, as observer-specific knowledge
/// (never world truth). Repeated deeds build the entry up to 1.
fn note_repute(w: &mut World, who: usize, to: AgentId, d: Domain, amount: f32) {
    let tick = w.meta.tick;
    let rep = &mut w.agents[who].repute;
    let add = (amount * 3.0).clamp(0.05, 0.5);
    match rep.iter_mut().find(|x| x.0 == to && x.1 == d as u8) {
        Some(x) => {
            x.2 = (x.2 + add).min(1.0);
            x.3 = tick;
        }
        None => {
            rep.push((to, d as u8, add.min(1.0), tick));
            if rep.len() > REPUTE_CAP {
                if let Some(k) = rep
                    .iter()
                    .enumerate()
                    .min_by(|a, b| a.1 .2.total_cmp(&b.1 .2))
                    .map(|x| x.0)
                {
                    rep.remove(k);
                }
            }
        }
    }
}

/// Each day what people hold of others fades, and the faint is let go.
fn fade_repute(w: &mut World) {
    // scaffold: forces daily .97 repute fade with .05 deletion threshold.
    for a in w.agents.iter_mut() {
        if a.repute.is_empty() {
            continue;
        }
        for x in a.repute.iter_mut() {
            x.2 *= 0.97;
        }
        a.repute.retain(|x| x.2 >= REPUTE_FAINT);
    }
}

/// `who` takes back deference from `to` in `d` (#297): a blessing they read was belied.
pub fn discredit(w: &mut World, who: usize, to: AgentId, d: Domain, amount: f32) {
    if let Some(x) = w.agents[who].defers.iter_mut().find(|x| x.0 == to) {
        x.1[d as usize] = (x.1[d as usize] - amount).max(0.0);
    }
}

/// Everyone of `doer`'s community awake within ten tiles, who actually had line of sight to
/// the deed, saw it (D48, #1247: a miner in the next gallery does not credit the cook).
fn witnessed(w: &mut World, doer: AgentId, d: Domain, amount: f32, also: Option<AgentId>) {
    // scaffold: forces ten-tile witness gates for leadership credit.
    let Some(i) = idx(w, doer) else { return };
    let (at, cid) = (w.agents[i].pos, w.agents[i].community);
    if cid.is_none() {
        return;
    }
    let seers: Vec<usize> = (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            k != i
                && a.alive
                && a.community == cid
                && a.pos.z == at.z
                && a.pos.dist(at) <= 10
                && !a.activity.is_asleep()
                && crate::mind::perception::has_sight(a)
                && crate::mind::perception::can_see(&w.grid, a.pos, at)
        })
        .collect();
    for k in seers {
        let more = if Some(w.agents[k].id) == also {
            2.0
        } else {
            1.0
        };
        credit(w, k, doer, d, amount * more);
    }
    // The one the deed was for credits it whether or not they were awake to see it.
    if let Some(b) = also.and_then(|b| idx(w, b)) {
        if w.agents[b].pos.dist(at) > 10 || w.agents[b].activity.is_asleep() {
            credit(w, b, doer, d, amount * 2.0);
        }
    }
}

/// The deeds of the last tick, credited by those who saw them.
pub fn observe(w: &mut World) {
    let events: Vec<EventKind> = w.last_events.iter().map(|e| e.kind.clone()).collect();
    for k in events {
        match k {
            EventKind::Built { agent, .. } => witnessed(w, agent, Domain::Provision, 0.05, None),
            EventKind::Harvested { agent, .. } => {
                witnessed(w, agent, Domain::Provision, 0.02, None)
            }
            EventKind::Cooked { agent, .. } => witnessed(w, agent, Domain::Provision, 0.03, None),
            EventKind::Hunted { agent, .. } => witnessed(w, agent, Domain::Provision, 0.1, None),
            EventKind::StoodAgainst { by, .. } => {
                for a in by {
                    witnessed(w, a, Domain::Protection, 0.4, None);
                }
            }
            EventKind::Fought { a, b } => {
                // Standing up to a stranger, not a quarrel at home.
                let stranger = |x: AgentId| {
                    w.agents
                        .iter()
                        .find(|o| o.id == x)
                        .is_some_and(|o| o.band.is_some())
                };
                if stranger(b) {
                    witnessed(w, a, Domain::Protection, 0.3, None);
                } else if stranger(a) {
                    witnessed(w, b, Domain::Protection, 0.3, None);
                }
            }
            EventKind::LaidToRest { by, .. } => witnessed(w, by, Domain::Spirit, 0.3, None),
            EventKind::Tended { healer, patient } => {
                witnessed(w, healer, Domain::Social, 0.2, Some(patient))
            }
            // #407: the cut is made at the patient's side, so those by the bed see the healer
            // save them from the rot.
            EventKind::LimbTaken { agent, by, .. } => {
                witnessed(w, by, Domain::Social, 0.3, Some(agent))
            }
            EventKind::Taught { teacher, pupil, .. } => {
                witnessed(w, teacher, Domain::Social, 0.2, Some(pupil))
            }
            EventKind::Welcomed { agent, .. } => witnessed(w, agent, Domain::Social, 0.2, None),
            _ => {}
        }
    }
}

/// Whether `k` could have seen what was done at `at` (#1765): eyes that work (a people that
/// sees, with at least one eye left) and a clear line to the spot. A settler who is blind, or
/// who stood behind stone, was near but did not see it. The dark is not weighed here.
fn could_see(w: &World, k: usize, at: TilePos) -> bool {
    use crate::body::Part;
    let a = &w.agents[k];
    a.species_def().sight_radius(1.0) > 0
        && a.body.sensory_share([Part::EYE_L, Part::EYE_R]) > 0.0
        && crate::mind::perception::line_of_sight(&w.grid, a.pos, at)
}

/// An offence: `offender` did `what` at `at`, to `victim` if anyone. Called where it happens
/// (systems/strain.rs: a fight, a tantrum).
pub fn offence(w: &mut World, offender: usize, victim: Option<AgentId>, what: &str, at: TilePos) {
    // scaffold: forces nearest eligible finder within 14 launches blame.
    // scaffold: forces without victim or witness, flat 50% return before searching for finder.
    // scaffold: forces victim, else nearest awake sighted witness within eight, supplies the accusation.
    // scaffold: forces non-fight, non-grave events use flat 35% reporting.
    let Some(cid) = w.agents[offender].community else {
        return;
    };
    let truly = w.agents[offender].id;
    let tick = w.meta.tick;
    // Not everyone makes a case of a broken stool: a third of the time for anything short of a
    // fight (C77 soaks: 240 to 475 judgements a run soured the valley into splitting).
    let mut r = crate::rng::stream(
        w.meta.seed,
        &[
            crate::rng::purpose::AGENT_SOCIAL,
            0x0FFE,
            truly.0 as u64,
            tick,
        ],
    );
    if !what.contains("fight")
        && !grave(what)
        && !crate::check::check(
            w,
            "justice.offence",
            None,
            &mut r,
            crate::check::Mode::Bool(0.35),
        )
        .passed
    {
        return;
    }
    let near = |w: &World, d: i32| -> Vec<usize> {
        (0..w.agents.len())
            .filter(|&k| {
                let a = &w.agents[k];
                k != offender
                    && a.alive
                    && a.community == Some(cid)
                    && a.pos.z == at.z
                    && a.pos.dist(at) <= d
            })
            .collect()
    };
    let seen: Vec<usize> = near(w, 8)
        .into_iter()
        .filter(|&k| !w.agents[k].activity.is_asleep() && could_see(w, k, at))
        .collect();
    let (by, of) = if let Some(v) = victim {
        (v, truly)
    } else if let Some(&k) = seen.iter().min_by_key(|&&k| (w.agents[k].pos.dist(at), k)) {
        (w.agents[k].id, truly)
    } else {
        // Nobody saw: half the time whoever finds it lays it on the one near they like least
        // (D48, lay_blame below).
        if crate::check::check(
            w,
            "justice.offence.2",
            None,
            &mut r,
            crate::check::Mode::Bool(0.5),
        )
        .passed
        {
            return;
        }
        let around = near(w, 14);
        let Some(&f) = around
            .iter()
            .min_by_key(|&&k| (w.agents[k].pos.dist(at), k))
        else {
            return;
        };
        let finder = w.agents[f].id;
        lay_blame(w, finder, truly, what, at);
        return;
    };
    accuse(w, cid, by, of, truly, what, at);
}

/// D48: with no witness, the one who finds a wrong (`finder`, standing at `at`) lays it on
/// whoever of their community on the offence's own level and within 14 tiles they like least
/// (#2011) — not necessarily `truly`, who really did it. Used by `offence`'s nobody-saw branch
/// and by a household keeper who finds food short in the chest (#1796). Does not re-check
/// `truly`'s whereabouts: call this only where the caller has already ruled out a witness, since
/// it never counts the finder as one (that is `offence`'s `seen` test, which this intentionally
/// skips).
///
/// The one blamed is accused as usual (`accuse`), and the finder's opinion of them alone
/// sours: `relate(blamed, -0.3)` and a `Hardship` memory of them. The finder's opinion of
/// `truly` (the real offender) never moves here unless `truly` is the one blamed.
pub fn lay_blame(
    w: &mut World,
    finder: AgentId,
    truly: AgentId,
    what: &str,
    at: TilePos,
) -> Option<AgentId> {
    let fi = idx(w, finder)?;
    let cid = w.agents[fi].community?;
    // Only someone on the offence's own level can be blamed (#2011): `dist` charges four a level,
    // so a member three levels down is inside the reach, and the witness, finder and
    // missing-food searches all stay on the level.
    let suspects: Vec<usize> = (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive
                && a.community == Some(cid)
                && a.id != finder
                && a.pos.z == at.z
                && a.pos.dist(at) <= 14
        })
        .collect();
    let &s = suspects.iter().min_by(|&&x, &&y| {
        let (ox, oy) = (
            w.agents[fi].opinion_of(w.agents[x].id),
            w.agents[fi].opinion_of(w.agents[y].id),
        );
        ox.total_cmp(&oy).then(x.cmp(&y))
    })?;
    let blamed = w.agents[s].id;
    let tick = w.meta.tick;
    let ev = accuse(w, cid, finder, blamed, truly, what, at);
    w.agents[fi].remember(
        tick,
        crate::mind::MemKind::Hardship,
        crate::mind::Subject::Person(blamed),
        -0.4,
        0.5,
        ev,
    );
    w.agents[fi].relate(blamed, -0.3, 0.1, tick);
    Some(blamed)
}

/// A household keeper's chest is short by `units`: nobody saw who took it (#1796). Recorded on
/// `cid`'s community (the household is not yet its own record; the whole settlement stands in
/// for it) against the real taker `truly`, capped at the last 4 unfound shortages.
pub fn report_missing_food(
    w: &mut World,
    cid: CommunityId,
    truly: AgentId,
    units: u32,
    at: TilePos,
) {
    let tick = w.meta.tick;
    let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) else {
        return;
    };
    c.missing_food.push(MissingFood {
        units,
        truly,
        at,
        tick,
    });
    if c.missing_food.len() > 4 {
        c.missing_food.remove(0);
    }
}

/// An unfound shortage older than this many ticks is given up on (#1796): nobody checked the
/// chest in time to ever lay blame for it.
const MISSING_FOOD_STALE: u64 = 10 * TICKS_PER_DAY;

/// A member of a household standing this close to its chest, awake, can find it short (#1796).
const MISSING_FOOD_FIND_RANGE: i32 = 3;

/// Once a day: any community member who comes within reach of a chest with an unfound shortage
/// finds it short and lays blame by D48's rule (#1796), as its own entry rather than through
/// `offence` (whose `seen` test would count the finder standing at the chest as a witness and
/// correctly name the true taker — see `lay_blame`'s doc comment).
pub fn find_missing_food(w: &mut World) {
    // scaffold: forces missing-food suspicion expires after ten days, finder within three.
    let tick = w.meta.tick;
    let cids: Vec<CommunityId> = w.communities.iter().map(|c| c.id).collect();
    for cid in cids {
        let Some(c) = w.communities.iter().find(|c| c.id == cid) else {
            continue;
        };
        if c.missing_food.is_empty() {
            continue;
        }
        let entries = c.missing_food.clone();
        let mut kept = Vec::new();
        for entry in entries {
            if tick.saturating_sub(entry.tick) > MISSING_FOOD_STALE {
                continue;
            }
            let found = (0..w.agents.len()).find(|&k| {
                let a = &w.agents[k];
                a.alive
                    && a.community == Some(cid)
                    && a.pos.z == entry.at.z
                    && a.pos.dist(entry.at) <= MISSING_FOOD_FIND_RANGE
                    && !a.activity.is_asleep()
            });
            match found {
                Some(k) => {
                    let finder = w.agents[k].id;
                    lay_blame(w, finder, entry.truly, "missing food", entry.at);
                }
                None => kept.push(entry),
            }
        }
        if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
            c.missing_food = kept;
        }
    }
}

/// #322: letting the deep's people up through a way down (societies.rs). Always taken up, and
/// a conviction is exile.
pub const DEEP_GATE: &str = "let the deep's people up";
/// #404: setting a fire in a rage (systems/strain.rs). Always taken up, and a conviction is exile.
pub const ARSON: &str = "setting a fire";

/// #404: a death from a wound struck in a fight (systems/health.rs). Always taken up, and a
/// conviction is exile.
pub const KILLING: &str = "a killing";
/// #404: a limb lost to a wound struck in a fight. Always taken up, and a conviction is exile.
pub const MAIMING: &str = "maiming";

/// The gravest offences: always taken up, and a conviction is exile, liked or not (#322, #404).
pub fn grave(what: &str) -> bool {
    // scaffold: forces deep gate, arson, killing and maiming form a universal grave list.
    what == DEEP_GATE || what == ARSON || what == KILLING || what == MAIMING
}

/// `victim` dies (`lost` None) or loses the part `lost` of a wound `striker` gave them in a fight
/// between people of the valley (systems/health.rs; #404). Called while the dead are still
/// living, so their kin can be found. On record; the two families are in a feud at once
/// (feuds.rs); and it is taken up for the evening's judging: the dead's nearest kin accuses, or
/// failing kin the one they named before they died; the maimed accuse for themselves. Where the
/// dead's kin are all away on a journey the case waits for the first of them to be back (#1837).
pub fn struck_down(w: &mut World, striker: AgentId, victim: AgentId, lost: Option<&str>) {
    let tick = w.meta.tick;
    let of_valley =
        |a: &crate::agents::Agent| a.species == crate::agents::Species::Person && a.band.is_none();
    let Some(si) = w.agents.iter().position(|a| a.id == striker) else {
        return;
    };
    let Some(vi) = w.agents.iter().position(|a| a.id == victim) else {
        return;
    };
    if striker == victim || !of_valley(&w.agents[si]) || !of_valley(&w.agents[vi]) {
        return;
    }
    let at = w.agents[vi].pos;
    match lost {
        None => w.events.push(
            tick,
            Some(at),
            Severity::Major,
            EventKind::Killing {
                agent: victim,
                by: striker,
            },
        ),
        Some(part) => w.events.push(
            tick,
            Some(at),
            Severity::Major,
            EventKind::Maiming {
                agent: victim,
                by: striker,
                part: part.to_string(),
            },
        ),
    };
    // The dead hold no feud: one is taken up only when they leave kin in the valley, those
    // away on a journey among them (#1837), as `feuds::grievance` counts them.
    let kin_left = lost.is_some()
        || crate::feuds::kin(w, victim)
            .iter()
            .any(|k| *k != victim && crate::feuds::here(w, *k));
    let cid = w.agents[vi].community.or(w.agents[si].community);
    if let (Some(cid), true) = (cid, kin_left) {
        crate::feuds::grievance(w, cid, striker, victim, true);
    }
    // Judged where the one who struck lives, if they are still of a community.
    let (Some(scid), true) = (w.agents[si].community, w.agents[si].alive) else {
        return;
    };
    let what = if lost.is_some() { MAIMING } else { KILLING };
    let kin: Vec<AgentId> = match lost {
        Some(_) => Vec::new(),
        None => crate::feuds::kin(w, victim)
            .into_iter()
            .filter(|k| *k != victim && *k != striker)
            .collect(),
    };
    let nearest = kin
        .iter()
        .filter_map(|k| w.agents.iter().find(|a| a.id == *k && a.alive))
        .filter(|a| a.community.is_some())
        .min_by_key(|a| (a.pos.dist(at), a.id))
        .map(|a| a.id);
    // Kin who are all away cannot bring it that evening, and know nothing of it: the case waits
    // for the first of them to be back. It is never brought in the dead's own name while they
    // have kin (#1837).
    let away = kin
        .iter()
        .copied()
        .filter(|k| crate::feuds::here(w, *k))
        .min();
    match (lost, nearest, away) {
        (None, None, Some(by)) => {
            if let Some(c) = w.communities.iter_mut().find(|c| c.id == scid) {
                c.accused.push(Accusation {
                    by,
                    of: striker,
                    truly: striker,
                    what: what.to_string(),
                    at: tick,
                    waiting: true,
                    evenings: 0,
                    unsat: 0,
                });
            }
        }
        _ => {
            let by = match lost {
                Some(_) => victim,
                None => nearest.unwrap_or(victim),
            };
            accuse(w, scid, by, striker, striker, what, at);
        }
    }
}

/// `by` accuses `of` of `what` (done in truth by `truly`): on the community's list for the
/// evening's judging, and on record.
pub fn accuse(
    w: &mut World,
    cid: CommunityId,
    by: AgentId,
    of: AgentId,
    truly: AgentId,
    what: &str,
    at: TilePos,
) -> Option<crate::ids::EventId> {
    let tick = w.meta.tick;
    if by == of {
        return None;
    }
    if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
        c.accused.push(Accusation {
            by,
            of,
            truly,
            what: what.to_string(),
            at: tick,
            waiting: false,
            evenings: 0,
            unsat: 0,
        });
    }
    Some(w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::Accused {
            by,
            of,
            what: what.to_string(),
        },
    ))
}

/// Once a day: deference fades and the followed are worked out; at six in the evening the
/// day's accusations are judged.
pub fn step(w: &mut World) {
    // scaffold: forces follow at hour 17 plus 300 ticks, hearings each quarter hour from 18:30 to 21:00, midnight repute and missing food.
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY == 17 * TICKS_PER_HOUR + 300 {
        follow(w);
    }
    // #204: a hearing is people being there. At six the judge, the accused and the accuser walk
    // to the hearth; from half past six to nine, every quarter hour, a case is judged once the
    // judge and the accused both stand there; the second evening the accused keeps away, it is
    // judged without them.
    let in_day = tick % TICKS_PER_DAY;
    if in_day == 18 * TICKS_PER_HOUR {
        hearing_gather(w);
    }
    let first = 18 * TICKS_PER_HOUR + HEARING_FIRST;
    let last = 21 * TICKS_PER_HOUR;
    if (first..=last).contains(&in_day) && (in_day - first).is_multiple_of(HEARING_EVERY) {
        if in_day != last {
            // Anyone who has since eaten, drunk or got up is called again.
            hearing_gather(w);
        }
        judge_all(w, in_day == last);
    }
    if tick.is_multiple_of(TICKS_PER_DAY) {
        fade_repute(w);
        find_missing_food(w);
    }
}

fn follow(w: &mut World) {
    // scaffold: forces domain follow threshold 1.0.
    // scaffold: forces deference multiplied by .95, total at most .01 removed.
    let tick = w.meta.tick;
    for a in w.agents.iter_mut() {
        for x in a.defers.iter_mut() {
            for v in x.1.iter_mut() {
                *v *= 0.95;
            }
        }
        a.defers.retain(|x| x.1.iter().sum::<f32>() > 0.01);
    }
    let cids: Vec<CommunityId> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| c.id)
        .collect();
    for cid in cids {
        let mut sums: std::collections::BTreeMap<AgentId, [f32; 4]> = Default::default();
        for a in w
            .agents
            .iter()
            .filter(|a| a.alive && a.community == Some(cid))
        {
            for (to, v) in &a.defers {
                let e = sums.entry(*to).or_insert([0.0; 4]);
                for d in 0..4 {
                    e[d] += v[d];
                }
            }
        }
        for d in ALL {
            let best = sums
                .iter()
                .filter(|(id, v)| {
                    v[d as usize] >= FOLLOWED_AT
                        && w.agents
                            .iter()
                            .any(|a| a.id == **id && a.alive && a.community == Some(cid))
                })
                .max_by(|a, b| {
                    a.1[d as usize]
                        .total_cmp(&b.1[d as usize])
                        .then(b.0.cmp(a.0))
                })
                .map(|(id, _)| *id);
            let c = w.communities.iter_mut().find(|c| c.id == cid).unwrap();
            if c.leaders[d as usize] != best {
                c.leaders[d as usize] = best;
                if let Some(agent) = best {
                    let at = w.agents.iter().find(|a| a.id == agent).map(|a| a.pos);
                    w.events.push(
                        tick,
                        at,
                        Severity::Notable,
                        EventKind::Followed {
                            agent,
                            domain: d.word().to_string(),
                        },
                    );
                }
            }
        }
    }
}

/// Who judges in `cid`: the one followed in the social domain, else the eldest adult; never
/// the accused.
fn judge_of(w: &World, cid: CommunityId, not: AgentId) -> Option<usize> {
    // scaffold: forces social leader judges, else oldest eligible adult, with ID tie resolution.
    let c = w.communities.iter().find(|c| c.id == cid)?;
    if let Some(l) = c.leaders[Domain::Social as usize].filter(|l| *l != not) {
        if let Some(i) = idx(w, l).filter(|&i| w.agents[i].community == Some(cid)) {
            return Some(i);
        }
    }
    let tick = w.meta.tick;
    (0..w.agents.len())
        .filter(|&k| {
            let a = &w.agents[k];
            a.alive && a.community == Some(cid) && a.id != not && !a.is_child(tick)
        })
        .max_by_key(|&k| {
            (
                w.agents[k].age_years(tick),
                std::cmp::Reverse(w.agents[k].id),
            )
        })
}

/// Half past six: the first quarter hour a hearing may be given, once those it needs are there.
const HEARING_FIRST: u64 = TICKS_PER_HOUR / 2;
/// How often, to nine, a hearing is tried.
const HEARING_EVERY: u64 = TICKS_PER_HOUR / 4;
/// How near the hearth the judge and the accused must stand for a hearing (#204).
const HEARING_NEAR: i32 = 4;
/// How near the hearth those who stand by are counted as present.
const HEARING_STANDING: i32 = 6;

/// Where a community holds its hearing: its hearth, else its home.
pub fn hearing_place(w: &World, cid: CommunityId) -> Option<TilePos> {
    crate::systems::culture::hearth_of(w, cid).or_else(|| {
        w.communities
            .iter()
            .find(|c| c.id == cid)
            .map(|c| w.grid.surface(c.home.x, c.home.y))
    })
}

/// A need so pressing that it outranks a summons: the same lines `decide` draws for breaking off
/// what one is doing (starving, parched, out on their feet, freezing asleep).
fn critical(a: &crate::agents::Agent) -> bool {
    a.needs.hunger < 0.08
        || a.needs.thirst < 0.15
        || a.needs.rest < 0.05
        || (a.needs.warmth < 0.25 && a.activity.is_asleep())
}

/// Whether `k` can be called to a hearing: of the community, not away on a band or a journey or
/// leaving, not hurt, and no need so pressing that it must come first (a summons is answered
/// until the case is judged, whatever the hour or the tiredness: #204). The accuser, who has a
/// choice, must also have food and shelter in hand.
fn can_attend(w: &World, k: usize, accuser: bool, days: f32) -> bool {
    !at_a_meal(&w.agents[k]) && could_come(w, k, accuser, days)
}

/// Eating or drinking: a reason to come a little later, not to be passed over.
fn at_a_meal(a: &crate::agents::Agent) -> bool {
    matches!(
        a.activity,
        crate::mind::Activity::Eating { .. } | crate::mind::Activity::Drinking { .. }
    )
}

/// Whether `a` is at something a summons does not outrank: sheltering from a fire or the
/// flood, keeping watch, standing against someone, tending a patient, lifting a curse or dousing
/// a fire.
fn on_duty(w: &World, a: &crate::agents::Agent) -> bool {
    use crate::mind::{Activity, Stay};
    match &a.activity {
        Activity::Staying { why, .. } => matches!(
            why,
            Stay::Sheltering
                | Stay::HigherGround
                | Stay::KeepingWatch
                | Stay::TakingCover
                | Stay::Confronting
        ),
        Activity::Working { plan } => w.designations.iter().any(|d| {
            d.id == plan.designation
                && matches!(
                    d.kind,
                    crate::work::DesignationKind::Tend(_)
                        | crate::work::DesignationKind::Douse
                        | crate::work::DesignationKind::BeatOut
                        | crate::work::DesignationKind::TakeLimb(_)
                        | crate::work::DesignationKind::Unbind(_)
                )
        }),
        _ => false,
    }
}

/// `can_attend` without the meal (true when nothing keeps them): the reasons that keep someone
/// from the hearing for the evening (hurt, away, in critical need, or at their post). A child can be accused and
/// called; only an adult can accuse.
fn could_come(w: &World, k: usize, accuser: bool, days: f32) -> bool {
    let a = &w.agents[k];
    let tick = w.meta.tick;
    a.alive
        && a.band.is_none()
        && a.caravan.is_none()
        && !a.leaving
        && !matches!(a.activity, crate::mind::Activity::Down { .. })
        && !on_duty(w, a)
        && !critical(a)
        && if accuser {
            !a.is_child(tick)
                && !a.activity.is_asleep()
                && crate::systems::decide::secured(w, a, Some(days)).all()
        } else {
            !a.body.needs_care()
        }
}

/// Six in the evening: for each community with a case waiting, the judge, the accused and the
/// accuser walk to the hearth and stand there (#204).
fn hearing_gather(w: &mut World) {
    use crate::mind::{Activity, Stay};
    let cids: Vec<CommunityId> = w.communities.iter().map(|c| c.id).collect();
    for cid in cids {
        let cases: Vec<(AgentId, AgentId)> = w
            .communities
            .iter()
            .find(|c| c.id == cid)
            .map(|c| {
                c.accused
                    .iter()
                    .filter(|a| !a.waiting)
                    .map(|a| (a.of, a.by))
                    .collect()
            })
            .unwrap_or_default();
        if cases.is_empty() {
            continue;
        }
        let Some(at) = hearing_place(w, cid) else {
            continue;
        };
        let days = crate::systems::settlement::food_days(w, cid);
        let mut called: Vec<(usize, bool)> = Vec::new();
        for (of, by) in cases {
            if let Some(j) = judge_of(w, cid, of) {
                called.push((j, false));
            }
            if let Some(i) = idx(w, of) {
                called.push((i, false));
            }
            if let Some(b) = idx(w, by) {
                called.push((b, true));
            }
        }
        called.sort();
        called.dedup();
        for (n, (k, accuser)) in called.into_iter().enumerate() {
            // scaffold: the judge and the accused are woken and sent to the hearth whatever they
            // are like or want (D140). It forces attendance, not a verdict; whether to come at all
            // is a choice for a later decision row.
            // A summons rouses a sleeper, as a cry does: it outranks the night's rest but not a
            // body that cannot do without it (`critical`).
            // Only one who can come is woken: a hurt sleeper is left to rest (checked first).
            if !accuser && could_come(w, k, false, days) && !critical(&w.agents[k]) {
                if let crate::mind::Activity::Sleeping { bed, until } = w.agents[k].activity {
                    crate::intent::failed(w, k, crate::intent::Outcome::Interrupted);
                    crate::systems::act::rise(w, k, until, bed);
                }
            }
            // Already on the way, or there.
            if matches!(
                &w.agents[k].activity,
                Activity::Going { then, .. } if matches!(**then, Activity::Staying { why: Stay::AtMeeting, .. })
            ) || matches!(
                w.agents[k].activity,
                Activity::Staying {
                    why: Stay::AtMeeting,
                    ..
                }
            ) {
                continue;
            }
            if w.agents[k].community != Some(cid)
                || (w.agents[k].pos.z == at.z && w.agents[k].pos.dist(at) <= 2)
                || !can_attend(w, k, accuser, days)
            {
                continue;
            }
            // Whatever they were at is put down properly: loose loads laid down, the job's
            // reservation let go, so another can take it.
            crate::systems::decide::leave_work(w, k);
            let (dx, dy) = [
                (0, 2),
                (2, 0),
                (0, -2),
                (-2, 0),
                (2, 2),
                (-2, 2),
                (2, -2),
                (-2, -2),
            ][n % 8];
            let spot = w.grid.surface(at.x + dx, at.y + dy);
            let spot = if w.grid.walkable(spot) { spot } else { at };
            if w.path_agent_to(k, spot) {
                w.agents[k].activity = Activity::Going {
                    to: spot,
                    then: Box::new(Activity::Staying {
                        why: Stay::AtMeeting,
                        ticks_left: 3 * TICKS_PER_HOUR as u32,
                    }),
                };
                w.agents[k].activity_ticks = 0;
            }
        }
    }
}

/// Whether `k` is awake and within `HEARING_NEAR` of `at` in the plane, no more than a step up
/// or down from it (a ledge by the fire is still the hearth).
fn standing_at(w: &World, k: usize, at: TilePos) -> bool {
    let a = &w.agents[k];
    let flat = (a.pos.x - at.x).abs().max((a.pos.y - at.y).abs());
    a.alive && !a.activity.is_asleep() && (a.pos.z - at.z).abs() <= 1 && flat <= HEARING_NEAR
}

/// Judge what is waiting: a case whose judge and accused both stand at the hearth now. At the
/// last call of an evening a case still short of them is kept to the next; the second time it is
/// judged without the accused (#204). `last` is true at that last call.
fn judge_all(w: &mut World, last: bool) {
    // scaffold: forces non-pardon imposes kin hostility toward the accuser even without personal knowledge.
    // scaffold: forces wrongful judgement imposes fixed resentment and ally response above .3.
    // scaffold: forces exile is carried out directly, true deep-gate offence also exposes society.
    // scaffold: forces amends verdict grants .2 and .3 opinion immediately.
    // scaffold: forces forty-day record, opinion sign and prior count prescribe pardon, amends or exile.
    // scaffold: forces wait up to 60 days for absent accuser on marked cases.
    let tick = w.meta.tick;
    let cids: Vec<CommunityId> = w.communities.iter().map(|c| c.id).collect();
    for cid in cids {
        let pending = std::mem::take(
            &mut w
                .communities
                .iter_mut()
                .find(|c| c.id == cid)
                .unwrap()
                .accused,
        );
        for mut acc in pending {
            if acc.waiting {
                let away = w.overworld.away.iter().any(|a| a.id == acc.by && a.alive);
                if away && tick.saturating_sub(acc.at) < WAITS_FOR_KIN {
                    // Still on the road: nothing of it is known to them yet.
                    if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
                        c.accused.push(acc);
                    }
                    continue;
                }
                // Back (or not coming back): it is brought now, in their name.
                if let Some(oi) = idx(w, acc.of) {
                    let at = w.agents[oi].pos;
                    w.events.push(
                        tick,
                        Some(at),
                        Severity::Notable,
                        EventKind::Accused {
                            by: acc.by,
                            of: acc.of,
                            what: acc.what.clone(),
                        },
                    );
                }
                acc.waiting = false;
            }
            let Some(oi) = idx(w, acc.of) else { continue };
            if w.agents[oi].community != Some(cid) {
                continue;
            }
            let Some(ji) = judge_of(w, cid, acc.of) else {
                continue;
            };
            // #204: the verdict is given where they stand, with the judge and the accused there.
            let hearth = hearing_place(w, cid).unwrap_or(w.agents[oi].pos);
            let accused_there = standing_at(w, oi, hearth);
            let mut ji = ji;
            // A judge who is also the accuser, or at their supper, is not simply replaced: the
            // first sits aside, the second is waited for (until the evening's end).
            let judge_is_accuser = w.agents[ji].id == acc.by;
            let judge_at_meal = at_a_meal(&w.agents[ji]) && !last;
            if judge_is_accuser
                || (accused_there
                    && !standing_at(w, ji, hearth)
                    && !judge_at_meal
                    && (last || !could_come(w, ji, false, 0.0)))
            {
                // The judge cannot come (hurt, away, in need, at their post), is the one
                // accusing, or has not by the evening's end: the eldest adult at the hearth who
                // is neither the accused nor the accuser sits in their place, and the accused
                // who came is not held to account for it.
                let tick = w.meta.tick;
                let stand_in = (0..w.agents.len())
                    .filter(|&k| {
                        let a = &w.agents[k];
                        k != ji
                            && a.id != acc.of
                            && a.id != acc.by
                            && a.community == Some(cid)
                            && !a.is_child(tick)
                            && standing_at(w, k, hearth)
                    })
                    .max_by_key(|&k| {
                        (
                            w.agents[k].age_years(tick),
                            std::cmp::Reverse(w.agents[k].id),
                        )
                    });
                if let Some(k) = stand_in {
                    ji = k;
                } else if judge_is_accuser {
                    // Nobody else is there to sit: an accuser is never their own judge, so the
                    // case waits for an evening when someone is; after a second such evening it
                    // lapses, with a line in the record, and no one is held to account. An
                    // evening the accused could not have come to anyway is not one of the two.
                    // scaffold: two evenings with nobody to sit let any case go, a killing the
                    // same as a stolen meal, until people weigh what was done.
                    if last && (accused_there || can_attend(w, oi, false, 0.0)) {
                        acc.unsat += 1;
                    }
                    if acc.unsat >= 2 {
                        w.events.push(
                            tick,
                            Some(hearth),
                            Severity::Notable,
                            EventKind::HearingLapsed {
                                by: acc.by,
                                of: acc.of,
                                what: acc.what.clone(),
                            },
                        );
                    } else {
                        keep_for_later(w, cid, acc);
                    }
                    continue;
                }
            }
            let judge = w.agents[ji].id;
            let present = standing_at(w, ji, hearth) && accused_there;
            let mut absent = false;
            if !present {
                if !last {
                    keep_for_later(w, cid, acc);
                    continue;
                }
                if accused_there {
                    // It is the judge who is missing: the case is kept, not charged to them.
                    keep_for_later(w, cid, acc);
                    continue;
                }
                if !can_attend(w, oi, false, 0.0) {
                    // The accused cannot come (hurt, in critical need, away, eating): the case
                    // is kept, no evening is counted, and no absence is held against them.
                    keep_for_later(w, cid, acc);
                    continue;
                }
                acc.evenings += 1;
                if acc.evenings < 2 {
                    keep_for_later(w, cid, acc);
                    continue;
                }
                absent = true;
            }
            let prior = w
                .communities
                .iter()
                .find(|c| c.id == cid)
                .map(|c| {
                    c.record
                        .iter()
                        .filter(|r| r.0 == acc.of && tick.saturating_sub(r.2) < 40 * TICKS_PER_DAY)
                        .count()
                })
                .unwrap_or(0);
            // One who would not come counts as an offence on their record (#204).
            let prior = prior + usize::from(absent);
            let liked = w.agents[ji].opinion_of(acc.of) >= 0.0;
            // Exile is for one who keeps starting fights and whom the judge does not like (C77
            // soaks: 17 to 28 exiles a run when any third offence was enough).
            let violent = acc.what.contains("fight");
            // #322 (2026-10-26 fix-322-reckoning): letting the deep up is exile, liked or not;
            // #404 (2026-10-27 fix-404-feuds): so is setting a fire.
            let grave = grave(&acc.what);
            let verdict = if grave || (prior >= 2 && violent && !liked) {
                "exiled"
            } else if prior == 0 && liked {
                "pardoned"
            } else {
                "to make amends"
            };
            let wrongly = acc.of != acc.truly;
            let at = hearth;
            let said = if absent {
                format!("{verdict} (did not come)")
            } else {
                verdict.to_string()
            };
            w.events.push(
                tick,
                Some(at),
                Severity::Notable,
                EventKind::Judged {
                    judge,
                    of: acc.of,
                    what: acc.what.clone(),
                    verdict: said,
                    wrongly,
                },
            );
            // Who stood by (#204).
            let by_ids: Vec<AgentId> = (0..w.agents.len())
                .filter(|&k| {
                    let a = &w.agents[k];
                    a.alive
                        && !a.activity.is_asleep()
                        && a.pos.z == at.z
                        && a.pos.dist(at) <= HEARING_STANDING
                })
                .map(|k| w.agents[k].id)
                .collect();
            w.events.push(
                tick,
                Some(at),
                Severity::Trace,
                EventKind::Hearing {
                    judge,
                    of: acc.of,
                    by: acc.by,
                    present: by_ids,
                },
            );
            if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
                c.record.push((acc.of, acc.by, tick));
            }
            match verdict {
                "to make amends" => {
                    // Made good: the grudge between them eases.
                    w.agents[oi].relate(acc.by, 0.2, 0.1, tick);
                    if let Some(b) = idx(w, acc.by) {
                        w.agents[b].relate(acc.of, 0.3, 0.1, tick);
                    }
                }
                "exiled" => {
                    if acc.what == DEEP_GATE && acc.of == acc.truly {
                        // The one who did it, convicted: what they were part of comes out.
                        crate::societies::exposed(w, cid, acc.of);
                    }
                    exile(w, oi)
                }
                _ => {}
            }
            if wrongly {
                // The wronged hold it against judge and accuser, and their friends follow the
                // judge less (a verdict's legitimacy is in who still defers after it).
                w.agents[oi].relate(judge, -0.4, 0.1, tick);
                w.agents[oi].relate(acc.by, -0.4, 0.1, tick);
                let friends: Vec<usize> = (0..w.agents.len())
                    .filter(|&k| {
                        w.agents[k].alive
                            && w.agents[k].community == Some(cid)
                            && w.agents[k].opinion_of(acc.of) > 0.3
                    })
                    .collect();
                for k in friends {
                    if let Some(x) = w.agents[k].defers.iter_mut().find(|x| x.0 == judge) {
                        x.1[Domain::Social as usize] *= 0.5;
                    }
                }
            }
            // #1807 (2026-11-16): a verdict against the accused, other than a pardon, leaves
            // their family cool toward whoever accused them, whatever the feud rules do later.
            if verdict != "pardoned" {
                for k in crate::feuds::kin(w, acc.of) {
                    if k == acc.of || k == acc.by {
                        continue;
                    }
                    if let Some(ki) = idx(w, k) {
                        w.agents[ki].relate(acc.by, -0.1, 0.02, tick);
                    }
                }
            }
            // #404 (2026-10-27 fix-404-feuds): a grievance between families, not only the pair.
            if !crate::feuds::judged(w, cid, judge, acc.of, acc.by, verdict) {
                crate::feuds::grievance(w, cid, acc.of, acc.by, verdict == "exiled");
            }
        }
    }
}

/// For tests: who would judge a case against `of`.
#[doc(hidden)]
pub fn judge_for_test(w: &World, cid: CommunityId, of: AgentId) -> Option<usize> {
    judge_of(w, cid, of)
}

/// A case not yet judged goes back to wait for the next try.
fn keep_for_later(w: &mut World, cid: CommunityId, acc: Accusation) {
    if let Some(c) = w.communities.iter_mut().find(|c| c.id == cid) {
        c.accused.push(acc);
    }
}

/// For tests: bring the judge and the accused of every waiting case to their hearth, awake, and
/// give the hearing at half past six. What the evening does when everyone comes.
#[doc(hidden)]
pub fn convene_and_judge(w: &mut World) {
    let day = w.meta.tick / TICKS_PER_DAY;
    let cids: Vec<CommunityId> = w.communities.iter().map(|c| c.id).collect();
    for cid in cids {
        let cases: Vec<AgentId> = w
            .communities
            .iter()
            .find(|c| c.id == cid)
            .map(|c| c.accused.iter().map(|a| a.of).collect())
            .unwrap_or_default();
        let Some(at) = hearing_place(w, cid) else {
            continue;
        };
        for of in cases {
            let mut who = vec![idx(w, of)];
            who.push(judge_of(w, cid, of));
            for k in who.into_iter().flatten() {
                w.agents[k].pos = at;
                w.agents[k].path.clear();
                w.agents[k].activity = crate::mind::Activity::Idle;
            }
        }
    }
    w.meta.tick = day * TICKS_PER_DAY + 18 * TICKS_PER_HOUR + HEARING_FIRST;
    step(w);
}

/// Out of the community and the valley, to the nearest inhabited place beyond it, which holds
/// it against the valley (siege.rs grudges).
fn exile(w: &mut World, i: usize) {
    // scaffold: forces exile sets state and routes to an inhabited destination.
    let tick = w.meta.tick;
    let who = w.agents[i].id;
    let at = w.agents[i].pos;
    w.leave_community(i);
    w.agents[i].leaving = true;
    w.agents[i].exiled = true;
    let mut went_to = None;
    let to = w
        .overworld
        .sites
        .iter_mut()
        .filter(|s| s.people > 0)
        .min_by_key(|s| (s.days, s.id))
        .map(|s| {
            s.people += 1;
            s.aggrieve(tick);
            went_to = Some(s.id);
            s.name.clone()
        })
        .unwrap_or_else(|| "the wilds".to_string());
    w.agents[i].exile_note = crate::agents::ExileNote {
        went_to,
        since: tick,
        unmet: Vec::new(),
    };
    w.events.push(
        tick,
        Some(at),
        Severity::Major,
        EventKind::Exiled { agent: who, to },
    );
}
