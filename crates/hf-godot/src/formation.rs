//! One setup worker owns its draft through the initial chronicle transaction.
//! Only owned Rust data crosses the thread boundary. Presentation may miss
//! intermediate cuts, but can never run a year, request a result early or
//! observe the unpublished world.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

use hf_sim::chronicle::Chronicle;
use hf_sim::events::{Event, Severity};
use hf_sim::policy::DecisionPolicy;
use hf_sim::realm::chronicle;
use hf_sim::setup::{SetupCut, WorldSetup};
use hf_sim::{Session, World};

const FEED: usize = 14;

pub struct Prepared {
    pub session: Session,
    pub early: Vec<Event>,
}

fn record(world: World, chronicle: Chronicle) -> anyhow::Result<Box<Prepared>> {
    let mut session = Session::new(world, chronicle);
    let early = session.write_pending()?;
    Ok(Box::new(Prepared { session, early }))
}

/// A failed initial write must leave any current session in place.
pub fn prepare(world: World) -> anyhow::Result<Box<Prepared>> {
    record(world, Chronicle::working()?)
}

pub struct Request {
    pub setup: WorldSetup,
    pub policy: DecisionPolicy,
}

impl Request {
    pub fn build(self, observe: &mut dyn FnMut(SetupCut<'_>)) -> anyhow::Result<Box<Prepared>> {
        prepare(World::from_setup_observed(
            &self.setup,
            self.policy,
            observe,
        ))
    }
}

/// One immutable preview. The terrain is shared, and a cut never includes the
/// full event list, figures, settlement records or a clone of the world.
#[derive(Default, Clone)]
pub struct Frame {
    pub phase: &'static str,
    pub completed: i64,
    pub total: i64,
    pub year: i64,
    pub realm_years: i64,
    pub living: i64,
    pub ruins: i64,
    pub region: i64,
    pub side: i64,
    pub terrain: Arc<Vec<u8>>,
    pub marks: Arc<Vec<i32>>,
    pub feed: VecDeque<String>,
}

impl Frame {
    fn visit(&mut self, cut: SetupCut<'_>) {
        let (phase, completed, total) = match cut {
            SetupCut::Map { terrain, region } => {
                self.terrain = Arc::new(hf_sim::realm::map::rgb(terrain));
                self.region = region as i64;
                self.side = terrain.size as i64;
                ("map", 1, 1)
            }
            SetupCut::Terrain => ("terrain", 1, 1),
            SetupCut::Realm { state, rows, total } => {
                self.year = state.year;
                self.realm_years = total as i64;
                self.living = state.sites.iter().filter(|s| s.alive()).count() as i64;
                self.ruins = state.sites.len() as i64 - self.living;
                let mut marks = Vec::with_capacity(2 * state.sites.len());
                hf_sim::view::legends::settlement_marks(state, state.year, |i, [r, g, b]| {
                    marks.push(i as i32);
                    marks.push(i32::from_be_bytes([0, r, g, b]));
                });
                self.marks = Arc::new(marks);
                // At most the last FEED qualifying rows in this cut can
                // survive. Do not render names for discarded rows.
                let mut begin = rows.len();
                let mut remaining = FEED;
                while begin > 0 && remaining > 0 {
                    begin -= 1;
                    if chronicle::severity(&rows[begin].kind) >= Severity::Notable {
                        remaining -= 1;
                    }
                }
                for row in &rows[begin..] {
                    if chronicle::severity(&row.kind) >= Severity::Notable {
                        if self.feed.len() == FEED {
                            self.feed.pop_front();
                        }
                        self.feed.push_back(format!(
                            "{}   {}",
                            row.year,
                            chronicle::line(state, &row.kind)
                        ));
                    }
                }
                ("realm", self.year, self.realm_years)
            }
            SetupCut::Valley { completed, history } => {
                ("valley", completed as i64, history.years as i64)
            }
            SetupCut::Traces => ("traces", 1, 1),
            SetupCut::Archives { completed, total } => ("archives", completed as i64, total as i64),
            SetupCut::Opening => ("opening", 1, 1),
        };
        self.phase = phase;
        self.completed = completed;
        self.total = total;
    }
}

type Slot = Arc<Mutex<Option<Frame>>>;
type Finished = anyhow::Result<(Box<Prepared>, Frame)>;

pub struct Job {
    latest: Slot,
    worker: Option<JoinHandle<Finished>>,
}

impl Job {
    pub fn start(request: Request) -> std::io::Result<Self> {
        Self::spawn(move |latest| {
            let mut frame = Frame::default();
            let ready = request.build(&mut |cut| {
                frame.visit(cut);
                let snapshot = frame.clone();
                *latest.lock().expect("setup slot") = Some(snapshot);
            })?;
            Ok((ready, frame))
        })
    }

    fn spawn(work: impl FnOnce(Slot) -> Finished + Send + 'static) -> std::io::Result<Self> {
        let latest = Slot::default();
        let sender = Arc::clone(&latest);
        let worker = thread::Builder::new()
            .name("history".into())
            .stack_size(8 * 1024 * 1024)
            .spawn(move || work(sender))?;
        Ok(Self {
            latest,
            worker: Some(worker),
        })
    }

    pub fn take_frame(&self) -> Option<Frame> {
        self.latest.lock().ok()?.take()
    }

    pub fn is_ready(&self) -> bool {
        self.worker.as_ref().is_some_and(JoinHandle::is_finished)
    }

    pub fn finish(mut self) -> Finished {
        self.worker
            .take()
            .expect("history worker")
            .join()
            .map_err(|_| anyhow::anyhow!("history worker stopped"))?
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // Never leave code running in an extension being unloaded. The worker
        // does not wait on the UI or use any engine objects.
        if let Some(thread) = self.worker.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
mod tests;
