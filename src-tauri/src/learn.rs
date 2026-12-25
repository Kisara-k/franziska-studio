//! Path 2 of memory: learning from conversations and the journal in the background. (Path 1
//! is the character saving something during a chat, in `memory`.) A while after a chat
//! goes quiet, the model is asked once what in the user's own eligible messages is worth
//! remembering, and the answer is reconciled with what is already remembered. A journal
//! entry the user typed is read the same way, once, and again when its text changes.
//!
//! What it may read is decided when a message is sent (`memory_eligible`): only messages
//! of normal chats whose memory switch was on while background learning was on. It reads
//! messages the user wrote and nothing else, so nothing a tool returned, and nothing from
//! a chat with memory off that a search brought into view, can reach memory this way.
//! Everything it stores goes through `memory::add`, the same checks as path 1.

use crate::agent::model::{self, Model};
use crate::core::{Core, OpError, OpResult, now};
use crate::memory::{self, AddInput};
use crate::ops::{OpDef, Risk};
use crate::{conversation, jobs, recall};
use agent_kit::models::{AnswerRequest, Error as ModelError, Message, Role};
use chrono::{DateTime, Duration, SecondsFormat, Utc};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tokio_util::sync::CancellationToken;

/// How long a chat must be quiet before it is read.
pub const IDLE_MINUTES: i64 = 10;
/// One run reads at most this much of one chat; the rest waits for the next run.
const BATCH_MESSAGES: usize = 24;
const BATCH_CHARS: usize = 6000;
/// One run reads at most this many journal entries; the rest wait for the next run.
const ENTRIES_PER_RUN: usize = 5;
/// An entry is read in parts of `BATCH_CHARS`, one request each, and at most this many:
/// what lies beyond in a very long entry is not read.
const ENTRY_PARTS: usize = 8;
/// Runs that failed in a row before learning stops until a retry or the next start.
const MAX_FAILURES: u32 = 3;
/// How long to wait after the provider could not be reached.
const UNREACHABLE_WAIT_MINUTES: i64 = 10;
const PROFILE_CHARS: usize = 900;

#[derive(Default)]
pub struct State {
    running: AtomicBool,
    failures: AtomicU32,
    last_run_at: Mutex<Option<String>>,
    last_result: Mutex<Option<String>>,
    wait_until: Mutex<Option<DateTime<Utc>>>,
}

#[derive(Default, Debug, PartialEq)]
pub struct Stats {
    pub messages: usize,
    pub entries: usize,
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
    pub requests: usize,
    pub profile: bool,
}

fn ts(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Chats with something to learn from: normal chats that hold eligible messages from the
/// user after their watermark, quiet since `idle` ago, with no reply in progress.
pub fn pending(core: &Core, at: DateTime<Utc>, idle: Duration) -> Vec<String> {
    let found: Vec<String> = {
        let conn = core.db();
        let Ok(mut stmt) = conn.prepare(
            "SELECT t.id FROM threads t
             WHERE t.mode = 'normal' AND t.updated_at <= ?1 AND EXISTS (
               SELECT 1 FROM messages m
               WHERE m.thread_id = t.id AND m.role = 'user' AND m.status = 'complete'
                 AND m.memory_eligible = 1
                 AND m.seq > coalesce((SELECT seq FROM memory_watermarks w WHERE w.thread_id = t.id), 0))
             ORDER BY t.updated_at",
        ) else {
            return Vec::new();
        };
        stmt.query_map([ts(at - idle)], |r| r.get::<_, String>(0))
            .map(|rows| rows.filter_map(Result::ok).collect())
            .unwrap_or_default()
    };
    let turns = core.turns.lock().unwrap();
    found
        .into_iter()
        .filter(|id| !turns.contains_key(id))
        .collect()
}

/// The next eligible messages of a chat after its watermark: (seq, text).
fn batch(core: &Core, thread_id: &str) -> Vec<(i64, String)> {
    let conn = core.db();
    let Ok(mut stmt) = conn.prepare(
        "SELECT m.seq, m.content FROM messages m JOIN threads t ON t.id = m.thread_id
         WHERE m.thread_id = ?1 AND t.mode = 'normal' AND m.role = 'user' AND m.status = 'complete'
           AND m.memory_eligible = 1
           AND m.seq > coalesce((SELECT seq FROM memory_watermarks w WHERE w.thread_id = ?1), 0)
         ORDER BY m.seq LIMIT ?2",
    ) else {
        return Vec::new();
    };
    let rows: Vec<(i64, String)> = stmt
        .query_map((thread_id, BATCH_MESSAGES as i64), |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();
    let mut used = 0;
    let mut taken = Vec::new();
    for (seq, text) in rows {
        used += text.chars().count();
        // Always at least one message, so a very long one cannot block the chat for good.
        if !taken.is_empty() && used > BATCH_CHARS {
            break;
        }
        taken.push((seq, text.chars().take(BATCH_CHARS).collect()));
    }
    taken
}

const CHAT_INTRO: &str = "You maintain the long-term memory an assistant keeps about one person, the user. You are given things the user said in a conversation, and what is already remembered about them.

Decide what is worth remembering for future conversations: lasting facts about the user, their preferences, aspirations, significant experiences, and temporary circumstances that will matter for a while. Ignore small talk, questions, requests made to the assistant, and anything about tasks, timers or reminders. Use only what the user said themselves; never guess or infer. Most conversations contain nothing worth remembering: then return no items.";

/// The journal as a source: the same judgement, on an entry the user typed. What is coming,
/// what worries them and what they tried are kept too, and an item about one day says which.
const JOURNAL_INTRO: &str = "You maintain the long-term memory an assistant keeps about one person, the user. You are given a journal entry the user wrote, with its date, and what is already remembered about them.

Decide what is worth remembering for future conversations: lasting facts about the user, their preferences, aspirations, significant experiences, and temporary circumstances that will matter for a while. Also keep events that are coming up, things they are worried about or looking forward to, and things they tried with how it went (kind experience). Ignore passing moods, the day's routine and anything about tasks, timers or reminders. Use only what the entry says; never guess or infer. Many entries contain nothing worth remembering: then return no items.";

const JOURNAL_RULES: &str = "
- When an item is about one particular day (an appointment, a deadline, an event, something planned or dreaded), also give \"concerns_on\": that day as YYYY-MM-DD, worked out from the entry's date. Give it only when the day is clear from the text; otherwise leave it out.
- For something they tried, say in the content what it was for, how it went, and when (the entry's date), so that it can be offered later with its date.
- Never propose anything listed under \"Not to be remembered again\".
- Leave \"profile\" empty: one entry is not who the user is.";

const FORMAT: &str = "Reply with JSON only, in this form:
{\"items\":[{\"action\":\"add\",\"kind\":\"fact\",\"content\":\"One short sentence that begins with The user.\",\"source_excerpt\":\"The user's own words it is based on.\"}],\"profile\":\"\"}

- action is \"add\" for something new, or \"update\" when the user said something that changes an item already remembered (they moved, changed jobs, changed their mind). For \"update\" give \"replaces\": the id of that item.
- kind is one of: fact, preference, aspiration, experience, circumstance.
- Do not add what is already remembered.
- profile is at most 80 words describing who the user is, written from everything remembered including the new items. Write it when there is no current profile and something is remembered, or when the new items change it; otherwise leave it empty to keep the current profile.";

const PROFILE: &str = "You write the short profile an assistant keeps about one person, the user. You are given everything that is remembered about them. Write at most 80 words describing who the user is, using only these items; never guess or add anything.

Reply with JSON only, in this form:
{\"profile\":\"A few sentences about the user.\"}";

#[derive(Deserialize)]
struct Proposal {
    #[serde(default)]
    items: Vec<Item>,
    #[serde(default)]
    profile: String,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    action: String,
    #[serde(default)]
    replaces: Option<String>,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    content: String,
    #[serde(default)]
    source_excerpt: String,
    /// Journal entries only: the day the item is about.
    #[serde(default)]
    concerns_on: Option<String>,
}

/// Where a batch of the user's words came from.
#[derive(Clone, Copy)]
enum Source<'a> {
    Chat(&'a str),
    Entry(&'a str),
}

/// The form asked for, for providers that can be held to one. `FORMAT` says the same in words.
fn form() -> Value {
    let text = || json!({ "type": "string" });
    json!({
        "type": "object",
        "properties": {
            "items": { "type": "array", "items": {
                "type": "object",
                "properties": {
                    "action": text(), "replaces": text(), "kind": text(), "content": text(),
                    "source_excerpt": text(), "concerns_on": text()
                },
                "required": ["action", "kind", "content", "source_excerpt"]
            } },
            "profile": text()
        },
        "required": ["items"]
    })
}

/// Reads the model's answer: the JSON object in it, whatever surrounds it.
fn parse_proposal(text: &str) -> Result<Proposal, String> {
    let (Some(start), Some(end)) = (text.find('{'), text.rfind('}')) else {
        return Err("The model's answer contained no JSON.".into());
    };
    serde_json::from_str(&text[start..=end])
        .map_err(|e| format!("The model's answer was not the expected JSON: {e}"))
}

/// What the model proposes for one piece of the user's words, with the ids of the
/// remembered items it was shown (only those may be replaced).
struct Proposed {
    proposal: Proposal,
    /// `memory::changed_at` when the model was asked.
    memory_at: Option<String>,
    known_ids: Vec<String>,
    said: String,
}

/// Asks the model once what in `said` is worth remembering. `heading` names what `said`
/// is; `also` is put before it (what must not be proposed again).
async fn propose(
    core: &Arc<Core>,
    model: &Arc<dyn Model>,
    instructions: &str,
    also: &str,
    heading: &str,
    said: String,
    cancel: &CancellationToken,
) -> Result<Proposed, ModelError> {
    let memory_at = memory::changed_at(&core.db());
    let known = recall::memories(core, &said, 20).unwrap_or_default();
    let known_ids: Vec<String> = known
        .iter()
        .filter_map(|m| m["id"].as_str().map(str::to_string))
        .collect();
    let remembered = if known.is_empty() {
        "(nothing yet)".to_string()
    } else {
        known
            .iter()
            .map(|m| {
                format!(
                    "- id {}: [{}] {}",
                    m["id"].as_str().unwrap_or(""),
                    m["kind"].as_str().unwrap_or(""),
                    m["content"].as_str().unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let profile = memory::profile(&core.db())
        .ok()
        .flatten()
        .map(|p| p["content"].as_str().unwrap_or("").to_string())
        .unwrap_or_default();
    let content = format!(
        "Already remembered:\n{remembered}\n\nCurrent profile:\n{}\n\n{also}{heading}:\n{said}",
        if profile.is_empty() {
            "(none)"
        } else {
            &profile
        }
    );
    Ok(Proposed {
        proposal: ask(model, instructions, content, form(), cancel).await?,
        memory_at,
        known_ids,
        said,
    })
}

/// One request, answered in the given form.
async fn ask(
    model: &Arc<dyn Model>,
    instructions: &str,
    content: String,
    schema: Value,
    cancel: &CancellationToken,
) -> Result<Proposal, ModelError> {
    let request = AnswerRequest {
        system: instructions.to_string(),
        messages: vec![Message {
            role: Role::User,
            content,
        }],
        schema: Some(schema),
        cancel: cancel.clone(),
        ..AnswerRequest::default()
    };
    let answer = model.answer(model::REMEMBER, request).await?;
    match answer.structured {
        Some(value) => serde_json::from_value(value)
            .map_err(|e| format!("The model's answer was not the expected JSON: {e}")),
        None => parse_proposal(&answer.text),
    }
    .map_err(ModelError::Provider)
}

/// Stores what was proposed, through the same checks as every other memory, and the
/// profile if one was written.
fn apply(core: &Arc<Core>, proposed: Proposed, source: Source, stats: &mut Stats) {
    let Proposed {
        proposal,
        memory_at,
        known_ids,
        said,
    } = proposed;
    // Reading a journal entry never changes the profile. Seen live: after one entry
    // the model replaced it with a sentence about that entry.
    if matches!(source, Source::Chat(_)) {
        let conn = core.db();
        // It may say what the user corrected or removed while the model was thinking.
        if memory::changed_at(&conn) == memory_at {
            stats.profile |= keep_profile(&conn, &proposal.profile);
        }
    }
    for item in proposal.items {
        // Grounded in what the user said in this batch, or not stored: the model is given
        // existing memories too and must not turn them, or anything it made up, into new ones.
        if item.content.trim().is_empty() || memory::similarity(&item.source_excerpt, &said) < 0.6 {
            stats.skipped += 1;
            continue;
        }
        let (thread, source_journal, concerns_on) = match source {
            Source::Chat(id) => (Some(id.to_string()), None, None),
            // A day the model wrote badly is dropped; the item itself is still worth keeping.
            Source::Entry(id) => (
                None,
                Some(id.to_string()),
                item.concerns_on
                    .filter(|day| chrono::NaiveDate::parse_from_str(day, "%Y-%m-%d").is_ok()),
            ),
        };
        let input = AddInput {
            kind: item.kind,
            content: item.content,
            tentative: false,
            source_excerpt: Some(item.source_excerpt),
            concerns_on,
            source_journal,
        };
        let replaces = item.replaces.filter(|id| known_ids.contains(id));
        let stored = match (item.action.as_str(), replaces) {
            ("update", Some(old)) => memory::supersede(core, &old, input, thread).map(|_| true),
            _ => memory::add(core, input, "background", thread).map(|_| false),
        };
        match stored {
            Ok(true) => stats.updated += 1,
            Ok(false) => stats.added += 1,
            // Excluded, removed before, invalid, or replaced by the user meanwhile.
            Err(_) => stats.skipped += 1,
        }
    }
}

/// Stores a profile the model wrote, unless it is empty, too long or about something excluded.
fn keep_profile(conn: &Connection, text: &str) -> bool {
    let text = text.trim();
    let excluded = memory::excluded_subjects(conn).unwrap_or_default();
    !text.is_empty()
        && text.chars().count() <= PROFILE_CHARS
        && !excluded
            .iter()
            .any(|subject| memory::similarity(text, subject) >= 0.6)
        && memory::set_profile(conn, text, false).unwrap_or(false)
}

/// What a profile that is due again is written from: what is remembered and certain, newest first,
/// once nothing about it changed since `idle` ago. A guess does not say who the user is.
fn profile_sources(core: &Core, at: DateTime<Utc>, idle: Duration) -> Option<(String, String)> {
    let conn = core.db();
    if !memory::profile_due(&conn) {
        return None;
    }
    let changed_at = memory::changed_at(&conn)?;
    if changed_at > ts(at - idle) {
        return None;
    }
    let mut items = String::new();
    for item in memory::active(&conn).ok()? {
        let line = format!("- {}\n", item["content"].as_str().unwrap_or(""));
        if items.chars().count() + line.chars().count() > BATCH_CHARS {
            break;
        }
        if item["certainty"] == "confirmed" {
            items.push_str(&line);
        }
    }
    (!items.is_empty()).then_some((changed_at, items))
}

/// Writes the profile again after a correction, a removal or the user cleared it. It is written from
/// the remembered items alone, so nothing that was taken back can return.
async fn write_profile(
    core: &Arc<Core>,
    model: &Arc<dyn Model>,
    cancel: &CancellationToken,
) -> Result<Stats, ModelError> {
    // A chat read earlier in the same run may have brought one.
    let Some((changed_at, items)) = profile_sources(core, Utc::now(), Duration::zero()) else {
        return Ok(Stats::default());
    };
    let form = json!({
        "type": "object",
        "properties": { "profile": { "type": "string" } },
        "required": ["profile"]
    });
    let content = format!("Remembered about the user:\n{items}");
    let proposal = ask(model, PROFILE, content, form, cancel).await?;
    let mut stats = Stats {
        requests: 1,
        ..Stats::default()
    };
    let conn = core.db();
    // Changed while the model was thinking: written later, from what is remembered then.
    if memory::changed_at(&conn).as_ref() == Some(&changed_at) {
        stats.profile = keep_profile(&conn, &proposal.profile);
        if !stats.profile {
            // Asking again would bring the same answer.
            let _ = memory::profile_settled(&conn);
        }
    }
    drop(conn);
    core.emit("memory.changed", json!({}));
    Ok(stats)
}

/// Learns from the next batch of one chat. The watermark moves only after the batch was
/// applied, so a run that fails or is interrupted reads the same messages again.
async fn learn_thread(
    core: &Arc<Core>,
    model: &Arc<dyn Model>,
    thread_id: &str,
    cancel: &CancellationToken,
) -> Result<Stats, ModelError> {
    let messages = batch(core, thread_id);
    let Some(&(last_seq, _)) = messages.last() else {
        return Ok(Stats::default());
    };
    let said: String = messages
        .iter()
        .map(|(_, text)| format!("- {}", text.replace('\n', " ")))
        .collect::<Vec<_>>()
        .join("\n");
    let proposed = propose(
        core,
        model,
        &format!("{CHAT_INTRO}\n\n{FORMAT}"),
        "",
        "What the user said",
        said,
        cancel,
    )
    .await?;
    let mut stats = Stats {
        messages: messages.len(),
        requests: 1,
        ..Stats::default()
    };
    // The chat may have been deleted while the model was thinking.
    if conversation::flags(&core.db(), thread_id).is_err() {
        return Ok(stats);
    }
    apply(core, proposed, Source::Chat(thread_id), &mut stats);
    let _ = core.db().execute(
        "INSERT INTO memory_watermarks(thread_id, seq, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(thread_id) DO UPDATE SET seq = excluded.seq, updated_at = excluded.updated_at",
        (thread_id, last_seq, now()),
    );
    core.emit("memory.changed", json!({}));
    Ok(stats)
}

/// Journal entries with something to learn from: typed by the user (an entry written from
/// a chat is the model's wording, and that chat was already open to learning), left alone
/// since `idle` ago, and never read or changed in the body since they were read.
pub fn pending_entries(core: &Core, at: DateTime<Utc>, idle: Duration) -> Vec<String> {
    let conn = core.db();
    let Ok(mut stmt) = conn.prepare(
        "SELECT id FROM journal
         WHERE source = 'manual' AND updated_at <= ?1
           AND (learned_body IS NULL OR learned_body != body)
         ORDER BY updated_at LIMIT ?2",
    ) else {
        return Vec::new();
    };
    stmt.query_map((ts(at - idle), ENTRIES_PER_RUN as i64), |r| {
        r.get::<_, String>(0)
    })
    .map(|rows| rows.filter_map(Result::ok).collect())
    .unwrap_or_default()
}

/// Splits an entry at paragraph breaks into parts the model reads one at a time. A single
/// paragraph longer than a part is cut.
fn parts(body: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut current = String::new();
    for paragraph in body.replace("\r\n", "\n").split("\n\n") {
        let paragraph = paragraph.trim();
        if paragraph.is_empty() {
            continue;
        }
        let chars: Vec<char> = paragraph.chars().collect();
        for piece in chars.chunks(BATCH_CHARS) {
            let piece: String = piece.iter().collect();
            if !current.is_empty()
                && current.chars().count() + piece.chars().count() + 2 > BATCH_CHARS
            {
                out.push(std::mem::take(&mut current));
            }
            if !current.is_empty() {
                current.push_str("\n\n");
            }
            current.push_str(&piece);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out.truncate(ENTRY_PARTS);
    out
}

fn entry_text(core: &Core, entry_id: &str) -> Option<(String, String)> {
    core.db()
        .query_row(
            "SELECT date, body FROM journal WHERE id = ?1 AND source = 'manual'",
            [entry_id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .ok()
}

/// Learns from one journal entry. Everything is asked first and stored afterwards, and
/// only if the entry still reads as it did: an entry edited or deleted while the model
/// was thinking stores nothing and, if it is still there, is read again later.
async fn learn_entry(
    core: &Arc<Core>,
    model: &Arc<dyn Model>,
    entry_id: &str,
    cancel: &CancellationToken,
) -> Result<Stats, ModelError> {
    let Some((date, body)) = entry_text(core, entry_id) else {
        return Ok(Stats::default());
    };
    let weekday = chrono::NaiveDate::parse_from_str(&date, "%Y-%m-%d")
        .map(|d| d.format(", a %A").to_string())
        .unwrap_or_default();
    let dismissed = memory::dismissed_from_journal(&core.db(), entry_id);
    let also = if dismissed.is_empty() {
        String::new()
    } else {
        format!(
            "Not to be remembered again (the user removed or replaced these):\n{}\n\n",
            dismissed
                .iter()
                .map(|content| format!("- {content}"))
                .collect::<Vec<_>>()
                .join("\n")
        )
    };
    let instructions = format!("{JOURNAL_INTRO}\n\n{FORMAT}{JOURNAL_RULES}");
    let mut stats = Stats {
        entries: 1,
        ..Stats::default()
    };
    let mut proposals = Vec::new();
    for part in parts(&body) {
        let heading = format!("The journal entry the user wrote on {date}{weekday}");
        proposals.push(propose(core, model, &instructions, &also, &heading, part, cancel).await?);
        stats.requests += 1;
    }
    if entry_text(core, entry_id).is_none_or(|(_, now_body)| now_body != body) {
        return Ok(stats);
    }
    for proposed in proposals {
        apply(core, proposed, Source::Entry(entry_id), &mut stats);
    }
    let _ = core.db().execute(
        "UPDATE journal SET learned_body = ?2 WHERE id = ?1",
        (entry_id, &body),
    );
    core.emit("memory.changed", json!({}));
    Ok(stats)
}

/// The scheduling policy of memory maintenance: with a window set, the background run
/// reads chats only between two times of day (the window may span midnight). "Learn now"
/// ignores it. Without a window, any quiet moment will do.
pub(crate) fn in_window(core: &Core, at: DateTime<Utc>) -> bool {
    let Ok(setting) = crate::settings::get(core, "memory") else {
        return true;
    };
    if !setting["learn_window"].as_bool().unwrap_or(false) {
        return true;
    }
    let time = |key: &str| {
        chrono::NaiveTime::parse_from_str(setting[key].as_str().unwrap_or(""), "%H:%M").ok()
    };
    let (Some(from), Some(to)) = (time("learn_from"), time("learn_to")) else {
        return true;
    };
    let now = at.with_timezone(&chrono::Local).time();
    if from <= to {
        now >= from && now < to
    } else {
        now >= from || now < to
    }
}

/// One run: every chat that is due, one batch each. `manual` is the user asking for it
/// now, which also clears a stop after repeated failures. Returns what happened, in words.
pub async fn run(core: &Arc<Core>, at: DateTime<Utc>, idle: Duration, manual: bool) -> String {
    let state = &core.learning;
    if !conversation::background_learning_on(core) {
        return "off".into();
    }
    if crate::ext::scheduler::suspended(core) {
        return "suspended".into();
    }
    if !manual && !in_window(core, at) {
        return "outside the window".into();
    }
    if manual {
        state.failures.store(0, Ordering::SeqCst);
        *state.wait_until.lock().unwrap() = None;
    }
    if state.failures.load(Ordering::SeqCst) >= MAX_FAILURES {
        return "stopped".into();
    }
    if state
        .wait_until
        .lock()
        .unwrap()
        .is_some_and(|until| at < until)
    {
        return "waiting".into();
    }
    let mut work: Vec<Work> = pending(core, at, idle)
        .into_iter()
        .map(Work::Chat)
        .collect();
    work.extend(waiting_entries(core, at, idle).into_iter().map(Work::Entry));
    work.extend(profile_sources(core, at, idle).map(|_| Work::Profile));
    if work.is_empty() {
        return "nothing".into();
    }
    if state.running.swap(true, Ordering::SeqCst) {
        return "running".into();
    }
    let result = run_work(core, at, work).await;
    state.running.store(false, Ordering::SeqCst);
    *state.last_run_at.lock().unwrap() = Some(now());
    *state.last_result.lock().unwrap() = Some(result.clone());
    core.emit("memory.learning", json!({}));
    result
}

/// One thing a run does: read a chat or a journal entry, or write the profile again.
enum Work {
    Chat(String),
    Entry(String),
    Profile,
}

/// The journal belongs to Personal: with it off, nothing new is learned from entries.
/// What was learned before stays.
fn waiting_entries(core: &Core, at: DateTime<Utc>, idle: Duration) -> Vec<String> {
    if crate::capability::module_enabled(core, "personal") {
        pending_entries(core, at, idle)
    } else {
        Vec::new()
    }
}

async fn run_work(core: &Arc<Core>, at: DateTime<Utc>, work: Vec<Work>) -> String {
    let state = &core.learning;
    let model = match model::of(core) {
        Ok(model) => model,
        Err(e) => return e.to_string(),
    };
    // No model chosen: nothing to do and nothing to report.
    if let Err(reason) = model.available(model::REMEMBER) {
        return reason;
    }
    let job = jobs::start(
        core,
        "memory.learn",
        "Learn from conversations and the journal",
        Some("P11"),
    );
    let mut total = Stats::default();
    for (index, item) in work.iter().enumerate() {
        if job.cancel.is_cancelled() {
            break;
        }
        let what = match item {
            Work::Chat(_) => "a conversation",
            Work::Entry(_) => "a journal entry",
            Work::Profile => "the profile",
        };
        jobs::progress(
            core,
            &job.id,
            Some(index as f64 / work.len() as f64),
            &format!("{} of {}: {what}", index + 1, work.len()),
        );
        let learned = match item {
            Work::Chat(id) => learn_thread(core, &model, id, &job.cancel).await,
            Work::Entry(id) => learn_entry(core, &model, id, &job.cancel).await,
            Work::Profile => write_profile(core, &model, &job.cancel).await,
        };
        match learned {
            Ok(stats) => {
                total.messages += stats.messages;
                total.entries += stats.entries;
                total.added += stats.added;
                total.updated += stats.updated;
                total.skipped += stats.skipped;
                total.requests += stats.requests;
                total.profile |= stats.profile;
            }
            Err(ModelError::Cancelled) => break,
            // Unreachable is not a failure of learning: wait and try again later.
            Err(ModelError::NotConnected(_) | ModelError::Timeout) => {
                *state.wait_until.lock().unwrap() =
                    Some(at + Duration::minutes(UNREACHABLE_WAIT_MINUTES));
                let detail = format!(
                    "{} The model could not be reached. It will try again in {UNREACHABLE_WAIT_MINUTES} minutes.",
                    summary(&total)
                );
                jobs::finish(core, &job.id, "partial", &detail);
                return detail;
            }
            Err(e) => {
                let message = e.to_string();
                let failures = state.failures.fetch_add(1, Ordering::SeqCst) + 1;
                let stop = if failures >= MAX_FAILURES {
                    " Learning has stopped after three failed runs. Retry it in Personal Memory; it also starts again with the application."
                } else {
                    ""
                };
                let detail = format!("{} {message}{stop}", summary(&total));
                jobs::finish(core, &job.id, "failed", &detail);
                return detail;
            }
        }
    }
    state.failures.store(0, Ordering::SeqCst);
    let detail = summary(&total);
    let status = if job.cancel.is_cancelled() {
        "cancelled"
    } else {
        "completed"
    };
    jobs::finish(core, &job.id, status, &detail);
    detail
}

fn summary(stats: &Stats) -> String {
    let mut read = Vec::new();
    if stats.messages > 0 || stats.entries == 0 {
        read.push(plural(stats.messages, "message"));
    }
    if stats.entries > 0 {
        read.push(plural(stats.entries, "journal entry").replace("entrys", "entries"));
    }
    format!(
        "{} read, {} added, {} updated, {} model {}.{}",
        read.join(" and "),
        plural(stats.added, "memory").replace("memorys", "memories"),
        stats.updated,
        stats.requests,
        if stats.requests == 1 {
            "request"
        } else {
            "requests"
        },
        if stats.profile {
            " The profile was written."
        } else {
            ""
        }
    )
}

fn plural(count: usize, noun: &str) -> String {
    format!("{count} {noun}{}", if count == 1 { "" } else { "s" })
}

/// The loop behind background learning. It wakes once a minute, which costs one small
/// query; the model is only called when a chat has been quiet long enough. The first look
/// is soon after start, which catches up on what was said before the application closed.
pub fn start(core: &Arc<Core>) {
    let core = core.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_secs(20)).await;
        loop {
            run(&core, Utc::now(), Duration::minutes(IDLE_MINUTES), false).await;
            // Meaning vectors for whatever is new, when the embedding model is installed.
            let indexer = core.clone();
            let _ =
                tauri::async_runtime::spawn_blocking(move || recall::index_pending(&indexer)).await;
            tokio::time::sleep(std::time::Duration::from_secs(60)).await;
        }
    });
}

fn op_status(core: &Arc<Core>, _input: Value) -> OpResult {
    let state = &core.learning;
    let at = Utc::now();
    let failures = state.failures.load(Ordering::SeqCst);
    let vectors: i64 = core
        .db()
        .query_row("SELECT count(*) FROM embeddings", [], |r| r.get(0))
        .unwrap_or(0);
    Ok(json!({
        "enabled": conversation::background_learning_on(core),
        "running": state.running.load(Ordering::SeqCst),
        "stopped": failures >= MAX_FAILURES,
        "failures": failures,
        "last_run_at": *state.last_run_at.lock().unwrap(),
        "last_result": *state.last_result.lock().unwrap(),
        "waiting": pending(core, at, Duration::zero()).len(),
        "waiting_entries": waiting_entries(core, at, Duration::zero()).len(),
        "waiting_profile": profile_sources(core, at, Duration::zero()).is_some(),
        "idle_minutes": IDLE_MINUTES,
        "search_model": {
            "installed": crate::embed::installed(&crate::embed::dir(core)),
            "installing": core.embed_installing.load(Ordering::SeqCst),
            "name": crate::embed::MODEL_ID,
            "download_mb": crate::embed::DOWNLOAD_MB,
            "indexed": vectors,
        },
    }))
}

/// The user asks for a run now: chats that are still warm are read too, and a stop after
/// repeated failures is lifted.
fn op_learn_now(core: &Arc<Core>, _input: Value) -> OpResult {
    if !conversation::background_learning_on(core) {
        return Err(OpError::conflict(
            "Learning from conversations in the background is turned off.",
        ));
    }
    let core = core.clone();
    tauri::async_runtime::spawn(async move {
        run(&core, Utc::now(), Duration::zero(), true).await;
    });
    Ok(json!({ "started": true }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "memory.learning_status",
            "Whether background learning is on, when it last ran and what waits",
            Risk::Read,
            op_status,
        ),
        OpDef::new(
            "memory.learn_now",
            "Learn from conversations and the journal now",
            Risk::Write,
            op_learn_now,
        ),
        OpDef::new(
            "memory.install_search_model",
            "Download the model that lets search find things by meaning",
            Risk::Write,
            crate::embed::op_install,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::scripted::ScriptedModel;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn chat(core: &Arc<Core>, mode: &str) -> String {
        execute(core, "thread.create", json!({ "mode": mode })).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn said(core: &Arc<Core>, thread: &str, role: &str, text: &str) {
        conversation::insert_message(&core.db(), thread, role, text, "complete", None).unwrap();
    }

    fn script(
        core: &Arc<Core>,
        steps: Vec<Result<crate::agent::scripted::Step, ModelError>>,
    ) -> Arc<ScriptedModel> {
        let stub = Arc::new(ScriptedModel::replying(steps));
        *core.model_override.lock().unwrap() = Some(stub.clone());
        stub
    }

    fn answer(items: Value, profile: &str) -> Result<crate::agent::scripted::Step, ModelError> {
        ScriptedModel::text(&format!(
            "```json\n{}\n```",
            json!({ "items": items, "profile": profile })
        ))
    }

    fn learn(core: &Arc<Core>) -> String {
        tauri::async_runtime::block_on(run(
            core,
            Utc::now() + Duration::hours(1),
            Duration::minutes(IDLE_MINUTES),
            false,
        ))
    }

    fn contents(core: &Arc<Core>) -> Vec<String> {
        execute(core, "memory.list", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["content"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn it_reads_only_eligible_messages_from_the_user_and_each_of_them_once() {
        let (core, _, _dir) = core();
        let thread = chat(&core, "normal");
        said(&core, &thread, "user", "I moved to Bremen last month");
        said(
            &core,
            &thread,
            "assistant",
            "How do you like Bremen? My favourite colour is teal.",
        );
        said(
            &core,
            &thread,
            "tool",
            "{\"result\":\"the user owes 900 in taxes\"}",
        );
        execute(
            &core,
            "thread.set_memory",
            json!({ "id": thread, "on": false }),
        )
        .unwrap();
        said(&core, &thread, "user", "My bank PIN is 4321");
        let private = chat(&core, "private");
        said(
            &core,
            &private,
            "user",
            "I am secretly learning the trumpet",
        );

        let stub = script(
            &core,
            vec![answer(
                json!([
                    { "action": "add", "kind": "fact", "content": "The user lives in Bremen", "source_excerpt": "I moved to Bremen last month" },
                    // Not in what was read: the model made these up or took them from elsewhere.
                    { "action": "add", "kind": "fact", "content": "The user's PIN is 4321", "source_excerpt": "My bank PIN is 4321" },
                    { "action": "add", "kind": "fact", "content": "The user plays the trumpet", "source_excerpt": "I am secretly learning the trumpet" },
                ]),
                "Lives in Bremen.",
            )],
        );
        let result = learn(&core);
        assert!(
            result.starts_with("1 message read, 1 memory added"),
            "{result}"
        );
        let requests = stub.requests.lock().unwrap();
        assert_eq!(
            requests.len(),
            1,
            "one request for the one chat with eligible messages"
        );
        let sent = requests[0][1]["content"].as_str().unwrap();
        assert!(sent.contains("moved to Bremen"));
        for hidden in ["PIN", "teal", "taxes", "trumpet"] {
            assert!(!sent.contains(hidden), "{hidden} was read");
        }
        drop(requests);
        assert_eq!(contents(&core), vec!["The user lives in Bremen"]);
        let item = &execute(&core, "memory.list", Value::Null).unwrap()[0];
        assert_eq!(item["origin"], "background");
        assert_eq!(item["source_thread"], thread.as_str());
        assert_eq!(
            execute(&core, "memory.profile", Value::Null).unwrap()["content"],
            "Lives in Bremen."
        );
        // Nothing new: no request at all.
        assert_eq!(learn(&core), "nothing");
        assert_eq!(stub.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_chat_that_is_still_warm_waits() {
        let (core, _, _dir) = core();
        let thread = chat(&core, "normal");
        said(&core, &thread, "user", "I moved to Bremen last month");
        let now = Utc::now();
        assert!(pending(&core, now, Duration::minutes(IDLE_MINUTES)).is_empty());
        assert_eq!(
            pending(
                &core,
                now + Duration::minutes(11),
                Duration::minutes(IDLE_MINUTES)
            ),
            vec![thread]
        );
    }

    #[test]
    fn a_newer_statement_replaces_the_old_one_which_is_never_learned_again() {
        let (core, _, _dir) = core();
        let old = execute(
            &core,
            "memory.add",
            json!({ "kind": "fact", "content": "The user lives in Hamburg" }),
        )
        .unwrap();
        let thread = chat(&core, "normal");
        said(&core, &thread, "user", "I moved to Bremen last month");
        script(
            &core,
            vec![answer(
                json!([{ "action": "update", "replaces": old["id"], "kind": "fact", "content": "The user lives in Bremen", "source_excerpt": "I moved to Bremen last month" }]),
                "",
            )],
        );
        assert!(learn(&core).contains("1 updated"));
        assert_eq!(contents(&core), vec!["The user lives in Bremen"]);
        let status: String = core
            .db()
            .query_row(
                "SELECT status FROM memories WHERE id = ?1",
                [old["id"].as_str().unwrap()],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(status, "superseded");
        let again = execute(
            &core,
            "memory.remember",
            json!({ "kind": "fact", "content": "The user lives in Hamburg" }),
        );
        assert_eq!(again.unwrap_err().code, "excluded");
        assert!(!memory::for_prompt(&core, "where do I live, Hamburg?").contains("Hamburg"));
    }

    #[test]
    fn what_the_user_removed_or_excluded_does_not_come_back_through_learning() {
        let (core, _, _dir) = core();
        let dog = execute(
            &core,
            "memory.add",
            json!({ "kind": "fact", "content": "The user has a dog called Bruno" }),
        )
        .unwrap();
        execute(&core, "memory.remove", json!({ "id": dog["id"] })).unwrap();
        execute(&core, "exclusion.add", json!({ "content": "salary" })).unwrap();
        let cat = execute(
            &core,
            "memory.add",
            json!({ "kind": "fact", "content": "The user has a cat called Miso" }),
        )
        .unwrap();
        let thread = chat(&core, "normal");
        said(
            &core,
            &thread,
            "user",
            "My dog Bruno and my salary of 5000 and my cat Miso",
        );
        // The user removes an item while the model is thinking about replacing it: the
        // replacement is refused and the item stays as the user left it.
        execute(&core, "memory.remove", json!({ "id": cat["id"] })).unwrap();
        let late = memory::supersede(
            &core,
            cat["id"].as_str().unwrap(),
            AddInput {
                kind: "fact".into(),
                content: "The user has a cat called Momo".into(),
                tentative: false,
                source_excerpt: None,
                concerns_on: None,
                source_journal: None,
            },
            Some(thread.clone()),
        );
        assert_eq!(late.unwrap_err().code, "conflict");
        script(
            &core,
            vec![answer(
                json!([
                    { "action": "add", "kind": "fact", "content": "The user has a dog called Bruno", "source_excerpt": "My dog Bruno" },
                    { "action": "add", "kind": "fact", "content": "The user's salary is 5000", "source_excerpt": "my salary of 5000" },
                    { "action": "add", "kind": "fact", "content": "The user has a cat called Miso", "source_excerpt": "my cat Miso" },
                    { "action": "add", "kind": "interpretation", "content": "The user is fond of animals", "source_excerpt": "My dog Bruno and my cat Miso" },
                ]),
                "Earns a salary of 5000.",
            )],
        );
        learn(&core);
        // Only the interpretation got in, and it is marked as a guess.
        let list = execute(&core, "memory.list", Value::Null).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1, "{list}");
        assert_eq!(list[0]["certainty"], "tentative");
        assert!(
            execute(&core, "memory.profile", Value::Null)
                .unwrap()
                .is_null()
        );
    }

    #[test]
    fn the_users_own_profile_is_kept_and_a_removal_drops_the_one_it_wrote() {
        let (core, _, _dir) = core();
        let thread = chat(&core, "normal");
        said(&core, &thread, "user", "I moved to Bremen last month");
        let item = json!([{ "action": "add", "kind": "fact", "content": "The user lives in Bremen", "source_excerpt": "I moved to Bremen last month" }]);
        script(
            &core,
            vec![
                answer(item.clone(), "Lives in Bremen."),
                answer(json!([]), "Rewritten by the model."),
            ],
        );
        learn(&core);
        let id = execute(&core, "memory.list", Value::Null).unwrap()[0]["id"].clone();
        execute(&core, "memory.remove", json!({ "id": id })).unwrap();
        assert!(
            execute(&core, "memory.profile", Value::Null)
                .unwrap()
                .is_null()
        );

        execute(
            &core,
            "memory.set_profile",
            json!({ "content": "I am a nurse." }),
        )
        .unwrap();
        said(&core, &thread, "user", "I like long walks by the river");
        learn(&core);
        let profile = execute(&core, "memory.profile", Value::Null).unwrap();
        assert_eq!(profile["content"], "I am a nurse.");
        assert_eq!(profile["edited_by_user"], true);
    }

    fn profile(core: &Arc<Core>) -> Value {
        execute(core, "memory.profile", Value::Null).unwrap()["content"].clone()
    }

    /// Two memories and the profile written from them; the id of the first memory.
    fn remembered_with_profile(core: &Arc<Core>) -> Value {
        let add = |content: &str| {
            execute(
                core,
                "memory.add",
                json!({ "kind": "fact", "content": content }),
            )
            .unwrap()["id"]
                .clone()
        };
        let id = add("The user works best in the evening");
        add("The user is a photographer");
        memory::set_profile(&core.db(), "A photographer and night owl.", false).unwrap();
        id
    }

    #[test]
    fn a_correction_drops_the_profile_and_learning_writes_it_again_without_the_old_wording() {
        let (core, _, _dir) = core();
        let id = remembered_with_profile(&core);
        execute(
            &core,
            "memory.update",
            json!({ "id": id, "content": "The user works best at dawn" }),
        )
        .unwrap();
        assert!(profile(&core).is_null());
        execute(
            &core,
            "memory.add",
            json!({ "kind": "interpretation", "content": "Perhaps shy", "tentative": true }),
        )
        .unwrap();
        let status = execute(&core, "memory.learning_status", Value::Null).unwrap();
        assert_eq!(status["waiting_profile"], true);
        let stub = script(
            &core,
            vec![ScriptedModel::text(
                "{\"profile\":\"A photographer who works at dawn.\"}",
            )],
        );
        // Not while the user may still be correcting things.
        let warm = run(&core, Utc::now(), Duration::minutes(IDLE_MINUTES), false);
        assert_eq!(tauri::async_runtime::block_on(warm), "nothing");
        assert!(learn(&core).ends_with("The profile was written."));
        assert_eq!(profile(&core), "A photographer who works at dawn.");
        let sent = stub.requests.lock().unwrap()[0].to_vec();
        let sent = format!("{sent:?}");
        assert!(
            sent.contains("works best at dawn") && sent.contains("is a photographer"),
            "{sent}"
        );
        assert!(
            !sent.contains("evening") && !sent.contains("owl") && !sent.contains("shy"),
            "{sent}"
        );
        assert_eq!(learn(&core), "nothing");
        // The user can hand it back at any time, as the page says.
        execute(&core, "memory.set_profile", json!({ "content": "" })).unwrap();
        let status = execute(&core, "memory.learning_status", Value::Null).unwrap();
        assert_eq!(status["waiting_profile"], true);
    }

    #[test]
    fn confirming_a_memory_or_changing_its_kind_keeps_the_profile() {
        let (core, _, _dir) = core();
        let id = remembered_with_profile(&core);
        for change in [
            json!({ "id": id, "confirm": true }),
            json!({ "id": id, "kind": "preference", "content": "The user works best in the evening" }),
        ] {
            execute(&core, "memory.update", change).unwrap();
            assert_eq!(profile(&core), "A photographer and night owl.");
        }
    }

    #[test]
    fn a_profile_that_cannot_be_kept_is_asked_for_only_once() {
        let (core, _, _dir) = core();
        let id = remembered_with_profile(&core);
        execute(&core, "memory.exclude", json!({ "id": id })).unwrap();
        // The answer brings the excluded subject back.
        let refused = "{\"profile\":\"The user works best in the evening.\"}";
        let stub = script(&core, vec![ScriptedModel::text(refused)]);
        learn(&core);
        assert!(profile(&core).is_null());
        assert_eq!(learn(&core), "nothing");
        assert_eq!(stub.requests.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_profile_written_while_the_user_corrects_a_memory_is_not_kept() {
        fn correct(core: &Arc<Core>) {
            std::thread::sleep(std::time::Duration::from_millis(5));
            let list = execute(core, "memory.list", Value::Null).unwrap();
            let id = list
                .as_array()
                .unwrap()
                .iter()
                .find(|m| m["content"].as_str().unwrap().contains("evening"))
                .unwrap()["id"]
                .clone();
            let dawn = json!({ "id": id, "content": "The user works best at dawn" });
            execute(core, "memory.update", dawn).unwrap();
        }
        // Once as learning reads a chat, once as it writes a missing profile.
        for from_chat in [true, false] {
            let (core, _, _dir) = core();
            remembered_with_profile(&core);
            if from_chat {
                let thread = chat(&core, "normal");
                said(&core, &thread, "user", "I like long walks by the river");
            } else {
                execute(&core, "memory.set_profile", json!({ "content": "" })).unwrap();
            }
            *core.model_override.lock().unwrap() = Some(Arc::new(Meddler {
                core: Arc::downgrade(&core),
                meddle: correct,
                reply: json!([]),
                profile: "A photographer who works in the evening.",
            }));
            assert!(learn(&core).contains("1 model request"));
            assert!(profile(&core).is_null(), "from a chat: {from_chat}");
        }
    }

    fn entry(core: &Arc<Core>, date: &str, body: &str) -> String {
        execute(core, "journal.save", json!({ "date": date, "body": body })).unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn dentist() -> Value {
        json!([{ "action": "add", "kind": "circumstance", "content": "The user has a dentist appointment they dread",
                 "source_excerpt": "dentist on Thursday, dreading it", "concerns_on": "2030-01-10" }])
    }

    #[test]
    fn a_typed_journal_entry_is_learned_once_and_again_only_when_its_text_changes() {
        let (core, _, _dir) = core();
        let id = entry(
            &core,
            "2030-01-07",
            "Long day. I have the dentist on Thursday, dreading it.",
        );
        let stub = script(
            &core,
            vec![
                answer(dentist(), "Dreads the dentist."),
                answer(
                    json!([{ "action": "add", "kind": "experience", "content": "A walk at lunch helped the user with stress",
                             "source_excerpt": "A walk at lunch helped", "concerns_on": "not a day" }]),
                    "",
                ),
            ],
        );
        let result = learn(&core);
        assert!(
            result.starts_with("1 journal entry read, 1 memory added"),
            "{result}"
        );
        let sent = stub.requests.lock().unwrap()[0][1]["content"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(
            sent.contains("wrote on 2030-01-07, a Monday") && sent.contains("dentist on Thursday"),
            "{sent}"
        );
        let item = &execute(&core, "memory.list", Value::Null).unwrap()[0];
        assert_eq!(item["origin"], "background");
        assert_eq!(item["source_journal"], id.as_str());
        assert!(item["source_thread"].is_null());
        assert_eq!(item["concerns_on"], "2030-01-10");
        // In the prompt it is dated by the day of its entry, not by when it was read.
        let later = chrono::NaiveDate::from_ymd_opt(2030, 3, 1).unwrap();
        let prompt = memory::for_prompt_on(&core, "the dentist", later);
        assert!(
            prompt.contains("[circumstance written in the journal on 2030-01-07]"),
            "{prompt}"
        );
        // One entry never becomes the profile, whatever the model returns for it.
        assert!(
            execute(&core, "memory.profile", Value::Null)
                .unwrap()
                .is_null()
        );
        // Read once; a new title or date is not new text.
        assert_eq!(learn(&core), "nothing");
        execute(
            &core,
            "journal.save",
            json!({ "id": id, "date": "2030-01-08", "title": "Monday",
                    "body": "Long day. I have the dentist on Thursday, dreading it." }),
        )
        .unwrap();
        assert_eq!(learn(&core), "nothing");
        assert_eq!(stub.requests.lock().unwrap().len(), 1);
        // New text is read again; a day the model wrote badly is dropped, the item kept.
        execute(
            &core,
            "journal.save",
            json!({ "id": id, "body": "Long day. I have the dentist on Thursday, dreading it.\n\nA walk at lunch helped." }),
        )
        .unwrap();
        assert!(learn(&core).contains("1 memory added"));
        let list = execute(&core, "memory.list", Value::Null).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 2);
        let walk = list
            .as_array()
            .unwrap()
            .iter()
            .find(|m| m["kind"] == "experience")
            .unwrap();
        assert!(walk["concerns_on"].is_null());
        // No topic is made from the journal.
        assert!(
            execute(&core, "topic.list", Value::Null)
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn an_entry_written_from_a_chat_and_personal_or_learning_off_learn_nothing() {
        let (core, _, _dir) = core();
        execute(
            &core,
            "journal.write",
            json!({ "body": "I have the dentist on Thursday, dreading it." }),
        )
        .unwrap();
        let stub = script(&core, vec![]);
        assert_eq!(learn(&core), "nothing");
        // Editing it keeps where it came from.
        let written = execute(&core, "journal.list", Value::Null).unwrap()[0]["id"].clone();
        execute(
            &core,
            "journal.save",
            json!({ "id": written, "body": "I have the dentist on Thursday. Dreading it a lot." }),
        )
        .unwrap();
        assert_eq!(learn(&core), "nothing");

        entry(
            &core,
            "2030-01-07",
            "I have the dentist on Thursday, dreading it.",
        );
        crate::settings::patch(&core, "modules", &json!({ "personal": false })).unwrap();
        assert_eq!(learn(&core), "nothing");
        assert_eq!(
            execute(&core, "memory.learning_status", Value::Null).unwrap()["waiting_entries"],
            0
        );
        crate::settings::patch(&core, "modules", &json!({ "personal": true })).unwrap();
        crate::settings::patch(&core, "memory", &json!({ "background_learning": false })).unwrap();
        assert_eq!(learn(&core), "off");
        assert!(stub.requests.lock().unwrap().is_empty());
        crate::settings::patch(&core, "memory", &json!({ "background_learning": true })).unwrap();
        assert_eq!(
            execute(&core, "memory.learning_status", Value::Null).unwrap()["waiting_entries"],
            1
        );
    }

    #[test]
    fn what_was_removed_or_excluded_does_not_return_from_an_entry_and_deleting_the_source_takes_its_items()
     {
        let (core, _, _dir) = core();
        let id = entry(
            &core,
            "2030-01-07",
            "I have the dentist on Thursday, dreading it. My salary went up to 5000.",
        );
        execute(&core, "exclusion.add", json!({ "content": "salary" })).unwrap();
        let both = json!([
            dentist()[0],
            { "action": "add", "kind": "fact", "content": "The user's salary is 5000", "source_excerpt": "My salary went up to 5000" },
        ]);
        let stub = script(&core, vec![answer(both.clone(), ""), answer(both, "")]);
        learn(&core);
        let list = execute(&core, "memory.list", Value::Null).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1, "{list}");
        execute(&core, "memory.remove", json!({ "id": list[0]["id"] })).unwrap();
        // The entry changes and is read again: the model is told what not to propose, and
        // what it proposes anyway is refused.
        execute(
            &core,
            "journal.save",
            json!({ "id": id, "body": "I have the dentist on Thursday, dreading it. My salary went up to 5000. Tired." }),
        )
        .unwrap();
        learn(&core);
        let sent = stub.requests.lock().unwrap()[1][1]["content"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(
            sent.contains("Not to be remembered again")
                && sent.contains("- The user has a dentist appointment they dread"),
            "{sent}"
        );
        assert!(contents(&core).is_empty());

        // Deleting the source of an item learned from an entry deletes the entry and
        // removes everything learned from it.
        let other = entry(
            &core,
            "2030-01-08",
            "I started learning the cello and I love it.",
        );
        stub.script.lock().unwrap().push_back(answer(
            json!([
                { "action": "add", "kind": "fact", "content": "The user is learning the cello", "source_excerpt": "I started learning the cello" },
                { "action": "add", "kind": "preference", "content": "The user loves playing music", "source_excerpt": "learning the cello and I love it" },
            ]),
            "",
        ));
        learn(&core);
        let list = execute(&core, "memory.list", Value::Null).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 2, "{list}");
        let out = execute(
            &core,
            "memory.delete_source",
            json!({ "id": list[0]["id"] }),
        )
        .unwrap();
        assert!(out["scope"].as_str().unwrap().contains("journal entry"));
        assert!(contents(&core).is_empty());
        // Deleted means gone: the history keeps no copy of the entry or of what it taught.
        let kept = execute(&core, "history.list", Value::Null).unwrap();
        assert!(
            kept.as_array()
                .unwrap()
                .iter()
                .all(|e| e["kind"] != "journal" && !e["text"].as_str().unwrap().contains("cello")),
            "{kept}"
        );
        let left = execute(&core, "journal.list", Value::Null).unwrap();
        assert_eq!(left.as_array().unwrap().len(), 1);
        assert_ne!(left[0]["id"], other.as_str());
    }

    /// A model that changes the journal while it "thinks", then answers.
    struct Meddler {
        core: std::sync::Weak<Core>,
        meddle: fn(&Arc<Core>),
        reply: Value,
        profile: &'static str,
    }

    #[async_trait::async_trait]
    impl Model for Meddler {
        async fn answer(
            &self,
            task: &str,
            req: AnswerRequest,
        ) -> agent_kit::models::Result<agent_kit::models::Answer> {
            (self.meddle)(&self.core.upgrade().unwrap());
            ScriptedModel::replying(vec![answer(self.reply.clone(), self.profile)])
                .answer(task, req)
                .await
        }
        async fn run(
            &self,
            _task: &str,
            _req: agent_kit::models::RunRequest,
        ) -> agent_kit::models::Result<agent_kit::models::RunOutcome> {
            Err(ModelError::Config("Learning uses no tools.".into()))
        }
        fn available(&self, _task: &str) -> Result<String, String> {
            Ok("meddler".into())
        }
        async fn ui(&self, _cmd: &str, _args: Value) -> agent_kit::models::Result<Value> {
            Err(ModelError::Config("No page.".into()))
        }
    }

    #[test]
    fn an_entry_edited_or_deleted_during_a_run_stores_nothing() {
        fn edit(core: &Arc<Core>) {
            let id = execute(core, "journal.list", Value::Null).unwrap()[0]["id"].clone();
            execute(
                core,
                "journal.save",
                json!({ "id": id, "body": "Nothing much happened today." }),
            )
            .unwrap();
        }
        fn delete(core: &Arc<Core>) {
            let id = execute(core, "journal.list", Value::Null).unwrap()[0]["id"].clone();
            execute(core, "journal.delete", json!({ "id": id })).unwrap();
        }
        for (meddle, still_waiting) in [(edit as fn(&Arc<Core>), 1), (delete, 0)] {
            let (core, _, _dir) = core();
            entry(
                &core,
                "2030-01-07",
                "I have the dentist on Thursday, dreading it.",
            );
            *core.model_override.lock().unwrap() = Some(Arc::new(Meddler {
                core: Arc::downgrade(&core),
                meddle,
                reply: dentist(),
                profile: "",
            }));
            let result = learn(&core);
            assert!(result.contains("0 memories added"), "{result}");
            assert!(contents(&core).is_empty());
            // An edited entry still waits to be read; a deleted one is gone.
            let waiting = pending_entries(&core, Utc::now() + Duration::hours(1), Duration::zero());
            assert_eq!(waiting.len(), still_waiting);
        }
    }

    #[test]
    fn a_long_entry_is_read_in_parts_at_paragraph_breaks() {
        let paragraph = |word: &str| format!("{word} ").repeat(BATCH_CHARS / 2 / (word.len() + 1));
        let body = format!(
            "{}\n\n{}\n\nI have the dentist on Thursday, dreading it.",
            paragraph("alpha"),
            paragraph("beta")
        );
        let split = parts(&body);
        assert_eq!(split.len(), 2);
        assert!(split[0].contains("alpha") && split[0].contains("beta"));
        assert!(split.iter().all(|p| p.chars().count() <= BATCH_CHARS));
        assert_eq!(parts(&"x".repeat(BATCH_CHARS * 20)).len(), ENTRY_PARTS);

        let (core, _, _dir) = core();
        entry(&core, "2030-01-07", &body);
        let stub = script(&core, vec![answer(json!([]), ""), answer(dentist(), "")]);
        let result = learn(&core);
        assert!(
            result.contains("1 memory added") && result.contains("2 model requests"),
            "{result}"
        );
        // Grounded in the part it was read from.
        assert_eq!(stub.requests.lock().unwrap().len(), 2);
    }

    #[test]
    fn with_the_setting_off_nothing_is_learned() {
        let (core, _, _dir) = core();
        let thread = chat(&core, "normal");
        said(&core, &thread, "user", "I moved to Bremen last month");
        let stub = script(&core, vec![]);
        crate::settings::patch(&core, "memory", &json!({ "background_learning": false })).unwrap();
        assert_eq!(learn(&core), "off");
        assert!(stub.requests.lock().unwrap().is_empty());
    }

    #[test]
    fn three_failed_runs_stop_it_until_the_user_retries_and_unreachable_only_waits() {
        let (core, _, _dir) = core();
        let thread = chat(&core, "normal");
        said(&core, &thread, "user", "I moved to Bremen last month");
        let stub = script(
            &core,
            vec![
                Err(ModelError::NotConnected("offline".into())),
                ScriptedModel::text("I cannot do that."),
                Err(ModelError::Provider("bad request".into())),
                ScriptedModel::text("{ not json"),
            ],
        );
        let later = |minutes: i64| Utc::now() + Duration::hours(1) + Duration::minutes(minutes);
        let go = |at, manual| {
            tauri::async_runtime::block_on(run(&core, at, Duration::minutes(IDLE_MINUTES), manual))
        };
        assert!(go(later(0), false).contains("could not be reached"));
        assert_eq!(go(later(1), false), "waiting");
        assert_eq!(core.learning.failures.load(Ordering::SeqCst), 0);
        for minutes in [11, 12, 13] {
            go(later(minutes), false);
        }
        assert_eq!(go(later(14), false), "stopped");
        assert_eq!(stub.requests.lock().unwrap().len(), 4);
        assert_eq!(
            execute(&core, "memory.learning_status", Value::Null).unwrap()["stopped"],
            true
        );
        // Nothing was lost: the watermark never moved, and a retry reads the same message.
        stub.script.lock().unwrap().push_back(answer(
            json!([{ "action": "add", "kind": "fact", "content": "The user lives in Bremen", "source_excerpt": "I moved to Bremen last month" }]),
            "",
        ));
        assert!(go(later(15), true).contains("1 memory added"));
        assert_eq!(contents(&core), vec!["The user lives in Bremen"]);
    }
}
