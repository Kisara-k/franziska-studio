//! Tasks and projects: the authoritative task list. Today, Planner, widgets and the
//! character all read and change tasks through these operations.

use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{OpDef, Risk};
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

const COLUMNS: &str = "id, title, notes, status, priority, due_date, planned_date, estimate_minutes, project, goal_id, parent_id, created_at, updated_at, completed_at, planned_time";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    Ok(json!({
        "id": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)?, "notes": r.get::<_, String>(2)?,
        "status": r.get::<_, String>(3)?, "priority": r.get::<_, i64>(4)?,
        "due_date": r.get::<_, Option<String>>(5)?, "planned_date": r.get::<_, Option<String>>(6)?,
        "estimate_minutes": r.get::<_, Option<i64>>(7)?, "project": r.get::<_, String>(8)?,
        "goal_id": r.get::<_, Option<String>>(9)?, "parent_id": r.get::<_, Option<String>>(10)?,
        "created_at": r.get::<_, String>(11)?, "updated_at": r.get::<_, String>(12)?,
        "completed_at": r.get::<_, Option<String>>(13)?,
        "planned_time": r.get::<_, Option<String>>(14)?,
    }))
}

pub fn get(conn: &Connection, id: &str) -> Result<Value, OpError> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM tasks WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or_else(|| OpError::not_found("The task"))
}

pub fn list(conn: &Connection, status: Option<&str>) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM tasks WHERE (?1 IS NULL OR status = ?1)
         ORDER BY status = 'done', priority DESC, coalesce(due_date, '9999') ASC, created_at ASC"
    ))?;
    let rows = stmt.query_map([status], row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn valid_date(date: &Option<String>) -> Result<(), OpError> {
    match date {
        Some(d) if !d.is_empty() && chrono::NaiveDate::parse_from_str(d, "%Y-%m-%d").is_err() => {
            Err(OpError::invalid("Dates are written as YYYY-MM-DD"))
        }
        _ => Ok(()),
    }
}

fn none_if_empty(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.trim().is_empty())
}

#[derive(Deserialize, Default)]
struct NewTask {
    title: String,
    #[serde(default)]
    notes: String,
    #[serde(default)]
    priority: i64,
    due_date: Option<String>,
    planned_date: Option<String>,
    estimate_minutes: Option<i64>,
    #[serde(default)]
    project: String,
    goal_id: Option<String>,
    parent_id: Option<String>,
}

fn insert(conn: &Connection, task: NewTask) -> Result<String, OpError> {
    let title = task.title.trim();
    if title.is_empty() {
        return Err(OpError::invalid("A task needs a title"));
    }
    valid_date(&task.due_date)?;
    valid_date(&task.planned_date)?;
    if let Some(parent) = &task.parent_id {
        get(conn, parent)?;
    }
    let id = new_id();
    conn.execute(
        "INSERT INTO tasks(id, title, notes, priority, due_date, planned_date, estimate_minutes, project, goal_id, parent_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
        (
            &id, title, task.notes.trim(), task.priority.clamp(0, 3),
            none_if_empty(task.due_date), none_if_empty(task.planned_date), task.estimate_minutes.filter(|m| *m != 0),
            task.project.trim(), none_if_empty(task.goal_id), task.parent_id, now(),
        ),
    )?;
    Ok(id)
}

fn changed(core: &Core, id: &str) {
    core.emit("task.changed", json!({ "id": id }));
}

fn op_create(core: &Arc<Core>, input: Value) -> OpResult {
    let id = insert(&core.db(), parse(input)?)?;
    changed(core, &id);
    get(&core.db(), &id)
}

#[derive(Deserialize)]
struct ManyInput {
    tasks: Vec<NewTask>,
    /// Optional parent the new tasks belong to.
    parent_id: Option<String>,
}

/// Saves several tasks at once, all or none. Offered to the character for breaking an
/// objective into steps; it needs approval, so nothing is saved before the user agrees.
fn op_create_many(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ManyInput = parse(input)?;
    if input.tasks.is_empty() {
        return Err(OpError::invalid("There are no tasks to save"));
    }
    let mut ids = Vec::new();
    {
        let mut conn = core.db();
        let tx = conn.transaction()?;
        for mut task in input.tasks {
            if task.parent_id.is_none() {
                task.parent_id = input.parent_id.clone();
            }
            ids.push(insert(&tx, task)?);
        }
        tx.commit()?;
    }
    core.emit("task.changed", json!({ "ids": ids }));
    let conn = core.db();
    let created: Result<Vec<Value>, OpError> = ids.iter().map(|id| get(&conn, id)).collect();
    Ok(json!({ "created": created? }))
}

#[derive(Deserialize)]
struct ListInput {
    status: Option<String>,
}

fn op_list(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ListInput = parse(if input.is_null() { json!({}) } else { input })?;
    Ok(json!(list(&core.db(), input.status.as_deref())?))
}

#[derive(Deserialize)]
struct UpdateInput {
    id: String,
    title: Option<String>,
    notes: Option<String>,
    priority: Option<i64>,
    /// An empty string clears the date.
    due_date: Option<String>,
    planned_date: Option<String>,
    planned_time: Option<String>,
    /// 0 clears the estimate.
    estimate_minutes: Option<i64>,
    project: Option<String>,
    goal_id: Option<String>,
}

fn op_update(core: &Arc<Core>, input: Value) -> OpResult {
    let input: UpdateInput = parse(input)?;
    // The character changes a planned day or time only through a proposal the user
    // approves. Tool input reaches this operation unchecked, so the rule is kept here.
    if crate::ops::caller_thread().is_some()
        && (input.planned_date.is_some() || input.planned_time.is_some())
    {
        return Err(OpError::new(
            "needs_proposal",
            "A task's planned day or time is not changed this way. Use plan_propose: the user sees the change and approves it. Nothing was changed.",
        ));
    }
    valid_date(&input.due_date)?;
    valid_date(&input.planned_date)?;
    {
        let conn = core.db();
        let current = get(&conn, &input.id)?;
        let title = input
            .title
            .as_deref()
            .map(str::trim)
            .unwrap_or_else(|| current["title"].as_str().unwrap_or(""));
        if title.is_empty() {
            return Err(OpError::invalid("A task needs a title"));
        }
        let keep = |new: Option<String>, key: &str| -> Option<String> {
            match new {
                Some(v) => none_if_empty(Some(v)),
                None => current[key].as_str().map(str::to_string),
            }
        };
        conn.execute(
            "UPDATE tasks SET title = ?2, notes = ?3, priority = ?4, due_date = ?5, planned_date = ?6,
                              estimate_minutes = ?7, project = ?8, goal_id = ?9, updated_at = ?10, planned_time = ?11 WHERE id = ?1",
            (
                &input.id,
                title,
                input.notes.unwrap_or_else(|| current["notes"].as_str().unwrap_or("").to_string()),
                input.priority.unwrap_or_else(|| current["priority"].as_i64().unwrap_or(0)).clamp(0, 3),
                keep(input.due_date, "due_date"),
                keep(input.planned_date, "planned_date"),
                input.estimate_minutes.or_else(|| current["estimate_minutes"].as_i64()).filter(|m| *m != 0),
                input.project.unwrap_or_else(|| current["project"].as_str().unwrap_or("").to_string()),
                keep(input.goal_id, "goal_id"),
                now(),
                keep(input.planned_time, "planned_time"),
            ),
        )?;
    }
    changed(core, &input.id);
    get(&core.db(), &input.id)
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

fn set_status(core: &Arc<Core>, id: &str, done: bool) -> OpResult {
    {
        let conn = core.db();
        let current = get(&conn, id)?;
        // Completing a task that is already complete is not an error and changes nothing.
        if (current["status"] == "done") != done {
            conn.execute(
                "UPDATE tasks SET status = ?2, completed_at = ?3, updated_at = ?4 WHERE id = ?1",
                (
                    id,
                    if done { "done" } else { "open" },
                    done.then(now),
                    now(),
                ),
            )?;
        }
    }
    changed(core, id);
    get(&core.db(), id)
}

fn op_complete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    set_status(core, &input.id, true)
}

fn op_reopen(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    set_status(core, &input.id, false)
}

fn op_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    let removed = core
        .db()
        .execute("DELETE FROM tasks WHERE id = ?1", [&input.id])?;
    if removed == 0 {
        return Err(OpError::not_found("The task"));
    }
    changed(core, &input.id);
    Ok(json!({ "deleted": true }))
}

/// What an approval of saving several tasks is bound to: their titles. A list that the
/// operation would refuse is refused here, before the user is asked.
fn many_target(_core: &Core, input: &Value) -> Result<Value, OpError> {
    let titles: Vec<&str> = input["tasks"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|t| t["title"].as_str().unwrap_or("").trim())
        .collect();
    if titles.is_empty() {
        return Err(OpError::invalid("There are no tasks to save"));
    }
    if titles.iter().any(|t| t.is_empty()) {
        return Err(OpError::invalid("A task needs a title"));
    }
    Ok(json!({ "titles": titles }))
}

/// What an approval of an operation on one task is bound to.
fn target(core: &Core, input: &Value) -> Result<Value, OpError> {
    let task = get(&core.db(), input["id"].as_str().unwrap_or(""))?;
    Ok(json!({ "name": task["title"], "status": task["status"], "updated_at": task["updated_at"] }))
}

pub fn summary_for_prompt(core: &Core) -> String {
    let conn = core.db();
    let Ok(open) = list(&conn, Some("open")) else {
        return String::new();
    };
    if open.is_empty() {
        return "Tasks: none open.".into();
    }
    let mut out = format!(
        "Tasks: {} open. The first few (use task_list for all, and for ids):\n",
        open.len()
    );
    for task in open.iter().take(6) {
        let due = task["due_date"]
            .as_str()
            .map(|d| format!(", due {d}"))
            .unwrap_or_default();
        out.push_str(&format!(
            "- {} (id {}{due})\n",
            task["title"].as_str().unwrap_or(""),
            task["id"].as_str().unwrap_or("")
        ));
    }
    out
}

fn task_properties() -> Value {
    json!({
        "title": { "type": "string" },
        "notes": { "type": "string" },
        "priority": { "type": "integer", "description": "0 none, 1 low, 2 medium, 3 high" },
        "due_date": { "type": "string", "description": "YYYY-MM-DD" },
        "planned_date": { "type": "string", "description": "The day it is planned for, YYYY-MM-DD" },
        "estimate_minutes": { "type": "integer" },
        "project": { "type": "string" }
    })
}

fn create_schema() -> Value {
    json!({ "type": "object", "properties": task_properties(), "required": ["title"] })
}

fn many_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "tasks": { "type": "array", "items": { "type": "object", "properties": task_properties(), "required": ["title"] } },
            "parent_id": { "type": "string", "description": "Existing task these are steps of, if any" }
        },
        "required": ["tasks"]
    })
}

fn update_schema() -> Value {
    let mut properties = task_properties();
    properties["id"] = json!({ "type": "string" });
    // Moving a task on the plan is plan_propose's, with the user's approval.
    if let Some(map) = properties.as_object_mut() {
        map.remove("planned_date");
    }
    json!({ "type": "object", "properties": properties, "required": ["id"] })
}

fn id_schema() -> Value {
    json!({ "type": "object", "properties": { "id": { "type": "string", "description": "The task's id from task_list" } }, "required": ["id"] })
}

fn list_schema() -> Value {
    json!({ "type": "object", "properties": { "status": { "type": "string", "enum": ["open", "done"] } } })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new("task.list", "List the user's tasks with their ids", Risk::Read, op_list).tool(list_schema),
        OpDef::new("task.create", "Create one task", Risk::Write, op_create).tool(create_schema),
        OpDef::new(
            "task.create_many",
            "Save several tasks at once, for example the steps of a larger objective. The user is shown the list and must approve it before anything is saved.",
            Risk::Confirm,
            op_create_many,
        )
        .tool(many_schema)
        .target(many_target),
        OpDef::new(
            "task.update",
            "Change a task's title, notes, priority, due date, estimate or project. Not its planned day or time: that is plan_propose.",
            Risk::Write,
            op_update,
        )
        .tool(update_schema),
        OpDef::new("task.complete", "Mark a task as done", Risk::Write, op_complete).tool(id_schema),
        OpDef::new("task.reopen", "Mark a done task as open again", Risk::Write, op_reopen).tool(id_schema),
        OpDef::new("task.delete", "Delete a task permanently", Risk::Confirm, op_delete)
            .tool(id_schema)
            .target(target),
    ]
}

#[cfg(test)]
mod tests {
    use crate::core::testing::core;
    use crate::ops::execute;
    use serde_json::{Value, json};

    #[test]
    fn create_edit_complete_and_delete() {
        let (core, events, _dir) = core();
        let task = execute(
            &core,
            "task.create",
            json!({ "title": " Write report ", "priority": 9 }),
        )
        .unwrap();
        assert_eq!(task["title"], "Write report");
        assert_eq!(task["priority"], 3);
        let id = task["id"].as_str().unwrap();
        execute(
            &core,
            "task.update",
            json!({ "id": id, "due_date": "2026-12-03", "project": "Work" }),
        )
        .unwrap();
        let done = execute(&core, "task.complete", json!({ "id": id })).unwrap();
        assert_eq!(done["status"], "done");
        assert!(done["completed_at"].is_string());
        // Completing again is the same result, not an error and not a second record.
        let again = execute(&core, "task.complete", json!({ "id": id })).unwrap();
        assert_eq!(again["completed_at"], done["completed_at"]);
        execute(&core, "task.update", json!({ "id": id, "due_date": "" })).unwrap();
        assert!(execute(&core, "task.list", Value::Null).unwrap()[0]["due_date"].is_null());
        for (sent, kept) in [
            (json!(15), json!(15)),
            (Value::Null, json!(15)),
            (json!(0), Value::Null),
        ] {
            let input = json!({ "id": id, "estimate_minutes": sent });
            assert_eq!(
                execute(&core, "task.update", input).unwrap()["estimate_minutes"],
                kept
            );
        }
        execute(&core, "task.delete", json!({ "id": id })).unwrap();
        assert!(
            execute(&core, "task.list", Value::Null)
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );
        assert!(events.lock().unwrap().iter().all(|e| e.0 == "task.changed"));
    }

    #[test]
    fn the_character_cannot_move_a_task_on_the_plan_without_a_proposal() {
        let (core, _, _dir) = core();
        let task = execute(
            &core,
            "task.create",
            json!({ "title": "Write report", "planned_date": "2030-01-07" }),
        )
        .unwrap();
        let id = task["id"].as_str().unwrap();
        let thread = execute(&core, "thread.create", json!({ "mode": "normal" })).unwrap();
        let thread = thread["id"].as_str().unwrap();
        for change in [
            json!({ "id": id, "planned_date": "2030-01-09" }),
            json!({ "id": id, "planned_date": "" }),
            json!({ "id": id, "planned_time": "10:00" }),
        ] {
            let refused =
                crate::ops::execute_for_thread(&core, thread, "task.update", change).unwrap_err();
            assert_eq!(refused.code, "needs_proposal");
            assert!(refused.message.contains("plan_propose"));
        }
        // Everything else it may still change, and the plan did not move.
        let renamed = crate::ops::execute_for_thread(
            &core,
            thread,
            "task.update",
            json!({ "id": id, "title": "Write the report" }),
        )
        .unwrap();
        assert_eq!(renamed["planned_date"], "2030-01-07");
        // The user's own edit, from the interface, is unaffected.
        let moved = execute(
            &core,
            "task.update",
            json!({ "id": id, "planned_date": "2030-01-09" }),
        )
        .unwrap();
        assert_eq!(moved["planned_date"], "2030-01-09");
        let schema = (crate::ops::find("task.update").unwrap().tool.unwrap())();
        assert!(schema["properties"]["planned_date"].is_null());
    }

    #[test]
    fn invalid_input_is_rejected_and_saving_many_is_all_or_nothing() {
        let (core, _, _dir) = core();
        assert!(execute(&core, "task.create", json!({ "title": " " })).is_err());
        assert!(
            execute(
                &core,
                "task.create",
                json!({ "title": "x", "due_date": "tomorrow" })
            )
            .is_err()
        );
        let bad = execute(
            &core,
            "task.create_many",
            json!({ "tasks": [{ "title": "one" }, { "title": "" }] }),
        );
        assert!(bad.is_err());
        assert!(
            execute(&core, "task.list", Value::Null)
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );
        let ok = execute(
            &core,
            "task.create_many",
            json!({ "tasks": [{ "title": "one" }, { "title": "two" }] }),
        )
        .unwrap();
        assert_eq!(ok["created"].as_array().unwrap().len(), 2);
    }
}
