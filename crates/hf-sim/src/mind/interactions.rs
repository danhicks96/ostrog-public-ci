//! Why one person needled or consoled another (OST-832, #317): a pure, deterministic choice
//! over the social acts a talk can carry, weighed from existing state only. Each candidate
//! keeps its named weight terms, and the chosen act records its top two as `because` on
//! `EventKind::Interacted`, so a watcher reads the motive that drove the choice rather than
//! prose re-derived from faded feelings later (D9). Ordinary chat stays on `EventKind::Talked`
//! so routine talks add no feed rows of their own.

use serde::{Deserialize, Serialize};

use crate::ids::AgentId;
use crate::mind::feelings::FeelingKind;
use crate::world_state::World;

/// How near a visible mourning at a grave or a weeping neighbour is noticed, in tiles.
const NOTICE_RANGE: i32 = 8;
/// Ordinary company: a talk with no special pull scores this.
const CHAT_BASE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Interaction {
    Chat,
    Needle,
    Console,
}

impl Interaction {
    /// The verb phrase the Why? lens prints after "chose to ".
    pub fn verb(self) -> &'static str {
        match self {
            Interaction::Chat => "talk with",
            Interaction::Needle => "needle",
            Interaction::Console => "comfort",
        }
    }
}

/// One named weight term behind a candidate social act.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub weight: f32,
    pub words: String,
}

/// The act `a` chooses toward `b`, with its positive weight terms, strongest first.
#[derive(Clone, Debug, PartialEq)]
pub struct Choice {
    pub interaction: Interaction,
    pub score: f32,
    pub terms: Vec<Term>,
    /// For a comfort, the death `a` perceived `b` mourning.
    pub dead: Option<AgentId>,
}

impl Choice {
    /// The top two weight terms, joined as the recorded `because` (empty only when nothing
    /// positive was weighed).
    pub fn because(&self) -> String {
        self.terms
            .iter()
            .take(2)
            .map(|t| t.words.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    }
}

/// A loss of `b`'s that `a` has perceived, how close it is, and whether `a` shares it.
struct PerceivedLoss {
    dead: AgentId,
    dead_name: String,
    strength: f32,
    shared: bool,
}

fn in_sight(w: &World, a: usize, b: usize) -> bool {
    let (ta, tb) = (&w.agents[a], &w.agents[b]);
    !ta.activity.is_asleep()
        && tb.pos.z == ta.pos.z
        && tb.pos.dist(ta.pos) <= NOTICE_RANGE
        && crate::mind::perception::can_see(&w.grid, ta.pos, tb.pos)
}

/// What `a` can perceive of `b`'s grief (rule 8): either `a` sees `b` mourning at `d`'s grave,
/// or `a` holds an account of `d`'s death and `b` grieves them (a partner, kin or someone who
/// told `a` of the loss or is seen weeping over them). `b`'s hidden feelings alone never count.
fn perceived_loss(w: &World, a: usize, b: usize) -> Option<PerceivedLoss> {
    let (ta, tb) = (&w.agents[a], &w.agents[b]);
    let kin = crate::feuds::kin(w, tb.id);
    let seen = in_sight(w, a, b);
    let mut best: Option<(f32, PerceivedLoss)> = None;
    let mut consider = |rank: f32, dead: AgentId| {
        let Some(d) = w.agents.iter().find(|o| o.id == dead) else {
            return;
        };
        let shared = ta.opinion_of(dead) > 0.3
            || ta.feelings.toward(FeelingKind::Grief, dead) > 0.05
            || ta.bereaved.iter().any(|x| x.who == dead);
        let loss = PerceivedLoss {
            dead,
            dead_name: d.name.clone(),
            strength: rank,
            shared,
        };
        if best.as_ref().is_none_or(|(r, _)| rank.total_cmp(r).is_gt()) {
            best = Some((rank, loss));
        }
    };

    if seen {
        if let crate::mind::Activity::Mourning { at, .. } = &tb.activity {
            if let Some(g) = w.graves.iter().find(|g| g.pos == *at) {
                consider(1.0, g.dead);
            }
        }
    }

    for acc in &ta.accounts {
        let Some(dead) = acc.of else { continue };
        if dead == tb.id || dead == ta.id {
            continue;
        }
        let partner = tb.partner == Some(dead)
            || tb
                .former
                .iter()
                .any(|(p, _, how)| *p == dead && *how == crate::agents::Parted::Died);
        let close_kin = kin.contains(&dead);
        let grieves = partner
            || close_kin
            || tb.bereaved.iter().any(|x| x.who == dead)
            || tb.feelings.toward(FeelingKind::Grief, dead) > 0.05;
        let told_a = acc.teller == Some(tb.id);
        let shows_it = seen && tb.feelings.toward(FeelingKind::Grief, dead) > 0.05;
        if grieves && (partner || close_kin || told_a || shows_it) {
            consider(if partner { 1.0 } else { 0.7 }, dead);
        }
    }
    best.map(|(_, l)| l)
}

fn push(terms: &mut Vec<Term>, weight: f32, words: String) {
    if weight > 0.005 {
        terms.push(Term { weight, words });
    }
}

fn sort_terms(terms: &mut [Term]) {
    terms.sort_by(|a, b| {
        b.weight
            .total_cmp(&a.weight)
            .then_with(|| a.words.cmp(&b.words))
    });
}

fn console_choice(w: &World, a: usize, b: usize, name: &str) -> (f32, Vec<Term>, Option<AgentId>) {
    let Some(loss) = perceived_loss(w, a, b) else {
        return (0.0, Vec::new(), None);
    };
    let ta = &w.agents[a];
    let mut terms = Vec::new();
    let grief = 1.2 * loss.strength;
    push(
        &mut terms,
        grief,
        format!("{name} is grieving for {}", loss.dead_name),
    );
    let warmth = ta.current_dispositions().map(|d| d.warmth).unwrap_or(0.5);
    push(&mut terms, (warmth - 0.5) * 1.0, "a warm heart".to_string());
    let opinion = ta.opinion_of(w.agents[b].id);
    if opinion >= 0.5 {
        push(
            &mut terms,
            0.6 * opinion,
            "they are close friends".to_string(),
        );
    } else if opinion > 0.0 {
        push(&mut terms, 0.4 * opinion, "they get on well".to_string());
    }
    if loss.shared {
        push(&mut terms, 0.5, format!("they lost {} too", loss.dead_name));
    }
    let score = terms.iter().map(|t| t.weight).sum::<f32>();
    let dead = loss.dead;
    sort_terms(&mut terms);
    (score, terms, Some(dead))
}

fn needle_choice(w: &World, a: usize, b: usize, name: &str) -> (f32, Vec<Term>) {
    let ta = &w.agents[a];
    let bid = w.agents[b].id;
    let mut terms = Vec::new();
    let grudge = (-ta.opinion_of(bid)).max(0.0);
    if grudge >= 0.25 {
        push(
            &mut terms,
            1.5 * grudge,
            format!("holds a grudge against {name}"),
        );
    } else {
        push(&mut terms, 1.5 * grudge, format!("thinks ill of {name}"));
    }
    let anger = ta.feelings.toward(FeelingKind::Anger, bid);
    push(&mut terms, 1.2 * anger, format!("angry with {name}"));
    let pain = ta.body.worst_wound().max(ta.body.ill());
    let expressed = ta.current_dispositions();
    let warmth = expressed.map(|d| d.warmth).unwrap_or(0.5);
    let irritability =
        (0.5 - warmth) + 0.5 * pain.clamp(0.0, 1.0) + 0.5 * ta.stress.clamp(0.0, 1.0);
    push(&mut terms, 0.4 * irritability, "short-tempered".to_string());
    let fondness = ta.opinion_of(bid).max(0.0);
    let score = terms.iter().map(|t| t.weight).sum::<f32>() - 0.5 * fondness;
    sort_terms(&mut terms);
    (score, terms)
}

/// Choose the social act `a` carries into a talk with `b`. Pure and draw-free: tracing or
/// re-rendering never moves the simulation, and the same state always gives the same terms.
pub fn choose(w: &World, a: usize, b: usize) -> Choice {
    let name = w.agents[b].name.clone();
    let (console_score, console_terms, dead) = console_choice(w, a, b, &name);
    let (needle_score, needle_terms) = needle_choice(w, a, b, &name);
    let mut choice = Choice {
        interaction: Interaction::Chat,
        score: CHAT_BASE,
        terms: vec![Term {
            weight: CHAT_BASE,
            words: "an ordinary word".to_string(),
        }],
        dead: None,
    };
    // Ties go to the kinder word: Chat holds against Needle, Console against both.
    if needle_score > choice.score && !needle_terms.is_empty() {
        choice = Choice {
            interaction: Interaction::Needle,
            score: needle_score,
            terms: needle_terms,
            dead: None,
        };
    }
    if console_score > choice.score && !console_terms.is_empty() {
        choice = Choice {
            interaction: Interaction::Console,
            score: console_score,
            terms: console_terms,
            dead,
        };
    }
    choice
}

/// The social act weighed when a talk was chosen (OST-832, #317), kept on the initiator
/// (`Agent::talk_act`) until that talk completes or is replaced, so the recorded `because`
/// is the motive they set out on rather than a re-derivation after the walk.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChosenAct {
    pub with: AgentId,
    pub interaction: Interaction,
    /// For a comfort, the death `a` perceived `b` mourning at choice time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dead: Option<AgentId>,
    /// The top two weight terms at choice time.
    pub because: String,
}

impl ChosenAct {
    pub fn weigh(w: &World, a: usize, b: usize, with: AgentId) -> Self {
        let choice = choose(w, a, b);
        Self {
            with,
            interaction: choice.interaction,
            dead: choice.dead,
            because: choice.because(),
        }
    }
}

/// The line for a chosen social act toward `who`: "chose to comfort Rossa: …". An empty
/// `because` (an old row saved before the field existed) says "no recorded reason" rather
/// than inventing a motive or printing a dangling colon (D9).
pub fn words(interaction: Interaction, who: &str, because: &str) -> String {
    if because.is_empty() {
        format!("chose to {} {who}: no recorded reason", interaction.verb())
    } else {
        format!("chose to {} {who}: {because}", interaction.verb())
    }
}

/// Kept for callers that already hold the target's id.
pub fn target_name(w: &World, id: AgentId) -> &str {
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|o| o.id == id)
        .map(|o| o.name.as_str())
        .unwrap_or("someone")
}
