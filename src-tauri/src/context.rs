//! Selected context added to the agent's instructions. Kept small and relevant: what the
//! character remembers that bears on the latest message, what earlier chats said about it,
//! the ongoing topics, and the state of the application.

use crate::conversation::Flags;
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

/// How this chat relates to memory. A chat that cannot be read is treated as a normal one.
pub fn flags(core: &Core, thread_id: &str) -> Flags {
    crate::conversation::flags(&core.db(), thread_id).unwrap_or(Flags {
        private: false,
        memory_writes: true,
        use_memory: true,
    })
}

/// What the character is told about the chat's own memory mode, so that it does not
/// promise to remember what it cannot save.
fn mode_note(flags: &Flags, memory_on: bool) -> Option<&'static str> {
    if flags.private && flags.use_memory {
        Some(
            "This is a private chat. Nothing said here is saved to your memory and no other chat can find it. Do not promise to remember it. You can still use what you already remember.",
        )
    } else if flags.private {
        Some(
            "This is a private chat that does not use memory. Nothing said here is saved, no other chat can find it, and you have no access here to what you remember about the user or to other chats. Do not promise to remember anything.",
        )
    } else if memory_on && !flags.memory_writes {
        Some(
            "Memory is switched off for this chat: you cannot save anything from it to your memory. Do not promise to remember it. What you already remember is available.",
        )
    } else {
        None
    }
}

pub fn for_prompt(core: &Core, thread_id: &str) -> String {
    let text = latest_user_text(core, thread_id);
    let flags = flags(core, thread_id);
    let memory_on = crate::capability::module_enabled(core, "memory");
    let mut sections = Vec::new();
    // With the Memory module off, or in a private chat that does not use memory, the
    // character neither recalls what it remembers nor sees other chats.
    if memory_on && flags.may_read() {
        sections.push(crate::memory::for_prompt(core, &text));
        sections.push(crate::recall::snippets_for_prompt(core, &text, thread_id));
    }
    if let Some(note) = mode_note(&flags, memory_on) {
        sections.push(note.to_string());
    }
    sections.extend(crate::extensions::context(core));
    sections.retain(|s| !s.trim().is_empty());
    sections.join("\n")
}
