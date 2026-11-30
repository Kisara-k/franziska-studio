//! Focus sessions and the timer. The deadline and pause state are stored; remaining time
//! is derived from them and the clock, so sleep, restart and a missed deadline all have a
//! defined outcome. At most one session is running or paused.

use super::notifications::{self, Intent};
use crate::core::{Core, OpError, OpResult, new_id, parse};
use crate::ops::{OpDef, Risk};
use chrono::{DateTime, Duration, SecondsFormat, Utc};
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

fn ts(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn parse_ts(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

const COLUMNS: &str = "s.id, s.task_id, s.label, s.planned_ms, s.status, s.started_at, s.ends_at, s.remaining_ms, s.focused_ms, s.resumed_at, s.revision, s.finished_at, t.title";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?, "task_id": r.get::<_, Option<String>>(1)?,
        "label": r.get::<_, String>(2)?, "planned_ms": r.get::<_, i64>(3)?,
        "status": r.get::<_, String>(4)?, "started_at": r.get::<_, String>(5)?,
        "ends_at": r.get::<_, Option<String>>(6)?, "remaining_ms": r.get::<_, Option<i64>>(7)?,
        "focused_ms": r.get::<_, i64>(8)?, "resumed_at": r.get::<_, Option<String>>(9)?,
        "revision": r.get::<_, i64>(10)?, "finished_at": r.get::<_, Option<String>>(11)?,
        "task_title": r.get::<_, Option<String>>(12)?,
    }))
}

/// The running or paused session, with the remaining time derived for `at`.
pub fn current(conn: &Connection, at: DateTime<Utc>) -> Result<Option<Value>, OpError> {
    let found = conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM focus_sessions s LEFT JOIN tasks t ON t.id = s.task_id WHERE s.status IN ('running', 'paused') LIMIT 1"),
            [],
            row,
        )
        .optional()?;
    Ok(found.map(|mut session| {
        if session["status"] == "running" {
            let ends = session["ends_at"].as_str().and_then(parse_ts).unwrap_or(at);
            session["remaining_ms"] = json!((ends - at).num_milliseconds().max(0));
        }
        session
    }))
}

fn by_id(conn: &Connection, id: &str) -> Result<Value, OpError> {
    Ok(conn.query_row(
        &format!("SELECT {COLUMNS} FROM focus_sessions s LEFT JOIN tasks t ON t.id = s.task_id WHERE s.id = ?1"),
        [id],
        row,
    )?)
}

fn changed(core: &Core, id: &str) {
    core.emit("focus.changed", json!({ "id": id }));
    core.wake_scheduler();
}

#[derive(Deserialize)]
struct StartInput {
    minutes: f64,
    task_id: Option<String>,
    #[serde(default)]
    label: String,
}

fn start(core: &Arc<Core>, input: StartInput, at: DateTime<Utc>) -> OpResult {
    if !(input.minutes > 0.0 && input.minutes <= 600.0) {
        return Err(OpError::invalid(
            "A session lasts between 1 and 600 minutes",
        ));
    }
    let id = new_id();
    {
        let conn = core.db();
        if let Some(active) = current(&conn, at)? {
            return Err(OpError::conflict(format!(
                "A focus session is already {}. Stop it before starting another.",
                active["status"].as_str().unwrap_or("active")
            )));
        }
        if let Some(task) = &input.task_id {
            super::tasks::get(&conn, task)?;
        }
        let planned = (input.minutes * 60_000.0) as i64;
        conn.execute(
            "INSERT INTO focus_sessions(id, task_id, label, planned_ms, status, started_at, ends_at, resumed_at)
             VALUES (?1, ?2, ?3, ?4, 'running', ?5, ?6, ?5)",
            (&id, &input.task_id, input.label.trim(), planned, ts(at), ts(at + Duration::milliseconds(planned))),
        )?;
    }
    changed(core, &id);
    Ok(current(&core.db(), at)?.unwrap_or(Value::Null))
}

fn active(conn: &Connection, at: DateTime<Utc>) -> Result<Value, OpError> {
    current(conn, at)?
        .ok_or_else(|| OpError::new("no_session", "No focus session is running or paused."))
}

fn pause(core: &Arc<Core>, at: DateTime<Utc>) -> OpResult {
    let id = {
        let conn = core.db();
        let session = active(&conn, at)?;
        if session["status"] != "running" {
            return Err(OpError::conflict("The session is already paused."));
        }
        let id = session["id"].as_str().unwrap_or_default().to_string();
        let stretch = session["resumed_at"]
            .as_str()
            .and_then(parse_ts)
            .map(|r| (at - r).num_milliseconds().max(0))
            .unwrap_or(0);
        conn.execute(
            "UPDATE focus_sessions SET status = 'paused', remaining_ms = ?2, ends_at = NULL, resumed_at = NULL,
                    focused_ms = focused_ms + ?3, revision = revision + 1 WHERE id = ?1",
            (&id, session["remaining_ms"].as_i64().unwrap_or(0), stretch),
        )?;
        id
    };
    changed(core, &id);
    Ok(current(&core.db(), at)?.unwrap_or(Value::Null))
}

fn resume(core: &Arc<Core>, at: DateTime<Utc>) -> OpResult {
    let id = {
        let conn = core.db();
        let session = active(&conn, at)?;
        if session["status"] != "paused" {
            return Err(OpError::conflict("The session is already running."));
        }
        let id = session["id"].as_str().unwrap_or_default().to_string();
        let remaining = session["remaining_ms"].as_i64().unwrap_or(0);
        conn.execute(
            "UPDATE focus_sessions SET status = 'running', ends_at = ?2, remaining_ms = NULL, resumed_at = ?3,
                    revision = revision + 1 WHERE id = ?1",
            (&id, ts(at + Duration::milliseconds(remaining)), ts(at)),
        )?;
        id
    };
    changed(core, &id);
    Ok(current(&core.db(), at)?.unwrap_or(Value::Null))
}

fn stop(core: &Arc<Core>, at: DateTime<Utc>) -> OpResult {
    let id = {
        let conn = core.db();
        let session = active(&conn, at)?;
        let id = session["id"].as_str().unwrap_or_default().to_string();
        let stretch = session["resumed_at"]
            .as_str()
            .and_then(parse_ts)
            .map(|r| (at - r).num_milliseconds().max(0))
            .unwrap_or(0);
        conn.execute(
            "UPDATE focus_sessions SET status = 'stopped', focused_ms = focused_ms + ?2, ends_at = NULL,
                    remaining_ms = NULL, resumed_at = NULL, finished_at = ?3, revision = revision + 1 WHERE id = ?1",
            (&id, stretch, ts(at)),
        )?;
        id
    };
    changed(core, &id);
    by_id(&core.db(), &id)
}

/// Stops the session if one is running or paused. Used when the Focus module is turned off.
pub fn stop_if_active(core: &Arc<Core>, at: DateTime<Utc>) -> Result<(), OpError> {
    let exists = current(&core.db(), at)?.is_some();
    if exists {
        stop(core, at)?;
    }
    Ok(())
}

/// Finalizes a running session whose deadline has passed. The completion and its
/// notification record are written together, once: a session that was paused, stopped or
/// already completed is no longer `running` and is left alone. Returns notification ids.
pub fn complete_due(core: &Core, at: DateTime<Utc>) -> Result<Vec<String>, OpError> {
    let mut notices = Vec::new();
    let mut finished = Vec::new();
    {
        let mut conn = core.db();
        let due: Vec<(String, String, String, i64, Option<String>, i64)> = {
            let mut stmt = conn.prepare(
                "SELECT s.id, s.ends_at, coalesce(s.resumed_at, s.started_at), s.planned_ms, t.title, s.revision
                 FROM focus_sessions s LEFT JOIN tasks t ON t.id = s.task_id
                 WHERE s.status = 'running' AND s.ends_at <= ?1",
            )?;
            let rows = stmt.query_map([ts(at)], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for (id, ends_at, resumed_at, planned_ms, task, revision) in due {
            let tx = conn.transaction()?;
            // Time focused runs to the deadline, not to whenever the process noticed it.
            let stretch = match (parse_ts(&ends_at), parse_ts(&resumed_at)) {
                (Some(end), Some(resumed)) => (end - resumed).num_milliseconds().max(0),
                _ => 0,
            };
            let updated = tx.execute(
                "UPDATE focus_sessions SET status = 'completed', focused_ms = focused_ms + ?2, finished_at = ?3,
                        ends_at = NULL, resumed_at = NULL WHERE id = ?1 AND status = 'running'",
                (&id, stretch, &ends_at),
            )?;
            if updated == 1 {
                let minutes = planned_ms / 60_000;
                let body = match &task {
                    Some(title) => format!("{minutes} minutes on {title}."),
                    None => format!("{minutes} minutes."),
                };
                let occurrence = format!("focus:{id}:{revision}");
                if let Some(notice) = notifications::record(
                    &tx,
                    &Intent {
                        kind: "focus",
                        title: "Focus session complete",
                        body: &body,
                        link: Some(("session", &id)),
                        occurrence: &occurrence,
                    },
                )? {
                    notices.push(notice);
                }
                finished.push(id.clone());
            }
            tx.commit()?;
        }
    }
    for id in &finished {
        core.emit("focus.changed", json!({ "id": id, "completed": true }));
    }
    Ok(notices)
}

/// When the running session ends, for the scheduler.
pub fn next_deadline(conn: &Connection) -> Option<DateTime<Utc>> {
    conn.query_row(
        "SELECT ends_at FROM focus_sessions WHERE status = 'running' LIMIT 1",
        [],
        |r| r.get::<_, String>(0),
    )
    .optional()
    .ok()
    .flatten()
    .and_then(|t| parse_ts(&t))
}

#[derive(Deserialize)]
struct HistoryInput {
    days: Option<i64>,
}

fn op_history(core: &Arc<Core>, input: Value) -> OpResult {
    let input: HistoryInput = parse(if input.is_null() { json!({}) } else { input })?;
    let since = ts(Utc::now() - Duration::days(input.days.unwrap_or(14).clamp(1, 365)));
    let conn = core.db();
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM focus_sessions s LEFT JOIN tasks t ON t.id = s.task_id
         WHERE s.status IN ('completed', 'stopped') AND s.started_at >= ?1 ORDER BY s.started_at DESC"
    ))?;
    let rows = stmt.query_map([since], row)?;
    Ok(Value::Array(rows.collect::<Result<Vec<_>, _>>()?))
}

fn op_current(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(current(&core.db(), Utc::now())?.unwrap_or(Value::Null))
}

fn op_start(core: &Arc<Core>, input: Value) -> OpResult {
    start(core, parse(input)?, Utc::now())
}
fn op_pause(core: &Arc<Core>, _input: Value) -> OpResult {
    pause(core, Utc::now())
}
fn op_resume(core: &Arc<Core>, _input: Value) -> OpResult {
    resume(core, Utc::now())
}
fn op_stop(core: &Arc<Core>, _input: Value) -> OpResult {
    stop(core, Utc::now())
}

pub fn summary_for_prompt(core: &Core) -> String {
    match current(&core.db(), Utc::now()) {
        Ok(Some(s)) => format!(
            "Focus timer: {} with {} minutes left{}.",
            s["status"].as_str().unwrap_or(""),
            (s["remaining_ms"].as_i64().unwrap_or(0) as f64 / 60_000.0).ceil(),
            s["task_title"]
                .as_str()
                .map(|t| format!(", on the task {t}"))
                .unwrap_or_default()
        ),
        _ => "Focus timer: no session is running.".into(),
    }
}

fn start_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "minutes": { "type": "number", "description": "Length of the session" },
            "task_id": { "type": "string", "description": "Task to work on, if any" },
            "label": { "type": "string" }
        },
        "required": ["minutes"]
    })
}

fn empty_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "focus.current",
            "The focus session that is running or paused, with the time left",
            Risk::Read,
            op_current,
        )
        .tool(empty_schema),
        OpDef::new(
            "focus.start",
            "Start a focus session with a timer",
            Risk::Write,
            op_start,
        )
        .tool(start_schema),
        OpDef::new(
            "focus.pause",
            "Pause the running focus session",
            Risk::Write,
            op_pause,
        )
        .tool(empty_schema),
        OpDef::new(
            "focus.resume",
            "Resume the paused focus session",
            Risk::Write,
            op_resume,
        )
        .tool(empty_schema),
        OpDef::new(
            "focus.stop",
            "Stop the focus session before its end",
            Risk::Write,
            op_stop,
        )
        .tool(empty_schema),
        OpDef::new(
            "focus.history",
            "Finished focus sessions",
            Risk::Read,
            op_history,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;

    fn t(minutes: i64) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-03-01T09:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
            + Duration::minutes(minutes)
    }
    fn input(minutes: f64) -> StartInput {
        StartInput {
            minutes,
            task_id: None,
            label: String::new(),
        }
    }

    #[test]
    fn only_one_session_at_a_time() {
        let (core, _, _dir) = core();
        start(&core, input(25.0), t(0)).unwrap();
        assert_eq!(
            start(&core, input(10.0), t(1)).unwrap_err().code,
            "conflict"
        );
        assert!(start(&core, input(0.0), t(1)).is_err());
    }

    #[test]
    fn pause_and_resume_keep_the_remaining_time_and_count_only_focused_time() {
        let (core, _, _dir) = core();
        start(&core, input(25.0), t(0)).unwrap();
        let paused = pause(&core, t(10)).unwrap();
        assert_eq!(paused["remaining_ms"], 15 * 60_000);
        // An hour passes while paused: nothing is finalized and nothing is lost.
        assert!(complete_due(&core, t(70)).unwrap().is_empty());
        let resumed = resume(&core, t(70)).unwrap();
        assert_eq!(resumed["status"], "running");
        assert_eq!(
            current(&core.db(), t(75)).unwrap().unwrap()["remaining_ms"],
            10 * 60_000
        );
        assert_eq!(complete_due(&core, t(85)).unwrap().len(), 1);
        let done = &ops_history(&core)[0];
        assert_eq!(done["status"], "completed");
        assert_eq!(done["focused_ms"], 25 * 60_000);
    }

    fn ops_history(core: &Arc<Core>) -> Vec<Value> {
        let conn = core.db();
        let mut stmt = conn
            .prepare(&format!("SELECT {COLUMNS} FROM focus_sessions s LEFT JOIN tasks t ON t.id = s.task_id ORDER BY s.started_at DESC"))
            .unwrap();
        stmt.query_map([], row)
            .unwrap()
            .map(|r| r.unwrap())
            .collect()
    }

    #[test]
    fn completion_is_finalized_once_even_when_noticed_late_or_twice() {
        let (core, events, _dir) = core();
        start(&core, input(25.0), t(0)).unwrap();
        assert!(complete_due(&core, t(24)).unwrap().is_empty());
        // The computer slept: the deadline is noticed three hours late.
        assert_eq!(complete_due(&core, t(205)).unwrap().len(), 1);
        assert!(complete_due(&core, t(206)).unwrap().is_empty());
        let done = &ops_history(&core)[0];
        assert_eq!(done["focused_ms"], 25 * 60_000);
        assert_eq!(done["finished_at"], ts(t(25)));
        let count: i64 = core
            .db()
            .query_row("SELECT count(*) FROM notifications", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 1);
        let completions = events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.1["completed"] == true)
            .count();
        assert_eq!(completions, 1);
    }

    #[test]
    fn a_stopped_session_never_completes_later() {
        let (core, _, _dir) = core();
        start(&core, input(25.0), t(0)).unwrap();
        let stopped = stop(&core, t(5)).unwrap();
        assert_eq!(stopped["status"], "stopped");
        assert_eq!(stopped["focused_ms"], 5 * 60_000);
        assert!(complete_due(&core, t(30)).unwrap().is_empty());
        assert!(current(&core.db(), t(30)).unwrap().is_none());
        // A new session can start, and the old deadline means nothing to it.
        start(&core, input(50.0), t(6)).unwrap();
        assert!(complete_due(&core, t(30)).unwrap().is_empty());
    }

    #[test]
    fn a_session_can_be_linked_to_a_task() {
        let (core, _, _dir) = core();
        let task =
            crate::ops::execute(&core, "task.create", json!({ "title": "Read paper" })).unwrap();
        let session = start(
            &core,
            StartInput {
                minutes: 20.0,
                task_id: task["id"].as_str().map(str::to_string),
                label: String::new(),
            },
            t(0),
        )
        .unwrap();
        assert_eq!(session["task_title"], "Read paper");
        assert!(
            start(
                &core,
                StartInput {
                    minutes: 5.0,
                    task_id: Some("nope".into()),
                    label: String::new()
                },
                t(0)
            )
            .is_err()
        );
    }
}
