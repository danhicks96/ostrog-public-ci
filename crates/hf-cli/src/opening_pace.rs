//! A bounded, read-only observer for the first three days of a wizard opening.
//! Never infer a find from search offers, accounts passed on, or a traveller's name.
use hf_sim::{
    agents::Species,
    events::EventKind,
    ids::AgentId,
    opening::SurvivorState,
    policy::DecisionPolicy,
    setup::WorldSetup,
    time::{TICKS_PER_DAY as DAY, TICKS_PER_HOUR as HOUR},
    view::known,
    World,
};
use serde_json::{json, Value};

pub fn wizard(seed: u64, engine: hf_sim::engine::Engine, policy: &str) -> World {
    // Mirror setup.gd and the bridge's begin(). Keep WorldSetup::new and --opening unchanged.
    let mut setup = WorldSetup::new(seed);
    setup.premise = hf_sim::crossing::Premise::MissingSeven;
    setup.lifepaths = true;
    setup.ancient_years = 5000;
    setup.engine = engine;
    let mut world = World::from_setup(&setup);
    if policy == "enhanced" {
        world.policy = DecisionPolicy::enhanced();
    }
    world
}

#[derive(Default)]
pub struct Pace {
    start: u64,
    founders: Vec<AgentId>,
    missing: Vec<(u8, AgentId)>,
    initial_missing: usize,
    finder_links: Vec<(AgentId, AgentId)>,
    unattributed: usize,
    first_find: Option<u64>,
    first_break: Option<u64>,
    first_visible_break: Option<u64>,
    first_pair: Option<u64>,
    breaks: usize,
    founder_breaks: usize,
    pairs: usize,
    finder_pairs: usize,
    finds_6h: Option<usize>,
    finds_24h: Option<usize>,
    pairs_24h: Option<usize>,
    return_view: Option<Value>,
    missing_72h: Option<usize>,
}

impl Pace {
    pub fn new(w: &World) -> Self {
        let missing: Vec<_> = w
            .survivor_pool
            .iter()
            .filter_map(|s| match s.state {
                SurvivorState::Lost {
                    agent,
                    found: false,
                } => Some((s.index, agent)),
                _ => None,
            })
            .collect();
        let founders = w
            .agents
            .iter()
            .filter(|a| a.species == Species::Person && !known::is_unfound(w, a.id))
            .map(|a| a.id)
            .collect();
        Self {
            start: w.tick(),
            founders,
            initial_missing: missing.len(),
            missing,
            ..Self::default()
        }
    }

    // reunite promotes a living slot to Starting, discarding its original id.
    // Keep the launch-time id and join only this tick's discovery at its location.
    // If multiple finders could fit, expose the gap instead of assigning credit.
    fn reunions(&mut self, w: &World, elapsed: u64) {
        self.missing.retain(|&(slot, id)| {
            let Some(s) = w.survivor_pool.iter().find(|s| s.index == slot) else {
                return true;
            };
            if matches!(s.state, SurvivorState::Lost { found: false, .. }) {
                return true;
            }
            self.first_find.get_or_insert(elapsed);
            if matches!(s.state, SurvivorState::Starting) {
                let pos = w.agents.iter().find(|a| a.id == id).map(|a| a.pos);
                let mut candidates = w.last_events.iter().filter_map(|e| match e.kind {
                    EventKind::Discovered { agent, at, .. }
                        if e.tick == w.tick() && Some(at) == pos =>
                    {
                        Some(agent)
                    }
                    _ => None,
                });
                match candidates.next() {
                    Some(finder) if candidates.all(|other| other == finder) => {
                        self.finder_links.push((finder, id))
                    }
                    _ => self.unattributed += 1,
                }
            }
            false
        });
    }

    pub fn observe(&mut self, w: &World) {
        let elapsed = w.tick() - self.start;
        if elapsed > 3 * DAY {
            return;
        }
        // A settled fate need not emit a discovery (for example, an echo).
        self.reunions(w, elapsed);
        for e in &w.last_events {
            if e.tick <= self.start {
                continue;
            }
            match e.kind {
                EventKind::Broke { agent, .. } => {
                    self.first_break.get_or_insert(elapsed);
                    if self.first_visible_break.is_none() && known::told(w, e) {
                        self.first_visible_break = Some(elapsed);
                    }
                    if elapsed <= DAY {
                        self.breaks += 1;
                        self.founder_breaks += usize::from(self.founders.contains(&agent));
                    }
                }
                EventKind::Paired { a, b } => {
                    self.first_pair.get_or_insert(elapsed);
                    self.pairs += 1;
                    if self.finder_links.contains(&(a, b)) || self.finder_links.contains(&(b, a)) {
                        self.finder_pairs += 1;
                    }
                }
                _ => {}
            }
        }
        let finds = self.initial_missing - self.missing.len();
        if elapsed == 6 * HOUR {
            self.finds_6h = Some(finds);
        }
        if elapsed == DAY {
            self.finds_24h = Some(finds);
            self.pairs_24h = Some(self.pairs);
        }
        if elapsed == 60 * HOUR {
            let crossing = w.meta.crossing.as_ref().expect("wizard opening");
            let accounts: Vec<_> = self
                .founders
                .iter()
                .map(|&id| {
                    json!({
                        "id": id.0, "known": crossing.known(id)
                    })
                })
                .collect();
            self.return_view = Some(json!({"accounted_for": finds, "founders": accounts}));
        }
        if elapsed == 3 * DAY {
            self.missing_72h = Some(self.missing.len());
        }
    }

    pub fn report(&self) -> Value {
        json!({
            "first_find_tick": self.first_find,
            "first_break_tick": self.first_break,
            "first_visible_break_tick": self.first_visible_break,
            "first_pair_tick": self.first_pair,
            "finds_6h": self.finds_6h, "finds_24h": self.finds_24h,
            "breaks_24h": self.breaks, "founder_breaks_24h": self.founder_breaks,
            "pairs_24h": self.pairs_24h, "return_60h": self.return_view,
            "missing_72h": self.missing_72h,
            "pairs": self.pairs, "finder_pairs": self.finder_pairs,
            "unattributed_reunions": self.unattributed,
            "finder_pair_share": (self.pairs > 0 && self.unattributed == 0)
                .then(|| self.finder_pairs as f64 / self.pairs as f64),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Cli, Cmd};
    use clap::Parser;
    use hf_sim::{
        engine::Engine,
        events::{Event, Severity},
        ids::EventId,
    };

    #[test]
    fn wizard_is_explicit_and_does_not_reinterpret_classic_soaks() {
        for args in [
            vec!["--policy", "enhanced"],
            vec!["--opening", "--policy", "enhanced"],
            vec!["--agents", "12", "--policy", "enhanced"],
            vec!["--peoples", "6", "--policy", "baseline"],
            vec!["--provision", "--policy", "enhanced"],
            vec!["--wizard-opening", "--policy", "typo"],
            vec!["--wizard-opening", "--opening"],
            vec!["--wizard-opening", "--agents", "8"],
            vec!["--wizard-opening", "--peoples", "6"],
            vec!["--wizard-opening", "--provision"],
        ] {
            assert!(Cli::try_parse_from(["ostrog", "soak"].into_iter().chain(args)).is_err());
        }
        let cli = Cli::try_parse_from(["ostrog", "soak", "--wizard-opening", "--alive"]).unwrap();
        assert!(matches!(
            cli.cmd,
            Cmd::Soak {
                wizard_opening: true,
                policy: None,
                ..
            }
        ));
        let w = wizard(6, Engine::Steady, "baseline");
        let setup = w.meta.setup.as_ref().unwrap();
        assert_eq!(w.policy, DecisionPolicy::baseline());
        assert!(setup.lifepaths && w.meta.crossing.is_some());
        assert_eq!(
            (setup.ancient_years, setup.realm_years, setup.history_years),
            (5000, 500, 150)
        );
        assert_eq!(setup.chosen, [0, 1, 2]);
        let pace = Pace::new(&w);
        assert_eq!(pace.founders.len(), 3);
        assert_eq!(pace.initial_missing, 7);
        check_client_defaults(include_str!("../../../godot/scripts/setup.gd"), &w);
        let classic = crate::soak_world(6, 12, true, None, false, Engine::Steady);
        assert!(classic.meta.crossing.is_none() && classic.meta.lives.is_none());
    }

    // Read the untouched client controls. Fail on changed or nonliteral
    // defaults so that the headless preset cannot drift unnoticed.
    fn check_client_defaults(script: &str, w: &World) {
        let setting = |name: &str| -> Value {
            let prefix = format!("var {name} := ");
            let raw = script
                .lines()
                .find_map(|s| s.strip_prefix(&prefix))
                .unwrap_or_else(|| panic!("missing wizard setting {name}"));
            serde_json::from_str(raw.trim())
                .unwrap_or_else(|_| panic!("check wizard setting {name}"))
        };
        let setup = json!(w.meta.setup);
        for key in ["ancient_years", "history_years", "realm_years", "lifepaths"] {
            assert_eq!(setting(key), setup[key], "{key}");
        }
        assert_eq!(setting("peoples_count"), setup["peoples"]["count"]);
        assert_eq!(setting("generated"), setup["peoples"]["generated"]);
        assert_eq!(setting("enhanced"), !w.policy.is_baseline());
        assert_eq!(setting("premise"), "missing_seven");
        assert_eq!(setup["premise"], "MissingSeven");
        assert_eq!(
            setting("deity"),
            setup["engine"].as_str().unwrap().to_lowercase()
        );
        assert_eq!(setting("region_v"), -1);
        assert_eq!(setting("use_character"), false);
        for key in ["held", "excluded", "rarities"] {
            assert_eq!(setting(key), json!({}), "{key}");
        }
        assert!(script.lines().any(|s| s.trim() == "chosen = [0, 1, 2]"));
        assert!(script.lines().any(|s| s.trim() == "rerolls.fill(0)"));
    }

    fn events(w: &mut World, kinds: Vec<EventKind>) {
        w.last_events = kinds
            .into_iter()
            .enumerate()
            .map(|(i, kind)| Event {
                tick: w.tick(),
                id: EventId(i as u32),
                at: None,
                severity: Severity::Major,
                kind,
            })
            .collect();
    }

    #[test]
    fn same_name_different_rescues_and_a_hidden_break() {
        let mut w = wizard(6, Engine::Steady, "enhanced");
        assert_eq!(w.policy, DecisionPolicy::enhanced());
        let mut p = Pace::new(&w);
        let (slot, subject) = p.missing[4];
        let other = p.missing[6].1;
        let person = |id| w.agents.iter().find(|a| a.id == id).unwrap();
        assert_eq!(person(subject).name, person(other).name);
        let at = person(subject).pos;
        let finder = p.founders[0];
        let broke = |agent| EventKind::Broke {
            agent,
            kind: "daze".into(),
            explanation: None,
        };
        w.meta.tick += 900;
        events(&mut w, vec![broke(subject)]);
        p.observe(&w);
        assert_eq!(p.first_break, Some(900));
        assert_eq!(p.first_visible_break, None);
        w.meta.tick = p.start + 6 * HOUR;
        w.survivor_pool[slot as usize].state = SurvivorState::Starting;
        events(
            &mut w,
            vec![
                EventKind::Discovered {
                    agent: finder,
                    at,
                    what: "wording may change".into(),
                },
                broke(finder),
                EventKind::Paired {
                    a: other,
                    b: finder,
                },
            ],
        );
        p.observe(&w);
        assert_eq!(p.finds_6h, Some(1));
        assert_eq!(p.first_visible_break, Some(6 * HOUR));
        assert_eq!((p.breaks, p.founder_breaks), (2, 1));
        assert_eq!((p.pairs, p.finder_pairs), (1, 0));
        assert!(p.report()["return_60h"].is_null());
        w.meta.tick = p.start + DAY;
        events(
            &mut w,
            vec![EventKind::Paired {
                a: subject,
                b: finder,
            }],
        );
        p.observe(&w);
        assert_eq!(p.pairs_24h, Some(2));
        assert_eq!(p.report()["finder_pair_share"], 0.5);
        w.meta.tick = p.start + 3 * DAY + 1;
        p.observe(&w);
        assert_eq!(p.pairs, 2);
    }

    #[test]
    fn a_settled_fate_counts_immediately_without_a_discovery() {
        let mut w = wizard(6, Engine::Steady, "baseline");
        let mut p = Pace::new(&w);
        let (slot, agent) = p.missing[0];
        w.survivor_pool[slot as usize].state = SurvivorState::Lost { agent, found: true };
        w.meta.tick += 6 * HOUR;
        events(
            &mut w,
            vec![EventKind::EchoSeen {
                agent: p.founders[0],
                of: String::new(),
                cause: String::new(),
                known: false,
            }],
        );
        p.observe(&w);
        assert_eq!(p.first_find, Some(6 * HOUR));
        assert_eq!(p.finds_6h, Some(1));
        assert!(p.finder_links.is_empty());
    }

    #[test]
    fn dead_discovery_and_ambiguous_reunion_never_manufacture_a_finder() {
        let mut w = wizard(2, Engine::Steady, "baseline");
        let mut p = Pace::new(&w);
        assert!(p.report()["finder_pair_share"].is_null());
        let (slot, subject) = p.missing[0];
        let (dead_slot, dead) = p.missing[1];
        let at = w.agents.iter().find(|a| a.id == subject).unwrap().pos;
        let seen = |agent| EventKind::Discovered {
            agent,
            at,
            what: String::new(),
        };
        w.meta.tick += 1;
        events(&mut w, vec![seen(p.founders[0])]);
        p.observe(&w);
        assert_eq!(p.first_find, None);
        w.meta.tick = p.start + 6 * HOUR;
        w.survivor_pool[dead_slot as usize].state = SurvivorState::Lost {
            agent: dead,
            found: true,
        };
        w.survivor_pool[slot as usize].state = SurvivorState::Starting;
        events(
            &mut w,
            vec![
                seen(p.founders[0]),
                seen(p.founders[1]),
                EventKind::Paired {
                    a: p.founders[0],
                    b: subject,
                },
            ],
        );
        p.observe(&w);
        assert_eq!(p.finds_6h, Some(2));
        assert_eq!(p.unattributed, 1);
        assert!(p.finder_links.is_empty());
        assert!(p.report()["finder_pair_share"].is_null());
    }
}
