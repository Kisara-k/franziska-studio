//! Personal memory and ongoing topics. Memory is what the character understands about the
//! user; it is distinct from conversation history and from authoritative application
//! state. Every item keeps its source and date, an inference stays marked tentative until
//! the user confirms it, and what the user removed or excluded never comes back.

use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{self, OpDef, Risk};
use chrono::NaiveDate;
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;

/// How many remembered items accompany one message.
pub const PROMPT_ITEMS: usize = 8;

pub const KINDS: &[&str] = &[
    "fact",
    "preference",
    "aspiration",
    "experience",
    "circumstance",
    "interpretation",
];

const STOPWORDS: &[&str] = &[
    "the", "a", "an", "and", "or", "of", "to", "in", "on", "at", "is", "are", "was", "were", "be",
    "user", "users", "their", "they", "them", "has", "have", "had", "that", "this", "with", "for",
    "my", "i", "me", "it", "its", "as", "by", "from", "about", "very", "really", "s",
];

fn tokens(text: &str) -> HashSet<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !STOPWORDS.contains(w))
        .map(|w| w.trim_end_matches('s').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}

/// Overlap of meaningful words, 0 to 1, measured against the smaller text so that a short
/// exclusion ("my salary") catches a longer sentence that contains it.
pub fn similarity(a: &str, b: &str) -> f64 {
    let (ta, tb) = (tokens(a), tokens(b));
    if ta.is_empty() || tb.is_empty() {
        return 0.0;
    }
    let shared = ta.intersection(&tb).count() as f64;
    shared / ta.len().min(tb.len()) as f64
}

fn row_json(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?,
        "kind": r.get::<_, String>(1)?,
        "content": r.get::<_, String>(2)?,
        "certainty": r.get::<_, String>(3)?,
        "status": r.get::<_, String>(4)?,
        "origin": r.get::<_, String>(5)?,
        "source_thread": r.get::<_, Option<String>>(6)?,
        "source_excerpt": r.get::<_, Option<String>>(7)?,
        "created_at": r.get::<_, String>(8)?,
        "updated_at": r.get::<_, String>(9)?,
        "source_journal": r.get::<_, Option<String>>(10)?,
        "concerns_on": r.get::<_, Option<String>>(11)?,
    }))
}

const COLUMNS: &str = "id, kind, content, certainty, status, origin, source_thread, source_excerpt, created_at, updated_at, source_journal, concerns_on";

/// How many days before and after its day a dated memory counts as near.
pub const NEAR_DAYS: i64 = 2;
/// How many near-day memories accompany one message.
const NEAR_ITEMS: usize = 5;

fn list(conn: &Connection, status: &str) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM memories WHERE status = ?1 ORDER BY updated_at DESC"
    ))?;
    let rows = stmt.query_map([status], row_json)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn get(conn: &Connection, id: &str) -> Result<Value, OpError> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM memories WHERE id = ?1"),
        [id],
        row_json,
    )
    .optional()?
    .ok_or_else(|| OpError::not_found("The memory"))
}

fn exclusions(conn: &Connection) -> Result<Vec<Value>, OpError> {
    let mut stmt =
        conn.prepare("SELECT id, content, created_at FROM exclusions ORDER BY created_at DESC")?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({ "id": r.get::<_, String>(0)?, "content": r.get::<_, String>(1)?, "created_at": r.get::<_, String>(2)? }))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Keeps the keyword index in step with one item: only an active item can be found.
fn reindex(conn: &Connection, id: &str) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM memory_fts WHERE memory_id = ?1", [id])?;
    conn.execute(
        "INSERT INTO memory_fts(content, memory_id) SELECT content, id FROM memories WHERE id = ?1 AND status = 'active'",
        [id],
    )?;
    // The vector belongs to the old wording, or to an item that is gone.
    conn.execute(
        "DELETE FROM embeddings WHERE owner_kind = 'memory' AND owner_id = ?1",
        [id],
    )?;
    Ok(())
}

/// Path 1, saving during a chat: refuses when the chat the character is in may not update
/// memory. Enforced here, in the core, so that it holds whatever the model tries. A call
/// that comes from no chat (the user's own entry) passes.
pub fn guard(conn: &Connection, thread: Option<&str>) -> Result<(), OpError> {
    let Some(thread) = thread else {
        return Ok(());
    };
    let flags = crate::conversation::flags(conn, thread)?;
    if flags.private {
        return Err(OpError::new(
            "private_chat",
            "This is a private chat: nothing from it is remembered.",
        ));
    }
    if !flags.memory_writes {
        return Err(OpError::new(
            "memory_off",
            "Memory is off for this chat: nothing from it is remembered.",
        ));
    }
    Ok(())
}

/// Why a proposed memory may not be stored, if it may not.
fn blocked(conn: &Connection, content: &str) -> Result<Option<&'static str>, OpError> {
    for exclusion in exclusions(conn)? {
        if similarity(content, exclusion["content"].as_str().unwrap_or("")) >= 0.6 {
            return Ok(Some(
                "The user excluded this from personalization. It was not saved.",
            ));
        }
    }
    for removed in list(conn, "removed")? {
        if similarity(content, removed["content"].as_str().unwrap_or("")) >= 0.75 {
            return Ok(Some(
                "The user removed this memory before. It was not saved again.",
            ));
        }
    }
    // What a newer item replaced is out of date and must not be learned again.
    for old in list(conn, "superseded")? {
        if similarity(content, old["content"].as_str().unwrap_or("")) >= 0.9 {
            return Ok(Some(
                "A newer memory replaced this one. It was not saved again.",
            ));
        }
    }
    Ok(None)
}

#[derive(Deserialize)]
pub struct AddInput {
    pub kind: String,
    pub content: String,
    /// True when this is the character's inference and not something the user stated.
    #[serde(default)]
    pub tentative: bool,
    /// What the user said that this is based on.
    pub source_excerpt: Option<String>,
    /// The day this is about (YYYY-MM-DD), when it is about one particular day.
    #[serde(default)]
    pub concerns_on: Option<String>,
    /// The journal entry it was learned from. Set by background learning only: never read
    /// from an operation's input, so the character cannot claim an entry as its source.
    #[serde(skip)]
    pub source_journal: Option<String>,
}

/// The one way a memory is stored, for both write paths and the user's own entry: the
/// exclusion, removal and duplicate checks all happen here.
pub fn add(core: &Arc<Core>, input: AddInput, origin: &str, thread: Option<String>) -> OpResult {
    let content = input.content.trim();
    if content.is_empty() {
        return Err(OpError::invalid("There is nothing to remember"));
    }
    if !KINDS.contains(&input.kind.as_str()) {
        return Err(OpError::invalid(format!(
            "kind must be one of {}",
            KINDS.join(", ")
        )));
    }
    let concerns_on = input.concerns_on.filter(|d| !d.trim().is_empty());
    if let Some(day) = &concerns_on
        && NaiveDate::parse_from_str(day, "%Y-%m-%d").is_err()
    {
        return Err(OpError::invalid(
            "concerns_on is a day written as YYYY-MM-DD",
        ));
    }
    // An interpretation is never stored as a confirmed fact unless the user entered it.
    let tentative = input.tentative || (input.kind == "interpretation" && origin != "user");
    let certainty = if tentative { "tentative" } else { "confirmed" };
    let id = {
        let conn = core.db();
        if origin != "user"
            && let Some(reason) = blocked(&conn, content)?
        {
            return Err(OpError::new("excluded", reason));
        }
        // The same thing said again refreshes the existing item instead of adding a copy.
        let existing = list(&conn, "active")?
            .into_iter()
            .find(|m| similarity(content, m["content"].as_str().unwrap_or("")) >= 0.85);
        match existing {
            Some(found) => {
                let id = found["id"].as_str().unwrap_or_default().to_string();
                // A tentative restatement does not downgrade something already confirmed.
                let keep_confirmed = found["certainty"] == "confirmed";
                // A day given with the restatement replaces the known one, which may then
                // be raised again; without one, the known day stays.
                conn.execute(
                    "UPDATE memories SET content = ?2, certainty = ?3, updated_at = ?4,
                            raised_at = CASE WHEN ?5 IS NOT NULL AND ?5 IS NOT concerns_on THEN NULL ELSE raised_at END,
                            concerns_on = coalesce(?5, concerns_on) WHERE id = ?1",
                    (&id, content, if keep_confirmed { "confirmed" } else { certainty }, now(), &concerns_on),
                )?;
                reindex(&conn, &id)?;
                id
            }
            None => {
                let id = new_id();
                conn.execute(
                    "INSERT INTO memories(id, kind, content, certainty, status, origin, source_thread, source_excerpt, created_at, updated_at, valid_from, source_journal, concerns_on)
                     VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?6, ?7, ?8, ?8, ?8, ?9, ?10)",
                    (&id, &input.kind, content, certainty, origin, thread, input.source_excerpt, now(), input.source_journal, &concerns_on),
                )?;
                reindex(&conn, &id)?;
                id
            }
        }
    };
    core.emit("memory.changed", json!({ "id": id }));
    get(&core.db(), &id)
}

fn op_add(core: &Arc<Core>, input: Value) -> OpResult {
    add(core, parse(input)?, "user", None)
}

/// The same operation as offered to the character: the item records the conversation it
/// came from, and exclusions apply.
fn op_remember(core: &Arc<Core>, input: Value) -> OpResult {
    let thread = ops::caller_thread();
    guard(&core.db(), thread.as_deref())?;
    add(core, parse(input)?, "conversation", thread)
}

#[derive(Deserialize)]
struct ListInput {
    #[serde(default)]
    removed: bool,
}

fn op_list(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ListInput = parse(if input.is_null() { json!({}) } else { input })?;
    Ok(json!(list(
        &core.db(),
        if input.removed { "removed" } else { "active" }
    )?))
}

#[derive(Deserialize)]
struct UpdateInput {
    id: String,
    content: Option<String>,
    kind: Option<String>,
    /// Marks a tentative item as confirmed by the user.
    #[serde(default)]
    confirm: bool,
}

/// A correction by the user. The corrected text is confirmed: the user said it.
fn op_update(core: &Arc<Core>, input: Value) -> OpResult {
    let input: UpdateInput = parse(input)?;
    let conn = core.db();
    let current = get(&conn, &input.id)?;
    let content = input
        .content
        .as_deref()
        .map(str::trim)
        .unwrap_or_else(|| current["content"].as_str().unwrap_or(""));
    if content.is_empty() {
        return Err(OpError::invalid("A memory needs some content"));
    }
    let kind = input
        .kind
        .as_deref()
        .unwrap_or_else(|| current["kind"].as_str().unwrap_or("fact"));
    if !KINDS.contains(&kind) {
        return Err(OpError::invalid("Unknown kind of memory"));
    }
    let corrected = input.content.is_some() && content != current["content"].as_str().unwrap_or("");
    let certainty = if input.confirm || corrected {
        "confirmed"
    } else {
        current["certainty"].as_str().unwrap_or("confirmed")
    };
    // The previous wording is kept as a removed item so that it is not learned again.
    if corrected {
        conn.execute(
            "INSERT INTO memories(id, kind, content, certainty, status, origin, source_thread, source_excerpt, created_at, updated_at, source_journal)
             SELECT ?2, kind, content, certainty, 'removed', origin, source_thread, source_excerpt, created_at, ?3, source_journal FROM memories WHERE id = ?1",
            (&input.id, new_id(), now()),
        )?;
    }
    conn.execute(
        "UPDATE memories SET content = ?2, kind = ?3, certainty = ?4, updated_at = ?5 WHERE id = ?1",
        (&input.id, content, kind, certainty, now()),
    )?;
    reindex(&conn, &input.id)?;
    drop(conn);
    // Confirming an item or changing its kind takes nothing back that the profile may say.
    if corrected {
        forget_from_profile(core);
    }
    core.emit("memory.changed", json!({ "id": input.id }));
    get(&core.db(), &input.id)
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

/// Removes the derived item only. Its source conversation stays, and the item is not
/// derived from it again.
fn op_remove(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    let changed = core.db().execute(
        "UPDATE memories SET status = 'removed', updated_at = ?2 WHERE id = ?1 AND status = 'active'",
        (&input.id, now()),
    )?;
    if changed == 0 {
        return Err(OpError::not_found("The memory"));
    }
    reindex(&core.db(), &input.id)?;
    forget_from_profile(core);
    core.emit("memory.changed", json!({ "id": input.id }));
    Ok(
        json!({ "removed": true, "scope": "The remembered item was removed. The conversation it came from is unchanged, and the item will not be learned from it again." }),
    )
}

/// Removes the item and excludes its subject from personalization from now on.
fn op_exclude(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    {
        let conn = core.db();
        let item = get(&conn, &input.id)?;
        conn.execute(
            "INSERT INTO exclusions(id, content, created_at) VALUES (?1, ?2, ?3)",
            (new_id(), item["content"].as_str().unwrap_or(""), now()),
        )?;
        conn.execute(
            "UPDATE memories SET status = 'removed', updated_at = ?2 WHERE id = ?1",
            (&input.id, now()),
        )?;
        reindex(&conn, &input.id)?;
    }
    forget_from_profile(core);
    core.emit("memory.changed", json!({ "id": input.id }));
    Ok(
        json!({ "excluded": true, "scope": "The item was removed and its subject is excluded: nothing similar is remembered or used again. Conversations that mention it are unchanged." }),
    )
}

#[derive(Deserialize)]
struct ExclusionInput {
    content: String,
}

fn op_exclusion_add(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ExclusionInput = parse(input)?;
    let content = input.content.trim();
    if content.is_empty() {
        return Err(OpError::invalid("Say what should not be remembered"));
    }
    {
        let conn = core.db();
        conn.execute(
            "INSERT INTO exclusions(id, content, created_at) VALUES (?1, ?2, ?3)",
            (new_id(), content, now()),
        )?;
        // Anything already remembered about it goes too.
        for item in list(&conn, "active")? {
            if similarity(content, item["content"].as_str().unwrap_or("")) >= 0.6 {
                let id = item["id"].as_str().unwrap_or("");
                conn.execute(
                    "UPDATE memories SET status = 'removed', updated_at = ?2 WHERE id = ?1",
                    (id, now()),
                )?;
                reindex(&conn, id)?;
            }
        }
    }
    forget_from_profile(core);
    core.emit("memory.changed", json!({}));
    Ok(json!({ "excluded": true }))
}

fn op_exclusion_list(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(json!(exclusions(&core.db())?))
}

fn op_exclusion_remove(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM exclusions WHERE id = ?1", [&input.id])?;
    core.emit("memory.changed", json!({}));
    Ok(json!({ "removed": true }))
}

/// Deletes what an item was learned from, a conversation or a journal entry, and removes
/// every item learned from it. Backups made earlier still contain both; the provider that
/// processed the source is not reached.
fn op_delete_source(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    let item = get(&core.db(), &input.id)?;
    let source = |key: &str| item[key].as_str().map(str::to_string);
    let (column, id) = match (source("source_journal"), source("source_thread")) {
        (Some(entry), _) => ("source_journal", entry),
        (None, Some(thread)) => ("source_thread", thread),
        (None, None) => {
            return Err(OpError::new(
                "no_source",
                "This item has no source conversation or journal entry to delete.",
            ));
        }
    };
    let journal = column == "source_journal";
    if !journal && core.turns.lock().unwrap().contains_key(&id) {
        return Err(OpError::conflict(
            "A reply is in progress in that conversation. Stop it first.",
        ));
    }
    {
        let conn = core.db();
        if journal {
            conn.execute("DELETE FROM journal WHERE id = ?1", [&id])?;
        } else {
            crate::conversation::delete_thread(&conn, &id)?;
        }
        conn.execute(
            &format!("UPDATE memories SET status = 'removed', source_excerpt = NULL, updated_at = ?2 WHERE {column} = ?1"),
            (&id, now()),
        )?;
        conn.execute(
            &format!("DELETE FROM memory_fts WHERE memory_id IN (SELECT id FROM memories WHERE {column} = ?1)"),
            [&id],
        )?;
        // Deleting a source means its text is gone: the history keeps no copy of the entry
        // or of what was learned from it.
        conn.execute(
            &format!(
                "DELETE FROM history WHERE (kind = 'journal' AND item_id = ?1)
                    OR (kind = 'memory' AND item_id IN (SELECT id FROM memories WHERE {column} = ?1))"
            ),
            [&id],
        )?;
        conn.execute(
            &format!("DELETE FROM embeddings WHERE owner_kind = 'memory' AND owner_id IN (SELECT id FROM memories WHERE {column} = ?1)"),
            [&id],
        )?;
    }
    if !journal {
        crate::trace::forget_thread(core, &id);
    }
    forget_from_profile(core);
    core.emit("memory.changed", json!({}));
    if journal {
        core.emit("journal.changed", json!({ "id": id, "deleted": true }));
        return Ok(
            json!({ "deleted": true, "scope": "The journal entry and every item remembered from it were deleted." }),
        );
    }
    core.emit(
        "conversation.changed",
        json!({ "thread_id": id, "deleted": true }),
    );
    Ok(
        json!({ "deleted": true, "scope": "The source conversation and every item remembered from it were deleted." }),
    )
}

/// What was learned from a journal entry and then removed, corrected or replaced: the
/// learner is told not to propose these again when the entry is read a second time.
pub fn dismissed_from_journal(conn: &Connection, entry_id: &str) -> Vec<String> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT content FROM memories WHERE source_journal = ?1 AND status IN ('removed', 'superseded')",
    ) else {
        return Vec::new();
    };
    stmt.query_map([entry_id], |r| r.get::<_, String>(0))
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default()
}

#[derive(Deserialize)]
struct SearchInput {
    query: String,
}

/// Reading memory from a chat: a private chat with memory use switched off may not.
pub(crate) fn guard_read(core: &Core) -> Result<(), OpError> {
    if let Some(thread) = ops::caller_thread()
        && !crate::conversation::flags(&core.db(), &thread)?.may_read()
    {
        return Err(OpError::new(
            "memory_not_used",
            "This private chat does not use memory or other chats.",
        ));
    }
    Ok(())
}

fn op_search(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SearchInput = parse(input)?;
    guard_read(core)?;
    Ok(json!(crate::recall::memories(core, &input.query, 12)?))
}

/// Finds what was said in other chats. Private chats are never among the results, and the
/// chat that asks is left out: its own history is already in view.
fn op_search_chats(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SearchInput = parse(input)?;
    guard_read(core)?;
    let thread = ops::caller_thread();
    Ok(json!(crate::recall::conversations(
        core,
        &input.query,
        thread.as_deref(),
        6,
        false
    )?))
}

// ---- the profile ----------------------------------------------------------------------

/// The short profile of the user that accompanies every message, if there is one.
pub fn profile(conn: &Connection) -> Result<Option<Value>, OpError> {
    Ok(conn
        .query_row(
            "SELECT content, edited_by_user, updated_at FROM memory_profile WHERE id = 1",
            [],
            |r| {
                Ok(json!({
                    "content": r.get::<_, String>(0)?,
                    "edited_by_user": r.get::<_, bool>(1)?,
                    "updated_at": r.get::<_, String>(2)?,
                }))
            },
        )
        .optional()?)
}

/// Stores the profile. Background learning never replaces one the user wrote.
pub fn set_profile(conn: &Connection, content: &str, by_user: bool) -> Result<bool, OpError> {
    let content = content.trim();
    if content.is_empty() {
        drop_profile(conn, "id = 1")?;
        return Ok(true);
    }
    let changed = conn.execute(
        "INSERT INTO memory_profile(id, content, edited_by_user, updated_at) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET content = excluded.content, edited_by_user = excluded.edited_by_user,
           updated_at = excluded.updated_at
         WHERE ?2 = 1 OR memory_profile.edited_by_user = 0",
        (content, by_user, now()),
    )?;
    profile_settled(conn)?;
    Ok(changed == 1)
}

/// Deletes the profile, and notes that background learning is to write it again.
fn drop_profile(conn: &Connection, which: &str) -> rusqlite::Result<()> {
    if conn.execute(&format!("DELETE FROM memory_profile WHERE {which}"), [])? > 0 {
        conn.execute(
            "INSERT OR IGNORE INTO memory_profile_due(id) VALUES (1)",
            [],
        )?;
    }
    Ok(())
}

/// Whether a profile was dropped or cleared and not written again yet.
pub fn profile_due(conn: &Connection) -> bool {
    conn.query_row("SELECT count(*) FROM memory_profile_due", [], |r| {
        r.get::<_, i64>(0)
    })
    .is_ok_and(|n| n > 0)
}

/// Nothing is to be written any more: there is a profile, or none could be made.
pub fn profile_settled(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute("DELETE FROM memory_profile_due", [])?;
    Ok(())
}

/// After something was removed, corrected or excluded, the profile the application wrote
/// may still say it, in words of its own that no comparison finds reliably. It is dropped
/// at once, and background learning writes it again from what is left (`learn::write_profile`).
/// A profile the user wrote is theirs and stays.
fn forget_from_profile(core: &Core) {
    let _ = drop_profile(&core.db(), "edited_by_user = 0");
}

fn op_profile(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(profile(&core.db())?.unwrap_or(Value::Null))
}

#[derive(Deserialize)]
struct ProfileInput {
    content: String,
}

/// The user's own wording of the profile. Saving it empty hands it back to the application.
fn op_profile_set(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ProfileInput = parse(input)?;
    set_profile(&core.db(), &input.content, true)?;
    core.emit("memory.changed", json!({}));
    Ok(profile(&core.db())?.unwrap_or(Value::Null))
}

/// Path 2, background learning: replaces an item with a newer statement about the same
/// thing. The new statement passes every check a new memory passes, and the old item is
/// replaced only if it is still active at this moment: an item the user removed or
/// excluded while the model was thinking stays as the user left it.
pub fn supersede(
    core: &Arc<Core>,
    old_id: &str,
    input: AddInput,
    thread: Option<String>,
) -> OpResult {
    if get(&core.db(), old_id)?["status"] != "active" {
        return Err(OpError::conflict(
            "The item to replace is no longer active.",
        ));
    }
    let new = add(core, input, "background", thread)?;
    let new_id = new["id"].as_str().unwrap_or_default();
    if new_id != old_id {
        let conn = core.db();
        let replaced = conn.execute(
            "UPDATE memories SET status = 'superseded', superseded_by = ?2, updated_at = ?3 WHERE id = ?1 AND status = 'active'",
            (old_id, new_id, now()),
        )?;
        if replaced == 1 {
            reindex(&conn, old_id)?;
        }
    }
    core.emit("memory.changed", json!({ "id": new_id }));
    Ok(new)
}

/// When anything remembered last changed, removals and corrections included.
pub fn changed_at(conn: &Connection) -> Option<String> {
    conn.query_row("SELECT max(updated_at) FROM memories", [], |r| r.get(0))
        .ok()
        .flatten()
}

/// Every active item, newest first, for ranking.
pub fn active(conn: &Connection) -> Result<Vec<Value>, OpError> {
    list(conn, "active")
}

pub fn excluded_subjects(conn: &Connection) -> Result<Vec<String>, OpError> {
    Ok(exclusions(conn)?
        .iter()
        .filter_map(|e| e["content"].as_str().map(str::to_string))
        .collect())
}

// ---- topics ---------------------------------------------------------------------------

fn topic_json(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)?, "summary": r.get::<_, String>(2)?,
        "status": r.get::<_, String>(3)?, "thread_id": r.get::<_, Option<String>>(4)?,
        "created_at": r.get::<_, String>(5)?, "updated_at": r.get::<_, String>(6)?,
    }))
}

fn topics(conn: &Connection, status: &str) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, summary, status, thread_id, created_at, updated_at FROM topics WHERE status = ?1 ORDER BY updated_at DESC",
    )?;
    let rows = stmt.query_map([status], topic_json)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[derive(Deserialize)]
struct TopicInput {
    title: String,
    #[serde(default)]
    summary: String,
}

/// Starts or updates an ongoing topic. A topic with a similar title is updated, so the
/// same subject never appears twice.
fn op_topic_note(core: &Arc<Core>, input: Value) -> OpResult {
    let input: TopicInput = parse(input)?;
    let title = input.title.trim();
    if title.is_empty() {
        return Err(OpError::invalid("A topic needs a title"));
    }
    let thread = ops::caller_thread();
    let id = {
        let conn = core.db();
        guard(&conn, thread.as_deref())?;
        if let Some(reason) = blocked(&conn, &format!("{title} {}", input.summary))? {
            return Err(OpError::new("excluded", reason));
        }
        let existing = topics(&conn, "open")?
            .into_iter()
            .find(|t| similarity(title, t["title"].as_str().unwrap_or("")) >= 0.7);
        match existing {
            Some(found) => {
                let id = found["id"].as_str().unwrap_or_default().to_string();
                conn.execute(
                    "UPDATE topics SET summary = ?2, thread_id = coalesce(?3, thread_id), updated_at = ?4 WHERE id = ?1",
                    (&id, input.summary.trim(), &thread, now()),
                )?;
                id
            }
            None => {
                let id = new_id();
                conn.execute(
                    "INSERT INTO topics(id, title, summary, status, thread_id, created_at, updated_at) VALUES (?1, ?2, ?3, 'open', ?4, ?5, ?5)",
                    (&id, title, input.summary.trim(), &thread, now()),
                )?;
                id
            }
        }
    };
    core.emit("topic.changed", json!({ "id": id }));
    Ok(json!({ "id": id, "title": title }))
}

fn op_topic_list(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(json!(topics(&core.db(), "open")?))
}

fn op_topic_close(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db().execute(
        "UPDATE topics SET status = 'closed', updated_at = ?2 WHERE id = ?1",
        (&input.id, now()),
    )?;
    core.emit("topic.changed", json!({ "id": input.id }));
    Ok(json!({ "closed": true }))
}

fn op_topic_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM topics WHERE id = ?1", [&input.id])?;
    core.emit("topic.changed", json!({ "id": input.id }));
    Ok(json!({ "deleted": true }))
}

/// Active memories about a day near `today`, soonest first: (id, day, content).
fn near_days(conn: &Connection, today: NaiveDate) -> Vec<(String, NaiveDate, String)> {
    let day = |offset: i64| {
        (today + chrono::Duration::days(offset))
            .format("%Y-%m-%d")
            .to_string()
    };
    let Ok(mut stmt) = conn.prepare(
        "SELECT id, concerns_on, content FROM memories
         WHERE status = 'active' AND concerns_on BETWEEN ?1 AND ?2
         ORDER BY concerns_on, created_at LIMIT ?3",
    ) else {
        return Vec::new();
    };
    stmt.query_map((day(-NEAR_DAYS), day(NEAR_DAYS), NEAR_ITEMS as i64), |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })
    .map(|rows| {
        rows.filter_map(Result::ok)
            .filter_map(|(id, day, content)| {
                let day = NaiveDate::parse_from_str(&day, "%Y-%m-%d").ok()?;
                Some((id, day, content))
            })
            .collect()
    })
    .unwrap_or_default()
}

fn relative_day(day: NaiveDate, today: NaiveDate) -> String {
    match (day - today).num_days() {
        0 => "today".into(),
        1 => "tomorrow".into(),
        -1 => "yesterday".into(),
        n if n > 0 => format!("in {n} days"),
        n => format!("{} days ago", -n),
    }
}

/// What the character is told about the user for this message: what concerns a day near
/// today, a few relevant items, each with its date and whether it is confirmed, and the
/// open topics.
pub fn for_prompt(core: &Core, latest_user_text: &str) -> String {
    for_prompt_on(core, latest_user_text, chrono::Local::now().date_naive())
}

pub fn for_prompt_on(core: &Core, latest_user_text: &str, today: NaiveDate) -> String {
    let near = near_days(&core.db(), today);
    // Ranked before the database is taken: ranking may run the embedding model. A dated
    // item shown on its own is not repeated in the ranked list, so a few more are asked for.
    let items = crate::recall::memories(core, latest_user_text, PROMPT_ITEMS + near.len());
    let conn = core.db();
    let mut out = String::new();
    if let Ok(Some(profile)) = profile(&conn) {
        out.push_str(&format!(
            "Who the user is, in short (your standing picture of them):\n{}\n",
            profile["content"].as_str().unwrap_or("")
        ));
    }
    if !near.is_empty() {
        out.push_str("Coming up or just past for the user, from what you remember (you may mention one when it fits; do not recite them):\n");
        for (_, day, content) in &near {
            out.push_str(&format!(
                "- [{}, {}, {}] {content}\n",
                day.format("%Y-%m-%d"),
                day.format("%A"),
                relative_day(*day, today)
            ));
        }
    }
    let items: Vec<Value> = items
        .unwrap_or_default()
        .into_iter()
        .filter(|m| !near.iter().any(|(id, _, _)| m["id"] == id.as_str()))
        .take(PROMPT_ITEMS)
        .collect();
    if !items.is_empty() {
        out.push_str("What you remember about the user that may be relevant (use it naturally; do not recite it):\n");
        for m in items {
            let date = m["updated_at"]
                .as_str()
                .unwrap_or("")
                .get(..10)
                .unwrap_or("");
            let note = if m["certainty"] == "tentative" {
                ", your own guess: treat as uncertain and do not state it as fact"
            } else {
                ""
            };
            // An item learned from the journal is dated by its entry, the day it is about,
            // not by the day it happened to be read: "what helped" is then offered with
            // the right day.
            let written = m["source_journal"].as_str().and_then(|id| {
                conn.query_row("SELECT date FROM journal WHERE id = ?1", [id], |r| {
                    r.get::<_, String>(0)
                })
                .ok()
            });
            let when = match written {
                Some(day) => format!("written in the journal on {day}"),
                None => format!("from {date}"),
            };
            out.push_str(&format!(
                "- [{} {when}{note}] {}\n",
                m["kind"].as_str().unwrap_or(""),
                m["content"].as_str().unwrap_or("")
            ));
        }
    }
    if let Ok(open) = topics(&conn, "open")
        && !open.is_empty()
    {
        out.push_str("Ongoing topics between you and the user:\n");
        for t in open.iter().take(5) {
            let date = t["updated_at"]
                .as_str()
                .unwrap_or("")
                .get(..10)
                .unwrap_or("");
            out.push_str(&format!(
                "- {} (last touched {date}): {}\n",
                t["title"].as_str().unwrap_or(""),
                t["summary"].as_str().unwrap_or("")
            ));
        }
    }
    out
}

fn remember_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "kind": { "type": "string", "enum": KINDS, "description": "fact, preference, aspiration (a hope or wish; never turn it into a task), experience, circumstance (temporary situation) or interpretation (your own reading of them)" },
            "content": { "type": "string", "description": "One short sentence that begins with \"The user\"." },
            "tentative": { "type": "boolean", "description": "True if this is your inference and the user did not state it." },
            "source_excerpt": { "type": "string", "description": "The user's own words this is based on." }
        },
        "required": ["kind", "content"]
    })
}

fn search_schema() -> Value {
    json!({ "type": "object", "properties": { "query": { "type": "string" } }, "required": ["query"] })
}

fn topic_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string", "description": "Short name of the ongoing personal topic." },
            "summary": { "type": "string", "description": "Where things stand now, in one or two sentences." }
        },
        "required": ["title"]
    })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new("memory.list", "Remembered items", Risk::Read, op_list),
        OpDef::new("memory.add", "Add a memory directly", Risk::Write, op_add),
        OpDef::new(
            "memory.remember",
            "Remember something lasting the user told you about themselves (a fact, preference, aspiration, experience or temporary circumstance). Use it when they share something worth remembering or ask you to remember; not for small talk.",
            Risk::Write,
            op_remember,
        )
        .tool(remember_schema),
        OpDef::new(
            "memory.search",
            "Look up what you remember about the user on a subject",
            Risk::Read,
            op_search,
        )
        .tool(search_schema),
        OpDef::new(
            "memory.search_chats",
            "Search your earlier conversations with the user for what was said about a subject. Use it when they refer to something from another conversation that you do not remember.",
            Risk::Read,
            op_search_chats,
        )
        .tool(search_schema),
        OpDef::new("memory.profile", "The short profile of the user", Risk::Read, op_profile),
        OpDef::new("memory.set_profile", "Write the profile yourself, or clear it", Risk::Write, op_profile_set),
        OpDef::new("memory.update", "Correct or confirm a memory", Risk::Write, op_update),
        OpDef::new("memory.remove", "Remove a remembered item, keeping its source", Risk::Write, op_remove),
        OpDef::new("memory.exclude", "Remove an item and exclude its subject from personalization", Risk::Write, op_exclude),
        OpDef::new("memory.delete_source", "Delete the conversation or journal entry an item came from", Risk::Confirm, op_delete_source),
        OpDef::new("exclusion.list", "Subjects excluded from personalization", Risk::Read, op_exclusion_list),
        OpDef::new("exclusion.add", "Exclude a subject from personalization", Risk::Write, op_exclusion_add),
        OpDef::new("exclusion.remove", "Allow a subject again", Risk::Write, op_exclusion_remove),
        OpDef::new("topic.list", "Ongoing topics", Risk::Read, op_topic_list),
        OpDef::new(
            "topic.note",
            "Keep track of something ongoing in the user's life that will matter in later conversations (a house move, a job search, a trip being planned, a worry they keep returning to), or update where it stands. Use it when they bring such a thing up.",
            Risk::Write,
            op_topic_note,
        )
        .tool(topic_schema),
        OpDef::new("topic.close", "Close an ongoing topic", Risk::Write, op_topic_close),
        OpDef::new("topic.delete", "Delete a topic", Risk::Write, op_topic_delete),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn remember(core: &Arc<Core>, kind: &str, content: &str) -> OpResult {
        execute(
            core,
            "memory.remember",
            json!({ "kind": kind, "content": content }),
        )
    }

    #[test]
    fn remembering_keeps_kind_date_and_origin_and_does_not_duplicate() {
        let (core, _, _dir) = core();
        let a = remember(&core, "fact", "The user works as a nurse on night shifts").unwrap();
        assert_eq!(a["origin"], "conversation");
        assert_eq!(a["certainty"], "confirmed");
        let b = remember(&core, "fact", "User works as a nurse on night shifts.").unwrap();
        assert_eq!(a["id"], b["id"]);
        assert_eq!(
            execute(&core, "memory.list", Value::Null)
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn an_inference_stays_tentative_until_the_user_confirms_it() {
        let (core, _, _dir) = core();
        let guess = remember(
            &core,
            "interpretation",
            "The user seems to dislike their manager",
        )
        .unwrap();
        assert_eq!(guess["certainty"], "tentative");
        assert!(for_prompt(&core, "my manager again").contains("treat as uncertain"));
        let confirmed = execute(
            &core,
            "memory.update",
            json!({ "id": guess["id"], "confirm": true }),
        )
        .unwrap();
        assert_eq!(confirmed["certainty"], "confirmed");
    }

    #[test]
    fn a_removed_memory_does_not_come_back_when_the_source_is_processed_again() {
        let (core, _, _dir) = core();
        let item = remember(&core, "fact", "The user has a dog called Bruno").unwrap();
        execute(&core, "memory.remove", json!({ "id": item["id"] })).unwrap();
        let again = remember(&core, "fact", "The user has a dog called Bruno").unwrap_err();
        assert_eq!(again.code, "excluded");
        assert!(for_prompt(&core, "how is my dog Bruno").is_empty());
    }

    #[test]
    fn excluding_a_subject_blocks_similar_items_and_removes_existing_ones() {
        let (core, _, _dir) = core();
        remember(&core, "fact", "The user's salary is 4000 a month").unwrap();
        execute(&core, "exclusion.add", json!({ "content": "salary" })).unwrap();
        assert!(
            execute(&core, "memory.list", Value::Null)
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            remember(&core, "fact", "The user got a salary raise")
                .unwrap_err()
                .code,
            "excluded"
        );
        // Entering it directly is the user's own decision and is allowed.
        assert!(
            execute(
                &core,
                "memory.add",
                json!({ "kind": "fact", "content": "My salary is private" })
            )
            .is_ok()
        );
    }

    #[test]
    fn a_correction_replaces_the_item_and_the_old_wording_is_not_learned_again() {
        let (core, _, _dir) = core();
        let item = remember(&core, "fact", "The user lives in Hamburg").unwrap();
        let fixed = execute(
            &core,
            "memory.update",
            json!({ "id": item["id"], "content": "The user lives in Bremen" }),
        )
        .unwrap();
        assert_eq!(fixed["certainty"], "confirmed");
        assert_eq!(
            remember(&core, "fact", "The user lives in Hamburg")
                .unwrap_err()
                .code,
            "excluded"
        );
        let prompt = for_prompt(&core, "where do I live");
        assert!(prompt.contains("Bremen") && !prompt.contains("Hamburg"));
    }

    #[test]
    fn recall_is_selective() {
        let (core, _, _dir) = core();
        remember(&core, "fact", "The user plays the cello").unwrap();
        for filler in [
            "peanuts allergy",
            "born in Leipzig",
            "drives an old Volvo",
            "sister named Ines",
            "likes hiking in autumn",
            "reads crime novels",
            "drinks oolong tea",
            "owns two bicycles",
            "studied geography",
            "paints watercolours",
        ] {
            remember(&core, "fact", &format!("The user {filler}")).unwrap();
        }
        // Only a few of the eleven items are passed on, the matching one first.
        let prompt = for_prompt(&core, "I practised cello today");
        let first = prompt.lines().nth(1).unwrap();
        assert!(first.contains("cello"), "{prompt}");
        assert_eq!(prompt.lines().count(), 1 + PROMPT_ITEMS);
    }

    #[test]
    fn a_memory_about_a_near_day_is_always_in_the_prompt_and_only_while_it_is_near() {
        let (core, _, _dir) = core();
        execute(
            &core,
            "memory.remember",
            json!({ "kind": "circumstance", "content": "The user has a dentist appointment they dread", "concerns_on": "2030-01-10" }),
        )
        .unwrap();
        for filler in [
            "peanuts allergy",
            "born in Leipzig",
            "drives an old Volvo",
            "sister named Ines",
            "likes hiking in autumn",
            "reads crime novels",
            "drinks oolong tea",
            "owns two bicycles",
            "studied geography",
            "paints watercolours",
        ] {
            remember(&core, "fact", &format!("The user {filler}")).unwrap();
        }
        let day = |d: &str| NaiveDate::parse_from_str(d, "%Y-%m-%d").unwrap();
        // Nothing in the message points at it, and ten newer items compete: it is there
        // because of its day, once, with the day stated.
        let near = for_prompt_on(&core, "what a nice morning", day("2030-01-08"));
        assert!(
            near.contains("- [2030-01-10, Thursday, in 2 days] The user has a dentist"),
            "{near}"
        );
        assert_eq!(near.matches("dentist").count(), 1, "{near}");
        assert_eq!(near.lines().count(), 2 + 1 + PROMPT_ITEMS, "{near}");
        assert!(for_prompt_on(&core, "hello", day("2030-01-12")).contains("2 days ago"));
        for far in ["2030-01-07", "2030-01-13"] {
            let prompt = for_prompt_on(&core, "what a nice morning", day(far));
            assert!(!prompt.contains("Coming up"), "{far}: {prompt}");
        }
        // A day that is not a date is refused; the source of an item is never taken from
        // the input of an operation.
        assert!(
            execute(
                &core,
                "memory.remember",
                json!({ "kind": "fact", "content": "The user flies to Oslo", "concerns_on": "next week" }),
            )
            .is_err()
        );
        let claimed = execute(
            &core,
            "memory.remember",
            json!({ "kind": "fact", "content": "The user keeps bees", "source_journal": "some-entry" }),
        )
        .unwrap();
        assert!(claimed["source_journal"].is_null());
    }

    #[test]
    fn an_aspiration_is_a_memory_and_a_topic_is_not_duplicated() {
        let (core, _, _dir) = core();
        let hope = remember(
            &core,
            "aspiration",
            "The user would like to learn Italian some day",
        )
        .unwrap();
        assert_eq!(hope["kind"], "aspiration");
        let a = execute(
            &core,
            "topic.note",
            json!({ "title": "Job search", "summary": "Two interviews planned" }),
        )
        .unwrap();
        let b = execute(
            &core,
            "topic.note",
            json!({ "title": "The job search", "summary": "Got an offer" }),
        )
        .unwrap();
        assert_eq!(a["id"], b["id"]);
        let open = execute(&core, "topic.list", Value::Null).unwrap();
        assert_eq!(open.as_array().unwrap().len(), 1);
        assert_eq!(open[0]["summary"], "Got an offer");
    }
}
