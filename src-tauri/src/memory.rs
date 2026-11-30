//! Personal memory and ongoing topics. Memory is what the character understands about the
//! user; it is distinct from conversation history and from authoritative application
//! state. Every item keeps its source and date, an inference stays marked tentative until
//! the user confirms it, and what the user removed or excluded never comes back.

use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{self, OpDef, Risk};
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
    }))
}

const COLUMNS: &str = "id, kind, content, certainty, status, origin, source_thread, source_excerpt, created_at, updated_at";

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
    Ok(None)
}

#[derive(Deserialize)]
struct AddInput {
    kind: String,
    content: String,
    /// True when this is the character's inference and not something the user stated.
    #[serde(default)]
    tentative: bool,
    /// What the user said that this is based on.
    source_excerpt: Option<String>,
}

fn add(core: &Arc<Core>, input: AddInput, origin: &str, thread: Option<String>) -> OpResult {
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
                conn.execute(
                    "UPDATE memories SET content = ?2, certainty = ?3, updated_at = ?4 WHERE id = ?1",
                    (&id, content, if keep_confirmed { "confirmed" } else { certainty }, now()),
                )?;
                id
            }
            None => {
                let id = new_id();
                conn.execute(
                    "INSERT INTO memories(id, kind, content, certainty, status, origin, source_thread, source_excerpt, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, 'active', ?5, ?6, ?7, ?8, ?8)",
                    (&id, &input.kind, content, certainty, origin, thread, input.source_excerpt, now()),
                )?;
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
    add(core, parse(input)?, "conversation", ops::caller_thread())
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
            "INSERT INTO memories(id, kind, content, certainty, status, origin, source_thread, source_excerpt, created_at, updated_at)
             SELECT ?2, kind, content, certainty, 'removed', origin, source_thread, source_excerpt, created_at, ?3 FROM memories WHERE id = ?1",
            (&input.id, new_id(), now()),
        )?;
    }
    conn.execute(
        "UPDATE memories SET content = ?2, kind = ?3, certainty = ?4, updated_at = ?5 WHERE id = ?1",
        (&input.id, content, kind, certainty, now()),
    )?;
    drop(conn);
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
    }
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
                conn.execute(
                    "UPDATE memories SET status = 'removed', updated_at = ?2 WHERE id = ?1",
                    (item["id"].as_str().unwrap_or(""), now()),
                )?;
            }
        }
    }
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

/// Deletes the conversation an item came from, and the item with it. Backups made earlier
/// still contain both; the provider that processed the conversation is not reached.
fn op_delete_source(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    let thread = get(&core.db(), &input.id)?["source_thread"]
        .as_str()
        .map(str::to_string);
    let Some(thread) = thread else {
        return Err(OpError::new(
            "no_source",
            "This item has no source conversation to delete.",
        ));
    };
    if core.turns.lock().unwrap().contains_key(&thread) {
        return Err(OpError::conflict(
            "A reply is in progress in that conversation. Stop it first.",
        ));
    }
    {
        let conn = core.db();
        conn.execute("DELETE FROM threads WHERE id = ?1", [&thread])?;
        conn.execute(
            "UPDATE memories SET status = 'removed', source_excerpt = NULL, updated_at = ?2 WHERE source_thread = ?1",
            (&thread, now()),
        )?;
    }
    core.emit("memory.changed", json!({}));
    core.emit(
        "conversation.changed",
        json!({ "thread_id": thread, "deleted": true }),
    );
    Ok(
        json!({ "deleted": true, "scope": "The source conversation and every item remembered from it were deleted here. Earlier backups still contain them, and the model provider that processed the conversation is not reached by this." }),
    )
}

#[derive(Deserialize)]
struct SearchInput {
    query: String,
}

/// Items ranked by relevance to a text. Used by the character to recall selectively.
pub fn relevant(conn: &Connection, text: &str, limit: usize) -> Result<Vec<Value>, OpError> {
    let mut scored: Vec<(f64, Value)> = list(conn, "active")?
        .into_iter()
        .map(|m| {
            let mut score = similarity(text, m["content"].as_str().unwrap_or(""));
            // Preferences shape every reply, so they are always considered a little relevant.
            if m["kind"] == "preference" {
                score += 0.2;
            }
            (score, m)
        })
        .collect();
    // Word overlap misses paraphrase ("my job" against "works as a nurse"), so items that
    // do not match are not dropped: the best matches come first and the most recent fill
    // the rest of the small allowance. The list was read newest first and the sort is
    // stable, which keeps that order among equals.
    scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    Ok(scored.into_iter().take(limit).map(|(_, m)| m).collect())
}

fn op_search(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SearchInput = parse(input)?;
    Ok(json!(relevant(&core.db(), &input.query, 12)?))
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

/// What the character is told about the user for this message: a few relevant items, each
/// with its date and whether it is confirmed, and the open topics.
pub fn for_prompt(core: &Core, latest_user_text: &str) -> String {
    let conn = core.db();
    let mut out = String::new();
    if let Ok(items) = relevant(&conn, latest_user_text, PROMPT_ITEMS)
        && !items.is_empty()
    {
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
            out.push_str(&format!(
                "- [{} from {date}{note}] {}\n",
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
            "content": { "type": "string", "description": "One short sentence about the user, written in the third person." },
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
        OpDef::new("memory.update", "Correct or confirm a memory", Risk::Write, op_update),
        OpDef::new("memory.remove", "Remove a remembered item, keeping its source", Risk::Write, op_remove),
        OpDef::new("memory.exclude", "Remove an item and exclude its subject from personalization", Risk::Write, op_exclude),
        OpDef::new("memory.delete_source", "Delete the conversation an item came from", Risk::Confirm, op_delete_source),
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
