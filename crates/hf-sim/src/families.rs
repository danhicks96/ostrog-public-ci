//! Household formation uses the existing pair, appetite, resources and crowding checks.
//! Once conceived the due date and family size are fixed even across save/load.
use crate::agents::{Agent, Childhood, Species};
use crate::ids::AgentId;
use crate::rng::{purpose, stream};
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use crate::World;
use rand::Rng;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pregnancy {
    pub carrier: AgentId,
    pub partner: AgentId,
    pub conceived: u64,
    pub due: u64,
    pub babies: u32,
    pub laid: bool,
}
pub fn present(a: &Agent) -> bool {
    a.alive
        && a.species == Species::Person
        && a.journey.is_none()
        && a.caravan.is_none()
        && a.held.is_none()
}
pub fn conceive(w: &mut World, a: AgentId, b: AgentId) -> bool {
    // scaffold: forces rest then ID chooses carrier.
    let Some(l) = &mut w.meta.lives else {
        return false;
    };
    if a == b
        || l.expecting
            .iter()
            .any(|p| [p.partner, p.carrier].iter().any(|&id| id == a || id == b))
    {
        return false;
    }
    let now = w.meta.tick;
    let parent = |id| {
        w.agents
            .iter()
            .find(|p| p.id == id && present(p) && p.fertile_years().contains(&p.age_years(now)))
    };
    let (Some(x), Some(y)) = (parent(a), parent(b)) else {
        return false;
    };
    if x.partner != Some(b)
        || y.partner != Some(a)
        || x.community != y.community
        || !crate::species::fertile(x.people, y.people)
    {
        return false;
    }
    // There is no sex field. Prefer the better rested partner, breaking ties by id.
    let (c, other) = if x.needs.rest > y.needs.rest || (x.needs.rest == y.needs.rest && a < b) {
        (x, y)
    } else {
        (y, x)
    };
    let mut r = stream(
        w.meta.seed,
        &[
            purpose::AGENT_BIRTH,
            0xfab1,
            c.id.0 as u64,
            other.id.0 as u64,
            now,
        ],
    );
    let life = &c.species_def().life;
    let [lo, hi] = life.litter;
    let duration =
        (0.75 * TICKS_PER_YEAR as f32 * (life.mature_years as f32 / 16.0).clamp(0.4, 2.0)
            / w.meta.life_speed.max(0.001)) as u64;
    l.expecting.push(Pregnancy {
        carrier: c.id,
        partner: other.id,
        conceived: now,
        due: now + duration.max(TICKS_PER_HOUR),
        laid: false,
        babies: r.gen_range(lo..=hi),
    });
    true
}

pub fn step(w: &mut World) {
    let now = w.meta.tick;
    if !now.is_multiple_of(TICKS_PER_HOUR) {
        return;
    }
    let Some(l) = &mut w.meta.lives else { return };
    let mut due = Vec::new();
    l.expecting.retain_mut(|p| {
        // The family tends a portable clutch after laying. If the first
        // caregiver dies the surviving partner can finish incubation.
        // A living carrier away from the local map is not dead. Resume a due
        // pregnancy on return; never teleport a clutch to the other parent.
        let away = |who| w.overworld.away.iter().any(|a| a.id == who && a.alive);
        if away(p.carrier) {
            return true;
        }
        if p.laid && !w.agents.iter().any(|a| a.id == p.carrier && a.alive) {
            std::mem::swap(&mut p.carrier, &mut p.partner);
            if away(p.carrier) {
                return true;
            }
        }
        let other = w
            .agents
            .iter()
            .find(|a| a.id == p.partner && present(a))
            .map(|a| a.pos);
        let Some(c) = w.agents.iter_mut().find(|a| a.id == p.carrier && a.alive) else {
            return false;
        };
        if !present(c) || now < p.conceived {
            return true;
        }
        if now >= p.due {
            due.push(p.clone());
            return false;
        }
        if c.species_def().id == "screeling" && now >= p.conceived + (p.due - p.conceived) / 3 {
            p.laid = true;
            let attended = other.is_some_and(|pos| pos.z == c.pos.z && pos.dist(c.pos) <= 1);
            if !attended && !c.activity.is_asleep() {
                c.needs.rest = (c.needs.rest - 0.002).max(0.0);
            }
        } else if !c.activity.is_asleep() {
            let progress = (now - p.conceived) as f32 / (p.due - p.conceived) as f32;
            c.needs.rest = (c.needs.rest - progress * 0.006).max(0.0);
        }
        true
    });
    for p in due {
        for delivered in 0..p.babies {
            if w.give_birth(p.carrier, p.partner).is_none() {
                // Records can be temporarily unavailable during transfers.
                if let Some(l) = &mut w.meta.lives {
                    l.expecting.push(Pregnancy {
                        babies: p.babies - delivered,
                        ..p
                    });
                }
                break;
            }
        }
    }
    // One nearby waking caregiver at a time. Parents and foster parents get first
    // choice. In bands and clans care can also come from outside the household.
    for i in 0..w.agents.len() {
        let baby = &w.agents[i];
        if !present(baby) || baby.past_infancy(now) || baby.needs.social >= 0.8 {
            continue;
        }
        let shared = matches!(
            baby.species_def().social.structure.as_str(),
            "clan" | "band"
        );
        let helper = w
            .agents
            .iter()
            .enumerate()
            .filter_map(|(k, a)| {
                let kin = [baby.mother, baby.father, baby.foster].contains(&Some(a.id));
                if !(kin || shared)
                    || !present(a)
                    || !a.of_age(now)
                    || a.activity.is_asleep()
                    || a.needs.rest < 0.35
                    || a.community != baby.community
                    || a.pos.z != baby.pos.z
                    || a.pos.dist(baby.pos) > 1
                    || !crate::mind::perception::can_see(&w.grid, baby.pos, a.pos)
                {
                    return None;
                }
                Some(((kin, (a.needs.rest * 100.0) as i32), k))
            })
            .max_by_key(|x| x.0);
        if let Some((_, k)) = helper {
            let (id, who) = (baby.id, w.agents[k].id);
            w.agents[k].needs.rest -= 0.012;
            w.agents[i].needs.social = (w.agents[i].needs.social + 0.15).min(1.0);
            w.agents[i].relate(who, 0.01, 0.01, now);
            w.agents[k].relate(id, 0.01, 0.01, now);
        }
    }
}
pub fn describe(w: &World, a: &Agent) -> Option<String> {
    let l = w.meta.lives.as_ref()?;
    if a.species != Species::Person {
        return None;
    }
    let now = w.meta.tick;
    let mut s = match a.childhood(now) {
        Some(Childhood::Infant) => "Infant · dependent on care".to_string(),
        Some(Childhood::Small) => "Child · learns by watching".to_string(),
        Some(Childhood::Older) => "Older child · learning through practice".to_string(),
        None => l
            .careers
            .get(&a.id)
            .unwrap_or(&Default::default())
            .potential(a),
    };
    if let Some(p) = l
        .expecting
        .iter()
        .find(|p| p.carrier == a.id || p.partner == a.id)
    {
        let state = if p.laid {
            "Incubating a clutch"
        } else if a.id == p.carrier {
            "Pregnant"
        } else {
            "Expecting family"
        };
        s += &format!(
            "\n{state} · due in {} days",
            p.due.saturating_sub(now).div_ceil(TICKS_PER_DAY)
        );
    }
    if !a.is_child(now) {
        if let Some(training) = &a.skills.growth {
            s += &format!("\n{}", training.describe());
        }
    }
    Some(s)
}
