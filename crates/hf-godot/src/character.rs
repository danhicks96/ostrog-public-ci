//! Read-only character sheet and drawing fields shared between setup and play.
use godot::prelude::*;
use hf_sim::{
    agents::Agent,
    mind::{Dispositions, Needs, Skills, Traits},
    World,
};

fn words<'a>(values: impl Iterator<Item = &'a str>) -> Array<GString> {
    values.map(GString::from).collect()
}
fn details(
    d: &mut VarDictionary,
    skills: &Skills,
    needs: &Needs,
    traits: &Traits,
    disposition: Option<Dispositions>,
) {
    let mut skill_rows = VarDictionary::new();
    for s in hf_sim::mind::skills::ALL {
        let state = skills.get(s);
        let mut record = VarDictionary::new();
        record.set("level", skills.level(s));
        record.set("aptitude", state.aptitude);
        record.set("xp", state.xp);
        record.set("speed", skills.speed(s));
        skill_rows.set(&GString::from(format!("{s:?}").as_str()), &record);
    }
    d.set("training", &skill_rows);
    let mut bars = VarDictionary::new();
    for (name, value) in [
        ("Food", needs.hunger),
        ("Water", needs.thirst),
        ("Rest", needs.rest),
        ("Warmth", needs.warmth),
        ("Company", needs.social),
        ("Comfort", needs.comfort),
    ] {
        bars.set(name, value);
    }
    d.set("condition", &bars);
    d.set(
        "tendencies",
        &words(traits.list.iter().map(|t| t.label())).to_variant(),
    );
    let mut nature = VarDictionary::new();
    if let Some(x) = disposition {
        for (name, value) in [
            ("Sociability", x.sociability),
            ("Curiosity", x.curiosity),
            ("Caution", x.caution),
            ("Warmth", x.warmth),
            ("Industry", x.industry),
            ("Independence", x.independence),
            ("Order", x.order),
            ("Cheerfulness", x.cheerfulness),
        ] {
            nature.set(name, value);
        }
    }
    d.set("temperament", &nature);
}

pub fn preview(
    d: &mut VarDictionary,
    it: &hf_sim::opening::Identity,
    life: &hf_sim::past::PastLife,
) {
    details(d, &it.skills, &it.needs, &it.traits, Some(it.dispositions));
    let a = it.appearance;
    let mut row = [0_i32; 25];
    row[6..12].copy_from_slice(&[
        a.body.into(),
        a.skin.into(),
        a.hair.into(),
        a.hair_colour.into(),
        a.clothing.into(),
        a.clothing_colour.into(),
    ]);
    d.set("figure", &PackedInt32Array::from(row.as_slice()));
    d.set("household", life.household as i32);
    d.set("species", "Human");
    d.set("height", it.genome.height_cm());
    d.set("mass", it.genome.mass_kg());
    let history: Array<GString> = life
        .events
        .iter()
        .map(|e| GString::from(hf_sim::past::narrate(&it.name, e.age, &e.what).as_str()))
        .collect();
    d.set("history", &history.to_variant());
    let beliefs = words(
        life.answers
            .iter()
            .map(|(t, s)| hf_sim::mind::beliefs::phrase(*t, *s)),
    );
    d.set("beliefs", &beliefs.to_variant());
    let learned: Array<GString> = life
        .skill_bonus
        .iter()
        .map(|(k, v)| GString::from(format!("{k:?} +{v:.1}").as_str()))
        .collect();
    d.set("learned", &learned.to_variant());
}

pub fn profile(w: &World, a: &Agent) -> VarDictionary {
    let mut d = VarDictionary::new();
    details(&mut d, &a.skills, &a.needs, &a.traits, a.dispositions);
    d.set("height", a.height_cm());
    d.set("mass", a.mass_kg());
    d.set("blood", a.body.blood);
    d.set("pain", a.body.pain(w.tick(), a.tended_until));
    let c = a.body.capacities();
    d.set("movement", c.moving);
    d.set("hands", c.manipulation);
    d.set("vision", c.sight);
    use hf_sim::body::Part;
    d.set("hearing", a.body.sensory_share([Part::EAR_L, Part::EAR_R]));
    if let Some(log) = w
        .meta
        .lives
        .as_ref()
        .and_then(|l| l.observations.get(&a.id))
    {
        let lines: Array<GString> = log
            .iter()
            .map(|(skill, p)| {
                let name = w
                    .agents
                    .iter()
                    .find(|t| t.id == p.latest_teacher && !hf_sim::view::known::is_unfound(w, t.id))
                    .map_or("an adult", |t| t.name.as_str());
                GString::from(
                    format!(
                        "{skill:?}   ·   {:.1} XP from {} observations   ·   last watched {name}",
                        p.xp, p.times
                    )
                    .as_str(),
                )
            })
            .collect();
        d.set("observed", &lines.to_variant());
    }
    if let Some(line) = w.meta.lives.as_ref().and_then(|l| l.lineage.get(&a.id)) {
        let family: Array<GString> = line
            .family
            .iter()
            .map(|(&id, &share)| {
                GString::from(
                    format!(
                        "{} {:.1}%",
                        w.kind(id).name,
                        f32::from(share) * 100.0 / 1024.0
                    )
                    .as_str(),
                )
            })
            .collect();
        d.set("ancestry", &family.to_variant());
        d.set(
            "paired",
            line.alternate
                .iter()
                .zip(a.genome.loci)
                .filter(|(x, y)| **x != *y)
                .count() as i32,
        );
        if line.family.len() > 1 || line.ears[0] != line.ears[1] {
            d.set("ears", if line.ears[0] { "pointed" } else { "rounded" });
            d.set(
                "carried_ears",
                if line.ears[1] { "pointed" } else { "rounded" },
            );
        }
    }
    d
}

pub fn look(w: &World, a: &Agent) -> VarDictionary {
    let mut d = VarDictionary::new();
    let face = if !a.alive || a.activity.is_asleep() {
        "closed"
    } else if a.body.pain(w.tick(), a.tended_until) > 0.25 {
        "pain"
    } else if let Some(f) = a.feelings.strongest().filter(|f| f.strength >= 0.2) {
        f.kind.word()
    } else if a.stress > 0.7 {
        "strained"
    } else {
        hf_sim::view::why::mood_word(hf_sim::view::why::mood_band(a))
    };
    d.set("expression", face);
    if let Some(line) = w.meta.lives.as_ref().and_then(|l| l.lineage.get(&a.id)) {
        if matches!(a.species_def().art.body.as_str(), "human" | "hollin") {
            d.set("pointed", line.ears[0]);
        }
    }
    if !a.body.parts.is_empty() || !a.body.wounds.is_empty() {
        let mut parts = VarDictionary::new();
        for wd in &a.body.wounds {
            parts.set(
                wd.part.key(),
                if wd.treated.is_some() {
                    "treated"
                } else {
                    "wounded"
                },
            );
        }
        use hf_sim::body::PartState;
        for (part, state) in &a.body.parts {
            parts.set(
                part.key(),
                match state {
                    PartState::Lost => "lost",
                    PartState::Replaced(_) => "replaced",
                    PartState::Scarred => "scarred",
                },
            );
        }
        d.set("parts", &parts);
    }
    d
}
