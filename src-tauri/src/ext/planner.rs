//! Planning and the schedule: which tasks are planned for which day and time, the fixed
//! commitments of a day, how much time is free, and what comes next. Tasks stay owned by
//! the task list; planning only sets their planned day and time. Commitments are never
//! changed silently: the character's plan changes are proposals that need approval.

use super::{duration_text, focus, tasks};
use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{OpDef, Risk};
use crate::settings;
use chrono::{Local, NaiveDate, NaiveTime, Utc};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

fn valid_date(date: &str) -> Result<(), OpError> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map(|_| ())
        .map_err(|_| OpError::invalid("Dates are written as YYYY-MM-DD"))
}

fn parse_time(time: &str) -> Result<NaiveTime, OpError> {
    NaiveTime::parse_from_str(time, "%H:%M")
        .map_err(|_| OpError::invalid("Times are written as HH:MM"))
}

fn minutes_between(from: &str, to: &str) -> i64 {
    match (parse_time(from), parse_time(to)) {
        (Ok(a), Ok(b)) => (b - a).num_minutes().max(0),
        _ => 0,
    }
}

fn event_row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)?, "date": r.get::<_, String>(2)?,
        "start_time": r.get::<_, String>(3)?, "end_time": r.get::<_, String>(4)?, "notes": r.get::<_, String>(5)?,
    }))
}

fn events(conn: &Connection, from: &str, to: &str) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(
        "SELECT id, title, date, start_time, end_time, notes FROM events WHERE date >= ?1 AND date <= ?2 ORDER BY date, start_time",
    )?;
    let rows = stmt.query_map([from, to], event_row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// One day as planned: commitments, planned tasks and the time that is left.
pub fn day(core: &Core, date: &str) -> Result<Value, OpError> {
    valid_date(date)?;
    let setting = settings::get(core, "planner")?;
    let conn = core.db();
    let events = events(&conn, date, date)?;
    let today = Local::now().format("%Y-%m-%d").to_string();
    let mut planned = Vec::new();
    let mut due = Vec::new();
    for task in tasks::list(&conn, None)? {
        let open = task["status"] == "open";
        if task["planned_date"] == date {
            planned.push(task);
        } else if open
            && (task["due_date"] == date
                || (date == today && task["due_date"].as_str().is_some_and(|d| d < date)))
        {
            // Due on this day, or overdue when looking at today, but not planned for it.
            due.push(task);
        }
    }
    planned.sort_by(|a, b| {
        let key = |t: &Value| {
            (
                t["status"] == "done",
                t["planned_time"].as_str().unwrap_or("99:99").to_string(),
            )
        };
        key(a).cmp(&key(b))
    });
    let available = minutes_between(
        setting["day_start"].as_str().unwrap_or("09:00"),
        setting["day_end"].as_str().unwrap_or("18:00"),
    );
    let committed: i64 = events
        .iter()
        .map(|e| {
            minutes_between(
                e["start_time"].as_str().unwrap_or(""),
                e["end_time"].as_str().unwrap_or(""),
            )
        })
        .sum();
    let planned_minutes: i64 = planned
        .iter()
        .filter(|t| t["status"] == "open")
        .map(|t| t["estimate_minutes"].as_i64().unwrap_or(0))
        .sum();
    let unestimated = planned
        .iter()
        .filter(|t| t["status"] == "open" && t["estimate_minutes"].is_null())
        .count();
    Ok(json!({
        "date": date,
        "events": events,
        "planned": planned,
        "due_unplanned": due,
        "available_minutes": available,
        "committed_minutes": committed,
        "planned_minutes": planned_minutes,
        "free_minutes": available - committed - planned_minutes,
        "unestimated_tasks": unestimated,
    }))
}

#[derive(Deserialize)]
struct DayInput {
    date: Option<String>,
}

fn op_day(core: &Arc<Core>, input: Value) -> OpResult {
    let input: DayInput = parse(if input.is_null() { json!({}) } else { input })?;
    day(
        core,
        &input
            .date
            .unwrap_or_else(|| Local::now().format("%Y-%m-%d").to_string()),
    )
}

#[derive(Deserialize)]
struct WeekInput {
    /// Any date; the seven days starting there are returned.
    from: String,
}

fn op_week(core: &Arc<Core>, input: Value) -> OpResult {
    let input: WeekInput = parse(input)?;
    let start = NaiveDate::parse_from_str(&input.from, "%Y-%m-%d")
        .map_err(|_| OpError::invalid("Dates are written as YYYY-MM-DD"))?;
    let days: Result<Vec<Value>, OpError> = (0..7)
        .map(|i| {
            day(
                core,
                &(start + chrono::Duration::days(i))
                    .format("%Y-%m-%d")
                    .to_string(),
            )
        })
        .collect();
    Ok(json!(days?))
}

#[derive(Deserialize)]
struct Change {
    task_id: String,
    /// The day to plan the task for; an empty string takes it off the plan.
    planned_date: String,
    planned_time: Option<String>,
}

#[derive(Deserialize)]
struct SetInput {
    changes: Vec<Change>,
}

/// Applies plan changes, all or none.
fn op_set(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SetInput = parse(input)?;
    if input.changes.is_empty() {
        return Err(OpError::invalid("There are no changes to apply"));
    }
    {
        let mut conn = core.db();
        let tx = conn.transaction()?;
        for change in &input.changes {
            tasks::get(&tx, &change.task_id)?;
            if !change.planned_date.is_empty() {
                valid_date(&change.planned_date)?;
            }
            let time = change.planned_time.as_deref().filter(|t| !t.is_empty());
            if let Some(time) = time {
                parse_time(time)?;
            }
            tx.execute(
                "UPDATE tasks SET planned_date = ?2, planned_time = ?3, updated_at = ?4 WHERE id = ?1",
                (
                    &change.task_id,
                    (!change.planned_date.is_empty()).then_some(&change.planned_date),
                    if change.planned_date.is_empty() { None } else { time },
                    now(),
                ),
            )?;
        }
        tx.commit()?;
    }
    core.emit("task.changed", json!({ "planned": true }));
    Ok(json!({ "applied": input.changes.len() }))
}

/// What an approval of a plan change is bound to: the tasks as they are now.
fn set_target(core: &Core, input: &Value) -> Result<Value, OpError> {
    let conn = core.db();
    let mut names = Vec::new();
    let mut state = Vec::new();
    for change in input["changes"].as_array().into_iter().flatten() {
        let task = tasks::get(&conn, change["task_id"].as_str().unwrap_or(""))?;
        let date = change["planned_date"].as_str().unwrap_or("");
        let title = task["title"].as_str().unwrap_or("");
        names.push(
            match (
                date.is_empty(),
                change["planned_time"].as_str().filter(|t| !t.is_empty()),
            ) {
                (true, _) => format!("take \"{title}\" off the plan"),
                (false, Some(time)) => format!("\"{title}\" on {date} at {time}"),
                (false, None) => format!("\"{title}\" on {date}"),
            },
        );
        state.push(json!([
            task["id"],
            task["planned_date"],
            task["status"],
            task["updated_at"]
        ]));
    }
    Ok(json!({ "name": names.join("; "), "state": state }))
}

#[derive(Deserialize)]
struct EventInput {
    id: Option<String>,
    title: String,
    date: String,
    start_time: String,
    end_time: String,
    #[serde(default)]
    notes: String,
}

fn op_event_save(core: &Arc<Core>, input: Value) -> OpResult {
    let input: EventInput = parse(input)?;
    let title = input.title.trim();
    if title.is_empty() {
        return Err(OpError::invalid("An entry needs a title"));
    }
    valid_date(&input.date)?;
    if parse_time(&input.end_time)? <= parse_time(&input.start_time)? {
        return Err(OpError::invalid("The end must be after the start"));
    }
    let id = input.id.unwrap_or_else(new_id);
    core.db().execute(
        "INSERT INTO events(id, title, date, start_time, end_time, notes, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)
         ON CONFLICT(id) DO UPDATE SET title = excluded.title, date = excluded.date, start_time = excluded.start_time,
            end_time = excluded.end_time, notes = excluded.notes, updated_at = excluded.updated_at",
        (&id, title, &input.date, &input.start_time, &input.end_time, input.notes.trim(), now()),
    )?;
    core.emit("plan.changed", json!({ "id": id }));
    Ok(json!({ "id": id }))
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

fn op_event_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM events WHERE id = ?1", [&input.id])?;
    core.emit("plan.changed", json!({ "id": input.id }));
    Ok(json!({ "deleted": true }))
}

/// What to do next, from the records alone: the running session, then what is planned for
/// now, then what is overdue or due, then priority. Each candidate carries its reason.
pub fn next(core: &Core) -> Result<Value, OpError> {
    let today = Local::now().format("%Y-%m-%d").to_string();
    let clock = Local::now().format("%H:%M").to_string();
    let plan = day(core, &today)?;
    let conn = core.db();
    let session = focus::current(&conn, Utc::now())?;
    let mut candidates: Vec<Value> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut push = |task: &Value, reason: String, candidates: &mut Vec<Value>| {
        if task["status"] == "open" && seen.insert(task["id"].as_str().unwrap_or("").to_string()) {
            candidates.push(json!({ "task": task, "reason": reason }));
        }
    };
    if let Some(s) = &session
        && let Some(task_id) = s["task_id"].as_str()
        && let Ok(task) = tasks::get(&conn, task_id)
    {
        push(
            &task,
            "You are in a focus session on it".into(),
            &mut candidates,
        );
    }
    for task in plan["planned"].as_array().into_iter().flatten() {
        let reason = match task["planned_time"].as_str() {
            Some(time) if time <= clock.as_str() => {
                format!("Planned for {time} today, which has passed")
            }
            Some(time) => format!("Planned for {time}"),
            None => "Planned for today".to_string(),
        };
        push(task, reason, &mut candidates);
    }
    for task in plan["due_unplanned"].as_array().into_iter().flatten() {
        let overdue = task["due_date"]
            .as_str()
            .is_some_and(|d| d < today.as_str());
        push(
            task,
            if overdue {
                format!("Overdue since {}", task["due_date"].as_str().unwrap_or(""))
            } else {
                "Due today".into()
            },
            &mut candidates,
        );
    }
    for task in tasks::list(&conn, Some("open"))?
        .iter()
        .filter(|t| t["priority"].as_i64().unwrap_or(0) >= 2)
        .take(3)
    {
        push(task, "High priority".into(), &mut candidates);
    }
    let upcoming = plan["events"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|e| e["end_time"].as_str().unwrap_or("") > clock.as_str())
        .cloned();
    Ok(json!({
        "now": clock,
        "session": session,
        "next_event": upcoming,
        "candidates": candidates.into_iter().take(5).collect::<Vec<_>>(),
        "free_minutes": plan["free_minutes"],
    }))
}

fn op_next(core: &Arc<Core>, _input: Value) -> OpResult {
    next(core)
}

/// A day's plan in one line: how many tasks, how much time is left, and the commitments.
pub fn summary(plan: &Value) -> String {
    let events: Vec<String> = plan["events"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|e| {
            format!(
                "{}-{} {}",
                e["start_time"].as_str().unwrap_or(""),
                e["end_time"].as_str().unwrap_or(""),
                e["title"].as_str().unwrap_or("")
            )
        })
        .collect();
    let open = open_planned(plan).len();
    let free = plan["free_minutes"].as_i64().unwrap_or(0);
    format!(
        "Today's plan: {open} {} planned, {} of {}. Commitments: {}.",
        if open == 1 { "task" } else { "tasks" },
        if free < 0 {
            format!("over by {}", duration_text(-free))
        } else {
            format!("{} free", duration_text(free))
        },
        duration_text(plan["available_minutes"].as_i64().unwrap_or(0)),
        if events.is_empty() {
            "none".to_string()
        } else {
            events.join(", ")
        }
    )
}

fn open_planned(plan: &Value) -> Vec<&Value> {
    plan["planned"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|t| t["status"] == "open")
        .collect()
}

/// The summary and the planned tasks with their ids, for the character only.
pub fn summary_for_prompt(core: &Core) -> String {
    let today = Local::now().format("%Y-%m-%d").to_string();
    let Ok(plan) = day(core, &today) else {
        return String::new();
    };
    let open = open_planned(&plan);
    let mut out = summary(&plan);
    // Named, so that a lighter day can be proposed without first asking what is planned.
    if !open.is_empty() {
        out.push_str("\nPlanned for today:");
        for task in open.iter().take(PROMPT_TASKS) {
            out.push_str(&format!(
                "\n- {}{} (id {})",
                task["planned_time"]
                    .as_str()
                    .map(|t| format!("{t} "))
                    .unwrap_or_default(),
                task["title"].as_str().unwrap_or(""),
                task["id"].as_str().unwrap_or("")
            ));
        }
        if open.len() > PROMPT_TASKS {
            out.push_str(&format!("\n- and {} more", open.len() - PROMPT_TASKS));
        }
    }
    out
}

/// How many of today's planned tasks are named in the character's context.
const PROMPT_TASKS: usize = 8;

fn day_schema() -> Value {
    json!({ "type": "object", "properties": { "date": { "type": "string", "description": "YYYY-MM-DD; today when omitted" } } })
}

fn set_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "changes": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "task_id": { "type": "string" },
                        "planned_date": { "type": "string", "description": "YYYY-MM-DD, or empty to take the task off the plan" },
                        "planned_time": { "type": "string", "description": "HH:MM, optional" }
                    },
                    "required": ["task_id", "planned_date"]
                }
            }
        },
        "required": ["changes"]
    })
}

fn empty_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new("plan.day", "The plan of one day: commitments, planned tasks, tasks due, and free time", Risk::Read, op_day).tool(day_schema),
        OpDef::new("plan.week", "Seven days of the plan", Risk::Read, op_week),
        OpDef::new("plan.next", "What the records suggest doing next, with the reason for each candidate", Risk::Read, op_next).tool(empty_schema),
        OpDef::new("plan.move", "Plan tasks for a day and time, directly", Risk::Write, op_set),
        OpDef::new(
            "plan.propose",
            "Propose changes to the user's plan (which task on which day and time). The user sees the proposal and must approve it; nothing is committed before that.",
            Risk::Confirm,
            op_set,
        )
        .tool(set_schema)
        .target(set_target),
        OpDef::new("plan.event_save", "Add or change a commitment on the schedule", Risk::Write, op_event_save),
        OpDef::new("plan.event_delete", "Remove a commitment from the schedule", Risk::Write, op_event_delete),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn today() -> String {
        Local::now().format("%Y-%m-%d").to_string()
    }

    #[test]
    fn a_day_shows_commitments_planned_tasks_and_the_time_left() {
        let (core, _, _dir) = core();
        let task = execute(
            &core,
            "task.create",
            json!({ "title": "Draft", "estimate_minutes": 90 }),
        )
        .unwrap();
        execute(
            &core,
            "task.create",
            json!({ "title": "Overdue thing", "due_date": "2020-01-01" }),
        )
        .unwrap();
        execute(&core, "plan.move", json!({ "changes": [{ "task_id": task["id"], "planned_date": today(), "planned_time": "10:00" }] })).unwrap();
        execute(&core, "plan.event_save", json!({ "title": "Dentist", "date": today(), "start_time": "14:00", "end_time": "15:00" })).unwrap();
        let plan = execute(&core, "plan.day", json!({})).unwrap();
        assert_eq!(plan["planned"][0]["planned_time"], "10:00");
        assert_eq!(plan["due_unplanned"][0]["title"], "Overdue thing");
        assert_eq!(plan["available_minutes"], 540);
        assert_eq!(plan["free_minutes"], 540 - 60 - 90);
        assert_eq!(plan["unestimated_tasks"], 0);
    }

    #[test]
    fn the_characters_context_names_todays_open_planned_tasks() {
        let (core, _, _dir) = core();
        assert!(!summary_for_prompt(&core).contains("Planned for today"));
        let mut done = None;
        for n in 1..=10 {
            let task = execute(
                &core,
                "task.create",
                json!({ "title": format!("Task {n}"), "planned_date": today() }),
            )
            .unwrap();
            done.get_or_insert(task);
        }
        let first = done.unwrap();
        execute(&core, "plan.move", json!({ "changes": [{ "task_id": first["id"], "planned_date": today(), "planned_time": "09:30" }] })).unwrap();
        let text = summary_for_prompt(&core);
        assert!(text.contains("10 tasks planned"), "{text}");
        assert!(
            text.contains(&format!(
                "- 09:30 Task 1 (id {})",
                first["id"].as_str().unwrap()
            )),
            "{text}"
        );
        assert!(text.contains("- and 2 more"), "{text}");
        execute(&core, "task.complete", json!({ "id": first["id"] })).unwrap();
        let text = summary_for_prompt(&core);
        assert!(
            !text.contains("Task 1 (") && text.contains("- and 1 more"),
            "{text}"
        );
    }

    #[test]
    fn plan_changes_are_all_or_nothing_and_events_are_validated() {
        let (core, _, _dir) = core();
        let task = execute(&core, "task.create", json!({ "title": "A" })).unwrap();
        let bad = execute(
            &core,
            "plan.move",
            json!({ "changes": [
            { "task_id": task["id"], "planned_date": today() },
            { "task_id": "missing", "planned_date": today() }
        ] }),
        );
        assert!(bad.is_err());
        assert!(execute(&core, "task.list", Value::Null).unwrap()[0]["planned_date"].is_null());
        assert!(
            execute(
                &core,
                "plan.event_save",
                json!({ "title": "x", "date": today(), "start_time": "10:00", "end_time": "09:00" })
            )
            .is_err()
        );
    }

    #[test]
    fn next_gives_reasons_and_does_not_change_the_plan() {
        let (core, events, _dir) = core();
        let a = execute(&core, "task.create", json!({ "title": "Planned one" })).unwrap();
        execute(
            &core,
            "task.create",
            json!({ "title": "Urgent", "priority": 3 }),
        )
        .unwrap();
        execute(
            &core,
            "plan.move",
            json!({ "changes": [{ "task_id": a["id"], "planned_date": today() }] }),
        )
        .unwrap();
        let before = events.lock().unwrap().len();
        let next = execute(&core, "plan.next", Value::Null).unwrap();
        assert_eq!(next["candidates"][0]["task"]["title"], "Planned one");
        assert_eq!(next["candidates"][0]["reason"], "Planned for today");
        assert_eq!(next["candidates"][1]["reason"], "High priority");
        assert_eq!(events.lock().unwrap().len(), before);
    }

    #[test]
    fn a_proposed_plan_names_what_would_move() {
        let (core, _, _dir) = core();
        let a = execute(&core, "task.create", json!({ "title": "Write essay" })).unwrap();
        let target = set_target(&core, &json!({ "changes": [{ "task_id": a["id"], "planned_date": "2026-12-01", "planned_time": "09:30" }] })).unwrap();
        assert_eq!(target["name"], "\"Write essay\" on 2026-12-01 at 09:30");
        let off = set_target(
            &core,
            &json!({ "changes": [{ "task_id": a["id"], "planned_date": "" }] }),
        )
        .unwrap();
        assert_eq!(off["name"], "take \"Write essay\" off the plan");
    }

    #[test]
    fn a_planned_time_that_has_passed_is_said_to_have_passed() {
        let (core, _, _dir) = core();
        let task = execute(&core, "task.create", json!({ "title": "Early one" })).unwrap();
        execute(&core, "plan.move", json!({ "changes": [{ "task_id": task["id"], "planned_date": today(), "planned_time": "00:00" }] })).unwrap();
        let next = execute(&core, "plan.next", Value::Null).unwrap();
        assert_eq!(
            next["candidates"][0]["reason"],
            "Planned for 00:00 today, which has passed"
        );
    }
}
