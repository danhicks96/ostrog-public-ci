//! The Legends browser (M3, C28): pages about the world's peoples, settlements, figures and
//! realms, written as BBCode with `[url=kind:id]` links between them, and the world map at any
//! year. Everything comes from the realm's state and from chronicle rows that reference the
//! thing (entity_ref); nothing here makes anything up.

use crate::chronicle::Chronicle;
use crate::realm::sites::{Realm, SiteKind};
use crate::realm::RealmMap;
use crate::world_state::World;

/// The portal stays fixed as the realm advances. Its last generated year was
/// the year before arrival. Live years are recorded on the anniversaries.
pub fn when(r: &Realm, year: i64) -> String {
    match year - r.arrived {
        0 => "the year before the portal".to_string(),
        1 => "1 year after the portal".to_string(),
        n if n > 1 => format!("{n} years after the portal"),
        n => format!("{} years before the portal", 1 - n),
    }
}

fn link(kind: &str, id: u32, text: &str) -> String {
    format!("[url={kind}:{id}]{text}[/url]")
}

fn site_link(r: &Realm, id: u32) -> String {
    r.sites
        .get(id as usize)
        .map(|s| link("site", id, &s.name))
        .unwrap_or_else(|| "a place".into())
}

fn figure_link(r: &Realm, id: u32) -> String {
    r.figures
        .get(id as usize)
        .map(|f| link("figure", id, &f.name))
        .unwrap_or_else(|| "someone".into())
}

/// The kind of a people, as it reads before what they do ("Grisk hunters", "Human farmers").
fn species_link(w: &World, id: crate::species::SpeciesId) -> String {
    link("species", id.0 as u32, &w.kind(id).name)
}

fn people_link(r: &Realm, id: u32) -> String {
    r.peoples
        .get(id as usize)
        .map(|p| link("people", id, &p.name))
        .unwrap_or_else(|| "a people".into())
}

fn polity_link(r: &Realm, id: u32) -> String {
    r.polities
        .get(id as usize)
        .map(|p| link("polity", id, &p.name))
        .unwrap_or_else(|| "a realm".into())
}

/// The chronicle's lines about one thing, oldest first (at most `limit`).
fn record(w: &World, c: &Chronicle, kind: &str, id: u32, limit: usize) -> Vec<String> {
    let Ok(mut st) = c.conn.prepare_cached(
        "SELECT r.id, r.tick, r.detail FROM real_history r JOIN entity_ref e ON e.history_id = r.id \
         WHERE e.entity_kind = ?1 AND e.entity_id = ?2 ORDER BY r.tick, r.id LIMIT ?3",
    ) else {
        return Vec::new();
    };
    let rows = st.query_map(rusqlite::params![kind, id as i64, limit as i64], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, String>(2)?,
        ))
    });
    let Ok(rows) = rows else { return Vec::new() };
    let date = |tick: u64| {
        // Ticks before the arrival map back to realm years (realm/chronicle.rs tick_of).
        let epoch = w.meta.epoch;
        if tick >= epoch {
            let elapsed = (tick - epoch) / crate::time::TICKS_PER_YEAR;
            if elapsed == 0 {
                return "the year of the portal".to_string();
            }
            when(&w.realm, w.realm.arrived + elapsed as i64)
        } else {
            let back = (epoch - tick).div_ceil(crate::time::TICKS_PER_YEAR) as i64;
            when(&w.realm, w.realm.arrived - back + 1)
        }
    };
    rows.filter_map(|r| r.ok())
        .filter_map(|(hid, tick, detail)| {
            let e = crate::view::history::event_from_row(hid, tick as u64, &detail)?;
            Some(format!(
                "[color=#9a9a9a]{}[/color]  {}",
                date(tick as u64),
                crate::view::narrate::line(w, &e)
            ))
        })
        .collect()
}

/// One page: "world", "people:N", "site:N", "figure:N", "polity:N" or "person:N".
pub fn page(w: &World, c: &Chronicle, target: &str) -> String {
    if target.starts_with("archives:") || target.starts_with("work:") {
        return crate::archives::page(w, target);
    }
    if target == "crossing:0" {
        return w
            .meta
            .crossing
            .as_ref()
            .map(|c| c.journal(w))
            .unwrap_or_default();
    }
    // Why it happened: the valley's own record, whatever the realm holds.
    if let Some(id) = target.strip_prefix("why:") {
        return crate::view::causes::page(w, c, id.parse().unwrap_or(0));
    }
    // A colonist's own page (OST-145): the valley's people, whatever the realm holds.
    if let Some(id) = target.strip_prefix("person:") {
        return person_page(w, c, id.parse().unwrap_or(0));
    }
    let r = &w.realm;
    if r.peoples.is_empty() {
        if w.meta.lives.is_some() {
            return crate::archives::page(w, "archives:0");
        }
        return "[b]Legends[/b]\n\nThis region's world has no recorded history beyond it.".into();
    }
    let (kind, id) = target.split_once(':').unwrap_or((target, "0"));
    let id: u32 = id.parse().unwrap_or(0);
    match kind {
        "people" => people_page(w, c, id),
        "site" => site_page(w, c, id),
        "figure" => figure_page(w, c, id),
        "polity" => polity_page(w, c, id),
        "war" => war_page(w, c, id),
        "species" => species_page(w, id),
        "culture" => culture_page(w, id),
        "beast" => beast_page(w, c, id),
        "community" => community_page(w, id),
        // What the valley knows now, not the world's history (#351, WP-08 8.5).
        "known" => crate::view::known_world::page(w),
        _ => {
            let mut s = world_page(w);
            if w.meta.lives.is_some() {
                s.insert_str(
                    0,
                    "[url=archives:0]Earlier ages and surviving works[/url]\n\n",
                );
            }
            s
        }
    }
}

/// A beast of the deep (P10): what it is, when it woke, and every settlement it fell on.
fn beast_page(w: &World, c: &Chronicle, id: u32) -> String {
    let r = &w.realm;
    let Some(b) = r.beasts.get(id as usize) else {
        return world_page(w);
    };
    let plan = crate::plan::plan(&b.plan)
        .map(|p| {
            p.parts
                .iter()
                .map(|d| d.id.label())
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default();
    let mut s = format!(
        "[b]{}[/b]\nA huge thing of {}, of {} parts ({plan}). It woke {} {}.\n",
        b.name,
        b.made_of,
        crate::plan::plan(&b.plan)
            .map(|p| p.parts.len())
            .unwrap_or(0),
        if b.layer == "underworld" {
            "in the underworld"
        } else {
            "in the deep caverns"
        },
        when(r, b.woke)
    );
    if !b.ruined.is_empty() {
        let places: Vec<String> = b.ruined.iter().map(|x| site_link(r, *x)).collect();
        s += &format!("It left {} empty.\n", places.join(", "));
    }
    let lines = record(w, c, "beast", id, 60);
    if !lines.is_empty() {
        s += "\n[b]The record[/b]\n";
        s += &lines.join("\n");
        s += "\n";
    }
    s += "\n[url=world:0]The world[/url]";
    s
}

/// A culture (P7): whose it is, where it grew, how its dead are kept, and what it holds firmly.
fn culture_page(w: &World, id: u32) -> String {
    let r = &w.realm;
    let Some(c) = r.cultures.get(id as usize) else {
        return world_page(w);
    };
    let mut s = format!(
        "[b]{}[/b], a culture of {}.\n",
        c.name,
        people_link(r, c.people)
    );
    match (c.from, c.site) {
        (Some(f), Some(site)) => {
            s += &format!(
                "It grew at {}, far from the homeland, {} (from {}).\n",
                site_link(r, site),
                when(r, c.founded),
                link("culture", f, &r.cultures[f as usize].name)
            )
        }
        _ => s += "The culture of their homeland.\n",
    }
    s += &format!("They {}.\n\n[b]What they hold[/b]\n", c.rite.name());
    let mut firm: Vec<_> = c.stances.iter().filter(|(_, v)| v.abs() >= 0.4).collect();
    firm.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()).then(a.0.cmp(&b.0)));
    if firm.is_empty() {
        s += "Nothing more firmly than their neighbours.\n";
    }
    for (t, v) in firm.iter().take(8) {
        s += &format!("That {}.\n", crate::mind::beliefs::phrase(*t, *v));
    }
    let sites = r
        .sites
        .iter()
        .filter(|x| x.culture == c.id && x.alive())
        .count();
    s += &format!(
        "\nHeld in {} now.\n",
        super::narrate::count(sites, "settlement", "settlements")
    );
    // P8: the gods it named, its grudges, and the stories it tells most lately.
    for g in &c.gods {
        s += &format!("They name {} for {}.\n", g.name, g.domain);
    }
    for g in &c.grudges {
        s += &format!(
            "They hold a grudge against {}.\n",
            people_link(r, g.against)
        );
    }
    // P9: the cultures they have traded and married with most.
    let mut rel: Vec<&crate::realm::relations::Relation> = r
        .relations
        .iter()
        .filter(|x| (x.a == c.id || x.b == c.id) && (x.trade > 0 || x.marriages > 0))
        .collect();
    rel.sort_by_key(|x| (std::cmp::Reverse(x.trade + 20 * x.marriages), x.a, x.b));
    if !rel.is_empty() {
        s += "\n[b]Who they deal with[/b]\n";
        for x in rel.iter().take(5) {
            let other = if x.a == c.id { x.b } else { x.a };
            let married = match x.marriages {
                0 => String::new(),
                1 => ", and one marriage".to_string(),
                n => format!(", and {n} marriages"),
            };
            s += &format!(
                "{}: {} caravans{married}, the last {}.\n",
                link("culture", other, &r.cultures[other as usize].name),
                x.trade,
                when(r, x.last_trade)
            );
        }
    }
    let told: Vec<_> = r
        .stories
        .iter()
        .rev()
        .filter(|x| x.culture == c.id)
        .take(6)
        .collect();
    if !told.is_empty() {
        s += "\n[b]What they tell[/b]\n";
        for st in told {
            let later = if st.version > 0 {
                " (a later telling)"
            } else {
                ""
            };
            s += &format!(
                "{}{later}, {}.\n",
                crate::realm::stories::telling(r, st),
                when(r, st.year)
            );
        }
    }
    s
}

/// A kind of people (P3): its body, senses, life and the world's peoples of that kind.
fn species_page(w: &World, id: u32) -> String {
    let Some(sp) = w
        .kinds()
        .into_iter()
        .find(|(k, _)| k.0 as u32 == id)
        .map(|(_, d)| d)
    else {
        return world_page(w);
    };
    let plan = sp.body_plan();
    let mut s = format!(
        "[b]{}[/b]\n{}.\n\nA body of {} parts ({}), {:.0} to {:.0} cm tall and {:.0} to {:.0} kg; \
         comfortable from {:.0} to {:.0} degrees, {}. They live in {}, build {}, and pair {}.\n",
        sp.plural,
        sp.describe(),
        plan.parts.len(),
        plan.parts
            .iter()
            .map(|d| d.id.label())
            .collect::<Vec<_>>()
            .join(", "),
        sp.size.height_cm[0],
        sp.size.height_cm[1],
        sp.size.mass_kg[0],
        sp.size.mass_kg[1],
        sp.climate.comfort_c[0],
        sp.climate.comfort_c[1],
        match sp.climate.coat.as_str() {
            "bare" => "bare-skinned".to_string(),
            c => format!("in {c}"),
        },
        match sp.social.structure.as_str() {
            "household" => "households".to_string(),
            o => format!("{o}s"),
        },
        sp.habitat.builds,
        match sp.social.bonding.as_str() {
            "pair" => "for life",
            "group" => "in groups",
            _ => "rarely",
        }
    );
    let peoples: Vec<String> = w
        .realm
        .peoples
        .iter()
        .filter(|p| p.species.0 as u32 == id)
        .map(|p| people_link(&w.realm, p.id))
        .collect();
    s += "\n[b]Peoples of this kind[/b]\n";
    if peoples.is_empty() {
        s += "None in this world.\n";
    } else {
        s += &(peoples.join(", ") + "\n");
    }
    s
}

/// Living people of one of the valley's communities.
fn living_of(w: &World, cid: crate::ids::CommunityId) -> usize {
    w.agents
        .iter()
        .filter(|a| {
            a.alive && a.community == Some(cid) && a.species == crate::agents::Species::Person
        })
        .count()
}

/// OST-144: the valley the game is about, one link for each of its communities, with its years
/// and its living.
fn valley_section(w: &World) -> String {
    if w.communities.is_empty() {
        return String::new();
    }
    let mut s = String::from("[b]The region[/b]\n");
    for c in &w.communities {
        let years = w.meta.tick.saturating_sub(c.founded) / crate::time::TICKS_PER_YEAR;
        let state = match &c.ended {
            Some((_, how)) => format!("it {how}"),
            None => format!("{} living", living_of(w, c.id)),
        };
        s += &format!(
            "{}, {}: {state}\n",
            link("community", c.id.0, &c.name),
            super::narrate::count(years, "year", "years")
        );
    }
    s + "\n"
}

/// A community of the valley: its home, its years, how many live in it, how it ended.
fn community_page(w: &World, id: u32) -> String {
    let Some(c) = w.communities.iter().find(|c| c.id.0 == id) else {
        return world_page(w);
    };
    let years = w.meta.tick.saturating_sub(c.founded) / crate::time::TICKS_PER_YEAR;
    let mut s = format!(
        "[b]{}[/b]\nFounded {} ago, at {}.\n",
        c.name,
        super::narrate::count(years, "year", "years"),
        c.home
    );
    match &c.ended {
        Some((_, how)) => s += &format!("It {how}.\n"),
        None => s += &format!("{} live in it now.\n", living_of(w, c.id)),
    }
    s += &people_section(w, c.id);
    s + "\n[url=world:0]The world[/url]"
}

/// Most of a community's living and its dead that its page names, each with a link to their own
/// page (OST-145).
const PEOPLE_LISTED: usize = 60;

/// The people of a community, the living first and then the dead, newest first, each a link to
/// the page of their own life.
fn people_section(w: &World, cid: crate::ids::CommunityId) -> String {
    let mine = |alive: bool| {
        let mut v: Vec<&crate::agents::Agent> = w
            .agents
            .iter()
            .filter(|a| {
                a.species == crate::agents::Species::Person
                    && a.community == Some(cid)
                    && a.alive == alive
            })
            .collect();
        v.sort_by_key(|a| std::cmp::Reverse(a.id.0));
        v
    };
    let (living, dead) = (mine(true), mine(false));
    let mut s = String::new();
    for (head, group) in [("[b]Living[/b]", living), ("[b]Remembered[/b]", dead)] {
        if group.is_empty() {
            continue;
        }
        s += &format!("\n{head}\n");
        for a in group.iter().take(PEOPLE_LISTED) {
            s += &format!("{}\n", link("person", a.id.0, &a.name));
        }
        if group.len() > PEOPLE_LISTED {
            s += &format!("and {} more\n", group.len() - PEOPLE_LISTED);
        }
    }
    s
}

/// A colonist of the valley, living or dead, in the valley or away.
fn colonist(w: &World, id: u32) -> Option<&crate::agents::Agent> {
    w.agents
        .iter()
        .chain(w.overworld.away.iter())
        .find(|a| a.id.0 == id && a.species == crate::agents::Species::Person)
}

/// A link to a colonist's page, or nothing if the world no longer holds them.
fn person_link(w: &World, id: crate::ids::AgentId) -> Option<String> {
    colonist(w, id.0).map(|a| link("person", id.0, &a.name))
}

/// How a pairing ended, as a page says it (OST-425).
fn parted_word(how: crate::agents::Parted) -> &'static str {
    use crate::agents::Parted;
    match how {
        Parted::Died => "died",
        Parted::Left => "left the valley",
        Parted::Exiled => "sent away",
        Parted::Separated => "parted",
    }
}

/// OST-145: one colonist's page. Who they were and where they lived, the kin the world still
/// holds as links to their own pages, and their years in chapters (OST-138, the same story the
/// inspector tells), closing "Still living." while no death is recorded.
fn person_page(w: &World, c: &Chronicle, id: u32) -> String {
    let Some(a) = colonist(w, id) else {
        return world_page(w);
    };
    let mut s = format!("[b]{}[/b]\n", a.name);
    match a
        .community
        .and_then(|cid| w.communities.iter().find(|c| c.id == cid))
    {
        Some(home) => {
            let verb = if a.alive { "Lives in" } else { "Lived in" };
            s += &format!("{verb} {}.\n", link("community", home.id.0, &home.name));
        }
        None => {
            s += if a.alive {
                "Belongs to no community.\n"
            } else {
                "Belonged to no community.\n"
            }
        }
    }
    // Those they were paired with before, newest first, each once: the survivor of a death is
    // still tied to the one who died (their pairing ended, the tie did not).
    let mut seen: Vec<crate::ids::AgentId> = Vec::new();
    let mut former: Vec<String> = Vec::new();
    for (p, _, how) in a.former.iter().rev() {
        if Some(*p) == a.partner || seen.contains(p) {
            continue;
        }
        if let Some(l) = person_link(w, *p) {
            seen.push(*p);
            former.push(format!("{l} ({})", parted_word(*how)));
        }
    }
    let kin: Vec<(&str, Vec<String>)> = vec![
        (
            "Mother",
            a.mother
                .and_then(|m| person_link(w, m))
                .into_iter()
                .collect(),
        ),
        (
            "Father",
            a.father
                .and_then(|f| person_link(w, f))
                .into_iter()
                .collect(),
        ),
        (
            "Partner",
            a.partner
                .and_then(|p| person_link(w, p))
                .into_iter()
                .collect(),
        ),
        (
            if former.len() == 1 {
                "Former partner"
            } else {
                "Former partners"
            },
            former,
        ),
        (
            "Children",
            a.children
                .iter()
                .filter_map(|k| person_link(w, *k))
                .collect(),
        ),
    ];
    if kin.iter().any(|(_, v)| !v.is_empty()) {
        s += "\n[b]Kin[/b]\n";
        for (what, links) in kin.iter().filter(|(_, v)| !v.is_empty()) {
            s += &format!("{what}: {}\n", links.join(", "));
        }
    }
    let life = crate::view::biography::life_chapters(w, c, a.id).unwrap_or_default();
    s += "\n[b]Their years[/b]\n";
    if life.is_empty() {
        s += "Nothing is recorded of them yet.\n";
    }
    for ch in &life {
        s += &format!("\n[b]{}[/b]\n", ch.title);
        for l in &ch.lines {
            s += &format!("{}\n", l.line);
        }
        if let Some(closing) = ch.closing {
            s += &format!("{closing}\n");
        }
    }
    s + "\n[url=world:0]The world[/url]"
}

fn world_page(w: &World) -> String {
    let r = &w.realm;
    let alive = r.sites.iter().filter(|s| s.alive()).count();
    let mut s = format!(
        "{}\n\n{}[b]The world[/b]\n{} remembered before the portal. {} peoples, {} \
         ({} still lived in), {} named figures, {} realms.\n\n[b]Peoples[/b]\n",
        link("known", 0, "What the region knows (not the world as it is)"),
        valley_section(w),
        super::narrate::count(r.arrived + 1, "year", "years"),
        r.peoples.len(),
        super::narrate::count(r.sites.len(), "settlement", "settlements"),
        alive,
        r.figures.len(),
        r.polities.len()
    );
    for p in &r.peoples {
        let n = r
            .sites
            .iter()
            .filter(|x| x.people == p.id && x.alive())
            .count();
        s += &format!(
            "{}, {} {}: {}\n",
            people_link(r, p.id),
            species_link(w, p.species),
            p.living.label(),
            super::narrate::count(n, "settlement", "settlements")
        );
    }
    s += "\n[b]Realms[/b]\n";
    for p in &r.polities {
        let state = match &p.ended {
            Some((y, cause)) => format!("ended {} ({cause})", when(r, *y)),
            None => format!("since {}", when(r, p.founded)),
        };
        s += &format!(
            "{} of the {}, seat {}: {state}\n",
            polity_link(r, p.id),
            people_link(r, p.people),
            site_link(r, p.seat)
        );
    }
    if !r.wars.is_empty() {
        s += "\n[b]Wars[/b] (the latest)\n";
        for x in r.wars.iter().rev().take(10) {
            let state = match &x.ended {
                Some((y, cause)) => format!("ended {} ({cause})", when(r, *y)),
                None => "still fought".to_string(),
            };
            s += &format!(
                "{}: {state}\n",
                link(
                    "war",
                    x.id,
                    &format!(
                        "{} against {}",
                        r.polities[x.a as usize].name, r.polities[x.b as usize].name
                    )
                )
            );
        }
    }
    if !r.beasts.is_empty() {
        s += "\n[b]Beasts of the deep[/b]\n";
        for b in &r.beasts {
            s += &format!(
                "{}, woke {}\n",
                link("beast", b.id, &b.name),
                when(r, b.woke)
            );
        }
    }
    if let Some(region) = w.meta.setup.as_ref().and_then(|x| x.region) {
        // The present-tense line names the people who live near, never a ruin's (#1669); with
        // none living in reach it says nothing.
        if let Some(p) = r.nearest_living_people(region) {
            s += &format!("\nThe region lies among the {}.\n", people_link(r, p.id));
        }
    }
    s
}

fn people_page(w: &World, c: &Chronicle, id: u32) -> String {
    let r = &w.realm;
    let Some(p) = r.peoples.get(id as usize) else {
        return world_page(w);
    };
    let _ = c;
    let mine: Vec<_> = r.sites.iter().filter(|s| s.people == id).collect();
    let alive = mine.iter().filter(|s| s.alive()).count();
    let home = match mine.first() {
        // A people of the deep (P10) lives in the caverns under the land.
        Some(first) if p.deep => format!(
            "They live in the caverns under the land. Their first home was {}.",
            site_link(r, first.id)
        ),
        Some(first) => format!("Their first home was {}.", site_link(r, first.id)),
        None => {
            // A rare people (P5) never had a land of its own.
            let among: Vec<String> = r
                .sites
                .iter()
                .filter(|x| x.minority == Some(id))
                .take(4)
                .map(|x| site_link(r, x.id))
                .collect();
            if among.is_empty() {
                "They have no land of their own.".to_string()
            } else {
                format!(
                    "They have no land of their own; households of them live in {}.",
                    among.join(", ")
                )
            }
        }
    };
    let mut s = format!(
        "[b]The {}[/b], {} {}. {home}\n\n[b]What they hold[/b]\n",
        p.name,
        species_link(w, p.species),
        p.living.label(),
    );
    let mut conv = p.convictions.clone();
    conv.sort_by(|a, b| {
        b.1.abs()
            .partial_cmp(&a.1.abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for (t, v) in conv.iter().take(4).filter(|c| c.1.abs() >= 0.2) {
        s += &format!("That {}.\n", crate::setup::held_words(*t, *v));
    }
    // Their cultures (P7): the first, and any grown at far settlements.
    let cultures: Vec<String> = r
        .cultures
        .iter()
        .filter(|c| c.people == id)
        .map(|c| link("culture", c.id, &c.name))
        .collect();
    if !cultures.is_empty() {
        s += &format!("\n[b]Cultures[/b] {}\n", cultures.join(", "));
    }
    s += &format!(
        "\n[b]Settlements[/b] {} founded, {alive} still lived in.{}\n",
        mine.len(),
        if alive == 0 { "" } else { " The largest:" }
    );
    let mut big: Vec<_> = mine.iter().filter(|s| s.alive()).collect();
    big.sort_by(|a, b| {
        b.population
            .partial_cmp(&a.population)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for x in big.iter().take(8) {
        s += &format!(
            "{}, a {} of {:.0}\n",
            site_link(r, x.id),
            x.kind.label(),
            x.population
        );
    }
    let realms: Vec<_> = r.polities.iter().filter(|q| q.people == id).collect();
    if !realms.is_empty() {
        s += "\n[b]Their realms[/b]\n";
        for q in realms {
            s += &format!("{}\n", polity_link(r, q.id));
        }
    }
    s += "\n[b]Remembered among them[/b]\n";
    let mut figs: Vec<_> = r.figures.iter().filter(|f| f.people == id).collect();
    figs.sort_by_key(|f| {
        (
            std::cmp::Reverse(
                f.died
                    .as_ref()
                    .map(|d| d.0 - f.born)
                    .unwrap_or(r.year - f.born),
            ),
            f.id,
        )
    });
    for f in figs.iter().take(8) {
        s += &format!("{}, {}\n", figure_link(r, f.id), f.role.label());
    }
    s += "\n[url=world:0]The world[/url]";
    s
}

fn site_page(w: &World, c: &Chronicle, id: u32) -> String {
    let r = &w.realm;
    let Some(x) = r.sites.get(id as usize) else {
        return world_page(w);
    };
    let mut s = format!(
        "[b]{}[/b], a {} of the {}.\nFounded {}",
        x.name,
        if x.kind == SiteKind::Mine {
            "mine"
        } else if x.alive() {
            x.kind.label()
        } else {
            "ruin"
        },
        people_link(r, x.people),
        when(r, x.founded)
    );
    if let Some(p) = x.parent {
        s += &format!(" by settlers from {}", site_link(r, p));
    }
    s += ".\n";
    match &x.ended {
        Some((y, cause)) => {
            s += &format!(
                "Left empty {}: {cause}. At its height {:.0} lived there.\n",
                when(r, *y),
                x.peak
            )
        }
        None => s += &format!("{:.0} live there (at most {:.0}).\n", x.population, x.peak),
    }
    // What it trades with the valley (C36), if the valley knows it: what it holds and the
    // last exchanges.
    if let Some(site) = w
        .overworld
        .sites
        .iter()
        .find(|o| o.realm_site == Some(id) && !o.known_by.is_empty())
    {
        let held: Vec<String> = site
            .stores
            .iter()
            .filter(|(_, v)| **v >= 1.0)
            .map(|(k, v)| format!("{:.0} {}", v, k.label()))
            .collect();
        if !held.is_empty() {
            s += &format!("They hold for trade: {}.\n", held.join(", "));
        }
        for t in site.trades.iter().rev().take(3) {
            let side = |v: &Vec<(crate::items::ItemKind, u32)>| {
                v.iter()
                    .map(|(k, n)| format!("{n} {}", k.label()))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            s += &format!(
                "A caravan from the region traded {} for {} ({}).\n",
                side(&t.gave),
                if t.got.is_empty() {
                    "nothing".to_string()
                } else {
                    side(&t.got)
                },
                crate::legend::when(w, t.tick)
            );
        }
        // With other settlements beyond the valley (P9).
        for x in site.exchanges.iter().rev().take(3) {
            let with = w
                .overworld
                .sites
                .iter()
                .find(|o| o.id == x.with)
                .map(|o| o.name.clone())
                .unwrap_or_else(|| "a neighbour".into());
            s += &format!(
                "Traded {} {} to {with} for {} {} ({}).\n",
                x.gave.1,
                x.gave.0.label(),
                x.got.1,
                x.got.0.label(),
                crate::legend::when(w, x.tick)
            );
        }
    }
    if let Some(q) = r
        .polities
        .iter()
        .find(|q| q.members.contains(&id) || q.seat == id)
    {
        let role = if q.seat == id {
            "the seat of"
        } else {
            "part of"
        };
        s += &format!("It is {role} the realm of {}.\n", polity_link(r, q.id));
    }
    // What each culture tells of what happened here (P8): the same battle told two ways.
    let here: Vec<_> = r.stories.iter().filter(|x| x.site == Some(id)).collect();
    if !here.is_empty() {
        s += "\n[b]What is told of it[/b]\n";
        // Each with its year, and never the same sentence twice (#222).
        let mut told: Vec<String> = Vec::new();
        for st in here.iter().rev() {
            if told.len() >= 6 {
                break;
            }
            let who = r
                .cultures
                .get(st.culture as usize)
                .map(|c| link("culture", c.id, &c.name))
                .unwrap_or_default();
            let later = if st.version > 0 {
                " (a later telling)"
            } else {
                ""
            };
            let line = format!(
                "{who} say: {}{later}, {}.\n",
                crate::realm::stories::telling(r, st),
                when(r, st.year)
            );
            if !told.contains(&line) {
                told.push(line);
            }
        }
        for line in told {
            s += &line;
        }
    }
    let born: Vec<_> = r.figures.iter().filter(|f| f.born_at == id).collect();
    if !born.is_empty() {
        s += &format!("\n[b]Born here[/b] ({})\n", born.len());
        for f in born.iter().take(10) {
            s += &format!("{}, {}\n", figure_link(r, f.id), f.role.label());
        }
    }
    let lines = record(w, c, "site", id, 40);
    if !lines.is_empty() {
        s += "\n[b]The record[/b]\n";
        s += &lines.join("\n");
        s += "\n";
    }
    s += &format!(
        "\n{}  [url=world:0]The world[/url]",
        people_link(r, x.people)
    );
    s
}

fn figure_page(w: &World, c: &Chronicle, id: u32) -> String {
    let r = &w.realm;
    let Some(f) = r.figures.get(id as usize) else {
        return world_page(w);
    };
    let mut s = format!(
        "[b]{}[/b], {} of the {}.\nBorn {} at {}",
        f.name,
        f.role.label(),
        people_link(r, f.people),
        when(r, f.born),
        site_link(r, f.born_at)
    );
    if let Some(p) = f.parent {
        s += &format!(", child of {}", figure_link(r, p));
    }
    s += ".\n";
    match &f.died {
        Some((y, cause)) => s += &format!("Died {} ({cause}), aged {}.\n", when(r, *y), y - f.born),
        None if r
            .sites
            .get(f.site as usize)
            .is_some_and(|site| !site.alive()) =>
        {
            s += &format!(
                "Last recorded at {}. Present home unknown.\n",
                site_link(r, f.site)
            );
        }
        None => {
            s += &format!(
                "Lives at {}, aged {}.\n",
                site_link(r, f.site),
                r.year - f.born
            )
        }
    }
    let children: Vec<_> = r.figures.iter().filter(|k| k.parent == Some(id)).collect();
    if !children.is_empty() {
        s += "\n[b]Children[/b]\n";
        for k in children.iter().take(10) {
            s += &format!("{}\n", figure_link(r, k.id));
        }
    }
    let lines = record(w, c, "figure", id, 40);
    if !lines.is_empty() {
        s += "\n[b]The record[/b]\n";
        s += &lines.join("\n");
        s += "\n";
    }
    s += &format!(
        "\n{}  [url=world:0]The world[/url]",
        people_link(r, f.people)
    );
    s
}

fn polity_page(w: &World, c: &Chronicle, id: u32) -> String {
    let r = &w.realm;
    let Some(q) = r.polities.get(id as usize) else {
        return world_page(w);
    };
    let mut s = format!(
        "[b]The realm of {}[/b], of the {}.\nIts seat is {}, since {}.\n",
        q.name,
        people_link(r, q.people),
        site_link(r, q.seat),
        when(r, q.founded)
    );
    match (&q.ended, q.ruler) {
        (Some((y, cause)), _) => s += &format!("It came to an end {}: {cause}.\n", when(r, *y)),
        (None, Some(f)) => s += &format!("Ruled now by {}.\n", figure_link(r, f)),
        (None, None) => s += "Nobody rules it now.\n",
    }
    s += &format!(
        "{} to it.\n",
        super::narrate::count(q.members.len(), "settlement belongs", "settlements belong")
    );
    // P9: common cause made with other realms.
    for x in r.alliances.iter().filter(|x| x.a == id || x.b == id) {
        let other = if x.a == id { x.b } else { x.a };
        let ended = match &x.ended {
            Some((y, why)) => format!(", until {} ({why})", when(r, *y)),
            None => String::new(),
        };
        s += &format!(
            "Allied with {} against {}, {}{ended}.\n",
            polity_link(r, other),
            polity_link(r, x.against),
            when(r, x.since)
        );
    }
    let lines = record(w, c, "polity", id, 60);
    if !lines.is_empty() {
        s += "\n[b]The record[/b]\n";
        s += &lines.join("\n");
        s += "\n";
    }
    s += &format!(
        "\n{}  [url=world:0]The world[/url]",
        people_link(r, q.people)
    );
    s
}

/// The world map as RGB bytes (size x size x 3): country by biome, rivers, and the settlements
/// living in `year` coloured by their people (ruins of that year dark); the valley in white.
pub fn map_rgb(w: &World, m: &RealmMap, year: i64) -> Vec<u8> {
    let mut out = crate::realm::map::rgb(m);
    map_marks(w, m.size, year, |region, colour| {
        out[region * 3..region * 3 + 3].copy_from_slice(&colour);
    });
    out
}

/// Markers only, in atlas coordinates. Keep the history reel and the interactive
/// atlas on the same rules even when a marker matches the colour of the terrain.
pub fn map_overlay(w: &World, n: usize, year: i64) -> Vec<u8> {
    let mut out = vec![0; n * n * 4];
    map_marks(w, n, year, |region, [r, g, b]| {
        out[region * 4..region * 4 + 4].copy_from_slice(&[r, g, b, 255]);
    });
    out
}

/// Paint only settlement markers. The opening progress view supplies the actual
/// realm at the end of a year, before any later change of ownership or status.
pub fn settlement_marks(r: &Realm, year: i64, mut paint: impl FnMut(usize, [u8; 3])) {
    // The deep's settlements (P10) first, darker, so a settlement on the land above wins.
    for x in r
        .sites
        .iter()
        .filter(|x| x.deep)
        .chain(r.sites.iter().filter(|x| !x.deep))
    {
        if x.founded > year {
            continue;
        }
        let gone = x.ended.as_ref().is_some_and(|(y, _)| *y <= year);
        let col = if gone {
            [20, 18, 24]
        } else {
            let c = r
                .peoples
                .get(x.people as usize)
                .map(|p| p.colour)
                .unwrap_or([255, 255, 255]);
            if x.deep {
                [c[0] / 2, c[1] / 2, c[2] / 2]
            } else {
                c
            }
        };
        paint(x.region, col);
    }
}

fn map_marks(w: &World, n: usize, year: i64, mut paint: impl FnMut(usize, [u8; 3])) {
    let r = &w.realm;
    settlement_marks(r, year, &mut paint);
    if let Some(region) = w.meta.setup.as_ref().and_then(|s| s.region) {
        if region < n * n {
            // Trade routes (C36): a line from the valley to every settlement its caravans
            // have traded with, in pale gold, drawn under the valley's mark. Only on the map
            // of the present: every trade is after the portal.
            for site in w
                .overworld
                .sites
                .iter()
                .filter(|s| !s.trades.is_empty() && year >= r.year)
            {
                let Some(to) = site
                    .realm_site
                    .and_then(|rs| r.sites.get(rs as usize))
                    .map(|x| x.region)
                else {
                    continue;
                };
                let (x0, y0) = ((region % n) as i32, (region / n) as i32);
                let (x1, y1) = ((to % n) as i32, (to / n) as i32);
                let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
                for t in 1..steps {
                    let x = x0 + (x1 - x0) * t / steps;
                    let y = y0 + (y1 - y0) * t / steps;
                    paint(y as usize * n + x as usize, [232, 196, 120]);
                }
            }
            paint(region, [255, 255, 255]);
        }
    }
}

fn war_page(w: &World, c: &Chronicle, id: u32) -> String {
    let r = &w.realm;
    let Some(x) = r.wars.get(id as usize) else {
        return world_page(w);
    };
    let mut s = format!(
        "[b]The war between {} and {}[/b]\nBegun {}: {}.\n",
        polity_link(r, x.a),
        polity_link(r, x.b),
        when(r, x.began),
        x.cause
    );
    match &x.ended {
        Some((y, cause)) => {
            s += &format!(
                "Ended {}: {cause}. {} battles were fought.\n",
                when(r, *y),
                x.battles
            )
        }
        None => s += &format!("Still fought; {} battles so far.\n", x.battles),
    }
    let lines = record(w, c, "war", id, 60);
    if !lines.is_empty() {
        s += "\n[b]The record[/b]\n";
        s += &lines.join("\n");
        s += "\n";
    }
    s += "\n[url=world:0]The world[/url]";
    s
}
