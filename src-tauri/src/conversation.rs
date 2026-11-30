//! Conversation threads and their items. The stored thread is the conversation; the agent
//! reads it and appends to it, and views re-read it on `conversation.changed`.

use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{OpDef, Risk};
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

fn message_row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    let meta: Option<String> = r.get(5)?;
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "thread_id": r.get::<_, String>(1)?,
        "role": r.get::<_, String>(2)?,
        "content": r.get::<_, String>(3)?,
        "status": r.get::<_, String>(4)?,
        "meta": meta.and_then(|m| serde_json::from_str::<Value>(&m).ok()),
        "created_at": r.get::<_, String>(6)?,
    }))
}

const MESSAGE_COLUMNS: &str = "id, thread_id, role, content, status, meta, created_at";

pub fn messages(conn: &Connection, thread_id: &str) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {MESSAGE_COLUMNS} FROM messages WHERE thread_id = ?1 ORDER BY seq"
    ))?;
    let rows = stmt.query_map([thread_id], message_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn next_seq(conn: &Connection, thread_id: &str) -> rusqlite::Result<i64> {
    conn.query_row(
        "SELECT coalesce(max(seq), 0) + 1 FROM messages WHERE thread_id = ?1",
        [thread_id],
        |r| r.get(0),
    )
}

pub fn insert_message(
    conn: &Connection,
    thread_id: &str,
    role: &str,
    content: &str,
    status: &str,
    meta: Option<&Value>,
) -> Result<String, OpError> {
    let id = new_id();
    let seq = next_seq(conn, thread_id)?;
    // Background learning may read a message only if its chat updates memory at the
    // moment it is sent. The sender narrows this further (`set_ineligible`).
    conn.execute(
        "INSERT INTO messages(id, thread_id, role, content, status, meta, created_at, seq, memory_eligible)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                 coalesce((SELECT mode = 'normal' AND memory_writes FROM threads WHERE id = ?2), 0))",
        (
            &id,
            thread_id,
            role,
            content,
            status,
            meta.map(|m| m.to_string()),
            now(),
            seq,
        ),
    )?;
    conn.execute(
        "UPDATE threads SET updated_at = ?2 WHERE id = ?1",
        (thread_id, now()),
    )?;
    if status == "complete" {
        index_message(conn, &id)?;
    }
    Ok(id)
}

/// Marks a message as closed to background learning, whatever its chat allows.
pub fn set_ineligible(conn: &Connection, message_id: &str) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE messages SET memory_eligible = 0 WHERE id = ?1",
        [message_id],
    )
}

/// Adds what was said to the keyword index that other chats search. A private chat is
/// never indexed, so nothing outside it can find it.
fn index_message(conn: &Connection, message_id: &str) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM message_fts WHERE message_id = ?1",
        [message_id],
    )?;
    conn.execute(
        "INSERT INTO message_fts(content, message_id, thread_id)
         SELECT m.content, m.id, m.thread_id FROM messages m JOIN threads t ON t.id = m.thread_id
         WHERE m.id = ?1 AND t.mode = 'normal' AND m.role IN ('user', 'assistant')
           AND m.status = 'complete' AND m.content != ''",
        [message_id],
    )?;
    Ok(())
}

/// How a chat relates to memory.
#[derive(Clone, Debug, PartialEq)]
pub struct Flags {
    pub private: bool,
    /// Normal chats: whether the chat updates long-term memory.
    pub memory_writes: bool,
    /// Private chats: whether the chat may read memory and other chats.
    pub use_memory: bool,
}

impl Flags {
    /// Whether the chat may add to long-term memory, by either path.
    pub fn may_write(&self) -> bool {
        !self.private && self.memory_writes
    }
    /// Whether the chat may read long-term memory and other chats.
    pub fn may_read(&self) -> bool {
        !self.private || self.use_memory
    }
}

pub fn flags(conn: &Connection, thread_id: &str) -> Result<Flags, OpError> {
    conn.query_row(
        "SELECT mode, memory_writes, use_memory FROM threads WHERE id = ?1",
        [thread_id],
        |r| {
            Ok(Flags {
                private: r.get::<_, String>(0)? == "private",
                memory_writes: r.get(1)?,
                use_memory: r.get(2)?,
            })
        },
    )
    .optional()?
    .ok_or_else(|| OpError::not_found("The conversation"))
}

/// Deletes a chat with everything search holds about it.
pub fn delete_thread(conn: &Connection, thread_id: &str) -> rusqlite::Result<usize> {
    conn.execute(
        "DELETE FROM embeddings WHERE owner_kind = 'message'
           AND owner_id IN (SELECT id FROM messages WHERE thread_id = ?1)",
        [thread_id],
    )?;
    conn.execute("DELETE FROM message_fts WHERE thread_id = ?1", [thread_id])?;
    conn.execute("DELETE FROM threads WHERE id = ?1", [thread_id])
}

/// The chat a reply nobody typed for should go to: the latest one that is not private.
pub fn latest_normal_thread(conn: &Connection) -> Option<String> {
    conn.query_row(
        "SELECT id FROM threads WHERE mode = 'normal' ORDER BY updated_at DESC LIMIT 1",
        [],
        |r| r.get(0),
    )
    .optional()
    .ok()
    .flatten()
}

/// Writes the final content of a response and moves it after any tool items it produced.
pub fn finish_message(
    conn: &Connection,
    thread_id: &str,
    message_id: &str,
    content: &str,
    status: &str,
    meta: Option<&Value>,
) -> Result<(), OpError> {
    let seq = next_seq(conn, thread_id)?;
    conn.execute(
        "UPDATE messages SET content = ?2, status = ?3, meta = ?4, seq = ?5 WHERE id = ?1",
        (
            message_id,
            content,
            status,
            meta.map(|m| m.to_string()),
            seq,
        ),
    )?;
    if status == "complete" {
        index_message(conn, message_id)?;
    }
    Ok(())
}

/// A response that was still streaming when the process stopped can never finish.
pub fn reconcile_interrupted(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE messages SET status = 'cancelled',
           meta = '{\"error\":{\"code\":\"interrupted\",\"message\":\"The application stopped before this reply finished.\"}}'
         WHERE status IN ('streaming', 'pending')",
        [],
    )
}

fn title_from(text: &str) -> String {
    let line = text.lines().next().unwrap_or("").trim();
    let mut title: String = line.chars().take(48).collect();
    if line.chars().count() > 48 {
        title.push_str("...");
    }
    if title.is_empty() {
        "New conversation".into()
    } else {
        title
    }
}

/// A normal chat that updates memory.
pub fn create_thread(conn: &Connection, title: &str) -> Result<String, OpError> {
    create_thread_with(conn, title, false, true)
}

pub fn create_thread_with(
    conn: &Connection,
    title: &str,
    private: bool,
    memory_writes: bool,
) -> Result<String, OpError> {
    let id = new_id();
    conn.execute(
        "INSERT INTO threads(id, title, created_at, updated_at, mode, memory_writes) VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
        (
            &id,
            title,
            now(),
            if private { "private" } else { "normal" },
            memory_writes && !private,
        ),
    )?;
    Ok(id)
}

const THREAD_COLUMNS: &str =
    "t.id, t.title, t.created_at, t.updated_at, t.mode, t.memory_writes, t.use_memory";

fn thread_row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "title": r.get::<_, String>(1)?,
        "created_at": r.get::<_, String>(2)?,
        "updated_at": r.get::<_, String>(3)?,
        "mode": r.get::<_, String>(4)?,
        "memory_writes": r.get::<_, bool>(5)?,
        "use_memory": r.get::<_, bool>(6)?,
    }))
}

fn thread_json(conn: &Connection, id: &str) -> Result<Value, OpError> {
    conn.query_row(
        &format!("SELECT {THREAD_COLUMNS} FROM threads t WHERE t.id = ?1"),
        [id],
        thread_row,
    )
    .optional()?
    .ok_or_else(|| OpError::not_found("The conversation"))
}

/// Whether a chat started now updates memory, from the user's default.
fn new_chats_update_memory(core: &Core) -> bool {
    crate::settings::get(core, "memory")
        .map(|m| m["new_chats_update"].as_bool().unwrap_or(true))
        .unwrap_or(true)
}

/// Whether background learning is allowed at all right now.
pub fn background_learning_on(core: &Core) -> bool {
    crate::capability::module_enabled(core, "memory")
        && crate::settings::get(core, "memory")
            .map(|m| m["background_learning"].as_bool().unwrap_or(true))
            .unwrap_or(true)
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

#[derive(Deserialize)]
struct RenameInput {
    id: String,
    title: String,
}

#[derive(Deserialize)]
struct SendInput {
    thread_id: Option<String>,
    text: String,
    /// "text" or "voice": how the user said it. Recorded with the item.
    #[serde(default)]
    modality: Option<String>,
}

#[derive(Deserialize)]
struct ThreadInput {
    thread_id: String,
}

fn op_thread_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let conn = core.db();
    let mut stmt = conn.prepare(&format!(
        "SELECT {THREAD_COLUMNS},
                (SELECT content FROM messages m WHERE m.thread_id = t.id AND m.role != 'tool' AND m.content != ''
                 ORDER BY seq DESC LIMIT 1)
         FROM threads t ORDER BY t.updated_at DESC"
    ))?;
    let rows = stmt.query_map([], |r| {
        let last: Option<String> = r.get(7)?;
        let mut thread = thread_row(r)?;
        thread["preview"] = json!(last.map(|t| t.chars().take(90).collect::<String>()));
        Ok(thread)
    })?;
    Ok(Value::Array(rows.collect::<Result<Vec<_>, _>>()?))
}

#[derive(Deserialize, Default)]
struct CreateInput {
    /// "normal" (the default) or "private".
    mode: Option<String>,
}

#[derive(Deserialize)]
struct SetMemoryInput {
    id: String,
    on: bool,
}

/// The one memory switch of a chat. In a normal chat it decides whether the chat updates
/// long-term memory; in a private chat, whether the chat may read memory and other chats.
/// It never changes what other chats can find.
fn op_thread_set_memory(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SetMemoryInput = parse(input)?;
    {
        let conn = core.db();
        let column = if flags(&conn, &input.id)?.private {
            "use_memory"
        } else {
            "memory_writes"
        };
        conn.execute(
            &format!("UPDATE threads SET {column} = ?2 WHERE id = ?1"),
            (&input.id, input.on),
        )?;
    }
    core.emit("conversation.changed", json!({ "thread_id": input.id }));
    thread_json(&core.db(), &input.id)
}

fn op_thread_get(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    let conn = core.db();
    let mut thread = thread_json(&conn, &input.id)?;
    thread["messages"] = Value::Array(messages(&conn, &input.id)?);
    Ok(thread)
}

fn op_thread_create(core: &Arc<Core>, input: Value) -> OpResult {
    let input: CreateInput = if input.is_null() {
        CreateInput::default()
    } else {
        parse(input)?
    };
    let private = match input.mode.as_deref() {
        None | Some("normal") => false,
        Some("private") => true,
        Some(other) => return Err(OpError::invalid(format!("unknown chat mode {other}"))),
    };
    let writes = new_chats_update_memory(core);
    let title = if private {
        "Private chat"
    } else {
        "New conversation"
    };
    let id = create_thread_with(&core.db(), title, private, writes)?;
    core.emit("conversation.changed", json!({ "thread_id": id }));
    thread_json(&core.db(), &id)
}

fn op_thread_rename(core: &Arc<Core>, input: Value) -> OpResult {
    let input: RenameInput = parse(input)?;
    let title = input.title.trim();
    if title.is_empty() {
        return Err(OpError::invalid("A conversation needs a title"));
    }
    let changed = core.db().execute(
        "UPDATE threads SET title = ?2 WHERE id = ?1",
        (&input.id, title),
    )?;
    if changed == 0 {
        return Err(OpError::not_found("The conversation"));
    }
    core.emit("conversation.changed", json!({ "thread_id": input.id }));
    thread_json(&core.db(), &input.id)
}

fn op_thread_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    if core.turns.lock().unwrap().contains_key(&input.id) {
        return Err(OpError::conflict(
            "A reply is in progress in this conversation. Stop it first.",
        ));
    }
    let changed = delete_thread(&core.db(), &input.id)?;
    if changed == 0 {
        return Err(OpError::not_found("The conversation"));
    }
    core.emit(
        "conversation.changed",
        json!({ "thread_id": input.id, "deleted": true }),
    );
    Ok(json!({ "deleted": true }))
}

fn op_send(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SendInput = parse(input)?;
    let text = input.text.trim();
    if text.is_empty() {
        return Err(OpError::invalid("There is nothing to send"));
    }
    crate::voice::on_user_message(core, input.modality.as_deref());
    // Read before the database is taken: settings use the same connection.
    let (writes, learning) = (new_chats_update_memory(core), background_learning_on(core));
    let (thread_id, user_id, assistant_id) = {
        let conn = core.db();
        let thread_id = match input.thread_id {
            Some(id) => {
                thread_json(&conn, &id)?;
                id
            }
            None => create_thread_with(&conn, &title_from(text), false, writes)?,
        };
        if core.turns.lock().unwrap().contains_key(&thread_id) {
            return Err(OpError::conflict(
                "A reply is still in progress in this conversation.",
            ));
        }
        // The first message names a conversation that was created empty.
        let count: i64 = conn.query_row(
            "SELECT count(*) FROM messages WHERE thread_id = ?1",
            [&thread_id],
            |r| r.get(0),
        )?;
        if count == 0 {
            conn.execute(
                "UPDATE threads SET title = ?2 WHERE id = ?1 AND title IN ('New conversation', 'Private chat')",
                (&thread_id, title_from(text)),
            )?;
        }
        let meta = input.modality.map(|m| json!({ "modality": m }));
        let user_id = insert_message(&conn, &thread_id, "user", text, "complete", meta.as_ref())?;
        // Said while background learning was off: it is never learned from later.
        if !learning {
            set_ineligible(&conn, &user_id)?;
        }
        let assistant_id = insert_message(&conn, &thread_id, "assistant", "", "streaming", None)?;
        (thread_id, user_id, assistant_id)
    };
    core.emit("conversation.changed", json!({ "thread_id": thread_id }));
    crate::agent::start_turn(core, &thread_id, &assistant_id);
    Ok(json!({
        "thread_id": thread_id,
        "user_message_id": user_id,
        "assistant_message_id": assistant_id,
    }))
}

fn op_cancel(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ThreadInput = parse(input)?;
    let turn = core.turns.lock().unwrap().get(&input.thread_id).cloned();
    match turn {
        Some(turn) => {
            turn.cancel.cancel();
            Ok(json!({ "cancelled": true }))
        }
        None => Ok(json!({ "cancelled": false })),
    }
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "thread.list",
            "List conversations",
            Risk::Read,
            op_thread_list,
        ),
        OpDef::new(
            "thread.get",
            "Read one conversation with its items",
            Risk::Read,
            op_thread_get,
        ),
        OpDef::new(
            "thread.create",
            "Start an empty conversation",
            Risk::Write,
            op_thread_create,
        ),
        OpDef::new(
            "thread.set_memory",
            "Switch a chat's memory: updating memory in a normal chat, using memory in a private one",
            Risk::Write,
            op_thread_set_memory,
        ),
        OpDef::new(
            "thread.rename",
            "Rename a conversation",
            Risk::Write,
            op_thread_rename,
        ),
        OpDef::new(
            "thread.delete",
            "Delete a conversation and its items",
            Risk::Confirm,
            op_thread_delete,
        ),
        OpDef::new(
            "conversation.send",
            "Say something to the character",
            Risk::Write,
            op_send,
        ),
        OpDef::new(
            "conversation.cancel",
            "Stop the reply in progress",
            Risk::Write,
            op_cancel,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    #[test]
    fn interrupted_replies_are_closed_at_start() {
        let (core, _, _dir) = core();
        let conn = core.db();
        let t = create_thread(&conn, "t").unwrap();
        insert_message(&conn, &t, "assistant", "half", "streaming", None).unwrap();
        assert_eq!(reconcile_interrupted(&conn).unwrap(), 1);
        let items = messages(&conn, &t).unwrap();
        assert_eq!(items[0]["status"], "cancelled");
        assert_eq!(items[0]["meta"]["error"]["code"], "interrupted");
    }

    #[test]
    fn thread_operations() {
        let (core, _, _dir) = core();
        let t = execute(&core, "thread.create", Value::Null).unwrap();
        let id = t["id"].as_str().unwrap();
        execute(
            &core,
            "thread.rename",
            json!({ "id": id, "title": " Plans " }),
        )
        .unwrap();
        let list = execute(&core, "thread.list", Value::Null).unwrap();
        assert_eq!(list[0]["title"], "Plans");
        assert!(execute(&core, "thread.rename", json!({ "id": id, "title": " " })).is_err());
        execute(&core, "thread.delete", json!({ "id": id })).unwrap();
        assert_eq!(
            execute(&core, "thread.get", json!({ "id": id }))
                .unwrap_err()
                .code,
            "not_found"
        );
    }

    #[test]
    fn empty_message_is_rejected() {
        let (core, _, _dir) = core();
        assert!(execute(&core, "conversation.send", json!({ "text": "  " })).is_err());
    }
}
