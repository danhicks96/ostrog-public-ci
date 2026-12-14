//! OST-1510. Follow the daily project review through to a resident's actual rest.
//! cargo run --release -p hf-sim --example shelter_access -- 1 300 [detail|silent] [reload_day]
//! Same setup and six-hour threshold as sleep_rough. Detail is local JSONL.
//! The morning sample brackets a whole tick. It cannot attribute a decision to
//! any particular obstacle. Order disappearance alone never proves waste.
use hf_sim::{
    agents::{Agent, Species},
    digest::digest,
    events::EventKind,
    ids::{AgentId, CommunityId, StructureId, TilePos},
    mind::{Activity, Known},
    project::ProjectKind,
    save::{self, snapshot::Snapshot},
    setup::WorldSetup,
    systems::{decide, hazards, projects, settlement::Here},
    time::TICKS_PER_DAY,
    work::{DesignationId, DesignationKind},
    World,
};
use serde::Serialize;
use serde_json::json;
use std::collections::BTreeMap;
fn claim(a: &Activity) -> Option<StructureId> {
    match a {
        Activity::Sleeping { bed: Some(id), .. } => Some(*id),
        Activity::Going { then, .. } => match **then {
            Activity::Sleeping { bed: Some(id), .. } => Some(id),
            _ => None,
        },
        _ => None,
    }
}

#[derive(Serialize, PartialEq)]
struct Place {
    id: StructureId,
    at: TilePos,
    complete: bool,
    covered: bool,
    unsafe_site: bool,
    remembered: bool,
    reachable: Option<bool>,
    claimed_by: Vec<AgentId>,
}
impl Place {
    fn alternative(&self) -> bool {
        self.complete
            && !self.unsafe_site
            && self.remembered
            && self.reachable == Some(true)
            && self.claimed_by.is_empty()
    }
}
#[derive(PartialEq, Serialize)]
struct Order {
    id: DesignationId,
    at: TilePos,
    owner: Option<AgentId>,
    delivered: u64,
    failures: u32,
}
#[derive(Serialize)]
struct Access {
    tick: u64,
    at: TilePos,
    community: CommunityId,
    population: usize,
    wet_weather: bool,
    hungry: bool,
    places: Vec<Place>,
    orders: Vec<Order>,
}
impl Access {
    fn sample(w: &World, a: &Agent) -> Option<Self> {
        let community = a.community?;
        let home = w
            .communities
            .iter()
            .find(|c| c.id == community && !c.dissolved)?
            .home;
        let here = Here::of(w, community, home);
        let places = w
            .structures
            .iter()
            .filter(|s| s.kind.is_sleeping_place() && here.holds(s.pos))
            .map(|s| Place {
                id: s.id,
                at: s.pos,
                complete: s.progress >= 1.0,
                covered: decide::rain_cover(w, s.pos),
                unsafe_site: decide::unsafe_ground(w, s.pos) || hazards::in_floods_way(w, s.pos),
                remembered: a.knowledge.get(Known::Structure(s.id)).is_some(),
                reachable: w.nav.as_ref().map(|nav| nav.reach(a.pos, s.pos)),
                claimed_by: w
                    .agents
                    .iter()
                    .filter(|b| b.id != a.id && b.alive && claim(&b.activity) == Some(s.id))
                    .map(|b| b.id)
                    .collect(),
            })
            .collect();
        let orders = w
            .designations
            .iter()
            .filter(|d| {
                let sleeping = matches!(
                    d.kind,
                    DesignationKind::BuildStructure(k, _) if k.is_sleeping_place()
                );
                !d.done && sleeping && here.holds(d.pos)
            })
            .map(|d| Order {
                id: d.id,
                at: d.pos,
                owner: d.owner,
                delivered: d.requirements.iter().map(|r| u64::from(r.delivered)).sum(),
                failures: d.failures,
            })
            .collect();
        Some(Self {
            tick: w.tick(),
            at: a.pos,
            community,
            wet_weather: w.weather.sky.wet(),
            hungry: a.needs.hunger < 0.3,
            places,
            orders,
            population: w
                .agents
                .iter()
                .filter(|b| {
                    b.alive && b.species == Species::Person && b.community == Some(community)
                })
                .count(),
        })
    }
    fn counted(&self) -> usize {
        self.places.len() + self.orders.len()
    }
    fn changed(&self, other: &Self) -> bool {
        self.wet_weather != other.wet_weather
            || self.community != other.community
            || self.population != other.population
            || self.places != other.places
            || self.orders != other.orders
    }
}

#[derive(Default, Serialize)]
struct Totals {
    bed: u64,
    rough: u64,
    unpaired: u64,
    changed_during_review: u64,
    moved: u64,
    rough_despite_capacity: u64,
    of_those_with_orders: u64,
    remembered_alternative_at_rest: u64,
    covered_ground: u64,
    interrupted_or_lost: u64,
    duplicate_claims: u64,
    reviews_without_sleep: u64,
}
#[derive(Serialize)]
struct Review {
    before: Access,
    changed: bool,
    proposed: Vec<u32>,
}
#[derive(Serialize)]
struct Rest {
    review: Option<Review>,
    start: Option<Access>,
    bed: Option<StructureId>,
    covered: bool,
}
#[derive(Default)]
struct Watch {
    pending: BTreeMap<AgentId, Review>,
    sleeping: BTreeMap<AgentId, Rest>,
    counts: Totals,
    closed: std::collections::BTreeSet<u32>,
}
impl Watch {
    // A nap may precede the first six-hour rest. Never put back a review
    // that has already been superseded by the next morning's sample.
    fn retry(&mut self, id: AgentId, rest: Rest, now: u64) {
        if let Some(r) = rest.review {
            if now.saturating_sub(r.before.tick) <= TICKS_PER_DAY {
                self.pending.entry(id).or_insert(r);
            }
        }
    }
    fn step(&mut self, w: &mut World, detail: bool) {
        let review_tick = (w.tick() + 1) % TICKS_PER_DAY == projects::AT && w.meta.autoplan;
        if review_tick {
            self.counts.reviews_without_sleep += self.pending.len() as u64;
            self.pending.clear();
            self.sleeping.retain(|id, _| {
                let present = w
                    .agents
                    .iter()
                    .any(|a| a.id == *id && a.alive && a.activity.is_asleep());
                if !present {
                    self.counts.interrupted_or_lost += 1;
                }
                present
            });
            for a in w
                .agents
                .iter()
                .filter(|a| a.alive && a.species == Species::Person)
            {
                if let Some(before) = Access::sample(w, a) {
                    self.pending.insert(
                        a.id,
                        Review {
                            before,
                            changed: true,
                            proposed: vec![],
                        },
                    );
                }
            }
        }
        w.step();
        if review_tick {
            for a in &w.agents {
                if let Some(r) = self.pending.get_mut(&a.id) {
                    r.changed = Access::sample(w, a).is_none_or(|s| r.before.changed(&s));
                    r.proposed = w
                        .projects
                        .iter()
                        .filter(|p| {
                            p.community == r.before.community
                                && p.proposed == w.tick()
                                && matches!(p.kind, ProjectKind::Home(_))
                        })
                        .map(|p| p.id)
                        .collect();
                }
            }
            if detail {
                for p in &w.projects {
                    if matches!(p.kind, ProjectKind::Home(_))
                        && (!p.done || self.closed.insert(p.id))
                    {
                        println!(
                            "{}",
                            json!({"project":p.id,"tick":w.tick(),"community":p.community,"by":p.by,"order":p.work,"site":p.site,"closed":p.done})
                        );
                    }
                }
            }
        }
        for e in &w.last_events {
            let EventKind::Slept {
                agent,
                hours,
                in_bed,
            } = &e.kind
            else {
                continue;
            };
            let rest = self.sleeping.remove(agent);
            if *hours < 6.0 {
                if let Some(r) = rest {
                    self.retry(*agent, r, w.tick());
                }
                continue;
            }
            if !w
                .agents
                .iter()
                .any(|a| a.id == *agent && a.species == Species::Person && a.community.is_some())
            {
                continue;
            }
            if *in_bed {
                self.counts.bed += 1;
            } else {
                self.counts.rough += 1;
            }
            if detail {
                println!(
                    "{}",
                    json!({"wake":w.tick(),"agent":agent,"hours":hours,"in_bed":in_bed,"rest":rest})
                );
            }
            let Some(r) = rest else {
                self.counts.unpaired += 1;
                continue;
            };
            let (Some(review), Some(start)) = (r.review, r.start) else {
                self.counts.unpaired += 1;
                continue;
            };
            if r.bed.is_some() != *in_bed {
                self.counts.unpaired += 1;
                continue;
            }
            if review.before.community != start.community {
                self.counts.moved += 1;
                continue;
            }
            if review.changed {
                self.counts.changed_during_review += 1;
                continue;
            }
            if !*in_bed {
                self.counts.covered_ground += u64::from(r.covered);
                if review.before.counted() >= review.before.population {
                    self.counts.rough_despite_capacity += 1;
                    self.counts.of_those_with_orders += u64::from(!review.before.orders.is_empty());
                    self.counts.remembered_alternative_at_rest +=
                        u64::from(start.places.iter().any(Place::alternative));
                }
            }
        }
        if self.sleeping.is_empty() && !w.agents.iter().any(|a| a.activity.is_asleep()) {
            return;
        }
        for a in w.agents.iter().filter(|a| a.species == Species::Person) {
            if let Activity::Sleeping { bed, .. } = a.activity {
                if !a.alive || self.sleeping.contains_key(&a.id) {
                    continue;
                }
                let start = Access::sample(w, a);
                if start.as_ref().is_some_and(|s| {
                    s.places
                        .iter()
                        .any(|p| Some(p.id) == bed && !p.claimed_by.is_empty())
                }) {
                    self.counts.duplicate_claims += 1;
                }
                self.sleeping.insert(
                    a.id,
                    Rest {
                        review: self.pending.remove(&a.id),
                        start,
                        bed,
                        covered: decide::rain_cover(w, a.pos),
                    },
                );
            } else if let Some(rest) = self.sleeping.remove(&a.id) {
                self.retry(a.id, rest, w.tick());
                self.counts.interrupted_or_lost += 1;
            }
        }
    }
}
fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let seed = args.next().unwrap_or("1".into()).parse()?;
    let days: u64 = args.next().unwrap_or("1".into()).parse()?;
    let mode = args.next().unwrap_or("counts".into());
    let reload: Option<u64> = args.next().map(|s| s.parse()).transpose()?;
    anyhow::ensure!(
        days > 0
            && matches!(mode.as_str(), "counts" | "detail" | "silent")
            && reload.is_none_or(|d| d > 0 && d <= days)
            && args.next().is_none()
    );
    let mut w = World::from_setup(&WorldSetup::new(seed));
    let mut watch = Watch::default();
    for day in 1..=days {
        for _ in 0..TICKS_PER_DAY {
            if mode == "silent" {
                w.step()
            } else {
                watch.step(&mut w, mode == "detail")
            }
        }
        if Some(day) == reload {
            w = save::decode(&save::encode(&Snapshot::capture(&w))?)?.restore();
        }
        if day % 10 == 0 {
            eprintln!("{}", json!({"seed":seed,"day":day,"counts":watch.counts}));
        }
    }
    println!(
        "{}",
        json!({"seed":seed,"days":days,"reload":reload,"mode":mode,"counts":(mode!="silent").then_some(watch.counts),"pending":watch.pending.len(),"asleep":watch.sleeping.len(),"digest":digest(&w)})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use hf_sim::{
        structures::StructureKind,
        systems::settlement,
        world::{gen::GenParams, Material, Shape, Tile, TileFlags},
    };

    fn camp() -> (World, usize, TilePos) {
        let mut w = World::generate(5, GenParams::small());
        w.flatten(2, 2, 40, 40, 1);
        let home = TilePos::new(20, 20, 2);
        let cid = w.found_community(home);
        let id = w.spawn_agent(Species::Person, home);
        let i = w.agents.iter().position(|a| a.id == id).unwrap();
        w.agents[i].community = Some(cid);
        w.rebuild_caches();
        w.ensure_nav();
        (w, i, home.offset(1, 0, 0))
    }
    fn read(w: &World, i: usize) -> Access {
        Access::sample(w, &w.agents[i]).unwrap()
    }
    #[test]
    fn a_counted_order_is_not_a_place_and_a_claim_is_personal() {
        let (mut w, i, p) = camp();
        let order = settlement::make(
            &mut w,
            DesignationKind::BuildStructure(StructureKind::LeanTo, Material::WOOD),
            p,
            7,
        );
        w.designations.push(order);
        assert_eq!(read(&w, i).counted(), 1);
        assert!(read(&w, i).places.is_empty());
        w.designations[0].done = true;
        w.place_structure(StructureKind::LeanTo, p, Material::WOOD, false);
        let id = w.structures.last().unwrap().id;
        assert_eq!(read(&w, i).counted(), 1);
        assert!(read(&w, i).places[0].covered);
        assert!(!read(&w, i).places[0].remembered);
        w.agents[i].knowledge.note(
            Known::Structure(id),
            p,
            w.meta.tick,
            StructureKind::LeanTo as u16,
        );
        assert!(read(&w, i).places[0].alternative());
        w.agents[i].needs.hunger = 0.;
        assert!(read(&w, i).hungry && read(&w, i).places[0].alternative());
        w.waters.full.insert(p);
        assert!(!read(&w, i).places[0].alternative());
        w.waters.full.remove(&p);
        let other = w.spawn_agent(Species::Person, p);
        w.agents.last_mut().unwrap().activity = Activity::Sleeping {
            bed: Some(id),
            until: w.tick() + 100,
        };
        assert_eq!(read(&w, i).places[0].claimed_by, [other]);
        assert!(!read(&w, i).places[0].alternative());
    }
    #[test]
    fn a_broken_stair_changes_access_without_changing_capacity() {
        let (mut w, i, top) = camp();
        let tile = |shape| Tile {
            material: Material::GRANITE,
            shape,
            flags: TileFlags::NONE,
        };
        let bottom = top.offset(1, 0, -1);
        w.grid.set(top, tile(Shape::StairsDown));
        w.grid.set(top.offset(0, 0, -1), tile(Shape::StairsUp));
        w.grid.set(bottom, tile(Shape::Floor));
        w.place_structure(StructureKind::Bed, bottom, Material::WOOD, false);
        w.rebuild_caches();
        assert_eq!(read(&w, i).places[0].reachable, None);
        w.ensure_nav();
        assert_eq!(read(&w, i).places[0].reachable, Some(true));
        w.grid.set(top.offset(0, 0, -1), tile(Shape::Wall));
        w.rebuild_caches();
        w.ensure_nav();
        assert_eq!(read(&w, i).places[0].reachable, Some(false));
        assert_eq!(read(&w, i).counted(), 1);
    }
    #[test]
    fn review_is_passive_across_reload() {
        let (mut w, _, _) = camp();
        w.meta.autoplan = true;
        w.meta.tick = projects::AT - 1;
        let mut control = save::decode(&save::encode(&Snapshot::capture(&w)).unwrap())
            .unwrap()
            .restore();
        let mut watch = Watch::default();
        for _ in 0..10 {
            watch.step(&mut w, false);
            control.step();
        }
        assert_eq!(digest(&w), digest(&control));
        assert!(!watch.pending.is_empty());
    }
}
