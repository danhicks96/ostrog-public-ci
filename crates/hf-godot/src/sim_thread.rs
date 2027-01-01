//! The sim on its own thread (#603, docs/design-renderer.md stage 1). A step used to run on
//! Godot's main thread, so a slow tick (15.9 ms at 500 people, more on the daily planner's
//! ticks) was a stutter in the frame it landed in. Now the host hands the session, with what
//! the feed, the director and the sounds keep between ticks, to one worker thread, which runs
//! the ticks the client asked for and hands everything back with a snapshot: a copy of the
//! world as the ticks left it, which the view reads while the next ticks run.
//!
//! Nothing about the sim changes: the same `Session::step` runs the same ticks in the same
//! order, only on another thread, so a world is the same tick for tick as one stepped in place
//! (`tests` below, and the GDScript guards in tools/gd_test.gd). The worker is one thread; the
//! sim's own parallel parts still use its rayon pool, capped as before (par.rs).

use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};
use std::sync::Arc;

use hf_sim::ids::{AgentId, TilePos};
use hf_sim::view::bodies::Bodies;
use hf_sim::view::director::{Director, Suggestion};
use hf_sim::{Session, World};

/// Feed lines kept for the client: (tick, where, severity, text, kind, favourite, because, fold
/// key; #1483: "" for a row that is always its own news).
pub(crate) type Feed = Vec<(
    u64,
    TilePos,
    i32,
    String,
    &'static str,
    bool,
    String,
    String,
)>;

/// Keep action order across tick batches. As with sounds, bound the display
/// backlog if the client never drains it. The simulation emits every credit.
pub(crate) type Gains = std::collections::VecDeque<(u64, hf_sim::mind::skills::SkillGain)>;

pub(crate) fn append_gains(
    target: &mut Gains,
    gains: impl IntoIterator<Item = (u64, hf_sim::mind::skills::SkillGain)>,
) {
    const MAX_PENDING: usize = 4096;
    for gain in gains {
        if target.len() == MAX_PENDING {
            target.pop_front();
        }
        target.push_back(gain);
    }
}

/// Everything a tick changes: the session and what the feed, director, sounds and bodies keep
/// between ticks.
pub(crate) struct Core {
    pub session: Session,
    pub feed: Feed,
    pub sounds: Vec<(&'static str, TilePos)>,
    pub gains: Gains,
    pub bodies: Bodies,
    pub director: Director,
    pub published: Option<u32>,
    pub favourites: std::collections::BTreeSet<AgentId>,
    /// The director's suggestion as the last ticks left the world, and whether the client is
    /// asking for one (FIXLOG 2026-11-14, #797 finding 2).
    pub suggestion: Option<Suggestion>,
    pub want_suggestion: bool,
    /// Why a tick's step failed: no further tick was run, and the host must run no more (#1459).
    pub failed: Option<String>,
}

impl Core {
    /// Run `ticks` ticks, passing each tick's events on as the host always has. A step that
    /// fails ends the run there, as it ends the CLI's: the record now lacks that tick.
    pub fn run(&mut self, ticks: u64) {
        let s = &mut self.session;
        for _ in 0..ticks {
            if let Err(e) = s.step() {
                self.failed = Some(format!("the chronicle could not be written: {e:#}"));
                break;
            }
            let tick = s.world.tick();
            append_gains(
                &mut self.gains,
                s.world
                    .skill_gains
                    .iter()
                    .filter(|g| !hf_sim::view::known::is_unfound(&s.world, g.agent))
                    .map(|g| (tick, *g)),
            );
            crate::publish(
                &s.world,
                &s.chronicle,
                tick,
                &s.world.last_events,
                &self.favourites,
                &mut self.feed,
                &mut self.director,
                crate::Seen {
                    sounds: &mut self.sounds,
                    bodies: &mut self.bodies,
                },
                &mut self.published,
            );
        }
        if hf_sim::debuglog::enabled() {
            hf_sim::debuglog::flush();
        }
        if self.want_suggestion {
            self.suggest();
        }
    }

    /// Work out the director's suggestion here, beside the ticks, while the client asks for
    /// one. The Director travels with the session, and at any speed above paused the session is
    /// on this thread nearly every time the client asks, so a suggestion made only at home was
    /// never made and the camera never moved (FIXLOG 2026-11-14, #797 finding 2). Within the
    /// current suggestion's dwell the answer is the same one, so the people are only counted
    /// when a new one is due.
    pub fn suggest(&mut self) {
        let w = &self.session.world;
        let tick = w.tick();
        let due = match &self.director.current {
            Some(c) => tick.saturating_sub(self.director.since) >= c.dwell as u64,
            None => true,
        };
        if due || self.suggestion.is_none() {
            let people = hf_sim::view::director::people(w);
            let fallback = hf_sim::view::director::settlement_centre(w);
            self.suggestion = Some(self.director.suggest(tick, fallback, &people));
        }
    }
}

/// What the view reads while the session is away on the worker: the world and the bodies as
/// the last ticks left them.
pub(crate) struct Snapshot {
    pub world: World,
    pub bodies: Bodies,
}

/// A batch of ticks done.
pub(crate) struct Done {
    pub core: Box<Core>,
    pub snapshot: Arc<Snapshot>,
    pub step_ms: f64,
}

enum Msg {
    Run(Box<Core>, u64),
    /// An old snapshot, dropped here so freeing a world never costs the main thread.
    Drop(Arc<Snapshot>),
    /// Finish work already accepted before the host goes away.
    Stop,
}

/// The step thread is gone, and the batch it had in hand with it, session and all (#1458).
#[derive(Debug)]
pub(crate) struct WorkerDied;

/// The worker and the one batch it may have in hand.
pub(crate) struct SimThread {
    tx: Sender<Msg>,
    rx: Receiver<Done>,
    worker: Option<std::thread::JoinHandle<()>>,
    pub in_flight: bool,
}

impl Drop for SimThread {
    fn drop(&mut self) {
        // A sync takes the last result, but releasing the previous snapshot
        // is a separate message. Neither job may outlive the extension. Both
        // channels are unbounded, so an unread result cannot block shutdown.
        let _ = self.tx.send(Msg::Stop);
        if let Some(worker) = self.worker.take() {
            // An already failed worker must not panic again during teardown.
            let _ = worker.join();
        }
    }
}

impl SimThread {
    pub fn spawn() -> SimThread {
        let (tx, jobs) = channel::<Msg>();
        let (done, rx) = channel::<Done>();
        let worker = std::thread::Builder::new()
            .name("hf-sim-step".into())
            .spawn(move || {
                for m in jobs {
                    match m {
                        Msg::Run(mut core, ticks) => {
                            let t0 = std::time::Instant::now();
                            core.run(ticks);
                            let step_ms = t0.elapsed().as_secs_f64() * 1000.0;
                            let snapshot = Arc::new(Snapshot {
                                world: core.session.world.clone(),
                                bodies: core.bodies.clone(),
                            });
                            if done
                                .send(Done {
                                    core,
                                    snapshot,
                                    step_ms,
                                })
                                .is_err()
                            {
                                return;
                            }
                        }
                        Msg::Drop(s) => drop(s),
                        Msg::Stop => break,
                    }
                }
            })
            .expect("the sim's step thread");
        SimThread {
            tx,
            rx,
            worker: Some(worker),
            in_flight: false,
        }
    }

    /// Hand `core` over to run `ticks` ticks.
    pub fn send(&mut self, core: Box<Core>, ticks: u64) {
        assert!(!self.in_flight, "one batch at a time");
        self.tx.send(Msg::Run(core, ticks)).expect("step thread");
        self.in_flight = true;
    }

    /// The batch, if it is done (Ok(None) while it is not); never waits. A worker that died
    /// with the batch is an error, the same one every time this thread is asked again.
    pub fn try_take(&mut self) -> Result<Option<Done>, WorkerDied> {
        if !self.in_flight {
            return Ok(None);
        }
        match self.rx.try_recv() {
            Ok(d) => {
                self.in_flight = false;
                Ok(Some(d))
            }
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(WorkerDied),
        }
    }

    /// The batch, waiting for it if it is still running (Ok(None) when none was sent). Fails
    /// as `try_take` does.
    pub fn wait(&mut self) -> Result<Option<Done>, WorkerDied> {
        if !self.in_flight {
            return Ok(None);
        }
        let d = self.rx.recv().map_err(|_| WorkerDied)?;
        self.in_flight = false;
        Ok(Some(d))
    }

    pub fn discard(&self, s: Arc<Snapshot>) {
        let _ = self.tx.send(Msg::Drop(s));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hf_sim::chronicle::Chronicle;

    fn core(seed: u64) -> Box<Core> {
        let w = World::opening_world(seed);
        let mut session = Session::new(w, Chronicle::in_memory().unwrap());
        session.write_pending().unwrap();
        Box::new(Core {
            session,
            feed: Vec::new(),
            sounds: Vec::new(),
            gains: Gains::new(),
            bodies: Bodies::default(),
            director: Director::default(),
            published: None,
            favourites: Default::default(),
            suggestion: None,
            want_suggestion: false,
            failed: None,
        })
    }

    #[test]
    fn conversation_credits_survive_a_batch_once_per_participant() {
        use hf_sim::mind::{Activity, Skill};
        let mut c = core(174);
        let w = &mut c.session.world;
        let at = w.agents[0].pos;
        let tick = w.tick() + 1;
        let mut expected = Vec::new();
        for i in 0..2 {
            let with = w.agents[1 - i].id;
            let a = &mut w.agents[i];
            a.pos = at;
            a.from = at;
            a.path.clear();
            a.activity = Activity::Talking {
                with,
                ticks_left: 1,
            };
            let mut control = a.skills.clone();
            control.practise(Skill::Social, 0.1);
            expected.push((
                a.id,
                control.get(Skill::Social).xp - a.skills.get(Skill::Social).xp,
            ));
        }
        c.run(3);
        c.run(17);
        assert!(c.failed.is_none());
        let credits: Vec<_> = c
            .gains
            .iter()
            .filter(|(t, g)| *t == tick && g.skill == Skill::Social)
            .map(|(_, g)| (g.agent, g.xp_gained))
            .collect();
        assert_eq!(credits, expected);
    }

    /// #603: ticks run on the step thread, in uneven batches handed back and forth, leave the
    /// world the same as the same ticks run in place, at every batch's end; and the snapshot is
    /// that world.
    #[test]
    fn the_step_thread_gives_the_world_ticks_in_place_give() {
        let mut here = core(3);
        let mut there = Some(core(3));
        let mut t = SimThread::spawn();
        for batch in [1u64, 7, 3, 40, 1, 20, 9] {
            here.run(batch);
            t.send(there.take().unwrap(), batch);
            let d = t.wait().expect("a live worker").expect("a batch");
            assert_eq!(d.core.session.world.tick(), here.session.world.tick());
            assert_eq!(
                hf_sim::digest::digest(&d.core.session.world),
                hf_sim::digest::digest(&here.session.world),
                "tick {}",
                here.session.world.tick()
            );
            assert_eq!(
                hf_sim::digest::digest(&d.snapshot.world),
                hf_sim::digest::digest(&here.session.world)
            );
            assert_eq!(d.core.gains, here.gains);
            assert_eq!(d.core.feed.len(), here.feed.len(), "the same feed lines");
            t.discard(d.snapshot);
            there = Some(d.core);
        }
        assert!(
            t.wait().expect("a live worker").is_none(),
            "nothing in hand"
        );
    }

    /// #1458: a worker that died with a batch in hand used to read as "not done yet" forever
    /// from `try_take`, while `wait` panicked. Both now say the worker is gone, and go on
    /// saying it.
    #[test]
    fn a_dead_step_thread_is_an_error_not_a_batch_still_running() {
        let mut doomed = core(3);
        // No ground to stand on: the first tick panics, on the worker.
        doomed.session.world.grid.ground.clear();
        let mut t = SimThread::spawn();
        t.send(doomed, 1);
        let start = std::time::Instant::now();
        let polled = loop {
            match t.try_take() {
                Ok(None) if start.elapsed() < std::time::Duration::from_secs(30) => {
                    std::thread::sleep(std::time::Duration::from_millis(5))
                }
                other => break other.map(|d| d.is_some()),
            }
        };
        assert!(
            matches!(polled, Err(WorkerDied)),
            "try_take with the worker dead: {polled:?} (Ok(false) is \"still running\")"
        );
        assert!(matches!(t.wait(), Err(WorkerDied)));
        assert!(matches!(t.try_take(), Err(WorkerDied)));
    }

    /// #797 finding 2: while the client asks, every batch the step thread hands back carries
    /// the director's suggestion for the world it ran to, the same one the director at home
    /// would give for those ticks; when nobody asks, none is worked out.
    #[test]
    fn the_step_thread_brings_the_directors_suggestion_home() {
        let mut here = core(3);
        let mut there = core(3);
        there.want_suggestion = true;
        let mut there = Some(there);
        let mut t = SimThread::spawn();
        for batch in [1u64, 20, 20, 7, 400, 20] {
            here.run(batch);
            let w = &here.session.world;
            let people = hf_sim::view::director::people(w);
            let fallback = hf_sim::view::director::settlement_centre(w);
            let want = here.director.suggest(w.tick(), fallback, &people);
            t.send(there.take().unwrap(), batch);
            let d = t.wait().expect("a live worker").expect("a batch");
            let got = d
                .core
                .suggestion
                .clone()
                .expect("a suggestion with every batch");
            assert_eq!(
                (got.at, got.kind, got.dwell),
                (want.at, want.kind, want.dwell),
                "tick {}",
                w.tick()
            );
            t.discard(d.snapshot);
            there = Some(d.core);
        }
        let mut idle = core(4);
        idle.run(20);
        assert!(
            idle.suggestion.is_none(),
            "nobody asked: no suggestion worked out"
        );
    }

    /// #1459: a tick whose chronicle write failed was logged and stepped past, leaving a hole
    /// in the record. No tick runs after it, and the batch comes home saying why.
    #[test]
    fn a_failed_chronicle_write_stops_the_ticks_and_comes_home_as_a_failure() {
        // Find the next event a world of this seed records.
        let mut twin = core(3);
        let start = twin.session.world.tick();
        let written = twin.session.chronicle.max_event_id().unwrap();
        let (bad_tick, row) = loop {
            twin.run(1);
            let w = &twin.session.world;
            let next = w
                .last_events
                .iter()
                .find(|e| e.severity != hf_sim::events::Severity::Trace && Some(e.id.0) > written);
            if let Some(e) = next {
                break (w.tick(), e.clone());
            }
            assert!(w.tick() < start + 2_000, "no event recorded to fail on");
        };
        // Already in the chronicle, so writing it again breaks the unique event id.
        let mut doomed = core(3);
        doomed.session.chronicle.record(&[row]).unwrap();
        let mut t = SimThread::spawn();
        t.send(doomed, bad_tick - start + 50);
        let d = t.rx.recv().expect("a batch");
        assert_eq!(
            d.core.session.world.tick(),
            bad_tick,
            "no tick runs after the one that failed"
        );
        let why = d.core.failed.expect("the failure comes home");
        assert!(why.contains("UNIQUE constraint failed"), "{why}");
    }

    #[test]
    fn finishing_the_last_synced_batch_releases_the_prior_snapshot() {
        let c = core(3);
        let tick = c.session.world.tick();
        let previous = Arc::new(Snapshot {
            world: c.session.world.clone(),
            bodies: c.bodies.clone(),
        });
        let witness = Arc::downgrade(&previous);
        let mut worker = SimThread::spawn();
        worker.send(c, 20);
        let d = worker.wait().unwrap().unwrap();
        assert_eq!(d.core.session.world.tick(), tick + 20);
        assert!(d.core.failed.is_none());
        worker.discard(previous);
        drop(worker);
        assert_eq!(
            witness.strong_count(),
            0,
            "still holding the previous world"
        );
    }
}
