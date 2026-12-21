//! #1819: where knowledge of a grave's place comes from. The burier and those who saw it dug
//! notice it, a warm talk passes it to someone who mourns the dead, and the words on the marker
//! name the place. What the bereaved are offered without any of these is in `grave_knowledge.rs`.

use hf_sim::accounts::{Account, Grave, How, Said};
use hf_sim::agents::Species;
use hf_sim::ids::{AgentId, EventId, StructureId, TilePos};
use hf_sim::mind::bereavement::{visit_key, Bereavement, Tie};
use hf_sim::mind::perception::can_see;
use hf_sim::mind::{Activity, Dispositions, Known, ThoughtKind};
use hf_sim::policy::DecisionPolicy;
use hf_sim::structures::{Structure, StructureKind};
use hf_sim::systems::{decide, feel};
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_YEAR};
use hf_sim::why::Cycle;
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn at(x: i32) -> TilePos {
    TilePos::new(x, 30, 2)
}

fn meadow() -> (World, AgentId, AgentId) {
    let mut w = World::generate(7, GenParams::small());
    w.policy = DecisionPolicy::baseline();
    w.flatten(2, 2, 60, 60, 1);
    w.items.clear();
    w.plants.clear();
    w.meta.autoplan = false;
    w.meta.tick = 30 * TICKS_PER_DAY + 10 * TICKS_PER_HOUR;
    w.meta.founding_site = at(30);
    w.rebuild_caches();
    w.weather.temperature_c = 22.0;
    w.ensure_nav();
    let me = w.spawn_agent(Species::Person, at(30));
    let home = w.found_community(at(30));
    let tick = w.meta.tick;
    let a = &mut w.agents[0];
    a.community = Some(home);
    a.born = tick as i64 - (25 * TICKS_PER_YEAR) as i64;
    a.traits.list.clear();
    a.skills = Default::default();
    a.techniques = Default::default();
    a.thoughts = Default::default();
    a.feelings = Default::default();
    a.beliefs = Default::default();
    a.needs.rest = 1.0;
    a.needs.hunger = 1.0;
    a.needs.thirst = 1.0;
    a.needs.social = 1.0;
    a.needs.warmth = 1.0;
    a.dispositions = Some(Dispositions {
        curiosity: 0.0,
        caution: 1.0,
        independence: 0.0,
        ..Default::default()
    });
    let dead = w.spawn_agent(Species::Person, at(55));
    w.agents[1].alive = false;
    w.agents[0].bereaved.push(Bereavement {
        who: dead,
        tie: Tie::Partner,
        bond: 1.0,
        since: tick,
    });
    w.trace_why(Some(me));
    (w, me, dead)
}

fn set_wall(w: &mut World, hidden: bool, target: TilePos) {
    if hidden {
        for y in 28..=32 {
            w.grid
                .set(TilePos::new(34, y, 2), Tile::solid(Material::GRANITE));
        }
    }
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    assert_eq!(can_see(&w.grid, at(30), target), !hidden);
    assert!(
        w.nav.as_ref().unwrap().reach(at(30), target),
        "grave must be reachable around the wall"
    );
}

fn place_grave(w: &mut World, dead: AgentId, pos: TilePos) -> StructureId {
    let tick = w.meta.tick;
    let sid = w.alloc_structure_id();
    w.structures.push(Structure {
        id: sid,
        kind: StructureKind::Grave,
        pos,
        material: Material::SOIL,
        progress: 1.0,
        active: false,
        condition: 1.0,
        owner: None,
        quality: 0.5,
    });
    w.graves.push(Grave {
        pos,
        dead,
        death: EventId(1),
        rite: EventId(2),
        laid: tick,
        words: Some("Dead, who carried the load".into()),
    });
    sid
}

fn choose(w: &mut World) -> Cycle {
    decide::step(w);
    w.why.as_ref().unwrap().latest().unwrap().clone()
}

fn visit_option(c: &Cycle) -> Option<&str> {
    c.options
        .iter()
        .find(|o| o.cycle == "visit_grave" && o.rejected.is_none())
        .map(|o| o.what.as_str())
}

#[test]
fn hidden_unknown_grave_is_not_offered_even_with_death_account() {
    // No grave: no visit.
    let (mut w, _, _) = meadow();
    set_wall(&mut w, true, at(37));
    assert_eq!(visit_option(&choose(&mut w)), None);

    // Hidden reachable grave at two positions, even when the mourner holds a death account:
    // knowing they died does not reveal where they were buried.
    for gap in [7, 8] {
        let (mut w, _, dead) = meadow();
        let target = at(30 + gap);
        let tick = w.meta.tick;
        w.agents[0].accounts.push(Account {
            death: EventId(1),
            of: Some(dead),
            at: target,
            said: Said::Sickness,
            teller: None,
            how: How::Told,
            heard: tick,
        });
        place_grave(&mut w, dead, target);
        set_wall(&mut w, true, target);
        let c = choose(&mut w);
        assert_eq!(
            visit_option(&c),
            None,
            "unknown hidden grave at {target} must not be offered: {c:#?}"
        );
    }

    // Out-of-sight grave on flat ground beyond sight_radius is also unknown.
    let (mut w, _, dead) = meadow();
    let far = at(50);
    place_grave(&mut w, dead, far);
    w.rebuild_caches();
    w.nav = None;
    w.ensure_nav();
    assert_eq!(visit_option(&choose(&mut w)), None);
}

#[test]
fn visible_grave_is_still_chosen() {
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    let c = choose(&mut w);
    let opt = visit_option(&c).expect("visible grave must be offered");
    assert!(opt.contains(&target.to_string()), "{opt}");
}

#[test]
fn reported_or_remembered_hidden_grave_is_offered() {
    // Arm 1: credibly told via Knowledge::note_heard (as from a warm talk) of the grave structure.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    let sid = place_grave(&mut w, dead, target);
    set_wall(&mut w, true, target);
    let tick = w.meta.tick;
    assert!(w.agents[0].knowledge.note_heard(
        Known::Structure(sid),
        target,
        tick,
        StructureKind::Grave as u16,
        0.6,
    ));
    let c = choose(&mut w);
    let opt = visit_option(&c).expect("reported grave structure must be offered");
    assert!(opt.contains(&target.to_string()), "{opt}");

    // Arm 2: told the marked grave's epitaph (How::Told + Said::Marked) naming the grave's tile.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, true, target);
    let tick = w.meta.tick;
    w.agents[0].accounts.push(Account {
        death: EventId(1),
        of: Some(dead),
        at: target,
        said: Said::Marked("Dead, who carried the load".into()),
        teller: None,
        how: How::Told,
        heard: tick,
    });
    let c = choose(&mut w);
    let opt = visit_option(&c).expect("retold marked grave must be offered");
    assert!(opt.contains(&target.to_string()), "{opt}");

    // Arm 3: real burial (`accounts::buried`) notes the grave for witnesses in sight,
    // not for someone behind a wall.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    w.agents[1].pos = target;
    let burier = w.spawn_agent(Species::Person, at(38));
    set_wall(&mut w, true, target);
    hf_sim::accounts::buried(&mut w, dead, EventId(1), EventId(2), Some(burier));
    let sid = w
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::Grave)
        .expect("buried created a grave structure")
        .id;
    let bi = w.agents.iter().position(|a| a.id == burier).unwrap();
    assert!(
        w.agents[bi].knowledge.get(Known::Structure(sid)).is_some(),
        "burier knows the grave they dug"
    );
    assert!(
        w.agents[0].knowledge.get(Known::Structure(sid)).is_none(),
        "walled-off mourner does not automatically learn the grave"
    );
    assert_eq!(visit_option(&choose(&mut w)), None);

    // Warm talk with the burier tells the bereaved mourner where the grave is.
    let me = w.agents[0].id;
    w.agents[bi].pos = at(31);
    w.agents[bi].relationships.entry(me).or_default().opinion = 0.9;
    w.agents[0].relationships.entry(burier).or_default().opinion = 0.9;
    w.agents[bi].activity = Activity::Talking {
        with: me,
        ticks_left: 1,
    };
    hf_sim::systems::act::step(&mut w);
    assert!(
        w.agents[0].knowledge.get(Known::Structure(sid)).is_some(),
        "warm talk shares the grave location with the bereaved"
    );
    w.agents[0].activity = Activity::Idle;
    w.agents[0].idle_ticks = 0;
    w.meta.tick += 1;
    let c = choose(&mut w);
    let opt = visit_option(&c).expect("grave learned in talk must now be offered");
    assert!(opt.contains(&target.to_string()), "{opt}");
}

#[test]
fn guards_and_away_body_mourning_still_hold() {
    // Visit cooldown still suppresses a visible grave.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    let until = w.meta.tick + TICKS_PER_DAY;
    w.agents[0].work_cooldowns.insert(visit_key(dead), until);
    assert_eq!(visit_option(&choose(&mut w)), None);

    // Hunger guard still suppresses a visible grave.
    let (mut w, _, dead) = meadow();
    let target = at(37);
    place_grave(&mut w, dead, target);
    set_wall(&mut w, false, target);
    w.agents[0].needs.hunger = 0.2;
    assert_eq!(visit_option(&choose(&mut w)), None);

    // Away-body mourning (no grave) keeps the Mourning thought intact without offering a visit.
    let (mut w, _, _) = meadow();
    let since = w.agents[0].bereaved[0].since;
    w.meta.tick = since - since % TICKS_PER_DAY + TICKS_PER_DAY + 450;
    feel::step(&mut w);
    let now = w.meta.tick;
    let mourning = w.agents[0]
        .thoughts
        .list
        .iter()
        .find(|t| t.kind == ThoughtKind::Mourning && t.until > now)
        .map(|t| t.weight)
        .unwrap_or(0.0);
    assert!(
        mourning < 0.0,
        "away-body mourning thought must stay active"
    );
    assert_eq!(visit_option(&choose(&mut w)), None);
}
