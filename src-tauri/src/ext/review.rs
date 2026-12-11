//! Reviews: what the records of a period show. Measured data (tasks, sessions, habit
//! records) and self-reports (what was tried and how it went) are kept apart, and
//! the caveats say what the numbers cannot support. No interpretation is computed here;
//! interpreting is left to the user, or to the character with this evidence in front of it.

use super::personal;
use crate::core::{Core, OpError, OpResult, parse};
use crate::ops::{OpDef, Risk};
use chrono::{Duration, Local, Utc};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

#[derive(Deserialize)]
struct Input {
    days: Option<i64>,
}

pub fn summary(core: &Core, days: i64) -> Result<Value, OpError> {
    let days = days.clamp(1, 365);
    let since_instant = (Utc::now() - Duration::days(days)).to_rfc3339();
    let today = Local::now().date_naive();
    let since_date = (today - Duration::days(days - 1))
        .format("%Y-%m-%d")
        .to_string();
    let conn = core.db();
    let mut measured = serde_json::Map::new();

    {
        let tasks_completed: i64 = conn.query_row(
            "SELECT count(*) FROM tasks WHERE status = 'done' AND completed_at >= ?1",
            [&since_instant],
            |r| r.get(0),
        )?;
        let tasks_created: i64 = conn.query_row(
            "SELECT count(*) FROM tasks WHERE created_at >= ?1",
            [&since_instant],
            |r| r.get(0),
        )?;
        let tasks_open: i64 = conn.query_row(
            "SELECT count(*) FROM tasks WHERE status = 'open'",
            [],
            |r| r.get(0),
        )?;
        measured.insert("tasks_completed".into(), json!(tasks_completed));
        measured.insert("tasks_created".into(), json!(tasks_created));
        measured.insert("tasks_open_now".into(), json!(tasks_open));
    }
    {
        let (sessions, focused_ms, completed_sessions): (i64, i64, i64) = conn.query_row(
            "SELECT count(*), coalesce(sum(focused_ms), 0), coalesce(sum(status = 'completed'), 0)
             FROM focus_sessions WHERE status IN ('completed', 'stopped') AND started_at >= ?1",
            [&since_instant],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )?;
        let mut by_task = conn.prepare(
            "SELECT coalesce(t.title, nullif(s.label, ''), 'No task'), sum(s.focused_ms) FROM focus_sessions s
             LEFT JOIN tasks t ON t.id = s.task_id WHERE s.status IN ('completed', 'stopped') AND s.started_at >= ?1
             GROUP BY 1 HAVING sum(s.focused_ms) >= 60000 ORDER BY 2 DESC LIMIT 5",
        )?;
        let focus_by_task: Vec<Value> = by_task
            .query_map([&since_instant], |r| {
                Ok(json!({ "name": r.get::<_, String>(0)?, "minutes": r.get::<_, i64>(1)? / 60_000 }))
            })?
            .collect::<Result<_, _>>()?;
        measured.insert("focus_sessions".into(), json!(sessions));
        measured.insert("focus_sessions_completed".into(), json!(completed_sessions));
        measured.insert("focus_minutes".into(), json!(focused_ms / 60_000));
        measured.insert("focus_by_task".into(), json!(focus_by_task));
    }
    {
        let habits: Vec<Value> = personal::habits(&conn, &today.format("%Y-%m-%d").to_string())?
            .into_iter()
            .map(|h| {
                let done = h["recent"]
                    .as_array()
                    .map(|d| {
                        d.iter()
                            .filter(|x| x.as_str().is_some_and(|x| x >= since_date.as_str()))
                            .count()
                    })
                    .unwrap_or(0);
                json!({ "name": h["name"], "status": h["status"], "days_done": done })
            })
            .collect();
        measured.insert("habits".into(), json!(habits));
    }
    {
        let journal_entries: i64 = conn.query_row(
            "SELECT count(*) FROM journal WHERE date >= ?1",
            [&since_date],
            |r| r.get(0),
        )?;
        measured.insert("journal_entries".into(), json!(journal_entries));
    }

    let outcomes: Vec<Value> = personal::outcomes(&conn)?
        .into_iter()
        .filter(|o| o["date"].as_str().is_some_and(|d| d >= since_date.as_str()))
        .collect();
    Ok(json!({
        "period": { "days": days, "from": since_date, "to": today.format("%Y-%m-%d").to_string() },
        "measured": measured,
        "self_reported": { "outcomes": outcomes },
        "caveats": [
            "Completed tasks and focus time count only what was recorded in this application.",
            "A relation between two numbers here would be a guess, not a finding.",
        ],
    }))
}

fn op_summary(core: &Arc<Core>, input: Value) -> OpResult {
    let input: Input = parse(if input.is_null() { json!({}) } else { input })?;
    summary(core, input.days.unwrap_or(7))
}

fn schema() -> Value {
    json!({ "type": "object", "properties": { "days": { "type": "integer", "description": "Length of the period, 7 by default" } } })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "review.summary",
            "What the records of the last days show: measured data and the user's self-reports, kept apart, with caveats. Use it for feedback on productivity or routines; say what is recorded and what is your interpretation, and do not judge the person by output.",
            Risk::Read,
            op_summary,
        )
        .tool(schema),
    ]
}

#[cfg(test)]
mod tests {
    use crate::core::testing::core;
    use crate::ops::execute;
    use serde_json::json;

    #[test]
    fn the_review_separates_records_from_self_reports_and_states_its_limits() {
        let (core, _, _dir) = core();
        let task = execute(&core, "task.create", json!({ "title": "Ship it" })).unwrap();
        execute(&core, "task.complete", json!({ "id": task["id"] })).unwrap();
        let tried = json!({ "activity": "A walk", "helped": true });
        execute(&core, "outcome.add", tried).unwrap();
        let habit = execute(&core, "habit.save", json!({ "name": "Walk" })).unwrap();
        execute(&core, "habit.log", json!({ "id": habit["id"] })).unwrap();
        let review = execute(&core, "review.summary", json!({ "days": 7 })).unwrap();
        assert_eq!(review["measured"]["tasks_completed"], 1);
        assert_eq!(review["measured"]["habits"][0]["days_done"], 1);
        assert_eq!(review["self_reported"]["outcomes"][0]["activity"], "A walk");
        let caveats = review["caveats"].to_string();
        assert!(caveats.contains("a guess, not a finding"));
    }
}
