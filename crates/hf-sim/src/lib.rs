//! Ostrog simulation core: deterministic, headless, engine-agnostic.

pub mod accounts;
pub mod agents;
pub mod aims;
pub mod aquifer;
pub mod archives;
pub mod arcs;
pub mod body;
pub mod building;
pub mod camp_members;
pub mod cascade;
pub mod cave_ecology;
pub mod cave_life;
pub mod channels;
pub mod check;
pub mod chronicle;
pub mod conditions;
pub mod cooperation;
pub mod cover;
pub mod creatures;
pub mod crossing;
pub mod culture;
pub mod debuglog;
pub mod deep;
pub mod deity;
pub mod delving;
pub mod development;
pub mod digest;
pub mod duties;
pub mod ecology;
pub mod economy;
pub mod engine;
pub mod engrave;
pub mod environment;
pub mod events;
pub mod expedition;
pub mod experience;
pub mod faith;
pub mod families;
pub mod fate;
pub mod fears;
pub mod feuds;
pub mod fish;
mod flight_recorder;
pub mod floods;
pub mod fmath;
pub mod fostering;
pub mod genetics;
pub mod grounds;
pub mod heresy;
pub mod houses;
pub mod ids;
pub mod initiative;
pub mod intent;
pub mod items;
pub mod journeys;
pub mod justice;
pub mod keepers;
pub mod known;
pub mod left_sites;
pub mod legend;
pub mod lineage;
pub mod livestock;
pub mod lore;
pub mod mind;
pub mod names;
pub mod nav;
pub mod nemesis;
pub mod observances;
pub mod omens;
pub mod opening;
pub mod par;
pub mod partlog;
pub mod past;
pub mod paths;
pub mod pilgrimage;
pub mod plan;
pub mod plants;
pub mod policy;
pub mod project;
pub mod raid_nerve;
pub mod realm;
pub mod relics;
pub mod resettle;
pub mod residue;
pub mod resonance;
pub mod rng;
pub mod save;
pub mod scenario;
pub mod setup;
pub mod shrines;
pub mod siege;
pub mod size;
pub mod social;
pub mod societies;
pub mod society;
pub mod species;
pub mod spells;
pub mod stirring;
pub mod storyteller;
pub mod structures;
pub mod systems;
pub mod table_census;
pub mod taken;
pub mod thefts;
pub mod thermal;
pub mod thin;
pub mod threat;
pub mod tiers;
pub mod ties;
pub mod time;
pub mod trade;
pub mod traditions;
pub mod traps;
pub mod tribute;
pub mod underground;
pub mod view;
pub mod vocation;
pub mod water;
pub mod wells;
pub mod why;
pub mod work;
pub mod world;
pub mod world_state;

pub use world_state::World;

/// Run a world with a chronicle attached, recording every tick's events.
pub struct Session {
    pub world: World,
    pub chronicle: chronicle::Chronicle,
    /// The newest event id already handed to the chronicle, so nothing is written twice: the
    /// events waiting for the first tick can be written early (`write_pending`), and a
    /// restored chronicle already holds everything up to its save.
    written: Option<u32>,
}

impl Session {
    pub fn new(world: World, chronicle: chronicle::Chronicle) -> Self {
        let stored = chronicle.max_event_id().ok().flatten();
        // Trace events never enter the chronicle, so a restored one cannot show them as
        // written. When everything the world's last tick holds beyond the stored rows is
        // trace, nothing is waiting to be written, and the first step must advance the world
        // like the run this one was saved from, not spend itself on a write.
        let beyond: Vec<_> = world
            .last_events
            .iter()
            .filter(|e| stored.is_none_or(|w| e.id.0 > w))
            .collect();
        let written =
            if !beyond.is_empty() && beyond.iter().all(|e| e.severity == events::Severity::Trace) {
                beyond.iter().map(|e| e.id.0).max()
            } else {
                stored
            };
        Session {
            world,
            chronicle,
            written,
        }
    }

    /// Has this event yet to be handed to the chronicle.
    pub fn unwritten(&self, e: &events::Event) -> bool {
        self.written.is_none_or(|w| e.id.0 > w)
    }

    /// Write the events still waiting for the first tick (the valley's past, the arrival) now,
    /// so the record is whole before anything is stepped. Returns them, for the viewer. The
    /// simulation state is untouched: systems still see the events after the next tick's flush.
    /// Any finished construction waiting for the writer is recorded and cleared.
    pub fn write_pending(&mut self) -> anyhow::Result<Vec<events::Event>> {
        let fresh: Vec<events::Event> = self
            .world
            .events
            .pending
            .iter()
            .filter(|e| self.unwritten(e))
            .cloned()
            .collect();
        if let Some(w) = write(&mut self.chronicle, &fresh, &self.world.surface_builds)? {
            self.written = Some(w);
        }
        self.world.surface_builds.clear();
        Ok(fresh)
    }

    pub fn step(&mut self) -> anyhow::Result<()> {
        // The world advances before its events are written. If that write failed, the tick is
        // already simulated: step again would overwrite last_events with the next tick and
        // lose this tick's ordinary history rows for good. Finish the interrupted write first,
        // without touching the world or the clock, and only step when nothing is unwritten.
        let k = self
            .world
            .last_events
            .partition_point(|e| self.written.is_some_and(|w| e.id.0 <= w));
        if k < self.world.last_events.len() {
            if let Some(w) = write(
                &mut self.chronicle,
                &self.world.last_events[k..],
                &self.world.surface_builds,
            )? {
                self.written = Some(w);
            }
            self.world.surface_builds.clear();
            return Ok(());
        }
        // Settle surfaces recorded before this tick, including after a failed writer call.
        if !self.world.surface_builds.is_empty() {
            self.write_pending()?;
        }
        self.world.step();
        let tick = self.world.tick();
        if tick > 0 && tick.is_multiple_of(time::TICKS_PER_YEAR) {
            // Year end: fold the year's counts into era_summary (derived from real rows).
            let from = tick - time::TICKS_PER_YEAR;
            for (kind, n) in self.chronicle.counts_between(from, tick)? {
                self.chronicle.write_era(from, tick, &kind, n)?;
            }
        }
        // Event ids only grow, so what was written early is a prefix.
        let k = self
            .world
            .last_events
            .partition_point(|e| self.written.is_some_and(|w| e.id.0 <= w));
        if let Some(w) = write(
            &mut self.chronicle,
            &self.world.last_events[k..],
            &self.world.surface_builds,
        )? {
            self.written = Some(w);
        }
        self.world.surface_builds.clear();
        Ok(())
    }

    pub fn run(&mut self, ticks: u64) -> anyhow::Result<()> {
        for _ in 0..ticks {
            self.step()?;
        }
        Ok(())
    }
}

/// Record a batch, and the taught tier for customs (a community's telling of a real event).
/// Returns the newest event id written, if any.
fn write(
    c: &mut chronicle::Chronicle,
    events: &[events::Event],
    builds: &[building::SurfaceBuild],
) -> anyhow::Result<Option<u32>> {
    if events.is_empty() && builds.is_empty() {
        return Ok(None);
    }
    c.record_tick(events, builds)?;
    for e in events {
        match &e.kind {
            events::EventKind::CustomFormed {
                community,
                origin,
                narrative,
                ..
            } => {
                if let Some(hid) = c.history_id(*origin)? {
                    c.teach(hid, community.0 as i64, 1, narrative, 0.8)?;
                }
            }
            events::EventKind::CustomAdopted {
                community,
                origin,
                narrative,
                version,
                ..
            } => {
                if let Some(hid) = c.history_id(*origin)? {
                    c.teach(hid, community.0 as i64, *version as i64, narrative, 0.6)?;
                }
            }
            _ => {}
        }
    }
    Ok(events.iter().map(|e| e.id.0).max())
}
