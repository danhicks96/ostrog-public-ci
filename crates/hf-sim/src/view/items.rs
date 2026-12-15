//! Item history and custody for the person inspection panel.

use crate::ids::AgentId;
use crate::items::{stack_name, Item, ItemKind};
use crate::{legend, World};

/// Held and carried items share the same account of who valued them.
/// Custody alone says nothing about whether a transfer was a gift.
pub fn inspect_item_line(w: &World, it: &Item, owner: AgentId) -> String {
    let mut line = if let Some(story) = legend::describe_item(w, it, "treasured") {
        story
    } else {
        let name = stack_name(&w.grid.materials, it.kind, it.material);
        if it.count == 1 {
            name
        } else {
            format!("{} {}", it.count, name)
        }
    };
    if let Some(story) = it.story.as_ref() {
        let custody: Vec<String> = story
            .owners
            .iter()
            .map(|(_, name, since)| format!("{} ({})", name, legend::when(w, *since)))
            .collect();
        if !custody.is_empty() {
            line.push_str(&format!(" | custody: {}", custody.join(" -> ")));
        }
        if story.owners.last().is_some_and(|(id, _, _)| *id == owner) {
            line.push_str(" | with them now");
        }
        if story.fights > 0 || story.hunts > 0 {
            line.push_str(&format!(
                " | fights: {}, hunts: {}",
                story.fights, story.hunts
            ));
        }
    } else if it.quality > 0.0 {
        line.push_str(&format!(
            " | {}",
            ItemKind::tier_name(ItemKind::tier(it.quality))
        ));
    }
    line
}
