//! The why of a mood (#292): what a person feels most and about whom, and the thoughts that
//! push their mood the way it leans. For the inspect panel.

use crate::agents::Agent;
use crate::mind::feelings::FeelingKind as F;
use crate::world_state::World;

/// The mood band the inspect panel words: 0 none (beasts, the dead), 1 miserable,
/// 2 low, 3 content, 4 cheerful. One rule for the panel word and any sprite cue.
pub fn mood_band(a: &Agent) -> u8 {
    if !a.alive || a.species != crate::agents::Species::Person {
        return 0;
    }
    match a.mood {
        m if m > 0.3 => 4,
        m if m > 0.0 => 3,
        m if m > -0.3 => 2,
        _ => 1,
    }
}

/// The panel's word for a band; empty for 0.
pub fn mood_word(band: u8) -> &'static str {
    match band {
        4 => "cheerful",
        3 => "content",
        2 => "low",
        1 => "miserable",
        _ => "",
    }
}

/// "afraid of Greyjaw", "grieving for Halgar", "glad"; empty when nothing is felt much.
pub fn feeling(w: &World, a: &Agent) -> String {
    let Some(f) = a.feelings.strongest().filter(|f| f.strength >= 0.2) else {
        return String::new();
    };
    let of = f
        .about
        .and_then(|id| w.agents.iter().find(|o| o.id == id))
        .map(|o| o.name.clone());
    match (f.kind, of) {
        (F::Fear, Some(n)) => format!("afraid of {n}"),
        (F::Grief, Some(n)) => format!("grieving for {n}"),
        (F::Anger, Some(n)) => format!("angry with {n}"),
        (F::Joy, Some(n)) => format!("glad of {n}"),
        (F::Awe, Some(n)) => format!("in awe of {n}"),
        (F::Shame, Some(n)) => format!("ashamed before {n}"),
        (k, None) => k.word().to_string(),
    }
}

/// The two kinds of thought weighing most on the side the mood leans, each naming who it is
/// about when that is someone the viewer may know of: "slept on the ground, quarrelled with
/// Huflio".
pub fn because(w: &World, a: &Agent) -> String {
    let now = w.meta.tick;
    let lean = a.thoughts.sum(now);
    let mut why: Vec<&crate::mind::Thought> = a
        .thoughts
        .list
        .iter()
        .filter(|t| t.live(now) && (t.weight < 0.0) == (lean < 0.0))
        .collect();
    // OST-209: by what each kind adds to the mood, its stack counted as `sum` counts it.
    let adds = |t: &crate::mind::Thought| a.thoughts.sum_of(t.kind, now).abs();
    why.sort_by(|x, y| adds(y).total_cmp(&adds(x)));
    // Copies of a stacked thought are named once.
    let mut named: Vec<(&str, String)> = Vec::new();
    for t in why {
        let label = t.kind.label();
        if named.iter().any(|(l, _)| *l == label) {
            continue;
        }
        let said = match subject(w, a, t.kind, now) {
            Some(n) => t.kind.label_about(&n),
            None => label.to_string(),
        };
        named.push((label, said));
        if named.len() == 2 {
            break;
        }
    }
    named
        .into_iter()
        .map(|(_, said)| said)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Who a person's thoughts of one kind are most about, by name (OST-213): the one whose copies
/// add most to the mood. None when they name nobody, or nobody the viewer knows of yet (one of
/// the unfound lost, `view::known`).
fn subject(w: &World, a: &Agent, kind: crate::mind::ThoughtKind, now: u64) -> Option<String> {
    let mut whom: Vec<crate::ids::AgentId> = a
        .thoughts
        .list
        .iter()
        .filter(|t| t.kind == kind)
        .filter_map(|t| t.about)
        .collect();
    whom.sort();
    whom.dedup();
    let adds = |id: crate::ids::AgentId| a.thoughts.sum_about(kind, Some(id), now).abs();
    let id = whom
        .into_iter()
        .max_by(|x, y| adds(*x).total_cmp(&adds(*y)))?;
    if crate::view::known::is_unfound(w, id) {
        return None;
    }
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|o| o.id == id)
        .map(|o| o.name.clone())
        .filter(|n| !n.is_empty())
}

/// How many lasting changes the inspect panel names.
pub const CHANGES_SHOWN: usize = 3;

/// How a person has changed, newest first, up to three lines (#201, OST-805), from the record
/// `mind::core_shift` keeps: the word for the change, what caused it as the recorded event's own
/// narration, and when ("quieter: Naludel lost Gooskge, spring of year 3"). A change whose cause
/// is not on record is told by its word and date alone. The panel shows words, never core
/// numbers (D67).
pub fn changed(w: &World, c: &crate::chronicle::Chronicle, a: &Agent) -> Vec<String> {
    a.core_shifts
        .iter()
        .rev()
        .take(CHANGES_SHOWN)
        .map(|s| {
            let (up, down) = s.axis.words();
            let word = if s.delta > 0.0 { up } else { down };
            let when = crate::legend::when(w, s.tick);
            let cause = s
                .cause
                .and_then(|id| c.row(id).ok().flatten())
                .and_then(|(hid, tick, detail)| {
                    crate::view::history::event_from_row(hid, tick, &detail)
                })
                .map(|ev| crate::view::narrate::line(w, &ev));
            match cause {
                Some(line) => format!("{word}: {}, {when}", line.trim_end_matches('.')),
                None => format!("{word}, {when}"),
            }
        })
        .collect()
}
