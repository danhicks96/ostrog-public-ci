//! #1661: a parent's want to look after a sick child is met when the parent has had news that the
//! child is well, not merely because the simulation's body for the child reads well. A child who
//! got better where nobody looked, or who is well somewhere the parent has not seen them since,
//! leaves the want open; a sighting, or word from someone who had one, closes it, whoever it was
//! that tended the child.

use hf_sim::aims::{self, AimKind, AimState};
use hf_sim::body::{Illness, IllnessKind};
use hf_sim::ids::{AgentId, TilePos};
use hf_sim::mind::Known;
use hf_sim::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use hf_sim::world::gen::GenParams;
use hf_sim::World;

const SEED: u64 = 1661;
/// The day the want is taken up, and the day it is next looked at.
const TAKEN: u64 = 30;
const LOOKED: u64 = 31;

struct Scene {
    w: World,
    parent: usize,
    child: usize,
    child_id: AgentId,
}

fn scene() -> Scene {
    let mut w = World::generate(SEED, GenParams::small());
    w.flatten(2, 2, 60, 60, 1);
    w.meta.founding_site = TilePos::new(30, 30, 2);
    w.rebuild_caches();
    let ids = w.found_party(3);
    let idx = |id: AgentId| w.agents.iter().position(|a| a.id == id).unwrap();
    let (parent, child) = (idx(ids[0]), idx(ids[1]));
    let child_id = w.agents[child].id;
    w.agents[parent].children.push(child_id);
    // The want was taken up at the morning look of day 30.
    w.meta.tick = TAKEN * TICKS_PER_DAY + aims::AT;
    assert!(w.agents[parent]
        .aims
        .take(AimKind::CareFor(child_id), w.meta.tick, 2));
    // And the next look is the morning after.
    w.meta.tick = LOOKED * TICKS_PER_DAY + aims::AT;
    Scene {
        w,
        parent,
        child,
        child_id,
    }
}

impl Scene {
    /// The child is well in the world's own record.
    fn well(&mut self) {
        self.w.agents[self.child].body.illness = None;
        self.w.agents[self.child].body.wounds.clear();
    }

    /// The child is still ill enough to need care.
    fn sick(&mut self) {
        self.w.agents[self.child].body.illness = Some(Illness {
            severity: 0.8,
            since: 0,
            kind: IllnessKind::default(),
            treated: None,
        });
        assert!(self.w.agents[self.child].body.needs_care());
    }

    /// The parent last saw the child `ago` ticks before the look.
    fn saw(&mut self, ago: u64) {
        let at = self.w.agents[self.child].pos;
        let tick = self.w.meta.tick - ago;
        self.w.agents[self.parent]
            .knowledge
            .note(Known::Agent(self.child_id), at, tick, 0);
    }

    fn progress(&self) -> f32 {
        let aim = self.w.agents[self.parent].aims.wants[0];
        aims::progress(&self.w, self.parent, &aim)
    }

    /// The morning look, as the game makes it; whether the want was met by it.
    fn look_met(&mut self) -> bool {
        aims::step(&mut self.w);
        let p = &self.w.agents[self.parent];
        p.aims
            .done
            .iter()
            .any(|x| x.kind == AimKind::CareFor(self.child_id) && x.state == AimState::Met)
    }
}

#[test]
fn a_parent_who_has_seen_the_child_well_is_relieved() {
    let mut s = scene();
    s.well();
    s.saw(60);
    assert_eq!(s.progress(), 1.0, "they have seen the child well");
    assert!(s.look_met(), "and the morning look closes the want");
}

#[test]
fn a_child_who_is_well_where_nobody_has_looked_leaves_the_want_open() {
    let mut s = scene();
    s.well();
    // The last the parent saw of them was before the want was taken up: nothing new.
    s.saw(TICKS_PER_DAY + 2 * TICKS_PER_HOUR);
    assert_eq!(s.progress(), 0.0, "no new sighting");
    assert!(!s.look_met(), "so the want is still held");
    assert!(s.w.agents[s.parent]
        .aims
        .holds(AimKind::CareFor(s.child_id)));
}

#[test]
fn a_child_the_parent_has_never_laid_eyes_on_leaves_the_want_open() {
    let mut s = scene();
    s.well();
    assert!(
        s.w.agents[s.parent]
            .knowledge
            .get(Known::Agent(s.child_id))
            .is_none(),
        "the parent knows nothing of the child's whereabouts"
    );
    assert_eq!(s.progress(), 0.0);
    assert!(!s.look_met());
}

#[test]
fn a_sighting_since_the_want_but_not_lately_is_not_news_of_now() {
    let mut s = scene();
    s.well();
    // Seen the afternoon before: after the want was taken up, but a night ago.
    s.saw(TICKS_PER_DAY - 6 * TICKS_PER_HOUR);
    assert_eq!(
        s.progress(),
        0.0,
        "they cannot say how the child is this morning"
    );
}

#[test]
fn a_child_seen_still_sick_keeps_the_want_open() {
    let mut s = scene();
    s.sick();
    s.saw(60);
    assert_eq!(s.progress(), 0.0, "control: a sighting of a sick child");
    assert!(!s.look_met());
}

#[test]
fn word_from_someone_who_saw_the_child_well_relieves_them_too() {
    let mut s = scene();
    s.well();
    // Somebody else tended the child and saw them well; they told the parent, who has not
    // looked for themselves. The report carries the teller's sighting and is trusted less.
    let at = s.w.agents[s.child].pos;
    let teller_saw = s.w.meta.tick - 300;
    assert!(s.w.agents[s.parent].knowledge.note_heard(
        Known::Agent(s.child_id),
        at,
        teller_saw,
        0,
        0.7
    ));
    assert_eq!(s.progress(), 1.0, "credibly reported");
    assert!(s.look_met());
}

#[test]
fn a_child_who_has_died_does_not_relieve_the_want() {
    let mut s = scene();
    s.well();
    s.saw(60);
    s.w.agents[s.child].alive = false;
    assert_eq!(s.progress(), 0.0, "control: the dead are not relieved");
}
