//! C67: a house is grown from what its household needs, a tile of floor at a time over the
//! ground there is, and walled round whatever floor was claimed; not set down from a template.

use std::collections::BTreeSet;

use hf_sim::houses::{layout, walls};
use hf_sim::ids::{CommunityId, TilePos};
use hf_sim::mind::ThoughtKind;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::work::DesignationKind;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn territory(seed: u64, party: usize) -> (World, CommunityId) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.plants.clear();
    w.meta.founding_site = TilePos::new(14, 14, 2);
    w.meta.tick = TICKS_PER_HOUR * 7;
    w.rebuild_caches();
    let ids = w.found_party(party);
    let cid = w
        .agents
        .iter()
        .find(|a| a.id == ids[0])
        .unwrap()
        .community
        .unwrap();
    w.meta.autoplan = true;
    w.ensure_nav();
    (w, cid)
}

fn a_morning(w: &mut World, cid: CommunityId) {
    let tick = w.meta.tick;
    for a in w.agents.iter_mut().filter(|a| a.community == Some(cid)) {
        a.thoughts.add(ThoughtKind::SleptRough, tick, None);
    }
    let day = w.meta.tick / TICKS_PER_DAY;
    w.meta.tick = day * TICKS_PER_DAY + hf_sim::systems::projects::AT;
    hf_sim::systems::projects::step(w);
    for _ in 0..2 {
        w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
        hf_sim::systems::settlement::step(w);
    }
}

fn wall_orders(w: &World) -> BTreeSet<TilePos> {
    w.designations
        .iter()
        .filter(|d| {
            matches!(
                d.kind,
                DesignationKind::BuildWall(_) | DesignationKind::BuildDoor
            )
        })
        .map(|d| d.pos)
        .collect()
}

/// The walls stand and the roof is on.
fn finish(w: &mut World, cid: CommunityId) {
    let c = w.communities.iter().find(|c| c.id == cid).unwrap();
    let plan = hf_sim::houses::plan(w, *c.house_sites.last().unwrap());
    for (q, _) in walls(&plan.floor) {
        if w.grid.get(q).shape != hf_sim::world::Shape::Wall {
            w.grid.set(q, Tile::solid(Material::WOOD));
        }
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
    }
    w.designations.clear();
    w.rebuild_caches();
    w.ensure_nav();
}

fn next_hour(w: &mut World) {
    w.meta.tick = (w.meta.tick / TICKS_PER_HOUR + 1) * TICKS_PER_HOUR;
    hf_sim::systems::settlement::step(w);
}

fn beds_ordered(w: &World, floor: &[TilePos]) -> usize {
    w.designations
        .iter()
        .filter(|d| {
            matches!(
                d.kind,
                DesignationKind::BuildStructure(StructureKind::Bed, _)
            ) && floor.contains(&d.pos)
        })
        .count()
}

#[test]
fn a_house_is_grown_to_its_household() {
    // Two people and eight: before C67 both got the same 7×6.
    let (mut small, sc) = territory(6701, 2);
    a_morning(&mut small, sc);
    let (mut big, bc) = territory(6702, 8);
    a_morning(&mut big, bc);
    let plan_of = |w: &World, cid: CommunityId| {
        let c = w.communities.iter().find(|c| c.id == cid).unwrap();
        assert_eq!(c.house_sites.len(), 1);
        hf_sim::houses::plan(w, c.house_sites[0])
    };
    let (ps, pb) = (plan_of(&small, sc), plan_of(&big, bc));
    let gap = 2;
    assert!(layout(&ps, gap).beds.len() >= 2);
    assert!(layout(&pb, gap).beds.len() >= 8);
    assert!(
        ps.floor.len() + 8 <= pb.floor.len(),
        "two get a smaller floor than eight: {} and {}",
        ps.floor.len(),
        pb.floor.len()
    );
    // The walls ordered are the line round the floor claimed, and one door, facing home.
    for (w, p) in [(&small, &ps), (&big, &pb)] {
        let ring: BTreeSet<TilePos> = walls(&p.floor).into_iter().map(|(q, _)| q).collect();
        assert_eq!(wall_orders(w), ring);
        assert_eq!(p.doors.len(), 1);
        assert!(ring.contains(&p.doors[0]));
    }
}

#[test]
fn a_big_folk_needs_more_floor() {
    let (w, _) = territory(6703, 2);
    let home = w.communities[0].home;
    let near = home.offset(-7, -5, 0);
    let most = hf_sim::houses::new_house(&w, near, home, 6, 2).unwrap();
    let big = hf_sim::houses::new_house(&w, near, home, 6, 3).unwrap();
    assert!(layout(&big, 3).beds.len() >= 6);
    assert!(
        big.floor.len() > most.floor.len(),
        "{} {}",
        big.floor.len(),
        most.floor.len()
    );
}

#[test]
fn the_floor_keeps_off_what_stands_in_the_way() {
    // A boulder where the house would go: the floor grows round it, with a way between.
    let (mut w, cid) = territory(6713, 6);
    let home = w.communities[0].home;
    let near = home.offset(-7, -5, 0);
    let first = hf_sim::houses::new_house(&w, near, home, 6, 2).unwrap();
    let rock = hf_sim::houses::heart(&first.floor).unwrap();
    w.grid.set(rock, Tile::solid(Material::GRANITE));
    w.rebuild_caches();
    w.ensure_nav();
    a_morning(&mut w, cid);
    let c = w.communities.iter().find(|c| c.id == cid).unwrap();
    let plan = hf_sim::houses::plan(&w, c.house_sites[0]);
    for p in plan
        .floor
        .iter()
        .chain(walls(&plan.floor).iter().map(|(q, _)| q))
    {
        assert!(
            (p.x - rock.x).abs().max((p.y - rock.y).abs()) >= 2,
            "{p:?} by the rock at {rock:?}"
        );
    }
}

#[test]
fn a_household_that_outgrows_its_house_adds_to_it() {
    let (mut w, cid) = territory(6705, 3);
    a_morning(&mut w, cid);
    finish(&mut w, cid);
    let origin = w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .house_sites[0];
    let before = hf_sim::houses::plan(&w, origin);
    let old_walls: BTreeSet<TilePos> = walls(&before.floor).into_iter().map(|(q, _)| q).collect();
    // Its beds are made; then five more come to live with them.
    for p in layout(&before, 2).beds {
        let id = w.alloc_structure_id();
        w.structures.push(hf_sim::structures::Structure {
            id,
            kind: StructureKind::Bed,
            pos: p,
            material: Material::WOOD,
            progress: 1.0,
            active: false,
            condition: 1.0,
            owner: None,
            quality: 0.5,
        });
    }
    let more = w.found_party(5);
    for id in more {
        let a = w.agents.iter_mut().find(|a| a.id == id).unwrap();
        a.community = Some(cid);
        w.communities
            .iter_mut()
            .find(|c| c.id == cid)
            .unwrap()
            .members
            .push(id);
    }
    // The house is seen to be roofed, its home is done, and they want more room.
    next_hour(&mut w);
    a_morning(&mut w, cid);
    a_morning(&mut w, cid);
    let c = w.communities.iter().find(|c| c.id == cid).unwrap();
    assert_eq!(
        c.house_sites.len(),
        1,
        "no second house: the first is added to"
    );
    let after = hf_sim::houses::plan(&w, origin);
    assert!(after.floor.len() > before.floor.len());
    assert!(before.floor.iter().all(|p| after.floor.contains(p)));
    // A door through the old wall between the old floor and the new.
    let between: Vec<TilePos> = after
        .doors
        .iter()
        .copied()
        .filter(|d| old_walls.contains(d) && !before.doors.contains(d))
        .collect();
    assert_eq!(between.len(), 1, "{:?}", after.doors);
    assert!(w
        .designations
        .iter()
        .any(|d| d.kind == DesignationKind::BuildDoor && d.pos == between[0]));
    // Built, the new floor takes beds.
    finish(&mut w, cid);
    let new: Vec<TilePos> = after
        .floor
        .iter()
        .copied()
        .filter(|p| !before.floor.contains(p))
        .collect();
    next_hour(&mut w);
    assert!(beds_ordered(&w, &new) >= 1);
}

#[test]
fn a_lamp_by_the_door_even_when_the_flanks_are_taken() {
    // #255 part 2: rooms added against the door side stand on the two tiles flanking the
    // door step, and the lamp there was skipped for good. A lamp belongs by the door: the
    // planner designates the nearest other open tile instead.
    let (mut w, cid) = territory(6706, 6);
    a_morning(&mut w, cid);
    finish(&mut w, cid);
    // The village has kept up with its other building (a store, a bed each, its hearth), so
    // the house-furnishing step is not held back by open build orders elsewhere.
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    for i in 0..4 {
        w.place_structure(
            StructureKind::Stockpile,
            home.offset(2 + i, 0, 0),
            Material::SOIL,
            true,
        );
    }
    for i in 0..6 {
        w.place_structure(
            StructureKind::Bed,
            home.offset(4 + i, 2, 0),
            Material::WOOD,
            false,
        );
    }
    w.place_structure(
        StructureKind::Hearth,
        home.offset(-2, 2, 0),
        Material::STONE_BLOCK,
        true,
    );
    let origin = w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .house_sites[0];
    let plan = hf_sim::houses::plan(&w, origin);
    let door = plan.doors[0];
    let (ox, oy) = [(0, 1), (0, -1), (1, 0), (-1, 0)]
        .into_iter()
        .find(|(dx, dy)| plan.floor.contains(&door.offset(-dx, -dy, 0)))
        .unwrap();
    let step = door.offset(ox, oy, 0);
    let (px, py) = (-oy, ox);
    let flanks = [step.offset(-px, -py, 0), step.offset(px, py, 0)];
    // Before anything stands in the way, this house would get its lamps (its flanks are
    // walkable open ground or the wall of the ring, as the grown plan leaves them).
    assert!(
        flanks
            .iter()
            .any(|p| w.grid.walkable(*p) && w.grid.get(*p).shape == hf_sim::world::Shape::Open),
        "a flank at {door:?} was a lamp spot before the rooms came"
    );
    // A room against the door side stands on both flanking tiles.
    for p in flanks {
        w.grid.set(p, Tile::solid(Material::GRANITE));
    }
    w.rebuild_caches();
    w.ensure_nav();
    next_hour(&mut w);
    let near: Vec<TilePos> = w
        .designations
        .iter()
        .filter(|d| {
            matches!(
                d.kind,
                DesignationKind::BuildStructure(StructureKind::Lamp, _)
            ) && d.pos.dist(door) <= 3
        })
        .map(|d| d.pos)
        .chain(
            w.structures
                .iter()
                .filter(|s| s.kind == StructureKind::Lamp && s.pos.dist(door) <= 3)
                .map(|s| s.pos),
        )
        .collect();
    assert!(!near.is_empty(), "no lamp within 3 of the door at {door}");
}

/// A finished, floored house of the first site with its door open and planks by the home,
/// and `beds` beds made on its first bed spots. Also gives the community's bed gap.
fn a_lived_in_house(beds: usize) -> (World, hf_sim::society::HousePlan, i32) {
    use hf_sim::items::ItemKind;
    use hf_sim::world::TileFlags;
    let (mut w, cid) = territory(6707, 4);
    a_morning(&mut w, cid);
    finish(&mut w, cid);
    let origin = w
        .communities
        .iter()
        .find(|c| c.id == cid)
        .unwrap()
        .house_sites[0];
    let plan = hf_sim::houses::plan(&w, origin);
    // `finish` walls the whole ring; this house is lived in, so its door is a door.
    for d in &plan.doors {
        let mut t = Tile::solid(Material::WOOD);
        t.flags = TileFlags(TileFlags::DOOR);
        w.grid.set(*d, t);
    }
    // The floor is laid.
    for p in &plan.floor {
        w.grid.set(p.offset(0, 0, -1), Tile::solid(Material::WOOD));
    }
    let gap = hf_sim::houses::bed_gap(&w, cid);
    make_beds(&mut w, &plan, gap, beds);
    // Planks enough for the tables, the stools and the chest, by the home.
    let home = w.communities.iter().find(|c| c.id == cid).unwrap().home;
    w.drop_item(ItemKind::Plank, 40, home);
    (w, plan, gap)
}

/// Beds made on the house's first `n` bed spots, the ones not made yet.
fn make_beds(w: &mut World, plan: &hf_sim::society::HousePlan, gap: i32, n: usize) {
    let beds = layout(plan, gap).beds;
    assert!(beds.len() >= n, "room for {n} beds: {}", beds.len());
    for p in beds.into_iter().take(n) {
        if !w.structures.iter().any(|s| s.pos == p) {
            put(w, StructureKind::Bed, p);
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
}

/// A finished piece of furniture set down at `p`.
fn put(w: &mut World, kind: StructureKind, p: TilePos) {
    let id = w.alloc_structure_id();
    w.structures.push(hf_sim::structures::Structure {
        id,
        kind,
        pos: p,
        material: Material::WOOD,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
}

/// Set down whatever the planner asks for, pass after pass, until it asks for nothing.
fn furnish(w: &mut World, plan: &hf_sim::society::HousePlan, gap: i32) {
    for _ in 0..12 {
        let next = hf_sim::houses::fittings_to_post(w, plan, gap);
        if next.is_empty() {
            return;
        }
        for (k, p) in next {
            put(w, k, p);
        }
    }
    panic!("the planner keeps asking for more");
}

fn run_days(w: &mut World, days: u64) {
    let end = w.meta.tick + days * hf_sim::time::TICKS_PER_DAY;
    while w.meta.tick < end {
        w.step();
    }
}

/// The tables and stools standing on the house's floor. Checks that every stool stands beside
/// a table, that there are at most two tables, and that nothing but a bed is on a bed spot.
fn tables_and_stools(
    w: &World,
    plan: &hf_sim::society::HousePlan,
    gap: i32,
) -> (Vec<TilePos>, Vec<TilePos>) {
    let built = |k: StructureKind| -> Vec<TilePos> {
        w.structures
            .iter()
            .filter(|s| s.kind == k && s.progress >= 1.0 && plan.floor.contains(&s.pos))
            .map(|s| s.pos)
            .collect()
    };
    let tables = built(StructureKind::Table);
    let stools = built(StructureKind::Stool);
    for s in &stools {
        assert!(
            tables
                .iter()
                .any(|t| t.z == s.z && (t.x - s.x).abs() + (t.y - s.y).abs() == 1),
            "the stool at {s:?} stands beside a table {tables:?}"
        );
    }
    assert!(tables.len() <= 2, "never more than two tables: {tables:?}");
    for b in layout(plan, gap).beds {
        assert!(
            !w.structures
                .iter()
                .any(|s| s.pos == b && s.kind != StructureKind::Bed),
            "the bed spot {b:?} is kept for a bed"
        );
    }
    (tables, stools)
}

/// OST-315: a house seats its household. With four beds made and planks in store, the planner
/// posts a stool for each sleeper, each one orthogonally beside a table, and the household
/// makes and sets them within three game-days. Before, every house got one table and two
/// stools on the four tiles nearest the door, whoever lived there and wherever the table stood.
#[test]
fn a_household_of_four_gets_four_seats() {
    let (mut w, plan, gap) = a_lived_in_house(4);
    // Keep the original untrained household and its shared morning. Someone
    // must still learn the craft before they can make any of these seats.
    for a in &mut w.agents {
        a.rhythm = None;
    }
    check_four_seats(w, plan, gap);
}

#[test]
fn a_household_with_personal_mornings_and_a_carpenter_seats_all_four() {
    use hf_sim::mind::techniques::{Learned, Technique};
    let (mut w, plan, gap) = a_lived_in_house(4);
    // Learning on the job depends on who tries and when. With different
    // mornings, give one resident the skill so this tests the furnishing.
    let now = w.tick();
    let a = w.agents.iter_mut().find(|a| a.community.is_some()).unwrap();
    assert!(a
        .techniques
        .learn(Technique::Carpentry, Learned::Past, 0.5, now));
    check_four_seats(w, plan, gap);
}

fn check_four_seats(mut w: World, plan: hf_sim::society::HousePlan, gap: i32) {
    run_days(&mut w, 3);
    let (tables, stools) = tables_and_stools(&w, &plan, gap);
    assert!(!tables.is_empty(), "a table is set");
    assert_eq!(stools.len(), 4, "four stools for four sleepers: {stools:?}");
}

/// OST-315 census follow-up: when a household grows, the seats it already has are counted, the
/// first table stays, and no fitting takes a bed spot the new beds need.
#[test]
fn a_growing_household_is_not_seated_twice() {
    let (mut w, plan, gap) = a_lived_in_house(1);
    furnish(&mut w, &plan, gap);
    let (tables, stools) = tables_and_stools(&w, &plan, gap);
    assert_eq!(
        (tables.len(), stools.len()),
        (1, 1),
        "a table and a stool for one"
    );
    let first = tables[0];
    // Three more come to sleep there: their beds go on the spots kept for them.
    let beds = layout(&plan, gap).beds;
    make_beds(&mut w, &plan, gap, 4);
    for b in beds.iter().take(4) {
        assert!(
            w.structures
                .iter()
                .any(|s| s.pos == *b && s.kind == StructureKind::Bed),
            "a bed at {b:?}"
        );
    }
    furnish(&mut w, &plan, gap);
    let (tables, stools) = tables_and_stools(&w, &plan, gap);
    assert!(tables.contains(&first), "the first table stays: {tables:?}");
    // The chest set for the household of one stays where it is, so a small house may seat
    // one fewer than four; never more than four, and the planner asks for nothing more.
    assert!(
        (3..=4).contains(&stools.len()),
        "a stool each for four as room allows, no more: {stools:?}"
    );
}

/// An old house keeps the stools of the old layout, one of them away from the table. Only the
/// seats beside a table count: the planner adds stools there until everyone is seated.
#[test]
fn a_stool_away_from_the_table_is_not_a_seat_at_it() {
    let (mut w, plan, gap) = a_lived_in_house(2);
    let lay = layout(&plan, gap);
    let t = lay.table[0];
    put(&mut w, StructureKind::Table, t);
    let away = lay
        .ground
        .iter()
        .copied()
        .find(|q| *q != t && (q.x - t.x).abs() + (q.y - t.y).abs() > 1)
        .expect("ground away from the table");
    put(&mut w, StructureKind::Stool, away);
    let next = hf_sim::houses::fittings_to_post(&w, &plan, gap);
    let stools: Vec<TilePos> = next
        .iter()
        .filter(|(k, _)| *k == StructureKind::Stool)
        .map(|(_, p)| *p)
        .collect();
    assert_eq!(stools.len(), 2, "two seats at the table for two: {next:?}");
}

/// An order that is soon done (a floor, clearing snow) on a tile beside the table does not
/// make the planner think the table has no room and order a second.
#[test]
fn a_passing_order_beside_the_table_is_no_reason_for_a_second() {
    for kind in [
        DesignationKind::BuildFloor(Material::WOOD),
        DesignationKind::ClearRoof,
    ] {
        let (mut w, plan, gap) = a_lived_in_house(1);
        furnish(&mut w, &plan, gap);
        let (tables, _) = tables_and_stools(&w, &plan, gap);
        let t = tables[0];
        let lay = layout(&plan, gap);
        let open: Vec<TilePos> = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .iter()
            .map(|(x, y)| t.offset(*x, *y, 0))
            .filter(|q| lay.ground.contains(q) && !w.structures.iter().any(|s| s.pos == *q))
            .collect();
        // As many sleepers as the table has seats, counting the one set for the first; the
        // order sits on one of the open sides.
        let want = 1 + open.len();
        assert!(
            !open.is_empty() && lay.beds.len() >= want,
            "room for the test"
        );
        make_beds(&mut w, &plan, gap, want);
        let d = hf_sim::systems::settlement::make(&mut w, kind, open[0], 4);
        w.designations.push(d);
        let next = hf_sim::houses::fittings_to_post(&w, &plan, gap);
        assert!(
            next.iter().all(|(k, _)| *k != StructureKind::Table),
            "no second table while the table has room ({kind:?}): {next:?}"
        );
    }
}

/// The beds of an upper room are sleepers of the house, and want seats at its table.
#[test]
fn the_upper_room_sleepers_are_seated_too() {
    let (mut w, mut plan, _) = a_lived_in_house(1);
    let up = plan.floor[0].offset(0, 0, 1);
    plan.upper_floor = vec![up, up.offset(1, 0, 0)];
    put(&mut w, StructureKind::Bed, up);
    put(&mut w, StructureKind::Bed, up.offset(1, 0, 0));
    assert_eq!(hf_sim::houses::sleepers_in(&w, &plan), 3);
}

#[test]
fn the_person_marking_the_floor_matters_but_cannot_skip_a_door_or_beds() {
    use hf_sim::mind::{Dispositions, Skill};
    let (mut w, cid) = territory(6703, 4);
    let home = w.communities[0].home;
    let near = home.offset(14, 12, 0);
    let builder = w
        .agents
        .iter()
        .position(|a| a.community == Some(cid) && a.of_age(w.meta.tick))
        .unwrap();
    w.agents[builder].skills.states[Skill::Construction as usize].level = 20.0;
    let draw = |w: &mut World, sociability: f32| {
        let a = &mut w.agents[builder];
        a.dispositions = Some(Dispositions {
            sociability,
            ..Default::default()
        });
        let plan = hf_sim::houses::new_house(w, near, home, 4, 2).unwrap();
        assert!(!plan.doors.is_empty());
        assert!(layout(&plan, 2).beds.len() >= 4);
        plan.floor.into_iter().collect::<BTreeSet<_>>()
    };
    assert_eq!(draw(&mut w, 0.0), draw(&mut w, 1.0));
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    let private = draw(&mut w, 0.0);
    let sociable = draw(&mut w, 1.0);
    assert_ne!(private, sociable);
    let total = |f: &BTreeSet<TilePos>| f.iter().map(|p| p.dist(home)).sum::<i32>();
    assert!(total(&private) * sociable.len() as i32 > total(&sociable) * private.len() as i32);
    assert_eq!(draw(&mut w, 0.0), private);
}

#[test]
fn dressed_blocks_can_run_out_partway_around_one_house() {
    use hf_sim::items::ItemKind;
    let (mut w, cid) = territory(6701, 2);
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    let home = w.communities[0].home;
    w.items.retain(|it| it.kind != ItemKind::StoneBlock);
    w.drop_item(ItemKind::StoneBlock, 8, home);
    a_morning(&mut w, cid);
    let mut stone = 0;
    let mut wood = 0;
    let mut doors = 0;
    for d in &w.designations {
        match d.kind {
            DesignationKind::BuildWall(Material::STONE_BLOCK) => {
                assert_eq!(
                    d.missing().collect::<Vec<_>>(),
                    vec![(ItemKind::StoneBlock, 1)]
                );
                stone += 1;
            }
            DesignationKind::BuildWall(Material::WOOD) => {
                assert_eq!(d.missing().collect::<Vec<_>>(), vec![(ItemKind::Plank, 2)]);
                wood += 1;
            }
            DesignationKind::BuildDoor => doors += 1,
            _ => continue,
        }
        assert!(!d.done);
        assert_ne!(w.grid.get(d.pos).shape, hf_sim::world::Shape::Wall);
    }
    assert!(
        stone > 0 && stone <= 8 && wood > 0,
        "{stone} stone, {wood} timber"
    );
    assert_eq!(doors, 1);
    assert_eq!(
        w.items
            .iter()
            .filter(|it| it.kind == ItemKind::StoneBlock)
            .map(|it| it.count)
            .sum::<u32>(),
        8
    );
}

#[test]
fn rain_prompts_a_supported_roof_before_the_last_wall() {
    let (mut w, cid) = territory(6701, 2);
    w.policy = hf_sim::policy::DecisionPolicy::enhanced();
    a_morning(&mut w, cid);
    w.weather.sky = hf_sim::systems::weather::Sky::Rain;
    next_hour(&mut w);
    let roof = |w: &World| {
        w.designations
            .iter()
            .find(|d| matches!(d.kind, DesignationKind::BuildRoof(_)))
            .map(|d| d.pos)
    };
    assert_eq!(roof(&w), None);
    let plan = hf_sim::houses::plan(&w, w.communities[0].house_sites[0]);
    let q = w
        .designations
        .iter()
        .find(|d| {
            matches!(d.kind, DesignationKind::BuildWall(_))
                && plan
                    .floor
                    .iter()
                    .any(|p| p.dist(d.pos) == 1 && (p.x == d.pos.x || p.y == d.pos.y))
        })
        .unwrap()
        .pos;
    w.grid.set(q, Tile::solid(Material::WOOD));
    w.designations.retain(|d| d.pos != q);
    next_hour(&mut w);
    let at = roof(&w).expect("a dry corner while the perimeter is still open");
    assert_eq!(at.dist(q), 1);
    assert!(hf_sim::building::supported(&w, at));
    assert!(!w.roofs.contains_key(&at));
    assert!(!wall_orders(&w).is_empty());
}
