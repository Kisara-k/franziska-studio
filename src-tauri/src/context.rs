//! Selected context added to the agent's instructions. Kept small and relevant: what the
//! character remembers that bears on the latest message, and the ongoing topics.

use crate::core::Core;
use rusqlite::OptionalExtension;

fn latest_user_text(core: &Core, thread_id: &str) -> String {
    core.db()
        .query_row(
            "SELECT content FROM messages WHERE thread_id = ?1 AND role = 'user' ORDER BY seq DESC LIMIT 1",
            [thread_id],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .ok()
        .flatten()
        .unwrap_or_default()
}

pub fn for_prompt(core: &Core, thread_id: &str) -> String {
    let text = latest_user_text(core, thread_id);
    let mut sections = Vec::new();
    // With the Memory module off the character neither saves nor recalls.
    if crate::capability::module_enabled(core, "memory") {
        sections.push(crate::memory::for_prompt(core, &text));
    }
    sections.extend(crate::extensions::context(core));
    sections.retain(|s| !s.trim().is_empty());
    sections.join("\n")
}
