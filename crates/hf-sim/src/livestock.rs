//! Livestock (#285): wild goats tamed into a community's herd graze near home, do not run
//! from people, and slowly breed; when food runs short one is killed for meat (an ordinary
//! hunt of a kept beast). A herd is tamed up to six by taming; it may grow to twelve.

use crate::agents::Species;
use crate::events::{EventKind, Severity};
use crate::ids::{AgentId, CommunityId, TilePos};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use crate::work::DesignationKind;
use crate::World;
use rand::Rng;

fn herd(w: &World, cid: CommunityId) -> Vec<usize> {
    (0..w.agents.len())
        .filter(|&k| w.agents[k].alive && w.agents[k].kept == Some(cid))
        .collect()
}

/// A kept animal's turn: back toward home if it has strayed, else a few steps about.
pub fn graze(w: &mut World, i: usize, cid: CommunityId, r: &mut impl Rng) {
    // A herd belongs to a settlement that still stands (#1750): once its record is gone or it
    // has dissolved, nobody is left to feed it, and the goat goes wild, its hunger clock
    // starting afresh as any beast's does when it is let go.
    let Some(home) = w
        .communities
        .iter()
        .find(|c| c.id == cid && !c.dissolved)
        .map(|c| c.home)
    else {
        w.agents[i].kept = None;
        w.agents[i].fed = w.meta.tick;
        return;
    };
    let me = w.agents[i].pos;
    let to = if me.dist(home) > 10 {
        home.offset(r.gen_range(-4..=4), r.gen_range(-4..=4), 0)
    } else {
        me.offset(r.gen_range(-3..=3), r.gen_range(-3..=3), 0)
    };
    let to = w.grid.surface(
        to.x.clamp(1, w.grid.width - 2),
        to.y.clamp(1, w.grid.height - 2),
    );
    if w.grid.walkable(to) && w.path_agent_to(i, to) {
        w.agents[i].set_activity(crate::mind::Activity::Wandering { to });
    }
}

/// The settlement's say (settlement.rs 7e): tame the nearest wild goat it can walk to while the
/// herd is under six; when `short` of food and the herd is more than two, kill one.
pub fn plan(w: &mut World, home: TilePos, short: bool) {
    let Some(cid) = w
        .communities
        .iter()
        .find(|c| !c.dissolved && c.home == home)
        .map(|c| c.id)
    else {
        return;
    };
    let kept = herd(w, cid);
    // One open taming order to a settlement, its own: another settlement's order is no answer to
    // this one's small herd, and a stuck one must not hold every other settlement back (#1787).
    let ordered = w
        .designations
        .iter()
        .any(|d| !d.done && d.community == Some(cid) && matches!(d.kind, DesignationKind::Tame(_)));
    if kept.len() < 6 && !ordered {
        // The nearest wild goat the settlement can walk to, and nobody has been sent for: a goat
        // sealed in or cut off is not to be tamed while another can be reached, and when none can
        // be, no order is posted. (From its home or from any of its people where they stand,
        // not the home tile alone: #1857.)
        let reach = crate::systems::settlement::Reach::of(w, cid, home);
        let reachable = |p: TilePos| reach.has(w, p);
        let sought = |id: AgentId| {
            w.designations
                .iter()
                .any(|d| !d.done && d.kind == DesignationKind::Tame(id))
        };
        if let Some((id, at)) = w
            .agents
            .iter()
            .filter(|a| {
                a.alive
                    && a.species == Species::Goat
                    && a.kept.is_none()
                    && a.pos.dist(home) <= 40
                    && !sought(a.id)
                    && reachable(a.pos)
            })
            .min_by_key(|a| (a.pos.dist(home), a.id))
            .map(|a| (a.id, a.pos))
        {
            let mut d = crate::systems::settlement::make(w, DesignationKind::Tame(id), at, 5);
            d.requirements = vec![];
            d.community = Some(cid);
            w.designations.push(d);
        }
    }
    // Only a hunt of this community's own herd is its cull: another settlement's order for its
    // goat is no answer to this one's shortage (#1678).
    let hunting_kept = w.designations.iter().any(|d| match d.kind {
        DesignationKind::Hunt(id) => w.agents.iter().any(|a| a.id == id && a.kept == Some(cid)),
        _ => false,
    });
    if short && kept.len() > 2 && !hunting_kept {
        // The first kept goat the settlement can walk to: a goat sealed in or cut off is not
        // to be hunted, and when none can be reached no order is posted.
        // (From its home or from any of its people where they stand, not the home tile alone:
        // #1857.)
        let reach = crate::systems::settlement::Reach::of(w, cid, home);
        let reachable = |p: TilePos| reach.has(w, p);
        if let Some(k) = kept.iter().copied().find(|&k| reachable(w.agents[k].pos)) {
            let (id, at) = (w.agents[k].id, w.agents[k].pos);
            let mut d = crate::systems::settlement::make(w, DesignationKind::Hunt(id), at, 8);
            d.requirements = vec![];
            w.designations.push(d);
        }
    }
}

/// `i` has tamed `beast` into their community's herd, or `false` when there was nothing left to
/// tame (#1938): the beast is gone, or is already kept, by this settlement or another, since the
/// order was given; or the tamer's own settlement is no more. Nothing then changes hands, and no
/// skill, taming or event is credited.
pub fn tamed(w: &mut World, i: usize, beast: AgentId) -> bool {
    let tick = w.meta.tick;
    let Some(cid) = w.agents[i]
        .community
        .filter(|&c| w.communities.iter().any(|k| k.id == c && !k.dissolved))
    else {
        return false;
    };
    let Some(b) = w.agents.iter().position(|a| a.id == beast && a.alive) else {
        return false;
    };
    if w.agents[b].kept.is_some() {
        return false;
    }
    w.agents[b].kept = Some(cid);
    w.agents[i].practise(crate::mind::Skill::Animals, 1.0, &mut w.skill_gains);
    let who = w.agents[i].id;
    let at = w.agents[b].pos;
    w.events.push(
        tick,
        Some(at),
        Severity::Notable,
        EventKind::Tamed {
            agent: who,
            animal: beast,
        },
    );
    true
}

/// Once a day: a herd of two or more that includes a pair of grown goats that can meet, under
/// twelve, has a kid one day in twenty.
pub fn step(w: &mut World) {
    let tick = w.meta.tick;
    if tick % TICKS_PER_DAY != 11 * TICKS_PER_HOUR + 321 {
        return;
    }
    let cids: Vec<CommunityId> = w
        .communities
        .iter()
        .filter(|c| !c.dissolved)
        .map(|c| c.id)
        .collect();
    for cid in cids {
        let h = herd(w, cid);
        if h.len() < 2 || h.len() >= 12 {
            continue;
        }
        let mut r = crate::rng::stream(
            w.meta.seed,
            &[
                crate::rng::purpose::ANIMALS,
                0x2850,
                cid.0 as u64,
                tick / TICKS_PER_DAY,
            ],
        );
        if !crate::check::check(
            w,
            "livestock.kid_born",
            None,
            &mut r,
            crate::check::Mode::Bool(0.05),
        )
        .passed
        {
            continue;
        }
        // A kid needs a pair that can meet, and is born where they are (#1604): not on whichever
        // goat happens to be first, shut in a cell or cut off from the rest.
        let Some((mother, _)) = pair(w, &h) else {
            continue;
        };
        let at = w.agents[mother].pos;
        let id = w.spawn_agent(Species::Goat, at);
        if let Some(a) = w.agents.iter_mut().find(|a| a.id == id) {
            a.kept = Some(cid);
            a.born = tick as i64;
        }
    }
}

/// A goat breeds from its first year on, as the wild ones do (`animals::breed_and_age`): a kid
/// born into the herd is no half of a pair until then (#1924).
const BREEDING_YEARS: u64 = 1;

/// The first two grown goats of a herd (in order) with a way between them on foot. Without a
/// walkable map to ask, any two will do.
fn pair(w: &World, herd: &[usize]) -> Option<(usize, usize)> {
    let tick = w.meta.tick;
    let grown: Vec<usize> = herd
        .iter()
        .copied()
        .filter(|&k| w.agents[k].age_years(tick) >= BREEDING_YEARS)
        .collect();
    for (n, &a) in grown.iter().enumerate() {
        for &b in &grown[n + 1..] {
            let (p, q) = (w.agents[a].pos, w.agents[b].pos);
            if w.nav.as_ref().is_none_or(|nav| nav.reach(p, q)) {
                return Some((a, b));
            }
        }
    }
    None
}
