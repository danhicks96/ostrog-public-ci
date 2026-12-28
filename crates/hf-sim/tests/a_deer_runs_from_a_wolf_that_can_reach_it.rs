//! #1695: the grazer flee check admitted only people. An approaching wolf — the animal that
//! brings a deer down with its pack — did not activate the flee response, so a deer could
//! stand while a wolf closed to the seize range. A predator that hunts the species now counts
//! as a threat on the same terms as a person, by the deliberate pairs in
//! `agents::hunted_by`: not every animal against every other.
//!
//! What these tests measure, and why: a flee is a *decision*, and the decision is only made
//! while the threat is inside the wary radius (6 tiles, 14 for the Hart). A free deer flees
//! once and is then clear of the radius for the rest of the day — it roams, and the roam is
//! directionless — so a day's travel or a free run's in-radius goals are too sparse to read
//! the rule from. These tests hold the subject at a point inside the threat's radius and count
//! the goals it picks there: the decision rule is what the fix changes, and holding the
//! subject still is what lets the rule be observed tick after tick. The walk that carries a
//! decided goal is the existing movement machinery, exercised elsewhere (the forage walk,
//! #2021); here the question is only whether the goal, once chosen, runs from the threat.
//!
//! "Away" means the goal increases the subject's distance to the threat, measured against the
//! subject's own position, so a subject beside the threat on either side is classified the
//! same way. A subject that flees scores away ≈ all; one that does not roams, and roams score
//! away ≈ toward.

use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Activity;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

/// A flat empty meadow, no people, no animals, no plants, at dawn on day 0 (spring).
fn meadow(seed: u64) -> World {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.agents.clear();
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.meta.tick = TICKS_PER_HOUR * 5;
    w.rebuild_caches();
    w
}

fn at(x: i32, y: i32) -> TilePos {
    TilePos::new(x, y, 2)
}

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A full adult at `p` (hunger is the fullness meter: 0.95 eats nothing), with a fresh belly
/// clock so no need drives it.
fn full_animal(w: &mut World, species: Species, p: TilePos) -> AgentId {
    let id = w.spawn_agent(species, p);
    let i = idx(w, id);
    w.agents[i].born = w.meta.tick as i64 - (hf_sim::time::TICKS_PER_YEAR * 3) as i64;
    w.agents[i].needs.hunger = 0.95;
    hf_sim::ecology::fed(w, i);
    id
}

/// Hold an agent at `home`, still and uncommitted, so it re-decides every tick and the run
/// measures decisions rather than one long walk.
fn hold(w: &mut World, who: AgentId, home: TilePos) {
    let i = idx(w, who);
    w.agents[i].pos = home;
    w.agents[i].path.clear();
    w.agents[i].move_total = 0;
    w.agents[i].move_ticks = 0;
    w.agents[i].activity_ticks = 0;
    w.agents[i].needs.hunger = 0.95;
}

/// Hold the subject at `home` and the threat at `threat_home` for `ticks`, and count the
/// subject's Wandering goals by whether each increases (away), decreases (toward) or leaves
/// level (beside) its distance to the threat. Returns (away, toward, beside, samples).
fn run_held(
    w: &mut World,
    subject: AgentId,
    home: TilePos,
    threat: AgentId,
    threat_home: TilePos,
    ticks: u64,
) -> (i64, i64, i64, i64) {
    let mut away = 0;
    let mut toward = 0;
    let mut beside = 0;
    let mut samples = 0;
    for _ in 0..ticks {
        hold(w, threat, threat_home);
        hold(w, subject, home);
        w.step();
        let si = idx(w, subject);
        if let Activity::Wandering { to } = &w.agents[si].activity {
            let sp = w.agents[si].pos;
            let tp = w.agents[idx(w, threat)].pos;
            let d_now = sp.dist(tp);
            let d_goal = to.dist(tp);
            samples += 1;
            if d_goal > d_now {
                away += 1;
            } else if d_goal < d_now {
                toward += 1;
            } else {
                beside += 1;
            }
        }
    }
    (away, toward, beside, samples)
}

fn share(away: i64, toward: i64, beside: i64) -> f64 {
    let total = away + toward + beside;
    if total == 0 {
        0.5
    } else {
        away as f64 / total as f64
    }
}

#[test]
fn a_deer_runs_from_a_wolf_that_can_reach_it() {
    // The issue's case: a wolf inside the wary radius a person would have activated, closing on
    // the deer. Held at 5 tiles — inside the 6-tile radius, but far enough that the roam's own
    // geometry does not read as a flee: at 3 tiles the ±6 roam square is ~85% tiles further from
    // the wolf than the deer stands, so a directionless deer scores away ≈ 0.85, close enough to
    // the 0.9 bar that the guard could pass with no flee at all. At 5 tiles the roam square is
    // ~60–70% away, and only a real flee clears 0.9.
    let mut w = meadow(1695);
    let deer = full_animal(&mut w, Species::Deer, at(30, 30));
    let wolf = full_animal(&mut w, Species::Wolf, at(35, 30));
    let (away, toward, beside, samples) =
        run_held(&mut w, deer, at(30, 30), wolf, at(35, 30), TICKS_PER_DAY);
    assert!(
        samples >= 50,
        "only {samples} decisions sampled — the fixture is not exercising the flee"
    );
    let s = share(away, toward, beside);
    assert!(
        s > 0.9,
        "the deer's goals were not away from the wolf: away={away} toward={toward} beside={beside} (share {s:.2})"
    );
}

#[test]
fn a_deer_stands_when_the_wolf_is_out_of_sight() {
    // The control the issue asks for: an unperceived predator sends no one running. The wolf
    // is held at 10 tiles — beyond the 6-tile wary radius, so never a threat — and the deer's
    // goals are the roam's, which run every way: no strong away bias. (Were the fix "flee from
    // every animal at every distance", these goals would still run away, and this would fail.)
    let mut w = meadow(1695);
    let deer = full_animal(&mut w, Species::Deer, at(30, 30));
    let wolf = full_animal(&mut w, Species::Wolf, at(40, 30)); // 10 tiles: outside wary (6) and seek (24)
    let (away, toward, beside, samples) =
        run_held(&mut w, deer, at(30, 30), wolf, at(40, 30), TICKS_PER_DAY);
    assert!(samples >= 50, "only {samples} decisions sampled");
    let s = share(away, toward, beside);
    assert!(
        s < 0.75,
        "the deer's goals ran away from a wolf held 10 tiles off (share {s:.2}, away={away} toward={toward}) — the fix is moving everything, not threats"
    );
}

#[test]
fn a_wolf_behind_rock_sends_no_deer_running() {
    // The other half of the issue's control: a wolf as near as the one the deer runs from, with a
    // bank of rock between them. The deer has not seen it, so it roams.
    let mut w = meadow(1695);
    let deer = full_animal(&mut w, Species::Deer, at(30, 30));
    let wolf = full_animal(&mut w, Species::Wolf, at(35, 30));
    for y in 26..=34 {
        for z in 1..=5 {
            w.grid.set(
                TilePos::new(33, y, z),
                hf_sim::world::Tile::solid(hf_sim::world::Material::GRANITE),
            );
        }
    }
    w.rebuild_caches();
    assert!(
        !hf_sim::mind::perception::can_see(&w.grid, at(30, 30), at(35, 30)),
        "the staging leaves the wolf in view"
    );
    let (away, toward, beside, samples) =
        run_held(&mut w, deer, at(30, 30), wolf, at(35, 30), TICKS_PER_DAY);
    assert!(samples >= 50, "only {samples} decisions sampled");
    let s = share(away, toward, beside);
    assert!(
        s < 0.9,
        "the deer ran from a wolf it had not seen (share {s:.2}, away={away} toward={toward})"
    );
}

#[test]
fn a_deer_still_runs_from_a_person() {
    // The existing human-threat control, unchanged by the fix.
    let mut w = meadow(1695);
    let deer = full_animal(&mut w, Species::Deer, at(30, 30));
    let person = full_animal(&mut w, Species::Person, at(34, 30));
    let (away, toward, beside, samples) =
        run_held(&mut w, deer, at(30, 30), person, at(34, 30), TICKS_PER_DAY);
    assert!(samples >= 50, "only {samples} decisions sampled");
    let s = share(away, toward, beside);
    assert!(
        s > 0.9,
        "the deer's goals were not away from the person: away={away} toward={toward} beside={beside} (share {s:.2})"
    );
}

#[test]
fn a_fox_does_not_send_a_deer_running() {
    // The table is deliberate, not "every animal": a fox takes hares, not deer, so a fox does
    // not activate the deer's flee. Held at 12 tiles — outside the deer's ±6 roam, so the roam
    // is genuinely directionless relative to it — the deer's goals run every way, not away.
    // (Held inside the roam instead, the geometry alone would pile goals up on the far side of
    // the fox and read as a flee that was never there.)
    let mut w = meadow(1695);
    let deer = full_animal(&mut w, Species::Deer, at(30, 30));
    let fox = full_animal(&mut w, Species::Fox, at(42, 30));
    let (away, toward, beside, _samples) =
        run_held(&mut w, deer, at(30, 30), fox, at(42, 30), TICKS_PER_DAY);
    let s = share(away, toward, beside);
    assert!(
        s < 0.75,
        "the deer's goals ran from a fox, which does not hunt deer (share {s:.2}, away={away} toward={toward})"
    );
}

#[test]
fn a_hare_runs_from_a_fox() {
    // The other side of the same table: the hare's predator is the fox. The fox is held at
    // 5 tiles — inside the 6-tile wary radius, but far enough that the roam's own geometry does
    // not read as a flee: at 2 tiles the ±6 roam square is ~92% tiles further from the fox than
    // the hare stands, so even a directionless roam scores away ≈ 0.9 and the test passes with
    // no flee at all. At 5 tiles the roam square is ~66% away, a directionless hare scores ≈ 0.5,
    // and only a real flee clears 0.9.
    let mut w = meadow(1695);
    let hare = full_animal(&mut w, Species::Hare, at(30, 30));
    let fox = full_animal(&mut w, Species::Fox, at(35, 30));
    let (away, toward, beside, samples) =
        run_held(&mut w, hare, at(30, 30), fox, at(35, 30), TICKS_PER_DAY);
    assert!(samples >= 50, "only {samples} decisions sampled");
    let s = share(away, toward, beside);
    assert!(
        s > 0.9,
        "the hare's goals were not away from the fox: away={away} toward={toward} beside={beside} (share {s:.2})"
    );
}
