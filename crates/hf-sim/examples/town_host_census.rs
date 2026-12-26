//! OST-117. Hosts per town, with one CSV row per overworld site
//! id, with how many hosts set out, their sizes, how many camped, and how each one ended. It
//! reads only `w.bands`, `w.overworld.sites` and `w.last_events`; nothing in the sim changes.
//!
//! Each host row lands in exactly one outcome column: sated, wall_held, tired, driven_off,
//! other_lifted, routed, closed_no_event, censored (no ending yet when the run stopped) or
//! unknown (the record does not say, or two bands could own it). `closed_no_event` says only
//! that the host was first seen turned for home on the tick it closed, with no ending event
//! that could be its own. It does not say anyone died. `still_out` overlaps the outcomes.
//! `longest_under_20d` is the longest streak of confirmed host departures from one site,
//! with each consecutive pair strictly less than 20 days apart. It is zero for a completely
//! observed site with no starts, and `unknown` when starts or their coverage are missing.
//! `lost_counter` is the sim's own `Band.lost`, which can count one raider more than once: it
//! is not a count of people or deaths, and it decides no outcome. `lost_gt_size` counts hosts
//! whose counter passed their size; a counter at or under size is not thereby shown correct.
//!
//! Run: cargo run --release -p hf-sim --example town_host_census -- <seed> <days> <steady|relentless|whimsical>
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use hf_sim::engine::Engine;
use hf_sim::events::{Event, EventKind as E};
use hf_sim::setup::WorldSetup;
use hf_sim::threat::BandState;
use hf_sim::time::TICKS_PER_DAY;
use hf_sim::World;

/// What one observation says about one band in `w.bands`.
#[derive(Clone, Debug)]
pub struct Seen {
    pub id: u32,
    pub site: u32,
    pub name: String,
    pub host: bool,
    pub size: u32,
    pub lost: u32,
    pub state: BandState,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Sated,
    WallHeld,
    Tired,
    DrivenOff,
    OtherLifted,
    Routed,
    /// Turned for home and closed on one observed tick with no ending event.
    ClosedNoEvent,
    Unknown,
}

#[derive(Clone, Debug)]
pub struct Row {
    /// `None`: the band was only ever seen closing, so its town and kind are not known.
    pub site: Option<u32>,
    pub name: String,
    pub host: Option<bool>,
    pub size: Option<u32>,
    /// The observed `BandSetOut` tick, not an estimate from the band state.
    pub start_tick: Option<u64>,
    pub camped: bool,
    pub ending: Option<Ending>,
    /// The last `Band.lost` seen, or `BandLeft.lost` once closed.
    pub lost: u32,
    pub closed: bool,
    /// Observation skipped ticks while this band was open.
    pub gapped: bool,
    state: Option<BandState>,
}

/// A band that this observation shows has turned for home, so an ending event on this tick
/// could be its own.
#[derive(Clone, Copy)]
struct Turn {
    /// It was seen not yet leaving on the tick just before, and its record is complete now.
    timed: bool,
    /// Its `BandLeft` is on this tick.
    left: bool,
}

#[derive(Default)]
pub struct Census {
    /// By band id: a band is one row however often it is reported.
    pub rows: BTreeMap<u32, Row>,
    /// The ids of the rows not yet closed. Per-tick work walks this, never all of `rows`.
    live: BTreeSet<u32>,
    /// Repeated, contradictory or impossible input. Zero in a sound run.
    pub anomalies: u32,
    /// Camp or ending events that no single band can be shown to own.
    pub unmatched: u32,
    pub gaps: u32,
    last_tick: Option<u64>,
    events_seen: BTreeSet<u32>,
    unresolved_dispatch: bool,
}

/// Whether row `id` bears this name and could be of the kind an event needs.
fn fits(rows: &BTreeMap<u32, Row>, id: u32, name: &str, host_only: bool) -> bool {
    rows.get(&id)
        .is_some_and(|r| r.name == name && !(host_only && r.host == Some(false)))
}

impl Census {
    /// A row closes once: it leaves the live set and is never put back.
    fn close(&mut self, id: u32) {
        if let Some(r) = self.rows.get_mut(&id) {
            r.closed = true;
        }
        self.live.remove(&id);
    }

    /// Reads the world as it stands after tick `tick`, with that tick's events.
    pub fn observe(&mut self, tick: u64, bands: &[Seen], events: &[Event]) {
        let mut continuous = false;
        if let Some(last) = self.last_tick {
            if tick <= last {
                self.anomalies += 1;
                return;
            }
            continuous = tick - last == 1;
            if !continuous {
                self.gaps += 1;
                for id in &self.live {
                    if let Some(r) = self.rows.get_mut(id) {
                        r.gapped = true;
                    }
                }
            }
        }
        self.last_tick = Some(tick);

        let mut fresh: Vec<&Event> = Vec::new();
        for e in events {
            if matches!(
                e.kind,
                E::BandSetOut { .. }
                    | E::Besieged { .. }
                    | E::Routed { .. }
                    | E::HostSated { .. }
                    | E::SiegeLifted { .. }
                    | E::BandLeft { .. }
            ) {
                if self.events_seen.insert(e.id.0) {
                    fresh.push(e);
                } else {
                    self.anomalies += 1;
                }
            }
        }

        // The bands as they now stand.
        let mut present: BTreeSet<u32> = BTreeSet::new();
        let mut turned: BTreeMap<u32, Turn> = BTreeMap::new();
        let mut camping: Vec<u32> = Vec::new();
        for b in bands {
            if !present.insert(b.id) {
                self.anomalies += 1;
                continue;
            }
            if !self.rows.contains_key(&b.id) {
                self.live.insert(b.id);
            }
            let r = self.rows.entry(b.id).or_insert_with(|| Row {
                site: Some(b.site),
                name: b.name.clone(),
                host: Some(b.host),
                size: Some(b.size),
                start_tick: None,
                camped: false,
                ending: None,
                lost: 0,
                closed: false,
                gapped: false,
                state: None,
            });
            if r.closed || r.site != Some(b.site) || r.host != Some(b.host) {
                self.anomalies += 1;
                continue;
            }
            let before = r.state;
            if matches!(b.state, BandState::Camped(_)) {
                r.camped = true;
                if continuous && matches!(before, Some(BandState::Approaching)) {
                    camping.push(b.id);
                }
            }
            if b.state == BandState::Leaving && before != Some(BandState::Leaving) {
                turned.insert(
                    b.id,
                    Turn {
                        timed: continuous && before.is_some(),
                        left: false,
                    },
                );
            }
            r.state = Some(b.state);
            r.lost = b.lost;
        }

        // Dispatches, then closings (`BandLeft` carries the band id).
        for e in &fresh {
            match &e.kind {
                E::BandSetOut { band, size, .. } => match self.rows.get_mut(band) {
                    Some(r) if r.start_tick.is_none() && r.size == Some(*size) => {
                        r.start_tick = Some(e.tick);
                    }
                    _ => {
                        self.anomalies += 1;
                        self.unresolved_dispatch = true;
                    }
                },
                E::BandLeft {
                    band, site, lost, ..
                } => {
                    let r = self.rows.entry(*band).or_insert_with(|| Row {
                        site: None,
                        name: site.clone(),
                        host: None,
                        size: None,
                        start_tick: None,
                        camped: false,
                        ending: None,
                        lost: 0,
                        closed: false,
                        gapped: true,
                        state: None,
                    });
                    if r.closed || present.contains(band) || r.name != *site {
                        self.anomalies += 1;
                        continue;
                    }
                    if r.state != Some(BandState::Leaving) {
                        turned.insert(
                            *band,
                            Turn {
                                timed: continuous && r.state.is_some(),
                                left: true,
                            },
                        );
                    }
                    r.lost = *lost;
                    self.close(*band);
                }
                _ => {}
            }
        }

        // Open before, absent now, and no `BandLeft`: the closing record is missing. Such a
        // band could still own an event on this tick.
        let vanished: Vec<u32> = self.live.difference(&present).copied().collect();
        for id in &vanished {
            if self
                .rows
                .get(id)
                .is_some_and(|r| r.state != Some(BandState::Leaving))
            {
                turned.insert(
                    *id,
                    Turn {
                        timed: false,
                        left: false,
                    },
                );
            }
        }

        // Camp and ending events carry only a site name. An ending is given to a band only if
        // it is the one possible owner and its turn is timed; otherwise nothing is guessed.
        let mut claims: BTreeMap<u32, Vec<Ending>> = BTreeMap::new();
        let mut contested: BTreeSet<u32> = BTreeSet::new();
        for e in &fresh {
            let (name, ending) = match &e.kind {
                E::Besieged { site, .. } => (site, None),
                E::Routed { site, .. } => (site, Some(Ending::Routed)),
                E::HostSated { site, .. } => (site, Some(Ending::Sated)),
                E::SiegeLifted { site, why, .. } => (
                    site,
                    Some(match why.as_str() {
                        "the wall held" => Ending::WallHeld,
                        "tired of waiting" => Ending::Tired,
                        "driven off" => Ending::DrivenOff,
                        _ => Ending::OtherLifted,
                    }),
                ),
                _ => continue,
            };
            // Hungry bands rout too; only hosts camp on record, are sated or lift a siege.
            let host_only = ending != Some(Ending::Routed);
            let Some(ending) = ending else {
                let owners = camping
                    .iter()
                    .filter(|id| fits(&self.rows, **id, name, host_only))
                    .count();
                if owners != 1 {
                    self.unmatched += 1;
                }
                continue;
            };
            let owners: Vec<u32> = turned
                .keys()
                .copied()
                .filter(|id| fits(&self.rows, *id, name, host_only))
                .collect();
            match owners[..] {
                [one] if turned[&one].timed => claims.entry(one).or_default().push(ending),
                _ => {
                    self.unmatched += 1;
                    contested.extend(owners);
                }
            }
        }

        // Decided only after every event is read, so the order of events does not matter. A
        // band emits at most one ending event, so a band with its own is not also the owner of
        // a contested one. The other candidates are not settled by elimination.
        for (id, turn) in turned {
            let Some(r) = self.rows.get_mut(&id) else {
                continue;
            };
            let mine = claims.remove(&id).unwrap_or_default();
            if r.ending.is_some() {
                // The first ending stands; a second is never counted.
                if !mine.is_empty() {
                    self.anomalies += 1;
                }
                continue;
            }
            r.ending = if !turn.timed {
                Some(Ending::Unknown)
            } else {
                match mine[..] {
                    [one] => Some(one),
                    [] if contested.contains(&id) => Some(Ending::Unknown),
                    [] if r.host == Some(false) => None,
                    [] if turn.left && !r.gapped => Some(Ending::ClosedNoEvent),
                    [] => Some(Ending::Unknown),
                    _ => {
                        self.anomalies += 1;
                        Some(Ending::Unknown)
                    }
                }
            };
        }

        for id in vanished {
            if let Some(r) = self.rows.get_mut(&id) {
                if r.ending.is_none() {
                    r.ending = Some(Ending::Unknown);
                }
                if !r.gapped {
                    self.anomalies += 1;
                }
            }
            self.close(id);
        }
    }

    /// The table, in site id order. `sites` is (id, name) for every town to list, whether or
    /// not it sent a host.
    pub fn table(&self, sites: &[(u32, String)]) -> String {
        let mut ordered: Vec<&(u32, String)> = sites.iter().collect();
        ordered.sort_by_key(|s| s.0);
        let mut out = format!("{HEADER}\n");
        // A missing span or an unplaced potential host could hide a dispatch from any site.
        let continuous_dispatches = self.gaps == 0
            && !self.unresolved_dispatch
            && self.rows.values().all(|r| r.host.is_some());
        for (id, name) in ordered {
            let hosts: Vec<&Row> = self
                .rows
                .values()
                .filter(|r| r.site == Some(*id) && r.host == Some(true))
                .collect();
            let shared = sites.iter().filter(|s| s.1 == *name).count() > 1;
            let mut sizes: BTreeMap<u32, u32> = BTreeMap::new();
            for r in &hosts {
                if let Some(s) = r.size {
                    *sizes.entry(s).or_default() += 1;
                }
            }
            let sizes: Vec<String> = sizes.iter().map(|(s, n)| format!("{s}x{n}")).collect();
            let count = |f: &dyn Fn(&Row) -> bool| hosts.iter().filter(|r| f(r)).count();
            let ended = |e: Ending| count(&|r| r.ending == Some(e));
            let cadence = continuous_dispatches
                .then(|| longest_start_streak(&hosts))
                .flatten()
                .map_or_else(|| "unknown".to_string(), |count| count.to_string());
            out += &format!(
                "{id},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{cadence}\n",
                field(name),
                u8::from(shared),
                hosts.len(),
                count(&|r| r.start_tick.is_some()),
                sizes.join(" "),
                count(&|r| r.camped),
                ended(Ending::Sated),
                ended(Ending::WallHeld),
                ended(Ending::Tired),
                ended(Ending::DrivenOff),
                ended(Ending::OtherLifted),
                ended(Ending::Routed),
                ended(Ending::ClosedNoEvent),
                count(&|r| r.ending.is_none()),
                ended(Ending::Unknown),
                count(&|r| !r.closed),
                hosts.iter().map(|r| u64::from(r.lost)).sum::<u64>(),
                count(&|r| r.size.is_some_and(|s| r.lost > s)),
            );
        }
        let unplaced = self.rows.values().filter(|r| r.host.is_none()).count();
        let hungry = self.rows.values().filter(|r| r.host == Some(false)).count();
        out += &format!(
            "# hungry_bands={hungry} bands_of_unknown_town_and_kind={unplaced} unmatched_events={} anomalies={} gaps={}\n",
            self.unmatched, self.anomalies, self.gaps
        );
        out
    }
}

/// A streak counts starts, not gaps. With incomplete start evidence there is no exact answer.
fn longest_start_streak(hosts: &[&Row]) -> Option<usize> {
    let mut ticks: Vec<u64> = hosts.iter().map(|r| r.start_tick).collect::<Option<_>>()?;
    ticks.sort_unstable();
    let mut streak = usize::from(!ticks.is_empty());
    let mut longest = streak;
    for pair in ticks.windows(2) {
        streak = if pair[1] - pair[0] < 20 * TICKS_PER_DAY {
            streak + 1
        } else {
            1
        };
        longest = longest.max(streak);
    }
    Some(longest)
}

/// One CSV field: quoted, with quotes doubled, if it holds a comma, a quote or a line break.
fn field(s: &str) -> Cow<'_, str> {
    if s.contains([',', '"', '\n', '\r']) {
        Cow::Owned(format!("\"{}\"", s.replace('"', "\"\"")))
    } else {
        Cow::Borrowed(s)
    }
}

pub const HEADER: &str = "site_id,site,name_shared,hosts,start_seen,sizes,camped,sated,wall_held,tired,driven_off,other_lifted,routed,closed_no_event,censored,unknown,still_out,lost_counter,lost_gt_size,longest_under_20d";

fn seen(w: &World) -> Vec<Seen> {
    w.bands
        .iter()
        .map(|b| Seen {
            id: b.id,
            site: b.site,
            name: b.site_name.clone(),
            host: b.host,
            size: b.size,
            lost: b.lost,
            state: b.state,
        })
        .collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let usage = "usage: town_host_census <seed> <days> <steady|relentless|whimsical>";
    let seed: u64 = args.get(1).and_then(|a| a.parse().ok()).expect(usage);
    let days: u64 = args.get(2).and_then(|a| a.parse().ok()).expect(usage);
    let engine: Engine = args.get(3).expect(usage).parse().expect(usage);
    let mut setup = WorldSetup::new(seed);
    setup.engine = engine;
    let mut w = World::from_setup(&setup);
    // Towns with people at the start; one that empties later keeps its row.
    let sites: Vec<(u32, String)> = w
        .overworld
        .sites
        .iter()
        .filter(|s| s.people > 0)
        .map(|s| (s.id, s.name.clone()))
        .collect();
    let mut c = Census::default();
    c.observe(w.meta.tick, &seen(&w), &[]);
    for _ in 0..days * TICKS_PER_DAY {
        w.step();
        c.observe(w.meta.tick, &seen(&w), &w.last_events);
    }
    // A host from a town not listed above would be missing from the table.
    let unlisted = c
        .rows
        .values()
        .filter(|r| r.host == Some(true))
        .filter(|r| !sites.iter().any(|s| r.site == Some(s.0)))
        .count();
    print!("{}", c.table(&sites));
    println!("# hosts_from_unlisted_sites={unlisted}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use hf_sim::events::Severity;
    use hf_sim::ids::EventId;

    fn ev(id: u32, kind: E) -> Event {
        Event {
            id: EventId(id),
            tick: 0,
            at: None,
            severity: Severity::Major,
            kind,
        }
    }

    fn band(id: u32, site: u32, state: BandState) -> Seen {
        Seen {
            id,
            site,
            name: "Nis".into(),
            host: true,
            size: 10,
            lost: 0,
            state,
        }
    }

    fn hungry(id: u32, site: u32, state: BandState) -> Seen {
        Seen {
            host: false,
            size: 4,
            ..band(id, site, state)
        }
    }

    fn set_out(id: u32, band: u32) -> Event {
        ev(
            id,
            E::BandSetOut {
                band,
                site: "Nis".into(),
                size: 10,
            },
        )
    }

    fn besieged(id: u32) -> Event {
        ev(
            id,
            E::Besieged {
                site: "Nis".into(),
                size: 10,
            },
        )
    }

    fn routed(id: u32) -> Event {
        ev(
            id,
            E::Routed {
                site: "Nis".into(),
                lost: 5,
                fought: 0,
                causes: Vec::new(),
            },
        )
    }

    fn sated(id: u32) -> Event {
        ev(
            id,
            E::HostSated {
                site: "Nis".into(),
                days: 1,
                taken: 80,
                captives: 0,
            },
        )
    }

    fn band_left(id: u32, band: u32, lost: u32) -> Event {
        ev(
            id,
            E::BandLeft {
                band,
                site: "Nis".into(),
                took: 0,
                lost,
                peaceful: false,
                members: Vec::new(),
            },
        )
    }

    const CAMP: BandState = BandState::Camped(2);

    /// Set out and camped, as observations 1 and 2.
    fn camped() -> Census {
        let mut c = Census::default();
        c.observe(1, &[band(1, 0, BandState::Approaching)], &[set_out(1, 1)]);
        c.observe(2, &[band(1, 0, CAMP)], &[besieged(2)]);
        c
    }

    fn nis() -> Vec<(u32, String)> {
        vec![(0, "Nis".into())]
    }

    /// The live set is exactly the rows not closed.
    fn assert_live(c: &Census) {
        let open: BTreeSet<u32> = c
            .rows
            .iter()
            .filter(|(_, r)| !r.closed)
            .map(|(id, _)| *id)
            .collect();
        assert_eq!(c.live, open);
    }

    fn cadence_cell(c: &Census, site: u32) -> String {
        let sites = (0..3).map(|id| (id, "Nis".into())).collect::<Vec<_>>();
        let table = c.table(&sites);
        let mut lines = table.lines();
        let column = lines
            .next()
            .unwrap()
            .split(',')
            .position(|field| field == "longest_under_20d")
            .expect("the per-site cadence column");
        lines
            .find(|row| row.starts_with(&format!("{site},")))
            .unwrap()
            .split(',')
            .nth(column)
            .unwrap()
            .to_string()
    }

    fn dispatch(id: u32, band: &Seen, tick: u64) -> Event {
        Event {
            tick,
            ..ev(
                id,
                E::BandSetOut {
                    band: band.id,
                    site: band.name.clone(),
                    size: band.size,
                },
            )
        }
    }

    #[test]
    fn cadence_tells_nineteen_days_from_exactly_twenty_and_uses_event_ticks() {
        let mut c = Census::default();
        // Band id order is not tick order. The event gaps are 19, 20, and 19 days.
        let bs = [9, 3, 8, 2].map(|id| band(id, 0, BandState::Approaching));
        let events = [0, 19, 39, 58].map(|day| day * TICKS_PER_DAY);
        for (i, b) in bs.iter().enumerate() {
            c.observe(i as u64 + 1, &bs, &[dispatch(i as u32, b, events[i])]);
        }
        assert_eq!(cadence_cell(&c, 0), "2");
    }

    #[test]
    fn cadence_uses_site_ids_and_does_not_count_hungry_bands() {
        let mut c = Census::default();
        let bs = [
            band(1, 0, BandState::Approaching),
            band(2, 1, BandState::Approaching),
            band(3, 1, BandState::Approaching),
            hungry(4, 2, BandState::Approaching),
        ];
        let events = bs.each_ref().map(|b| dispatch(b.id, b, 0));
        c.observe(0, &bs, &events);
        assert_eq!(cadence_cell(&c, 0), "1");
        assert_eq!(cadence_cell(&c, 1), "2");
        assert_eq!(cadence_cell(&c, 2), "0");
    }

    #[test]
    fn cadence_does_not_guess_a_missing_or_unresolved_dispatch() {
        let mut c = Census::default();
        let missed = band(1, 0, BandState::Approaching);
        c.observe(0, std::slice::from_ref(&missed), &[]);
        assert_eq!(cadence_cell(&c, 0), "unknown");
        assert_eq!(cadence_cell(&c, 1), "0");
        // The unrecognized band id provides only a name shared by all three sites.
        let unresolved = band(2, 2, BandState::Approaching);
        c.observe(1, &[missed], &[dispatch(1, &unresolved, 1)]);
        assert_eq!(cadence_cell(&c, 1), "unknown");
    }

    #[test]
    fn cadence_is_unavailable_after_a_gap_even_if_visible_hosts_have_starts() {
        let mut c = Census::default();
        let b = band(1, 0, BandState::Approaching);
        let departure = dispatch(1, &b, 0);
        c.observe(0, std::slice::from_ref(&b), &[departure]);
        assert_eq!(cadence_cell(&c, 0), "1");
        c.observe(2, &[b], &[]);
        assert_eq!(cadence_cell(&c, 0), "unknown");
        assert_eq!(cadence_cell(&c, 1), "unknown");
    }

    #[test]
    fn duplicated_rows_count_once() {
        let mut c = Census::default();
        let b = band(1, 0, BandState::Approaching);
        c.observe(1, &[b.clone(), b.clone()], &[set_out(1, 1), set_out(1, 1)]);
        assert_eq!((c.rows.len(), c.anomalies), (1, 2));
        c.observe(1, &[b], &[set_out(1, 1)]);
        assert_eq!((c.rows.len(), c.anomalies), (1, 3), "a replayed tick");
        assert!(c.table(&nis()).contains("\n0,Nis,0,1,1,10x1,0,"));
        assert_live(&c);
    }

    #[test]
    fn routed_after_camp_is_one_camped_routed_host() {
        let mut c = camped();
        let mut b = band(1, 0, BandState::Leaving);
        b.lost = 5;
        c.observe(3, &[b], &[routed(3)]);
        assert_live(&c);
        c.observe(4, &[], &[band_left(4, 1, 5)]);
        let r = &c.rows[&1];
        assert!(r.start_tick.is_some() && r.camped && r.closed);
        assert_eq!((r.ending, r.lost), (Some(Ending::Routed), 5));
        assert_eq!((c.anomalies, c.unmatched), (0, 0));
        assert_live(&c);
    }

    #[test]
    fn routed_and_closed_on_one_tick_is_still_routed() {
        let mut c = camped();
        c.observe(3, &[], &[routed(3), band_left(4, 1, 10)]);
        assert_eq!(c.rows[&1].ending, Some(Ending::Routed));
        assert_eq!(c.anomalies, 0);
        assert_live(&c);
    }

    #[test]
    fn closing_without_an_event_does_not_depend_on_the_loss_counter() {
        for lost in [9, 10, 11] {
            let mut c = camped();
            c.observe(3, &[], &[band_left(3, 1, lost)]);
            assert_eq!(
                c.rows[&1].ending,
                Some(Ending::ClosedNoEvent),
                "lost {lost}"
            );
            assert_live(&c);
        }
        // Seen going home with no event, closed later: not that signature.
        let mut c = camped();
        c.observe(3, &[band(1, 0, BandState::Leaving)], &[]);
        c.observe(4, &[], &[band_left(3, 1, 10)]);
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
    }

    #[test]
    fn inflated_losses_are_flagged_and_decide_nothing() {
        let four = |state, lost| Seen {
            size: 4,
            lost,
            ..band(1, 0, state)
        };
        let mut c = Census::default();
        c.observe(1, &[four(BandState::Approaching, 0)], &[]);
        c.observe(2, &[four(CAMP, 0)], &[besieged(1)]);
        c.observe(3, &[four(BandState::Leaving, 5)], &[routed(2)]);
        c.observe(4, &[], &[band_left(3, 1, 6)]);
        assert_eq!(c.rows[&1].ending, Some(Ending::Routed));
        let t = c.table(&nis());
        assert!(
            t.contains("\n0,Nis,0,1,0,4x1,1,0,0,0,0,0,1,0,0,0,0,6,1,unknown\n"),
            "{t}"
        );
    }

    #[test]
    fn losses_after_an_ending_do_not_change_it() {
        let mut c = camped();
        c.observe(3, &[band(1, 0, BandState::Leaving)], &[sated(3)]);
        c.observe(4, &[], &[band_left(4, 1, 11)]);
        assert_eq!(c.rows[&1].ending, Some(Ending::Sated));
    }

    #[test]
    fn ambiguous_hungry_and_host_closure_is_unknown() {
        let start = || {
            let mut c = Census::default();
            c.observe(1, &[band(1, 0, CAMP), hungry(2, 1, CAMP)], &[]);
            c
        };
        let leaving = [
            band(1, 0, BandState::Leaving),
            hungry(2, 1, BandState::Leaving),
        ];

        // One rout, both close: neither owns it, and the host is not closed_no_event.
        let mut c = start();
        c.observe(
            2,
            &[],
            &[routed(1), band_left(2, 1, 10), band_left(3, 2, 2)],
        );
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
        assert_eq!(c.rows[&2].ending, Some(Ending::Unknown));
        assert_eq!((c.unmatched, c.anomalies), (1, 0));
        assert_live(&c);

        // The host's own ending stands in either event order; the other is not guessed.
        for events in [[sated(1), routed(2)], [routed(2), sated(1)]] {
            let mut c = start();
            c.observe(2, &leaving, &events);
            assert_eq!(c.rows[&1].ending, Some(Ending::Sated));
            assert_eq!(c.rows[&2].ending, Some(Ending::Unknown));
            assert_eq!((c.unmatched, c.anomalies), (1, 0));
        }

        // A hungry band turning beside a sated host is no ambiguity.
        let mut c = start();
        c.observe(2, &leaving, &[sated(1)]);
        assert_eq!(c.rows[&1].ending, Some(Ending::Sated));
        assert_eq!(c.rows[&2].ending, None);
        assert_eq!((c.unmatched, c.anomalies), (0, 0));
    }

    #[test]
    fn a_band_only_seen_closing_still_contests_an_event() {
        let mut c = camped();
        c.observe(
            3,
            &[band(1, 0, BandState::Leaving)],
            &[routed(3), band_left(4, 7, 5)],
        );
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
        assert_eq!(c.rows[&7].ending, Some(Ending::Unknown));
        assert_eq!(c.unmatched, 1);
        assert_live(&c);
    }

    #[test]
    fn same_name_sites_stay_apart_and_ambiguity_is_unknown() {
        let two = |a, b| [band(1, 0, a), band(2, 1, b)];
        let ap = BandState::Approaching;
        let sites = vec![(0, "Nis".to_string()), (1, "Nis".to_string())];

        // One of them turns: the event has one possible owner.
        let mut c = Census::default();
        c.observe(1, &two(ap, ap), &[set_out(1, 1), set_out(2, 2)]);
        c.observe(2, &two(ap, BandState::Leaving), &[routed(3)]);
        assert_eq!(c.rows[&1].ending, None);
        assert_eq!(c.rows[&2].ending, Some(Ending::Routed));

        // Both turn on one tick: neither is guessed.
        let mut c = Census::default();
        c.observe(1, &two(ap, ap), &[set_out(1, 1), set_out(2, 2)]);
        c.observe(
            2,
            &two(BandState::Leaving, BandState::Leaving),
            &[routed(3)],
        );
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
        assert_eq!(c.rows[&2].ending, Some(Ending::Unknown));
        assert_eq!(c.unmatched, 1);
        let t = c.table(&sites);
        assert!(
            t.contains("\n0,Nis,1,1,") && t.contains("\n1,Nis,1,1,"),
            "{t}"
        );
    }

    #[test]
    fn a_saved_gap_leaves_the_ending_unknown() {
        // Closed after a gap, with only the closing record.
        let mut c = camped();
        c.observe(900, &[], &[band_left(3, 1, 10)]);
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
        assert_eq!((c.gaps, c.anomalies), (1, 0));
        assert_live(&c);

        // Turned somewhere in the gap: an event on the next tick seen is not given to it.
        let mut c = camped();
        c.observe(900, &[band(1, 0, BandState::Leaving)], &[routed(3)]);
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
        assert_eq!(c.unmatched, 1);
        assert_live(&c);

        // Gone without any closing record.
        let mut c = camped();
        c.observe(900, &[], &[]);
        assert!(c.rows[&1].closed);
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
        assert_live(&c);

        // Only ever seen closing: no town, no kind, no size.
        let mut c = Census::default();
        c.observe(1, &[], &[band_left(1, 7, 10)]);
        assert_eq!((c.rows[&7].host, c.rows[&7].site), (None, None));
        assert!(c.table(&nis()).contains("bands_of_unknown_town_and_kind=1"));
        assert_live(&c);

        // First seen already going home.
        let mut c = Census::default();
        c.observe(1, &[band(1, 0, BandState::Leaving)], &[]);
        assert!(c.rows[&1].start_tick.is_none());
        assert_eq!(c.rows[&1].ending, Some(Ending::Unknown));
    }

    #[test]
    fn a_closed_row_is_not_reopened() {
        let mut c = camped();
        c.observe(3, &[], &[band_left(3, 1, 10)]);
        c.observe(4, &[band(1, 0, CAMP)], &[]);
        c.observe(5, &[], &[band_left(4, 1, 10)]);
        assert!(c.rows[&1].closed);
        assert_eq!(c.rows[&1].ending, Some(Ending::ClosedNoEvent));
        assert_eq!(c.anomalies, 2);
        assert_live(&c);
    }

    #[test]
    fn a_host_still_out_is_censored_unless_it_has_ended() {
        let c = camped();
        assert_eq!(c.rows[&1].ending, None);
        assert!(c
            .table(&nis())
            .contains("\n0,Nis,0,1,1,10x1,1,0,0,0,0,0,0,0,1,0,1,0,0,1\n"));

        let mut c = camped();
        c.observe(3, &[band(1, 0, BandState::Leaving)], &[routed(3)]);
        assert!(c
            .table(&nis())
            .contains("\n0,Nis,0,1,1,10x1,1,0,0,0,0,0,1,0,0,0,1,0,0,1\n"));
    }

    #[test]
    fn town_names_are_escaped_and_rows_follow_site_id() {
        assert_eq!(field("Nis"), "Nis");
        assert_eq!(field("a,b"), "\"a,b\"");
        assert_eq!(field("a\"b"), "\"a\"\"b\"");
        assert_eq!(field("a\nb"), "\"a\nb\"");
        assert_eq!(field("a\rb"), "\"a\rb\"");

        let sites = vec![
            (5, "Ash".to_string()),
            (3, "Nis, \"the\"\r\nold".to_string()),
        ];
        let t = Census::default().table(&sites);
        let want = format!(
            "{HEADER}\n3,\"Nis, \"\"the\"\"\r\nold\",0,0,0,,0,0,0,0,0,0,0,0,0,0,0,0,0,0\n5,Ash,0,0,0,,0,0,0,0,0,0,0,0,0,0,0,0,0,0\n"
        );
        assert!(t.starts_with(&want), "{t}");
    }
}
