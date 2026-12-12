//! Optional contact history for the map. No persistence, score changes,
//! random draws, or knowledge writes. The origin is where sensing happened.
use crate::ids::{AgentId, TilePos};
use std::collections::BTreeMap;

#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Sight,
    Smell,
    Hearing,
    Touch,
    Wildlife,
    Recall,
    Route,
    Taste,
}

#[derive(Clone, Copy, Debug)]
pub struct Ray {
    pub from: TilePos,
    pub to: TilePos,
    pub channel: Channel,
    pub label: &'static str,
    pub tick: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Contacts(pub Vec<Ray>);
impl Contacts {
    /// Keep the nearest contact in each direction per sense. A single
    /// stockpile must not obscure everything behind the viewer.
    pub fn note(
        &mut self,
        from: TilePos,
        to: TilePos,
        channel: Channel,
        label: &'static str,
        tick: u64,
    ) {
        let sector = |p: TilePos| ((p.x - from.x).signum(), (p.y - from.y).signum());
        let ray = Ray {
            from,
            to,
            channel,
            label,
            tick,
        };
        if let Some(old) = self
            .0
            .iter_mut()
            .find(|r| r.channel == channel && sector(r.to) == sector(to))
        {
            if to.dist(from) < old.to.dist(from) {
                *old = ray;
            }
        } else if self.0.len() < 36 {
            self.0.push(ray);
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Trace {
    pub looks: BTreeMap<AgentId, Contacts>,
    pub sounds: BTreeMap<AgentId, Vec<Ray>>,
}
impl Trace {
    pub fn transient(
        &mut self,
        id: AgentId,
        from: TilePos,
        to: TilePos,
        label: &'static str,
        tick: u64,
        channel: Channel,
    ) {
        let list = self.sounds.entry(id).or_default();
        list.retain(|r| r.to != to || r.label != label);
        if list.len() >= 6 {
            list.remove(0);
        }
        list.push(Ray {
            from,
            to,
            channel,
            label,
            tick,
        });
    }
    pub fn rays(&self, id: AgentId, now: u64) -> impl Iterator<Item = &Ray> {
        self.looks
            .get(&id)
            .into_iter()
            .flat_map(|c| &c.0)
            .filter(move |r| now.saturating_sub(r.tick) <= 40)
            .chain(
                self.sounds.get(&id).into_iter().flatten().filter(move |r| {
                    now.saturating_sub(r.tick) <= 5 * crate::time::TICKS_PER_MINUTE
                }),
            )
    }
}
