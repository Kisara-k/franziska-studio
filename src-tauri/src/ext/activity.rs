//! Activity context: which application was in front, and for how long. Off unless the
//! user opts in. Only the application name and window title are recorded, never screen
//! content, and only when they change. Records are facts about what was in front; they say
//! nothing about what the user intended.

use crate::core::{Core, OpError, OpResult, new_id, parse};
use crate::ops::{OpDef, Risk};
use crate::settings;
use chrono::{DateTime, Duration, Local, SecondsFormat, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

/// A gap longer than this between samples ends the record (the computer slept or the
/// application was not running), so time away is not counted as activity.
const MAX_GAP: Duration = Duration::seconds(120);
/// Records are kept this long.
pub const RETENTION_DAYS: i64 = 30;

fn ts(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Whether the user turned activity history on. One switch: the Activity history module,
/// off until the user opts in.
pub fn enabled(core: &Core) -> bool {
    crate::capability::module_enabled(core, "activity")
}

fn paused(core: &Core) -> bool {
    settings::get(core, "activity")
        .map(|a| a["paused"].as_bool().unwrap_or(false))
        .unwrap_or(false)
}

/// Without keyboard or pointer input for this long, nobody is taken to be at the computer:
/// a window merely left in front is not activity, so nothing is recorded and a stretch of
/// activity ends.
const AWAY_AFTER_SECONDS: u64 = 180;

#[cfg_attr(not(windows), allow(dead_code))]
fn away(idle_seconds: u64) -> bool {
    idle_seconds >= AWAY_AFTER_SECONDS
}

/// Seconds since the last keyboard or pointer input anywhere in the session.
#[cfg(windows)]
fn idle_seconds() -> u64 {
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut info = LASTINPUTINFO {
        cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };
    unsafe {
        if !GetLastInputInfo(&mut info).as_bool() {
            return 0;
        }
        // Both are milliseconds since start as 32 bits; the difference survives the wrap.
        u64::from(GetTickCount().wrapping_sub(info.dwTime)) / 1000
    }
}

/// The application and window title in front right now, while someone is using the
/// computer; `None` when there has been no input for a while.
#[cfg(windows)]
pub fn foreground() -> Option<(String, String)> {
    if away(idle_seconds()) {
        return None;
    }
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
        QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };
    use windows::core::PWSTR;
    unsafe {
        let window = GetForegroundWindow();
        if window.0.is_null() {
            return None;
        }
        let mut title = [0u16; 256];
        let len = GetWindowTextW(window, &mut title).max(0) as usize;
        let title = String::from_utf16_lossy(&title[..len]);
        let mut pid = 0u32;
        GetWindowThreadProcessId(window, Some(&mut pid));
        let mut app = String::from("Unknown");
        if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut path = [0u16; 512];
            let mut size = path.len() as u32;
            if QueryFullProcessImageNameW(
                process,
                PROCESS_NAME_WIN32,
                PWSTR(path.as_mut_ptr()),
                &mut size,
            )
            .is_ok()
            {
                let full = String::from_utf16_lossy(&path[..size as usize]);
                app = full
                    .rsplit(['\\', '/'])
                    .next()
                    .unwrap_or(&full)
                    .trim_end_matches(".exe")
                    .to_string();
            }
            let _ = CloseHandle(process);
        }
        Some((app, title))
    }
}

#[cfg(not(windows))]
pub fn foreground() -> Option<(String, String)> {
    None
}

/// Records one observation: extends the current record when nothing changed, starts a new
/// one otherwise. Does nothing unless the user opted in and capture is not paused.
pub fn sample(
    core: &Core,
    at: DateTime<Utc>,
    observed: Option<(String, String)>,
) -> Result<bool, OpError> {
    if !enabled(core) || paused(core) {
        return Ok(false);
    }
    let Some((app, title)) = observed else {
        return Ok(false);
    };
    let conn = core.db();
    let last: Option<(String, String, String, String)> = conn
        .query_row(
            "SELECT id, app, title, ended_at FROM activity ORDER BY started_at DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .ok();
    if let Some((id, last_app, last_title, ended)) = last {
        let recent = DateTime::parse_from_rfc3339(&ended)
            .map(|e| at - e.with_timezone(&Utc) <= MAX_GAP)
            .unwrap_or(false);
        if recent && last_app == app && last_title == title {
            conn.execute(
                "UPDATE activity SET ended_at = ?2 WHERE id = ?1",
                (&id, ts(at)),
            )?;
            return Ok(true);
        }
        if recent {
            // The previous record ends where this one starts.
            conn.execute(
                "UPDATE activity SET ended_at = ?2 WHERE id = ?1",
                (&id, ts(at)),
            )?;
        }
    }
    conn.execute(
        "INSERT INTO activity(id, started_at, ended_at, app, title) VALUES (?1, ?2, ?2, ?3, ?4)",
        (new_id(), ts(at), &app, &title),
    )?;
    conn.execute(
        "DELETE FROM activity WHERE started_at < ?1",
        [ts(at - Duration::days(RETENTION_DAYS))],
    )?;
    drop(conn);
    core.emit("activity.changed", json!({}));
    Ok(true)
}

fn records(core: &Core, since: DateTime<Utc>, until: DateTime<Utc>) -> Result<Vec<Value>, OpError> {
    let conn = core.db();
    let mut stmt = conn.prepare("SELECT id, started_at, ended_at, app, title FROM activity WHERE started_at >= ?1 AND started_at < ?2 ORDER BY started_at DESC")?;
    let rows = stmt.query_map([ts(since), ts(until)], |r| {
        Ok(json!({
            "id": r.get::<_, String>(0)?, "started_at": r.get::<_, String>(1)?, "ended_at": r.get::<_, String>(2)?,
            "app": r.get::<_, String>(3)?, "title": r.get::<_, String>(4)?,
        }))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[derive(Deserialize)]
struct ListInput {
    /// Local date YYYY-MM-DD; today when omitted.
    date: Option<String>,
}

fn op_list(core: &Arc<Core>, input: Value) -> OpResult {
    use chrono::TimeZone;
    let input: ListInput = parse(if input.is_null() { json!({}) } else { input })?;
    let date = match input.date {
        Some(d) => chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d")
            .map_err(|_| OpError::invalid("Dates are written as YYYY-MM-DD"))?,
        None => Local::now().date_naive(),
    };
    let start = Local
        .from_local_datetime(&date.and_hms_opt(0, 0, 0).unwrap())
        .earliest()
        .map(|d| d.with_timezone(&Utc))
        .unwrap_or_else(Utc::now);
    Ok(json!({
        "date": date.format("%Y-%m-%d").to_string(),
        "records": records(core, start, start + Duration::days(1))?,
    }))
}

fn op_status(core: &Arc<Core>, _input: Value) -> OpResult {
    let count: i64 = core
        .db()
        .query_row("SELECT count(*) FROM activity", [], |r| r.get(0))?;
    Ok(
        json!({ "enabled": enabled(core), "paused": paused(core), "records": count, "retention_days": RETENTION_DAYS }),
    )
}

#[derive(Deserialize)]
struct PauseInput {
    paused: bool,
}

fn op_pause(core: &Arc<Core>, input: Value) -> OpResult {
    let input: PauseInput = parse(input)?;
    settings::patch(core, "activity", &json!({ "paused": input.paused }))?;
    core.emit("activity.changed", json!({}));
    Ok(json!({ "paused": input.paused }))
}

#[derive(Deserialize)]
struct DeleteInput {
    /// One record, or everything when absent.
    id: Option<String>,
}

fn op_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: DeleteInput = parse(if input.is_null() { json!({}) } else { input })?;
    let removed = core.db().execute(
        "DELETE FROM activity WHERE (?1 IS NULL OR id = ?1)",
        [input.id],
    )?;
    core.emit("activity.changed", json!({}));
    Ok(json!({ "deleted": removed, "scope": "The records were deleted. Focus sessions are kept." }))
}

/// What was in front recently, for the character. Without the opt-in it says so plainly
/// and returns nothing, so the character cannot present a guess as history.
fn op_recent(core: &Arc<Core>, _input: Value) -> OpResult {
    if !enabled(core) {
        return Ok(json!({
            "available": false,
            "note": "Activity history is turned off, so there is no record of what was on screen. Say so; do not guess. Tasks and focus sessions are still available.",
        }));
    }
    let now = Utc::now();
    let items: Vec<Value> = records(core, now - Duration::hours(6), now + Duration::minutes(1))?
        .into_iter()
        .take(40)
        .collect();
    Ok(json!({
        "available": true,
        "records": items,
        "note": "Each record says which application and window was in front and when. It shows what was open, not what the user was trying to do; there are gaps when capture was paused or the computer was asleep.",
    }))
}

fn empty_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new("activity.list", "Activity records of one day", Risk::Read, op_list),
        OpDef::new("activity.status", "Whether activity is observed, and how much is stored", Risk::Read, op_status),
        OpDef::new("activity.pause", "Pause or resume activity capture", Risk::Write, op_pause),
        OpDef::new("activity.delete", "Delete activity records", Risk::Write, op_delete),
        OpDef::new(
            "activity.recent",
            "Which applications and windows were in front during the last hours, when the user allowed that to be observed. Use it for questions about what they were doing earlier or where they left off.",
            Risk::Read,
            op_recent,
        )
        .tool(empty_schema),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn t(seconds: i64) -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-03-01T09:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
            + Duration::seconds(seconds)
    }
    #[test]
    fn a_window_left_in_front_is_not_activity_once_input_has_stopped() {
        assert!(!away(0) && !away(AWAY_AFTER_SECONDS - 1));
        assert!(away(AWAY_AFTER_SECONDS));
        // Nothing observed means nothing recorded, so the record ends where input did.
        let (core, _, _dir) = core();
        crate::settings::patch(&core, "modules", &json!({ "activity": true })).unwrap();
        assert!(sample(&core, t(0), seen("Editor", "notes")).unwrap());
        assert!(!sample(&core, t(60), None).unwrap());
    }

    fn seen(app: &str, title: &str) -> Option<(String, String)> {
        Some((app.to_string(), title.to_string()))
    }

    #[test]
    fn nothing_is_recorded_without_the_opt_in_and_the_character_is_told_so() {
        let (core, _, _dir) = core();
        assert!(!sample(&core, t(0), seen("Code", "main.rs")).unwrap());
        assert_eq!(
            execute(&core, "activity.status", Value::Null).unwrap()["records"],
            0
        );
        let recent = execute(&core, "activity.recent", Value::Null).unwrap();
        assert_eq!(recent["available"], false);
    }

    #[test]
    fn unchanged_activity_extends_one_record_and_a_long_gap_starts_another() {
        let (core, _, _dir) = core();
        settings::patch(&core, "modules", &json!({ "activity": true })).unwrap();
        sample(&core, t(0), seen("Code", "main.rs")).unwrap();
        sample(&core, t(30), seen("Code", "main.rs")).unwrap();
        sample(&core, t(60), seen("Browser", "Docs")).unwrap();
        // The computer sleeps for an hour; the time away is not attributed to anything.
        sample(&core, t(3660), seen("Browser", "Docs")).unwrap();
        let conn = core.db();
        let rows: Vec<(String, String, String)> = conn
            .prepare("SELECT app, started_at, ended_at FROM activity ORDER BY started_at")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], ("Code".into(), ts(t(0)), ts(t(60))));
        assert_eq!(rows[1].2, ts(t(60)));
        assert_eq!(rows[2].1, ts(t(3660)));
    }

    #[test]
    fn pausing_stops_capture_and_deleting_removes_records() {
        let (core, _, _dir) = core();
        settings::patch(&core, "modules", &json!({ "activity": true })).unwrap();
        sample(&core, t(0), seen("Code", "a")).unwrap();
        execute(&core, "activity.pause", json!({ "paused": true })).unwrap();
        assert!(!sample(&core, t(30), seen("Mail", "b")).unwrap());
        assert_eq!(
            execute(&core, "activity.status", Value::Null).unwrap()["records"],
            1
        );
        let out = execute(&core, "activity.delete", Value::Null).unwrap();
        assert_eq!(out["deleted"], 1);
    }
}
