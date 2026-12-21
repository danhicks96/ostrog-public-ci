//! OST-825. Exercise the hourly planner with an already finished house.
use hf_sim::houses;
use hf_sim::society::{SuggestNeed, Suggestion};
use hf_sim::structures::StructureKind as K;
use hf_sim::systems::settlement;
use hf_sim::time::TICKS_PER_HOUR;
use hf_sim::work::DesignationKind as D;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn house() -> World {
    let mut w = World::opening_world(5);
    w.designations.clear();
    w.items.clear();
    w.structures.clear();
    let c = &mut w.communities[0];
    let site = c.home;
    c.house_sites = vec![site];
    c.house_plans.clear();
    c.house_stage = vec![3];
    let people = c.members.len();
    let plan = houses::plan(&w, site);
    for (p, _) in houses::walls(&plan.floor) {
        w.grid.set(p, Tile::solid(Material::WOOD));
    }
    for p in &plan.floor {
        w.roofs.insert(
            *p,
            hf_sim::building::Roof {
                material: Material::THATCH,
                quality: 0.6,
                built: 0,
                snow: 0.0,
            },
        );
        w.grid.set(p.offset(0, 0, -1), Tile::solid(Material::WOOD));
    }
    // No outstanding stock or bed orders to shut the furnishing gate.
    for i in 0..6 {
        w.place_structure(K::Stockpile, site.offset(7, i, 0), Material::SOIL, false);
    }
    for i in 0..people {
        w.place_structure(K::Bed, site.offset(-7, i as i32, 0), Material::WOOD, false);
    }
    w.meta.autoplan = true;
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    w
}

#[test]
fn the_planner_writes_a_suggestion_for_each_furniture_post() {
    let mut w = house();
    settlement::step(&mut w);
    let c = &w.communities[0];
    let orders: Vec<_> = w
        .designations
        .iter()
        .filter(|d| {
            d.community == Some(c.id)
                && matches!(
                    d.kind,
                    D::BuildStructure(K::Table | K::Stool | K::Chest | K::Lamp | K::Workbench, _)
                )
        })
        .collect();
    assert!(orders
        .iter()
        .any(|d| matches!(d.kind, D::BuildStructure(K::Table, _))));
    assert!(orders
        .iter()
        .any(|d| matches!(d.kind, D::BuildStructure(K::Workbench, _))));
    for d in &orders {
        assert!(d.owner.is_none());
        let need = if matches!(d.kind, D::BuildStructure(K::Workbench, _)) {
            SuggestNeed::Craft
        } else {
            SuggestNeed::Furnish
        };
        let expected = Suggestion {
            kind: d.kind,
            pos: d.pos,
            need,
            since: d.created,
            awaiting_adoption: false,
        };
        assert_eq!(c.suggestions.iter().filter(|s| **s == expected).count(), 1);
    }
    let original = c.suggestions.clone();
    assert_eq!(original.len(), orders.len());
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert_eq!(
        w.communities[0].suggestions, original,
        "no duplicate or new age"
    );
}

#[test]
fn a_finished_or_withdrawn_post_stops_being_a_suggestion() {
    let mut w = house();
    settlement::step(&mut w);
    let before = w.communities[0].suggestions.clone();
    let table = before
        .iter()
        .find(|s| matches!(s.kind, D::BuildStructure(K::Table, _)))
        .unwrap();
    let bench = before
        .iter()
        .find(|s| matches!(s.kind, D::BuildStructure(K::Workbench, _)))
        .unwrap();
    let lamp = before
        .iter()
        .find(|s| matches!(s.kind, D::BuildStructure(K::Lamp, _)))
        .unwrap();
    w.designations
        .iter_mut()
        .find(|d| d.pos == table.pos && d.kind == table.kind)
        .unwrap()
        .done = true;
    w.place_structure(K::Table, table.pos, Material::WOOD, false);
    w.designations
        .retain(|d| d.pos != bench.pos || d.kind != bench.kind);
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    let active = &w.communities[0].suggestions;
    assert!(!active.contains(table));
    assert!(
        !active.contains(bench),
        "a replacement post has its own age"
    );
    assert!(active.contains(lamp));
    // Removing the house withdraws the reason even if an old order survives.
    w.communities[0].house_sites.clear();
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert!(!w.communities[0].suggestions.contains(lamp));
}

#[test]
fn an_unroofed_tile_has_a_roof_suggestion_instead_of_an_unposted_table() {
    let mut w = house();
    let c = &w.communities[0];
    let plan = houses::plan(&w, c.house_sites[0]);
    let spot = houses::table_spot(&w, &plan, houses::bed_gap(&w, c.id)).unwrap();
    w.roofs.clear();
    settlement::step(&mut w);
    let active = &w.communities[0].suggestions;
    assert!(active
        .iter()
        .any(|s| s.pos == spot && matches!(s.kind, D::BuildRoof(_))));
    assert!(!active
        .iter()
        .any(|s| matches!(s.kind, D::BuildStructure(K::Table, _))));
}

#[test]
fn old_communities_start_empty_and_only_the_newest_sixty_four_posts_survive() {
    let mut w = house();
    let c = &w.communities[0];
    let old = rmp_serde::to_vec_named(c).unwrap();
    assert!(!old
        .windows(b"suggestions".len())
        .any(|w| w == b"suggestions"));
    let old: hf_sim::society::Community = rmp_serde::from_slice(&old).unwrap();
    assert!(old.suggestions.is_empty());
    assert_eq!(old.last_survival_order_day, None);
    let site = c.home;
    let cid = c.id;
    for n in 0..65 {
        let pos = site.offset(10 + n % 10, 10 + n / 10, 0);
        let mut d = settlement::make(&mut w, D::BuildWall(Material::WOOD), pos, 6);
        d.created -= 65 - n as u64;
        d.community = Some(cid);
        w.communities[0].suggestions.push(Suggestion {
            pos,
            kind: d.kind,
            since: d.created,
            need: SuggestNeed::Other,
            awaiting_adoption: false,
        });
        w.designations.push(d);
    }
    let last = w.communities[0].suggestions[64];
    let first = w.communities[0].suggestions[0];
    settlement::step(&mut w);
    let c = &w.communities[0];
    assert_eq!(c.suggestions.len(), 64);
    assert!(!c.suggestions.contains(&first));
    assert!(c.suggestions.contains(&last));
    let saved = rmp_serde::to_vec_named(c).unwrap();
    let restored: hf_sim::society::Community = rmp_serde::from_slice(&saved).unwrap();
    assert_eq!(restored.suggestions, c.suggestions);
}

#[test]
fn the_first_roof_still_matters_after_the_walls_are_up() {
    let mut w = house();
    w.roofs.clear();
    w.communities[0].house_stage[0] = 2;
    w.structures.retain(|s| !s.kind.is_sleeping_place());
    settlement::step(&mut w);
    let roof = w.communities[0]
        .suggestions
        .iter()
        .find(|s| matches!(s.kind, D::BuildRoof(_)))
        .unwrap();
    assert_eq!(roof.need, SuggestNeed::FirstShelter);
}

// Start with a site the normal planner would choose. Model the next step of
// adoption by offering that task first, before anyone places the order.
fn offered(w: &mut World, need: SuggestNeed) -> Suggestion {
    let cid = w.communities[0].id;
    let mut direct = w.clone();
    settlement::step(&mut direct);
    let d = direct
        .designations
        .iter()
        .find(|d| {
            d.community == Some(cid)
                && match need {
                    SuggestNeed::Food => d.kind == D::Sow,
                    SuggestNeed::FirstShelter => matches!(d.kind, D::BuildRoof(_)),
                    SuggestNeed::Sleep => matches!(d.kind, D::BuildStructure(K::Bed, _)),
                    SuggestNeed::Furnish => matches!(d.kind, D::BuildStructure(K::Table, _)),
                    _ => false,
                }
        })
        .unwrap();
    let s = Suggestion {
        kind: d.kind,
        pos: d.pos,
        need,
        since: w.meta.tick,
        awaiting_adoption: true,
    };
    if need == SuggestNeed::Food {
        w.communities[0].field_tiles = direct.communities[0].field_tiles.clone();
    }
    w.communities[0].suggestions.push(s);
    s
}

fn until_due(w: &mut World, s: Suggestion) -> hf_sim::work::DesignationId {
    let cid = w.communities[0].id;
    let orders = |w: &World| {
        w.designations
            .iter()
            .filter(|d| d.community == Some(cid) && d.pos == s.pos && d.kind == s.kind)
            .cloned()
            .collect::<Vec<_>>()
    };
    for hour in 0..6 {
        w.meta.tick = s.since + hour * TICKS_PER_HOUR;
        settlement::step(w);
        assert!(orders(w).is_empty(), "already ordered after {hour} hours");
        assert!(w.communities[0].suggestions.contains(&s));
    }
    w.meta.tick = s.since + 6 * TICKS_PER_HOUR - 1;
    settlement::step(w);
    assert!(orders(w).is_empty());
    w.meta.tick += 1;
    settlement::step(w);
    settlement::step(w); // Repeating the same planning hour must be harmless.
    let posted = orders(w);
    assert_eq!(posted.len(), 1, "missing or duplicate fallback for {s:?}");
    assert_eq!(posted[0].created, w.meta.tick);
    assert_eq!(posted[0].owner, None);
    assert!(!w.communities[0].suggestions.contains(&s));
    posted[0].id
}

#[test]
fn a_short_store_gets_its_field_within_six_hours() {
    let mut w = house();
    let cid = w.communities[0].id;
    assert_eq!(settlement::food_days(&w, cid), 0.0);
    // Hold every sowing job offered at this site. A single deferred
    // tile should not let the other plots mask an immediate direct order.
    let mut direct = w.clone();
    settlement::step(&mut direct);
    let field: Vec<_> = direct
        .designations
        .iter()
        .filter(|d| d.kind == D::Sow && d.community == Some(cid))
        .map(|d| Suggestion {
            kind: d.kind,
            pos: d.pos,
            need: SuggestNeed::Food,
            since: w.meta.tick,
            awaiting_adoption: true,
        })
        .collect();
    assert!(field.len() > 1);
    w.communities[0].field_tiles = direct.communities[0].field_tiles.clone();
    w.communities[0].suggestions.extend_from_slice(&field);
    let ordered = |w: &World| {
        w.designations
            .iter()
            .filter(|d| d.kind == D::Sow && d.community == Some(cid))
            .map(|d| (d.id, d.pos, d.owner, d.created))
            .collect::<Vec<_>>()
    };
    for hour in 0..6 {
        settlement::step(&mut w);
        let jobs = ordered(&w);
        assert_eq!(
            w.communities[0]
                .suggestions
                .iter()
                .filter(|s| s.awaiting_adoption)
                .count(),
            field.len()
        );
        assert!(jobs.is_empty(), "already posted after {hour} hours");
        w.meta.tick += TICKS_PER_HOUR;
    }
    settlement::step(&mut w);
    let jobs = ordered(&w);
    assert_eq!(jobs.len(), field.len());
    for s in field {
        assert!(jobs.iter().any(|(_, pos, owner, created)| *pos == s.pos
            && owner.is_none()
            && *created == w.meta.tick));
    }
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert_eq!(ordered(&w), jobs);
}

/// These scenes read the shared dusk (20:00) and night. A person with a saved rhythm has their own
/// dusk and night (OST-262), so give everyone the shared clock the scene was written for.
fn on_the_shared_clock(w: &mut World) {
    for a in &mut w.agents {
        a.rhythm = None;
    }
}

#[test]
fn the_first_shelter_is_built_before_the_first_night_even_unadopted() {
    use hf_sim::mind::Activity;
    use hf_sim::systems::perceive;
    use hf_sim::time::{Calendar, TICKS_PER_DAY};
    use hf_sim::{chronicle::Chronicle, Session};

    let mut w = house();
    on_the_shared_clock(&mut w);
    // One supported tile left to cover. At 20:00 there are two hours to night.
    w.meta.tick = w.meta.tick / TICKS_PER_DAY * TICKS_PER_DAY + 14 * TICKS_PER_HOUR;
    let site = w.communities[0].house_sites[0];
    let floor = houses::plan(&w, site).floor;
    let last = houses::heart(&floor).unwrap();
    w.roofs.remove(&last);
    w.communities[0].house_stage[0] = 2;
    w.structures.retain(|s| !s.kind.is_sleeping_place());
    let who = w.communities[0].members[0];
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    w.agents[i].pos = last;
    w.agents[i].from = last;
    w.agents[i].knowledge = Default::default();
    w.agents[i].activity = Activity::Idle;
    w.rebuild_caches();
    let s = offered(&mut w, SuggestNeed::FirstShelter);
    assert_eq!(s.pos, last);
    let id = until_due(&mut w, s);
    assert!(!w.roofs.contains_key(&last), "an order is not a roof");

    // Give the worker a real look at the nearby plank before they decide.
    // Leave competing jobs, the reservation and the choice to the simulation.
    let supply = *floor
        .iter()
        .find(|&&p| p != last && p.dist(last) == 1 && !w.designations.iter().any(|d| d.pos == p))
        .unwrap();
    let order = w.designations.iter().find(|d| d.id == id).unwrap().clone();
    let mut without = w.clone();
    without.ensure_nav();
    perceive::step(&mut without);
    let mut control = Session::new(without, Chronicle::in_memory().unwrap());
    for req in &order.requirements {
        w.drop_item(req.kind, req.needed, supply);
    }
    w.ensure_nav();
    perceive::step(&mut w);
    let deadline = w.meta.tick + 2 * TICKS_PER_HOUR;
    let mut sim = Session::new(w, Chronicle::in_memory().unwrap());
    let mut took_job = false;
    while sim.world.meta.tick < deadline && !sim.world.roofs.contains_key(&last) {
        sim.step().unwrap();
        control.step().unwrap();
        took_job |= matches!(&sim.world.agents[i].activity,
            Activity::Working { plan } if plan.designation == id);
    }
    let w = &sim.world;
    assert!(took_job);
    assert!(!control.world.roofs.contains_key(&last));
    assert!(control
        .world
        .designations
        .iter()
        .any(|d| d.id == id && !d.done));
    assert!(w.designations.iter().any(|d| d.id == id && d.done));
    assert!(floor.iter().all(|p| w.roofs.contains_key(p)));
    assert!(!Calendar::is_night(w.meta.tick));
}

#[test]
fn the_call_for_help_records_an_order_once_a_day_even_after_reload() {
    use hf_sim::events::{EventKind, Severity};
    use hf_sim::view::narrate;
    use hf_sim::{digest::digest, save};
    let mut w = house();
    // Start at noon, so the first two releases share a date (18 and
    // 19) while the third crosses midnight (01 the next day).
    let day = hf_sim::time::TICKS_PER_DAY;
    w.meta.tick = w.meta.tick / day * day + 12 * TICKS_PER_HOUR;
    let s = offered(&mut w, SuggestNeed::Food);
    let mut planner = w.clone();
    planner.communities[0].suggestions.clear();
    settlement::step(&mut planner);
    let more: Vec<_> = planner
        .designations
        .iter()
        .filter(|d| d.kind == D::Sow && d.pos != s.pos)
        .take(2)
        .map(|d| Suggestion {
            pos: d.pos,
            since: s.since + TICKS_PER_HOUR,
            ..s
        })
        .collect();
    assert_eq!(more.len(), 2);
    w.communities[0].suggestions.push(more[0]);
    let id = until_due(&mut w, s);
    let calls = |w: &World| {
        w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "survival_order")
            .cloned()
            .collect::<Vec<_>>()
    };
    let first = calls(&w);
    assert_eq!(first.len(), 1);
    let e = &first[0];
    assert!(
        matches!(e.kind, EventKind::SurvivalOrder { community, order, since, .. }
        if community == w.communities[0].id && order == id && since == s.since)
    );
    assert_eq!(
        (e.tick, e.at, e.severity),
        (w.meta.tick, Some(s.pos), Severity::Minor)
    );
    assert!(e.participants().is_empty());
    assert!(narrate::line(&w, e).contains("order for sowing"));

    let mut record = hf_sim::chronicle::Chronicle::in_memory().unwrap();
    record.record(&first).unwrap();
    assert_eq!(
        record.counts_between(e.tick, e.tick + 1).unwrap(),
        vec![("survival_order".into(), 1)]
    );
    let (_, tick, detail) = record.row(e.id).unwrap().unwrap();
    let recalled = hf_sim::view::history::event_from_row(e.id.0 as i64, tick, &detail).unwrap();
    assert_eq!(recalled.kind, e.kind);
    assert_eq!(narrate::line(&w, &recalled), narrate::line(&w, e));
    w.events.drain();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("orders.hfsave");
    save::write(&w, &mut record, &path).unwrap();
    let (mut resumed, mut record) = save::read(&path).unwrap();
    assert_eq!(digest(&resumed), digest(&w));
    assert_eq!(record.row(e.id).unwrap().unwrap().2, detail);
    resumed.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut resumed);
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert!(w
        .designations
        .iter()
        .any(|d| d.pos == more[0].pos && d.kind == D::Sow));
    assert_eq!(digest(&resumed), digest(&w));
    let mut w = resumed;
    assert!(calls(&w).is_empty());
    let initial_ids = |w: &World| {
        w.designations
            .iter()
            .filter(|d| d.pos == s.pos && d.kind == s.kind)
            .map(|d| d.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(initial_ids(&w), vec![id]);

    // A newly offered plot after today's call can get tomorrow's first call.
    w.designations.retain(|d| d.pos != more[1].pos);
    w.communities[0].suggestions.push(Suggestion {
        since: w.meta.tick,
        ..more[1]
    });
    w.meta.tick += 6 * TICKS_PER_HOUR;
    settlement::step(&mut w);
    settlement::step(&mut w);
    assert_eq!(initial_ids(&w), vec![id]);
    assert_eq!(w.meta.tick / day, e.tick / day + 1);
    assert_eq!(calls(&w).len(), 1);
    assert_eq!(calls(&w)[0].at, Some(more[1].pos));
    record.record(&calls(&w)).unwrap();
    assert_eq!(
        record.counts_between(e.tick, w.meta.tick + 1).unwrap(),
        vec![("survival_order".into(), 2)]
    );
}

#[test]
fn full_stores_or_an_adopter_prevent_a_fallback() {
    use hf_sim::items::ItemKind;
    use hf_sim::plants::{Plant, PlantKind};
    let mut w = house();
    let s = offered(&mut w, SuggestNeed::Food);
    let cid = w.communities[0].id;
    w.meta.tick += 6 * TICKS_PER_HOUR;
    let mut adopted = w.clone();
    let mut order = settlement::make(&mut adopted, D::Sow, s.pos, 3);
    order.community = Some(cid);
    order.owner = Some(adopted.communities[0].members[0]);
    adopted.designations.push(order.clone());
    settlement::step(&mut adopted);
    assert!(!adopted.communities[0].suggestions.contains(&s));
    assert_eq!(
        adopted
            .designations
            .iter()
            .filter(|d| d.pos == s.pos)
            .count(),
        1
    );
    assert!(adopted
        .designations
        .iter()
        .any(|d| d.id == order.id && d.owner == order.owner));
    assert_eq!(adopted.communities[0].last_survival_order_day, None);

    // Exactly two days. Withholding an order must also leave the site alone.
    w.plants.retain(|p| p.pos != s.pos);
    w.plants.push(Plant::new(s.pos, PlantKind::Shrub, 0.5, 0));
    let mut early = w.clone();
    early.meta.tick -= TICKS_PER_HOUR;
    settlement::step(&mut early);
    assert!(early.communities[0].suggestions.contains(&s));
    assert!(!early.designations.iter().any(|d| d.pos == s.pos));
    assert!(early.plants.iter().any(|p| p.pos == s.pos && p.alive));
    use hf_sim::{digest::digest, save};
    let bytes = save::encode(&save::snapshot::Snapshot::capture(&early)).unwrap();
    let mut resumed = save::decode(&bytes).unwrap().restore();
    for trial in [&mut early, &mut resumed] {
        trial.meta.tick += TICKS_PER_HOUR;
        settlement::step(trial);
    }
    assert_eq!(digest(&early), digest(&resumed));
    let call = |trial: &World| {
        trial
            .events
            .pending
            .iter()
            .find(|e| e.kind_name() == "survival_order")
            .unwrap()
            .kind
            .clone()
    };
    assert_eq!(call(&early), call(&resumed));
    assert!(early
        .designations
        .iter()
        .any(|d| d.pos == s.pos && d.kind == D::Uproot && d.owner.is_none()));

    let meals = 6 * w.communities[0].members.len() as u32;
    w.drop_item(ItemKind::Meal, meals, w.communities[0].home);
    assert_eq!(settlement::food_days(&w, cid), 2.0);
    settlement::step(&mut w);
    assert!(!w
        .designations
        .iter()
        .any(|d| d.kind == D::Sow && d.pos == s.pos));
    assert!(w.plants.iter().any(|p| p.pos == s.pos));
    assert_eq!(w.communities[0].last_survival_order_day, None);
    assert!(!w.designations.iter().any(|d| d.pos == s.pos));
    assert!(w.communities[0].suggestions.contains(&s));
    w.items.clear();
    w.meta.tick += TICKS_PER_HOUR;
    settlement::step(&mut w);
    // Short again. The fallback orders the necessary labour, not a free
    // change to the plot. Only after that trip can the sow order appear.
    assert!(!w.communities[0].suggestions.contains(&s));
    assert!(w.plants.iter().any(|p| p.pos == s.pos && p.alive));
    let orders: Vec<_> = w.designations.iter().filter(|d| d.pos == s.pos).collect();
    assert_eq!(orders.len(), 1);
    let d = orders[0];
    assert_eq!((d.kind, d.owner, d.community), (D::Uproot, None, Some(cid)));
    let calls: Vec<_> = w
        .events
        .pending
        .iter()
        .filter(|e| e.kind_name() == "survival_order")
        .collect();
    assert_eq!(calls.len(), 1);
    assert!(
        matches!(&calls[0].kind, hf_sim::events::EventKind::SurvivalOrder {order, since, what, ..}
        if *order == d.id && *since == s.since && *what == d.label())
    );
    let id = d.id;
    // house() seals the wall ring. Stage a field hand outside after
    // posting, then use the actual plan, leases and work ticks.
    let who = w.spawn_agent(hf_sim::agents::Species::Person, s.pos);
    w.join_community(who, cid);
    w.ensure_nav();
    let i = w.agents.iter().position(|a| a.id == who).unwrap();
    let d = w.designations.iter().find(|d| d.id == id).unwrap();
    let job = hf_sim::work::planner::plan_for(&w, who, d).unwrap();
    assert!(w
        .reservations
        .acquire_all(who, &job.keys, w.meta.tick + 4800));
    w.agents[i].activity = hf_sim::mind::Activity::Working { plan: job.plan };
    for _ in 0..4800 {
        if hf_sim::systems::work::run(&mut w, i) {
            break;
        }
        hf_sim::systems::movement::step(&mut w);
        w.meta.tick += 1;
    }
    assert!(w.reservations.held_by(who).is_empty());
    assert!(!w.plants.iter().any(|p| p.pos == s.pos));
    w.meta.tick = w.meta.tick.div_ceil(TICKS_PER_HOUR) * TICKS_PER_HOUR;
    settlement::step(&mut w);
    assert_eq!(
        w.events
            .pending
            .iter()
            .filter(|e| e.kind_name() == "survival_order")
            .count(),
        1
    );
    assert!(w
        .designations
        .iter()
        .any(|d| d.kind == D::Sow && d.pos == s.pos));
    assert!(!w.plants.iter().any(|p| p.pos == s.pos));
}

#[test]
fn a_bed_can_wait_until_dusk_and_a_table_never_becomes_an_emergency() {
    use hf_sim::time::TICKS_PER_DAY;
    let mut w = house();
    on_the_shared_clock(&mut w);
    w.meta.tick = w.meta.tick / TICKS_PER_DAY * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    let table = offered(&mut w, SuggestNeed::Furnish);
    let mut furnished = w.clone();
    furnished.meta.tick += 8 * TICKS_PER_HOUR;
    settlement::step(&mut furnished);
    assert!(furnished.communities[0].suggestions.contains(&table));
    assert!(!furnished
        .designations
        .iter()
        .any(|d| d.pos == table.pos && d.kind == table.kind));
    assert_eq!(furnished.communities[0].last_survival_order_day, None);

    w.structures.retain(|s| !s.kind.is_sleeping_place());
    let who = w.communities[0].members[0];
    let outside = w.communities[0].home.offset(-7, 0, 0);
    let a = w.agents.iter_mut().find(|a| a.id == who).unwrap();
    a.pos = outside;
    a.knowledge = Default::default();
    w.rebuild_caches();
    w.weather.sky = hf_sim::systems::weather::Sky::Clear;
    let s = offered(&mut w, SuggestNeed::Sleep);
    for hour in [18, 19, 20] {
        w.meta.tick = s.since + (hour - 12) * TICKS_PER_HOUR;
        settlement::step(&mut w);
        let bed = w
            .designations
            .iter()
            .find(|d| d.kind == s.kind && d.pos == s.pos);
        assert_eq!(bed.is_some(), hour == 20, "at hour {hour}");
        if let Some(d) = bed {
            assert_eq!(d.owner, None);
        }
    }
}
