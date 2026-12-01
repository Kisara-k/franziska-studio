//! Notifications: the record of what the user was to be told, and the delivery policy.
//! Recording is part of the state change that causes it; delivery is decided afterwards
//! and never cancels the state change.

use crate::core::{Core, OpResult, new_id, now, parse};
use crate::ops::{OpDef, Risk};
use crate::settings;
use chrono::{DateTime, Local, NaiveTime, Utc};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

pub struct Intent<'a> {
    pub kind: &'a str,
    pub title: &'a str,
    pub body: &'a str,
    pub link: Option<(&'a str, &'a str)>,
    /// Stable id of the occurrence. A second record for the same occurrence is ignored.
    pub occurrence: &'a str,
}

/// Records the intent inside the caller's transaction. Returns the id when this is the
/// first record for the occurrence.
pub fn record(conn: &Connection, intent: &Intent) -> rusqlite::Result<Option<String>> {
    let id = new_id();
    let inserted = conn.execute(
        "INSERT OR IGNORE INTO notifications(id, kind, title, body, link_kind, link_id, occurrence, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        (
            &id,
            intent.kind,
            intent.title,
            intent.body,
            intent.link.map(|l| l.0),
            intent.link.map(|l| l.1),
            intent.occurrence,
            now(),
        ),
    )?;
    Ok((inserted == 1).then_some(id))
}

fn in_quiet_hours(setting: &Value, at: DateTime<Utc>) -> bool {
    if setting["quiet"].as_bool().unwrap_or(false) {
        return true;
    }
    if !setting["quiet_schedule"].as_bool().unwrap_or(false) {
        return false;
    }
    let parse =
        |key: &str| NaiveTime::parse_from_str(setting[key].as_str().unwrap_or(""), "%H:%M").ok();
    let (Some(from), Some(to)) = (parse("quiet_from"), parse("quiet_to")) else {
        return false;
    };
    let time = at.with_timezone(&Local).time();
    if from <= to {
        time >= from && time < to
    } else {
        time >= from || time < to
    }
}

/// Whether quiet mode is in effect now. Unsolicited output is held back while it is.
pub fn quiet_now(core: &Core, at: DateTime<Utc>) -> bool {
    settings::get(core, "notifications")
        .map(|s| in_quiet_hours(&s, at))
        .unwrap_or(false)
}

/// Decides delivery for a recorded notification and requests the system notification when
/// allowed. `forced_reason` suppresses delivery outright (for example a missed reminder
/// under the silent policy). The record stays either way.
pub fn deliver(core: &Core, id: &str, at: DateTime<Utc>, forced_reason: Option<&str>) {
    let setting = settings::get(core, "notifications").unwrap_or(Value::Null);
    let row: Option<(String, String, String)> = core
        .db()
        .query_row(
            "SELECT kind, title, body FROM notifications WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .ok();
    let Some((kind, title, body)) = row else {
        return;
    };
    let kind_enabled = match kind.as_str() {
        "focus" => setting["focus"].as_bool().unwrap_or(true),
        "reminder" => setting["reminders"].as_bool().unwrap_or(true),
        "habit" => setting["habits"].as_bool().unwrap_or(true),
        "automation" => setting["automations"].as_bool().unwrap_or(true),
        _ => true,
    };
    // Reminders and timer completions were asked for; quiet mode holds them back only when
    // the user chose that.
    let requested = matches!(kind.as_str(), "focus" | "reminder");
    let quiet_blocks = in_quiet_hours(&setting, at)
        && !(requested && setting["quiet_allows_requested"].as_bool().unwrap_or(true));
    let reason = if let Some(reason) = forced_reason {
        Some(reason.to_string())
    } else if !setting["enabled"].as_bool().unwrap_or(true) {
        Some("System notifications are turned off.".to_string())
    } else if !kind_enabled {
        Some("Notifications of this kind are turned off.".to_string())
    } else if quiet_blocks {
        Some("Quiet mode was on.".to_string())
    } else {
        None
    };
    let _ = core.db().execute(
        "UPDATE notifications SET delivered = ?2, suppressed = ?3 WHERE id = ?1",
        (id, reason.is_none(), &reason),
    );
    if reason.is_none() {
        // Development and test profiles mark their notifications so they are never taken
        // for personal ones.
        let marker = if core.profile.name == "personal" {
            String::new()
        } else {
            format!("[{}] ", core.profile.name)
        };
        core.emit(
            "notify.os",
            json!({ "title": format!("{marker}{title}"), "body": body }),
        );
    }
    core.emit("notification.changed", json!({ "id": id }));
}

fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let conn = core.db();
    let mut stmt = conn.prepare(
        "SELECT id, kind, title, body, link_kind, link_id, delivered, suppressed, created_at, read_at
         FROM notifications ORDER BY created_at DESC LIMIT 100",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "id": r.get::<_, String>(0)?, "kind": r.get::<_, String>(1)?, "title": r.get::<_, String>(2)?,
            "body": r.get::<_, String>(3)?, "link_kind": r.get::<_, Option<String>>(4)?,
            "link_id": r.get::<_, Option<String>>(5)?, "delivered": r.get::<_, bool>(6)?,
            "suppressed": r.get::<_, Option<String>>(7)?, "created_at": r.get::<_, String>(8)?,
            "read_at": r.get::<_, Option<String>>(9)?,
        }))
    })?;
    Ok(Value::Array(rows.collect::<Result<Vec<_>, _>>()?))
}

#[derive(Deserialize)]
struct ReadInput {
    /// One notification, or all when absent.
    id: Option<String>,
}

fn op_mark_read(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ReadInput = parse(if input.is_null() { json!({}) } else { input })?;
    core.db().execute(
        "UPDATE notifications SET read_at = ?2 WHERE read_at IS NULL AND (?1 IS NULL OR id = ?1)",
        (input.id, now()),
    )?;
    core.emit("notification.changed", json!({}));
    Ok(json!({}))
}

fn op_clear(core: &Arc<Core>, _input: Value) -> OpResult {
    core.db()
        .execute("DELETE FROM notifications WHERE read_at IS NOT NULL", [])?;
    core.emit("notification.changed", json!({}));
    Ok(json!({}))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "notification.list",
            "Notification history",
            Risk::Read,
            op_list,
        ),
        OpDef::new(
            "notification.mark_read",
            "Mark notifications as seen",
            Risk::Write,
            op_mark_read,
        ),
        OpDef::new(
            "notification.clear",
            "Remove seen notifications from the history",
            Risk::Write,
            op_clear,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;

    fn intent<'a>(kind: &'a str, occurrence: &'a str) -> Intent<'a> {
        Intent {
            kind,
            title: "T",
            body: "",
            link: None,
            occurrence,
        }
    }

    #[test]
    fn one_record_per_occurrence() {
        let (core, _, _dir) = core();
        let conn = core.db();
        assert!(record(&conn, &intent("reminder", "r1")).unwrap().is_some());
        assert!(record(&conn, &intent("reminder", "r1")).unwrap().is_none());
    }

    #[test]
    fn quiet_mode_holds_back_optional_output_but_not_requested_reminders() {
        let (core, events, _dir) = core();
        settings::patch(&core, "notifications", &json!({ "quiet": true })).unwrap();
        let (reminder, info) = {
            let conn = core.db();
            (
                record(&conn, &intent("reminder", "a")).unwrap().unwrap(),
                record(&conn, &intent("info", "b")).unwrap().unwrap(),
            )
        };
        deliver(&core, &reminder, Utc::now(), None);
        deliver(&core, &info, Utc::now(), None);
        let toasts = events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.0 == "notify.os")
            .count();
        assert_eq!(toasts, 1);
        let reason: Option<String> = core
            .db()
            .query_row(
                "SELECT suppressed FROM notifications WHERE id = ?1",
                [&info],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(reason.as_deref(), Some("Quiet mode was on."));
        // The user can choose to silence requested ones too; the record still exists.
        settings::patch(
            &core,
            "notifications",
            &json!({ "quiet_allows_requested": false }),
        )
        .unwrap();
        let second = record(&core.db(), &intent("reminder", "c"))
            .unwrap()
            .unwrap();
        deliver(&core, &second, Utc::now(), None);
        assert_eq!(
            events
                .lock()
                .unwrap()
                .iter()
                .filter(|e| e.0 == "notify.os")
                .count(),
            1
        );
    }

    #[test]
    fn quiet_schedule_spans_midnight() {
        let setting = json!({ "quiet": false, "quiet_schedule": true, "quiet_from": "22:00", "quiet_to": "07:00" });
        let local = |h: u32| {
            Local::now()
                .with_time(NaiveTime::from_hms_opt(h, 30, 0).unwrap())
                .unwrap()
                .with_timezone(&Utc)
        };
        assert!(in_quiet_hours(&setting, local(23)));
        assert!(in_quiet_hours(&setting, local(3)));
        assert!(!in_quiet_hours(&setting, local(12)));
    }

    #[test]
    fn a_test_profile_marks_its_notifications() {
        let (core, events, _dir) = core();
        let id = record(&core.db(), &intent("reminder", "x"))
            .unwrap()
            .unwrap();
        deliver(&core, &id, Utc::now(), None);
        let events = events.lock().unwrap();
        let toast = events.iter().find(|e| e.0 == "notify.os").unwrap();
        assert!(toast.1["title"].as_str().unwrap().starts_with("[test] "));
    }
}
