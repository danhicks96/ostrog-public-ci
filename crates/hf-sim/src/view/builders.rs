//! Who decided that a thing got built (OST-103). A project (project.rs) is one person's
//! proposal; the planner's own posts have none. This reads the world and answers, for a
//! finished piece, which proposal (if any) it came from. Reads only.

use crate::ids::{AgentId, TilePos};
use crate::world_state::World;

/// How far, in tiles, a piece may stand from a home project's site and still be part of it.
pub const SITE_REACH: i32 = 8;

/// A place a proposal's work is or will be: where the planner posted its designation, or the
/// site it chose.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    pub project: u32,
    pub by: AgentId,
    pub at: TilePos,
    /// True for a site (a piece may stand within `SITE_REACH` of it), false for a posted
    /// designation (a piece must stand on it).
    pub site: bool,
}

/// The marks of every project now. A designation is gone once its work is done, so a census
/// that wants to know who proposed a piece must take these before the step that builds it.
pub fn marks(w: &World) -> Vec<Mark> {
    let mut out = Vec::new();
    for p in &w.projects {
        if let Some(d) = p.work {
            if let Some(d) = w.designations.iter().find(|x| x.id == d) {
                out.push(Mark {
                    project: p.id,
                    by: p.by,
                    at: d.pos,
                    site: false,
                });
            }
        }
        if let Some(s) = p.site {
            out.push(Mark {
                project: p.id,
                by: p.by,
                at: s,
                site: true,
            });
        }
    }
    out
}

/// The mark a piece finished at `at` belongs to, if any: a designation on that tile, else a
/// site within reach on the same level. `None` is a piece the planner decided by itself.
pub fn decided_by<'a>(marks: &'a [Mark], at: TilePos) -> Option<&'a Mark> {
    marks.iter().find(|m| !m.site && m.at == at).or_else(|| {
        marks.iter().find(|m| {
            m.site
                && m.at.z == at.z
                && (m.at.x - at.x).abs() <= SITE_REACH
                && (m.at.y - at.y).abs() <= SITE_REACH
        })
    })
}
