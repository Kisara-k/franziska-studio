//! Reviews: what the records of a period show. Measured data (tasks, sessions, habit
//! records) and self-reports (check-ins, outcomes) are kept apart, each with its count, and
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

fn average(values: &[f64]) -> Option<f64> {
    (!values.is_empty())
        .then(|| (values.iter().sum::<f64>() / values.len() as f64 * 10.0).round() / 10.0)
}

pub fn summary(core: &Core, days: i64) -> Result<Value, OpError> {
    let days = days.clamp(1, 365);
    let since_instant = (Utc::now() - Duration::days(days)).to_rfc3339();
    let today = Local::now().date_naive();
    let since_date = (today - Duration::days(days - 1))
        .format("%Y-%m-%d")
        .to_string();
    let conn = core.db();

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
    let (sessions, focused_ms, completed_sessions): (i64, i64, i64) = conn.query_row(
        "SELECT count(*), coalesce(sum(focused_ms), 0), coalesce(sum(status = 'completed'), 0)
         FROM focus_sessions WHERE status IN ('completed', 'stopped') AND started_at >= ?1",
        [&since_instant],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    let mut by_task = conn.prepare(
        "SELECT coalesce(t.title, nullif(s.label, ''), 'No task'), sum(s.focused_ms) FROM focus_sessions s
         LEFT JOIN tasks t ON t.id = s.task_id WHERE s.status IN ('completed', 'stopped') AND s.started_at >= ?1
         GROUP BY 1 ORDER BY 2 DESC LIMIT 5",
    )?;
    let focus_by_task: Vec<Value> = by_task
        .query_map([&since_instant], |r| {
            Ok(json!({ "name": r.get::<_, String>(0)?, "minutes": r.get::<_, i64>(1)? / 60_000 }))
        })?
        .collect::<Result<_, _>>()?;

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

    let checkins = personal::checkins(&conn, days)?;
    let numbers =
        |key: &str| -> Vec<f64> { checkins.iter().filter_map(|c| c[key].as_f64()).collect() };
    let (mood, energy, stress, sleep) = (
        numbers("mood"),
        numbers("energy"),
        numbers("stress"),
        numbers("sleep_hours"),
    );
    let journal_entries: i64 = conn.query_row(
        "SELECT count(*) FROM journal WHERE date >= ?1",
        [&since_date],
        |r| r.get(0),
    )?;
    let outcomes: Vec<Value> = personal::outcomes(&conn)?
        .into_iter()
        .filter(|o| o["date"].as_str().is_some_and(|d| d >= since_date.as_str()))
        .collect();

    let mut caveats = vec!["Completed tasks and focus time measure what was recorded in this application, not everything that was done, and say nothing about a person's worth.".to_string()];
    if checkins.len() < 5 {
        caveats.push(format!(
            "Wellbeing check-ins in this period: {}. Averages from so few are not a trend.",
            checkins.len()
        ));
    }
    if !checkins.is_empty() {
        caveats.push("Check-in values are how it felt at the moment of each report.".to_string());
    }
    caveats.push("A relation between two numbers here would be a guess, not a finding. Nothing here is a medical assessment.".to_string());

    Ok(json!({
        "period": { "days": days, "from": since_date, "to": today.format("%Y-%m-%d").to_string() },
        "measured": {
            "tasks_completed": tasks_completed, "tasks_created": tasks_created, "tasks_open_now": tasks_open,
            "focus_sessions": sessions, "focus_sessions_completed": completed_sessions,
            "focus_minutes": focused_ms / 60_000, "focus_by_task": focus_by_task,
            "habits": habits, "journal_entries": journal_entries,
        },
        "self_reported": {
            "checkins": checkins.len(),
            "mood": { "average": average(&mood), "reports": mood.len() },
            "energy": { "average": average(&energy), "reports": energy.len() },
            "stress": { "average": average(&stress), "reports": stress.len() },
            "sleep_hours": { "average": average(&sleep), "reports": sleep.len() },
            "outcomes": outcomes,
        },
        "caveats": caveats,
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
            "What the records of the last days show: measured data and the user's self-reports, kept apart, with caveats. Use it for feedback on productivity, routines or wellbeing; say what is recorded and what is your interpretation, and do not judge the person by output.",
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
        execute(&core, "checkin.add", json!({ "mood": 4, "energy": 2 })).unwrap();
        execute(&core, "checkin.add", json!({ "mood": 2 })).unwrap();
        let habit = execute(&core, "habit.save", json!({ "name": "Walk" })).unwrap();
        execute(&core, "habit.log", json!({ "id": habit["id"] })).unwrap();
        let review = execute(&core, "review.summary", json!({ "days": 7 })).unwrap();
        assert_eq!(review["measured"]["tasks_completed"], 1);
        assert_eq!(review["measured"]["habits"][0]["days_done"], 1);
        assert_eq!(review["self_reported"]["mood"]["average"], 3.0);
        assert_eq!(review["self_reported"]["mood"]["reports"], 2);
        assert_eq!(review["self_reported"]["energy"]["reports"], 1);
        assert!(review["self_reported"]["sleep_hours"]["average"].is_null());
        let caveats = review["caveats"].to_string();
        assert!(
            caveats.contains("Wellbeing check-ins in this period: 2")
                && caveats.contains("medical assessment")
        );
    }
}
