//! Reminders: durable, due at an absolute instant, fired once per occurrence. Snoozing
//! creates a new deadline; dismissing never touches the item a reminder refers to.

use super::notifications::{self, Intent};
use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{OpDef, Risk};
use crate::settings;
use chrono::{DateTime, Duration, Local, NaiveDateTime, SecondsFormat, TimeZone, Utc};
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

/// A reminder noticed this long after its time came due while the application was not
/// running or the computer slept: it is handled by the missed-reminder policy.
const MISSED_AFTER: Duration = Duration::seconds(90);

fn ts(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

/// Accepts an instant with offset, or a local date and time without one.
pub fn parse_when(text: &str) -> Result<DateTime<Utc>, OpError> {
    let text = text.trim();
    if let Ok(instant) = DateTime::parse_from_rfc3339(text) {
        return Ok(instant.with_timezone(&Utc));
    }
    for format in ["%Y-%m-%dT%H:%M:%S", "%Y-%m-%dT%H:%M", "%Y-%m-%d %H:%M"] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(text, format)
            && let Some(local) = Local.from_local_datetime(&naive).earliest()
        {
            return Ok(local.with_timezone(&Utc));
        }
    }
    Err(OpError::invalid(
        "The time is written as YYYY-MM-DDTHH:MM (local time)",
    ))
}

const COLUMNS: &str = "id, text, due_at, status, link_kind, link_id, missed, created_at, fired_at";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?, "text": r.get::<_, String>(1)?, "due_at": r.get::<_, String>(2)?,
        "status": r.get::<_, String>(3)?, "link_kind": r.get::<_, Option<String>>(4)?,
        "link_id": r.get::<_, Option<String>>(5)?, "missed": r.get::<_, bool>(6)?,
        "created_at": r.get::<_, String>(7)?, "fired_at": r.get::<_, Option<String>>(8)?,
    }))
}

fn get(conn: &Connection, id: &str) -> Result<Value, OpError> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM reminders WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or_else(|| OpError::not_found("The reminder"))
}

fn changed(core: &Core, id: &str) {
    core.emit("reminder.changed", json!({ "id": id }));
    core.wake_scheduler();
}

#[derive(Deserialize)]
struct CreateInput {
    text: String,
    due_at: Option<String>,
    in_minutes: Option<f64>,
    link_kind: Option<String>,
    link_id: Option<String>,
}

fn due_from(
    due_at: &Option<String>,
    in_minutes: Option<f64>,
    at: DateTime<Utc>,
) -> Result<DateTime<Utc>, OpError> {
    match (due_at, in_minutes) {
        (Some(text), _) if !text.trim().is_empty() => parse_when(text),
        (_, Some(minutes)) if minutes > 0.0 => {
            Ok(at + Duration::milliseconds((minutes * 60_000.0) as i64))
        }
        _ => Err(OpError::invalid(
            "A reminder needs a time: due_at or in_minutes",
        )),
    }
}

fn create(core: &Arc<Core>, input: CreateInput, at: DateTime<Utc>) -> OpResult {
    let text = input.text.trim();
    if text.is_empty() {
        return Err(OpError::invalid("A reminder needs a text"));
    }
    let due = due_from(&input.due_at, input.in_minutes, at)?;
    if due < at - Duration::minutes(1) {
        return Err(OpError::invalid("That time has already passed"));
    }
    let id = new_id();
    core.db().execute(
        "INSERT INTO reminders(id, text, due_at, status, link_kind, link_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, 'scheduled', ?4, ?5, ?6, ?6)",
        (&id, text, ts(due), input.link_kind, input.link_id, now()),
    )?;
    changed(core, &id);
    get(&core.db(), &id)
}

#[derive(Deserialize)]
struct UpdateInput {
    id: String,
    text: Option<String>,
    due_at: Option<String>,
}

fn op_update(core: &Arc<Core>, input: Value) -> OpResult {
    let input: UpdateInput = parse(input)?;
    {
        let conn = core.db();
        let current = get(&conn, &input.id)?;
        if current["status"] != "scheduled" {
            return Err(OpError::conflict(
                "Only a scheduled reminder can be edited.",
            ));
        }
        let text = input
            .text
            .as_deref()
            .map(str::trim)
            .unwrap_or_else(|| current["text"].as_str().unwrap_or(""));
        if text.is_empty() {
            return Err(OpError::invalid("A reminder needs a text"));
        }
        let due = match &input.due_at {
            Some(when) => ts(parse_when(when)?),
            None => current["due_at"].as_str().unwrap_or("").to_string(),
        };
        conn.execute(
            "UPDATE reminders SET text = ?2, due_at = ?3, updated_at = ?4 WHERE id = ?1",
            (&input.id, text, due, now()),
        )?;
    }
    changed(core, &input.id);
    get(&core.db(), &input.id)
}

fn transition(core: &Arc<Core>, id: &str, from: &[&str], to: &str, refusal: &str) -> OpResult {
    {
        let conn = core.db();
        let current = get(&conn, id)?;
        if !from.contains(&current["status"].as_str().unwrap_or("")) {
            return Err(OpError::conflict(refusal));
        }
        conn.execute(
            "UPDATE reminders SET status = ?2, updated_at = ?3 WHERE id = ?1",
            (id, to, now()),
        )?;
    }
    changed(core, id);
    get(&core.db(), id)
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

fn op_cancel(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    transition(
        core,
        &input.id,
        &["scheduled"],
        "cancelled",
        "Only a scheduled reminder can be cancelled.",
    )
}

/// Dismisses a due reminder. The task, habit or session it refers to is not touched.
fn op_dismiss(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    transition(
        core,
        &input.id,
        &["due"],
        "dismissed",
        "Only a due reminder can be dismissed.",
    )
}

#[derive(Deserialize)]
struct SnoozeInput {
    id: String,
    minutes: f64,
}

fn snooze(core: &Arc<Core>, input: SnoozeInput, at: DateTime<Utc>) -> OpResult {
    if !(input.minutes > 0.0 && input.minutes <= 7.0 * 24.0 * 60.0) {
        return Err(OpError::invalid("Snooze for between a minute and a week"));
    }
    {
        let conn = core.db();
        let current = get(&conn, &input.id)?;
        if current["status"] != "due" {
            return Err(OpError::conflict("Only a due reminder can be snoozed."));
        }
        // A new deadline: the occurrence that fires next is a different one.
        let due = at + Duration::milliseconds((input.minutes * 60_000.0) as i64);
        conn.execute(
            "UPDATE reminders SET status = 'scheduled', due_at = ?2, missed = 0, fired_at = NULL, updated_at = ?3 WHERE id = ?1",
            (&input.id, ts(due), now()),
        )?;
    }
    changed(core, &input.id);
    get(&core.db(), &input.id)
}

fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let conn = core.db();
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM reminders ORDER BY status = 'due' DESC, status = 'scheduled' DESC, due_at ASC LIMIT 200"
    ))?;
    let rows = stmt.query_map([], row)?;
    Ok(Value::Array(rows.collect::<Result<Vec<_>, _>>()?))
}

/// Marks every scheduled reminder whose time has come as due, once, and records its
/// notification in the same transaction. Returns (notification id, forced suppression).
pub fn fire_due(
    core: &Core,
    at: DateTime<Utc>,
) -> Result<Vec<(String, Option<&'static str>)>, OpError> {
    let silent_missed = settings::get(core, "notifications")
        .map(|s| s["missed_policy"] == "silent")
        .unwrap_or(false);
    let mut notices = Vec::new();
    let mut fired = Vec::new();
    {
        let mut conn = core.db();
        let due: Vec<(String, String, String)> = {
            let mut stmt = conn.prepare("SELECT id, text, due_at FROM reminders WHERE status = 'scheduled' AND due_at <= ?1")?;
            let rows = stmt.query_map([ts(at)], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for (id, text, due_at) in due {
            let late = DateTime::parse_from_rfc3339(&due_at)
                .map(|d| at - d.with_timezone(&Utc) > MISSED_AFTER)
                .unwrap_or(false);
            let tx = conn.transaction()?;
            let updated = tx.execute(
                "UPDATE reminders SET status = 'due', fired_at = ?2, missed = ?3 WHERE id = ?1 AND status = 'scheduled'",
                (&id, ts(at), late),
            )?;
            if updated == 1 {
                let title = if late {
                    "Reminder (missed while away)"
                } else {
                    "Reminder"
                };
                let occurrence = format!("reminder:{id}:{due_at}");
                if let Some(notice) = notifications::record(
                    &tx,
                    &Intent {
                        kind: "reminder",
                        title,
                        body: &text,
                        link: Some(("reminder", &id)),
                        occurrence: &occurrence,
                    },
                )? {
                    let forced = (late && silent_missed).then_some("It came due while the application was not running; the missed-reminder policy is to list it without a notification.");
                    notices.push((notice, forced));
                }
                fired.push(id);
            }
            tx.commit()?;
        }
    }
    for id in &fired {
        core.emit("reminder.changed", json!({ "id": id, "due": true }));
    }
    Ok(notices)
}

/// After the Reminders module was off: every reminder that came due meanwhile becomes due
/// now, and the user is told once, in one notification, instead of once per reminder.
pub fn catch_up_after_off(core: &Core, at: DateTime<Utc>) -> Result<usize, OpError> {
    let (ids, notice) = {
        let mut conn = core.db();
        let tx = conn.transaction()?;
        let due: Vec<(String, String)> = {
            let mut stmt = tx.prepare(
                "SELECT id, text FROM reminders WHERE status = 'scheduled' AND due_at <= ?1 ORDER BY due_at",
            )?;
            let rows = stmt.query_map([ts(at)], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        if due.is_empty() {
            return Ok(0);
        }
        tx.execute(
            "UPDATE reminders SET status = 'due', fired_at = ?1, missed = 1 WHERE status = 'scheduled' AND due_at <= ?1",
            [ts(at)],
        )?;
        let mut body: Vec<&str> = due.iter().take(5).map(|(_, text)| text.as_str()).collect();
        let more = format!("and {} more", due.len().saturating_sub(5));
        if due.len() > 5 {
            body.push(&more);
        }
        let title = if due.len() == 1 {
            "1 reminder came due while Reminders was off".to_string()
        } else {
            format!("{} reminders came due while Reminders was off", due.len())
        };
        let occurrence = format!("reminders-off:{}", ts(at));
        let notice = notifications::record(
            &tx,
            &Intent {
                kind: "reminder",
                title: &title,
                body: &body.join(", "),
                link: None,
                occurrence: &occurrence,
            },
        )?;
        tx.commit()?;
        (
            due.into_iter().map(|(id, _)| id).collect::<Vec<_>>(),
            notice,
        )
    };
    if let Some(notice) = notice {
        notifications::deliver(core, &notice, at, None);
    }
    for id in &ids {
        core.emit("reminder.changed", json!({ "id": id, "due": true }));
    }
    Ok(ids.len())
}

pub fn next_deadline(conn: &Connection) -> Option<DateTime<Utc>> {
    conn.query_row(
        "SELECT min(due_at) FROM reminders WHERE status = 'scheduled'",
        [],
        |r| r.get::<_, Option<String>>(0),
    )
    .ok()
    .flatten()
    .and_then(|t| DateTime::parse_from_rfc3339(&t).ok())
    .map(|d| d.with_timezone(&Utc))
}

fn op_create(core: &Arc<Core>, input: Value) -> OpResult {
    create(core, parse(input)?, Utc::now())
}

fn op_snooze(core: &Arc<Core>, input: Value) -> OpResult {
    snooze(core, parse(input)?, Utc::now())
}

pub fn summary_for_prompt(core: &Core) -> String {
    let conn = core.db();
    let Ok(mut stmt) = conn.prepare("SELECT id, text, due_at, status FROM reminders WHERE status IN ('scheduled', 'due') ORDER BY due_at LIMIT 5") else {
        return String::new();
    };
    let rows: Vec<String> = stmt
        .query_map([], |r| {
            let due: String = r.get(2)?;
            let local = DateTime::parse_from_rfc3339(&due)
                .map(|d| d.with_timezone(&Local).format("%a %d %b %H:%M").to_string())
                .unwrap_or(due);
            Ok(format!(
                "- {} ({} {local}, id {})",
                r.get::<_, String>(1)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(0)?
            ))
        })
        .map(|rows| rows.flatten().collect())
        .unwrap_or_default();
    if rows.is_empty() {
        "Reminders: none scheduled.".into()
    } else {
        format!("Reminders:\n{}", rows.join("\n"))
    }
}

fn create_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "text": { "type": "string" },
            "due_at": { "type": "string", "description": "Local date and time, YYYY-MM-DDTHH:MM" },
            "in_minutes": { "type": "number", "description": "Alternative to due_at: minutes from now" }
        },
        "required": ["text"]
    })
}

fn id_schema() -> Value {
    json!({ "type": "object", "properties": { "id": { "type": "string" } }, "required": ["id"] })
}

fn empty_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "reminder.list",
            "Reminders with their status and ids",
            Risk::Read,
            op_list,
        )
        .tool(empty_schema),
        OpDef::new(
            "reminder.create",
            "Set a reminder for a time",
            Risk::Write,
            op_create,
        )
        .tool(create_schema),
        OpDef::new(
            "reminder.update",
            "Change a scheduled reminder",
            Risk::Write,
            op_update,
        ),
        OpDef::new(
            "reminder.cancel",
            "Cancel a scheduled reminder",
            Risk::Write,
            op_cancel,
        )
        .tool(id_schema),
        OpDef::new(
            "reminder.snooze",
            "Postpone a due reminder",
            Risk::Write,
            op_snooze,
        ),
        OpDef::new(
            "reminder.dismiss",
            "Dismiss a due reminder",
            Risk::Write,
            op_dismiss,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn t(minutes: i64) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-03-01T09:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
            + Duration::minutes(minutes)
    }
    fn make(core: &Arc<Core>, text: &str, in_minutes: f64) -> Value {
        create(
            core,
            CreateInput {
                text: text.into(),
                due_at: None,
                in_minutes: Some(in_minutes),
                link_kind: None,
                link_id: None,
            },
            t(0),
        )
        .unwrap()
    }

    #[test]
    fn fires_once_and_reopening_causes_no_second_delivery() {
        let (core, _, _dir) = core();
        let r = make(&core, "Call Ana", 10.0);
        assert!(fire_due(&core, t(9)).unwrap().is_empty());
        let fired = fire_due(&core, t(10)).unwrap();
        assert_eq!(fired.len(), 1);
        assert!(fired[0].1.is_none());
        assert!(fire_due(&core, t(11)).unwrap().is_empty());
        let listed = execute(&core, "reminder.list", Value::Null).unwrap();
        assert_eq!(listed[0]["status"], "due");
        assert_eq!(listed[0]["id"], r["id"]);
        assert_eq!(listed[0]["missed"], false);
    }

    #[test]
    fn snooze_creates_a_new_deadline_and_dismiss_persists() {
        let (core, _, _dir) = core();
        let r = make(&core, "Stretch", 5.0);
        let id = r["id"].as_str().unwrap().to_string();
        fire_due(&core, t(5)).unwrap();
        snooze(
            &core,
            SnoozeInput {
                id: id.clone(),
                minutes: 15.0,
            },
            t(6),
        )
        .unwrap();
        assert!(fire_due(&core, t(20)).unwrap().is_empty());
        assert_eq!(fire_due(&core, t(21)).unwrap().len(), 1);
        execute(&core, "reminder.dismiss", json!({ "id": id })).unwrap();
        assert!(fire_due(&core, t(500)).unwrap().is_empty());
        assert_eq!(
            execute(&core, "reminder.dismiss", json!({ "id": id }))
                .unwrap_err()
                .code,
            "conflict"
        );
        let count: i64 = core
            .db()
            .query_row("SELECT count(*) FROM notifications", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 2);
    }

    #[test]
    fn a_cancelled_reminder_never_fires() {
        let (core, _, _dir) = core();
        let r = make(&core, "Old plan", 5.0);
        execute(&core, "reminder.cancel", json!({ "id": r["id"] })).unwrap();
        assert!(fire_due(&core, t(60)).unwrap().is_empty());
    }

    #[test]
    fn a_reminder_missed_while_away_is_marked_and_follows_the_policy() {
        let (core, _, _dir) = core();
        make(&core, "Take medicine", 5.0);
        // Noticed three hours late: marked missed, still delivered by default, once.
        let fired = fire_due(&core, t(185)).unwrap();
        assert_eq!(fired.len(), 1);
        assert!(fired[0].1.is_none());
        assert_eq!(
            execute(&core, "reminder.list", Value::Null).unwrap()[0]["missed"],
            true
        );

        settings::patch(
            &core,
            "notifications",
            &json!({ "missed_policy": "silent" }),
        )
        .unwrap();
        make(&core, "Water plants", 5.0);
        let fired = fire_due(&core, t(400)).unwrap();
        assert!(fired[0].1.is_some());
    }

    #[test]
    fn times_are_validated() {
        let (core, _, _dir) = core();
        assert!(execute(&core, "reminder.create", json!({ "text": "x" })).is_err());
        assert!(
            execute(
                &core,
                "reminder.create",
                json!({ "text": "x", "due_at": "soon" })
            )
            .is_err()
        );
        assert!(
            execute(
                &core,
                "reminder.create",
                json!({ "text": "x", "due_at": "2020-01-01T10:00" })
            )
            .is_err()
        );
        assert!(parse_when("2030-05-01T08:30").is_ok());
    }
}
