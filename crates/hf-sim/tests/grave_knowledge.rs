//! #1819: the bereaved walk to a grave only if they know of it: its marker in sight, or one they
//! have noticed or been told of. Knowing that someone has died is not knowing where they lie.
//! The graves here have not been read, so what is offered is to go and see whose they are; what
//! makes it a visit to their own dead is in `grave_sources.rs`. Each case is the real deliberation
//! step with its control.

use hf_sim::events::{EventKind, Severity};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::activity::Activity;
use hf_sim::mind::bereavement::{visit_key, Bereavement, Tie};
use hf_sim::mind::knowledge::Known;
use hf_sim::structures::StructureKind;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::world::{Material, Tile};
use hf_sim::World;

fn idx(w: &World, id: AgentId) -> usize {
    w.agents.iter().position(|a| a.id == id).unwrap()
}

/// A flat valley with a widow, fed and rested (`returned.1`), and a grave (`returned.2`) for her
/// partner (dead) `dx` tiles east of her, with its marker standing there. A wall of bare granite
/// one tile across stands four tiles east of her from eight tiles north to eight tiles south of
/// her when `walled`. Nothing is in her knowledge. It is midday, two days after the death.
fn staged(seed: u64, walled: bool, dx: i32, graved: bool) -> (World, AgentId, TilePos) {
    let mut w = World::generate(seed, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    let at = TilePos::new(24, 30, 2);
    w.meta.founding_site = at;
    w.rebuild_caches();
    let ids = w.found_party(2);
    w.meta.autoplan = false;
    let (dead, wid) = (ids[0], ids[1]);
    let home = w.communities[0].home;
    w.drop_item(hf_sim::items::ItemKind::Meal, 120, home.offset(3, 3, 0));
    w.meta.tick = w.meta.epoch + 5 * TICKS_PER_DAY + 12 * TICKS_PER_HOUR;
    let tick = w.meta.tick;
    let me = w.grid.surface(at.x, at.y);
    let wi = idx(&w, wid);
    w.agents[wi].pos = me;
    w.agents[wi].activity = Activity::Idle;
    w.agents[wi].idle_ticks = 0;
    w.agents[wi].needs.hunger = 1.0;
    w.agents[wi].needs.thirst = 1.0;
    w.agents[wi].needs.rest = 1.0;
    w.agents[wi].bereaved.push(Bereavement {
        who: dead,
        tie: Tie::Partner,
        bond: 0.9,
        since: tick - 2 * TICKS_PER_DAY,
    });
    let di = idx(&w, dead);
    w.agents[di].alive = false;
    w.agents[di].pos = w.grid.surface(at.x, at.y + 20);
    if walled {
        for y in -8..=8 {
            w.grid
                .set(me.offset(4, y, 0), Tile::solid(Material::GRANITE));
        }
    }
    let grave = w.grid.surface(me.x + dx, me.y);
    if graved {
        let ev = w.events.push(
            tick,
            None,
            Severity::Major,
            EventKind::Died {
                agent: dead,
                cause: "fever".into(),
            },
        );
        w.place_structure(StructureKind::Grave, grave, Material::SOIL, false);
        w.graves.push(hf_sim::accounts::Grave {
            pos: grave,
            dead,
            death: ev,
            rite: ev,
            laid: tick,
            words: None,
        });
    }
    w.rebuild_caches();
    w.ensure_nav();
    w.events.drain();
    (w, wid, grave)
}

/// One round of deliberation for the widow with her decisions traced: the words of the option to
/// stand at a grave if she was offered one, with the tile it names.
fn grave_offered(w: &mut World, wid: AgentId) -> Option<String> {
    w.trace_why(Some(wid));
    hf_sim::systems::decide::step(w);
    let cycle = w.why.as_ref()?.cycles.back()?;
    cycle
        .options
        .iter()
        .find(|o| o.what.contains("grave"))
        .map(|o| o.what.clone())
}

fn names(tile: TilePos) -> String {
    format!("({},{},{})", tile.x, tile.y, tile.z)
}

#[test]
fn a_grave_in_sight_is_offered_as_a_place_to_stand() {
    // The control: the marker eight tiles off with nothing between.
    let (mut w, wid, grave) = staged(2921, false, 8, true);
    let here = w.agents[idx(&w, wid)].pos;
    assert!(hf_sim::mind::perception::can_see(&w.grid, here, grave));
    let offered = grave_offered(&mut w, wid).expect("the grave in sight is an option");
    assert!(offered.contains(&names(grave)), "{offered}");
}

#[test]
fn knowing_of_a_death_does_not_reveal_a_grave_out_of_sight() {
    // The grave is eight tiles off behind a wall; she has seen no marker and been told of none.
    let (mut w, wid, grave) = staged(2922, true, 8, true);
    let here = w.agents[idx(&w, wid)].pos;
    assert!(!hf_sim::mind::perception::can_see(&w.grid, here, grave));
    assert!(w.agents[idx(&w, wid)]
        .knowledge
        .iter_kind(|_| true)
        .next()
        .is_none());
    assert_eq!(grave_offered(&mut w, wid), None);
}

#[test]
fn a_marker_she_has_noticed_is_offered_though_out_of_sight() {
    // Seen when it was dug, since walled out of view: she remembers the place.
    let (mut w, wid, grave) = staged(2923, true, 8, true);
    let sid = w
        .structures
        .iter()
        .find(|s| s.kind == StructureKind::Grave && s.pos == grave)
        .unwrap()
        .id;
    let tick = w.meta.tick;
    let i = idx(&w, wid);
    w.agents[i]
        .knowledge
        .note(Known::Structure(sid), grave, tick - TICKS_PER_DAY, 0);
    let offered = grave_offered(&mut w, wid).expect("a grave she remembers is an option");
    assert!(offered.contains(&names(grave)), "{offered}");
}

#[test]
fn nothing_is_offered_when_there_is_no_grave() {
    let (mut w, wid, _) = staged(2924, false, 8, false);
    assert_eq!(grave_offered(&mut w, wid), None);
}

#[test]
fn a_visit_made_today_is_not_offered_again_even_for_a_known_grave() {
    // The once-a-day guard still holds with the grave in sight.
    let (mut w, wid, _) = staged(2925, false, 8, true);
    let i = idx(&w, wid);
    let dead = w.agents[i].bereaved[0].who;
    let tick = w.meta.tick;
    w.agents[i]
        .work_cooldowns
        .insert(visit_key(dead), tick + 2 * TICKS_PER_DAY);
    assert_eq!(grave_offered(&mut w, wid), None);
}
