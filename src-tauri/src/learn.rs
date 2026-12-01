//! Path 2 of memory: learning from conversations in the background. (Path 1 is the
//! character saving something during a chat, in `memory`.) A while after a chat goes
//! quiet, the model is asked once what in the user's own eligible messages is worth
//! remembering, and the answer is reconciled with what is already remembered.
//!
//! What it may read is decided when a message is sent (`memory_eligible`): only messages
//! of normal chats whose memory switch was on while background learning was on. It reads
//! messages the user wrote and nothing else, so nothing a tool returned, and nothing from
//! a chat with memory off that a search brought into view, can reach memory this way.
//! Everything it stores goes through `memory::add`, the same checks as path 1.

use crate::agent::provider::{ChatProvider, ChatRequest, ProviderError};
use crate::core::{Core, OpError, OpResult, now};
use crate::memory::{self, AddInput};
use crate::ops::{OpDef, Risk};
use crate::{conversation, jobs, recall};
use chrono::{DateTime, Duration, SecondsFormat, Utc};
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
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
    pub requests: usize,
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

const INSTRUCTIONS: &str = "You maintain the long-term memory an assistant keeps about one person, the user. You are given things the user said in a conversation, and what is already remembered about them.

Decide what is worth remembering for future conversations: lasting facts about the user, their preferences, aspirations, significant experiences, and temporary circumstances that will matter for a while. Ignore small talk, questions, requests made to the assistant, and anything about tasks, timers or reminders. Use only what the user said themselves; never guess or infer. Most conversations contain nothing worth remembering: then return no items.

Reply with JSON only, in this form:
{\"items\":[{\"action\":\"add\",\"kind\":\"fact\",\"content\":\"One short sentence about the user, in the third person.\",\"source_excerpt\":\"The user's own words it is based on.\"}],\"profile\":\"\"}

- action is \"add\" for something new, or \"update\" when the user said something that changes an item already remembered (they moved, changed jobs, changed their mind). For \"update\" give \"replaces\": the id of that item.
- kind is one of: fact, preference, aspiration, experience, circumstance.
- Do not add what is already remembered.
- profile is at most 80 words describing who the user is, written from everything remembered including the new items. Write it when there is no current profile and something is remembered, or when the new items change it; otherwise leave it empty to keep the current profile.";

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
}

/// Reads the model's answer: the JSON object in it, whatever surrounds it.
fn parse_proposal(text: &str) -> Result<Proposal, String> {
    let (Some(start), Some(end)) = (text.find('{'), text.rfind('}')) else {
        return Err("The model's answer contained no JSON.".into());
    };
    serde_json::from_str(&text[start..=end])
        .map_err(|e| format!("The model's answer was not the expected JSON: {e}"))
}

/// Learns from the next batch of one chat. The watermark moves only after the batch was
/// applied, so a run that fails or is interrupted reads the same messages again.
async fn learn_thread(
    core: &Arc<Core>,
    provider: &Arc<dyn ChatProvider>,
    thread_id: &str,
    cancel: &CancellationToken,
) -> Result<Stats, ProviderError> {
    let messages = batch(core, thread_id);
    let Some(&(last_seq, _)) = messages.last() else {
        return Ok(Stats::default());
    };
    let said: String = messages
        .iter()
        .map(|(_, text)| format!("- {}", text.replace('\n', " ")))
        .collect::<Vec<_>>()
        .join("\n");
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
    let request = ChatRequest {
        messages: vec![
            json!({ "role": "system", "content": INSTRUCTIONS }),
            json!({ "role": "user", "content": format!(
                "Already remembered:\n{remembered}\n\nCurrent profile:\n{}\n\nWhat the user said:\n{said}",
                if profile.is_empty() { "(none)" } else { &profile }
            ) }),
        ],
        tools: Vec::new(),
    };
    let mut sink = |_: &str| {};
    let outcome = provider.stream(request, &mut sink, cancel.clone()).await?;
    let proposal = parse_proposal(&outcome.text).map_err(ProviderError::Rejected)?;

    let mut stats = Stats {
        messages: messages.len(),
        requests: 1,
        ..Stats::default()
    };
    // The chat may have been deleted while the model was thinking.
    if conversation::flags(&core.db(), thread_id).is_err() {
        return Ok(stats);
    }
    for item in proposal.items {
        // Grounded in what the user said in this batch, or not stored: the model is given
        // existing memories too and must not turn them, or anything it made up, into new ones.
        if item.content.trim().is_empty() || memory::similarity(&item.source_excerpt, &said) < 0.6 {
            stats.skipped += 1;
            continue;
        }
        let input = AddInput {
            kind: item.kind,
            content: item.content,
            tentative: false,
            source_excerpt: Some(item.source_excerpt),
        };
        let thread = Some(thread_id.to_string());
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
    {
        let conn = core.db();
        let text = proposal.profile.trim();
        let excluded = memory::excluded_subjects(&conn).unwrap_or_default();
        if !text.is_empty()
            && text.chars().count() <= PROFILE_CHARS
            && !excluded
                .iter()
                .any(|subject| memory::similarity(text, subject) >= 0.6)
        {
            let _ = memory::set_profile(&conn, text, false);
        }
        let _ = conn.execute(
            "INSERT INTO memory_watermarks(thread_id, seq, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(thread_id) DO UPDATE SET seq = excluded.seq, updated_at = excluded.updated_at",
            (thread_id, last_seq, now()),
        );
    }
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
    let threads = pending(core, at, idle);
    if threads.is_empty() {
        return "nothing".into();
    }
    if state.running.swap(true, Ordering::SeqCst) {
        return "running".into();
    }
    let result = run_threads(core, at, threads).await;
    state.running.store(false, Ordering::SeqCst);
    *state.last_run_at.lock().unwrap() = Some(now());
    *state.last_result.lock().unwrap() = Some(result.clone());
    core.emit("memory.learning", json!({}));
    result
}

async fn run_threads(core: &Arc<Core>, at: DateTime<Utc>, threads: Vec<String>) -> String {
    let state = &core.learning;
    let provider = match crate::agent::resolve_provider(core) {
        Ok(provider) => provider,
        // No model configured: nothing to do and nothing to report.
        Err(reason) => return reason,
    };
    let job = jobs::start(
        core,
        "memory.learn",
        "Learn from conversations",
        Some("P11"),
    );
    let mut total = Stats::default();
    for (index, thread_id) in threads.iter().enumerate() {
        if job.cancel.is_cancelled() {
            break;
        }
        jobs::progress(
            core,
            &job.id,
            Some(index as f64 / threads.len() as f64),
            &format!("Conversation {} of {}", index + 1, threads.len()),
        );
        match learn_thread(core, &provider, thread_id, &job.cancel).await {
            Ok(stats) => {
                total.messages += stats.messages;
                total.added += stats.added;
                total.updated += stats.updated;
                total.skipped += stats.skipped;
                total.requests += stats.requests;
            }
            Err(ProviderError::Cancelled) => break,
            // Unreachable is not a failure of learning: wait and try again later.
            Err(ProviderError::Unavailable(_)) => {
                *state.wait_until.lock().unwrap() =
                    Some(at + Duration::minutes(UNREACHABLE_WAIT_MINUTES));
                let detail = format!(
                    "{} The AI provider could not be reached. It will try again in {UNREACHABLE_WAIT_MINUTES} minutes.",
                    summary(&total)
                );
                jobs::finish(core, &job.id, "partial", &detail);
                return detail;
            }
            Err(ProviderError::Rejected(message)) => {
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
    format!(
        "{} read, {} added, {} updated, {} model {}.",
        plural(stats.messages, "message"),
        plural(stats.added, "memory").replace("memorys", "memories"),
        stats.updated,
        stats.requests,
        if stats.requests == 1 {
            "request"
        } else {
            "requests"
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
            "Learn from conversations now",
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
    use crate::agent::provider::StubProvider;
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
        steps: Vec<Result<crate::agent::provider::ChatOutcome, ProviderError>>,
    ) -> Arc<StubProvider> {
        let stub = Arc::new(StubProvider::replying(steps));
        *core.provider_override.lock().unwrap() = Some(stub.clone());
        stub
    }

    fn answer(
        items: Value,
        profile: &str,
    ) -> Result<crate::agent::provider::ChatOutcome, ProviderError> {
        StubProvider::text(&format!(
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

    #[test]
    fn with_the_setting_or_the_module_off_nothing_is_learned() {
        let (core, _, _dir) = core();
        let thread = chat(&core, "normal");
        said(&core, &thread, "user", "I moved to Bremen last month");
        let stub = script(&core, vec![]);
        crate::settings::patch(&core, "memory", &json!({ "background_learning": false })).unwrap();
        assert_eq!(learn(&core), "off");
        crate::settings::patch(&core, "memory", &json!({ "background_learning": true })).unwrap();
        crate::settings::patch(&core, "modules", &json!({ "memory": false })).unwrap();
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
                Err(ProviderError::Unavailable("offline".into())),
                StubProvider::text("I cannot do that."),
                Err(ProviderError::Rejected("bad request".into())),
                StubProvider::text("{ not json"),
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
