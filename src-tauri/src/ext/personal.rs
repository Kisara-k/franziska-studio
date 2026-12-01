//! Personal management: habits, wellbeing check-ins, journal, goals and reported outcomes.
//! These are the user's own records. Everything is dated and carries its source; nothing
//! here infers a condition, and an aspiration never becomes a task on its own.

use super::notifications::{self, Intent};
use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{self, OpDef, Risk};
use chrono::{DateTime, Datelike, Duration, Local, NaiveDate, Utc};
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn valid_date(date: &str) -> Result<NaiveDate, OpError> {
    NaiveDate::parse_from_str(date, "%Y-%m-%d")
        .map_err(|_| OpError::invalid("Dates are written as YYYY-MM-DD"))
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

// ---- habits ---------------------------------------------------------------------------

fn habit_days(text: &str) -> Vec<u32> {
    serde_json::from_str::<Vec<u32>>(text).unwrap_or_default()
}

fn scheduled_on(days: &[u32], date: NaiveDate) -> bool {
    days.contains(&date.weekday().num_days_from_monday())
}

/// Habits with what happened recently. Progress is a count of days done, never a streak
/// that a missed day would break.
pub fn habits(conn: &Connection, on: &str) -> Result<Vec<Value>, OpError> {
    let date = valid_date(on)?;
    let since = (date - Duration::days(27)).format("%Y-%m-%d").to_string();
    let week = (date - Duration::days(6)).format("%Y-%m-%d").to_string();
    let mut stmt = conn.prepare(
        "SELECT id, name, days, remind_time, status, pause_note FROM habits ORDER BY created_at",
    )?;
    let rows: Vec<(String, String, String, Option<String>, String, String)> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let mut out = Vec::new();
    for (id, name, days, remind_time, status, pause_note) in rows {
        let days = habit_days(&days);
        let logged: Vec<String> = conn
            .prepare("SELECT date FROM habit_logs WHERE habit_id = ?1 AND date >= ?2 AND date <= ?3 ORDER BY date")?
            .query_map((&id, &since, on), |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        out.push(json!({
            "id": id, "name": name, "days": days, "remind_time": remind_time, "status": status, "pause_note": pause_note,
            "scheduled_today": status == "active" && scheduled_on(&days, date),
            "done_today": logged.iter().any(|d| d == on),
            "done_last_7": logged.iter().filter(|d| d.as_str() >= week.as_str()).count(),
            "done_last_28": logged.len(),
            "recent": logged,
        }));
    }
    Ok(out)
}

fn habit_changed(core: &Core, id: &str) {
    core.emit("habit.changed", json!({ "id": id }));
    core.wake_scheduler();
}

#[derive(Deserialize)]
struct HabitInput {
    id: Option<String>,
    name: String,
    days: Option<Vec<u32>>,
    remind_time: Option<String>,
}

fn op_habit_save(core: &Arc<Core>, input: Value) -> OpResult {
    let input: HabitInput = parse(input)?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err(OpError::invalid("A habit needs a name"));
    }
    let days: Vec<u32> = input
        .days
        .unwrap_or_else(|| (0..7).collect())
        .into_iter()
        .filter(|d| *d < 7)
        .collect();
    if days.is_empty() {
        return Err(OpError::invalid("Choose at least one day"));
    }
    let remind = input.remind_time.filter(|t| !t.trim().is_empty());
    if let Some(time) = &remind
        && chrono::NaiveTime::parse_from_str(time, "%H:%M").is_err()
    {
        return Err(OpError::invalid("Times are written as HH:MM"));
    }
    let id = input.id.unwrap_or_else(new_id);
    core.db().execute(
        "INSERT INTO habits(id, name, days, remind_time, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, days = excluded.days, remind_time = excluded.remind_time, updated_at = excluded.updated_at",
        (&id, name, json!(days).to_string(), remind, now()),
    )?;
    habit_changed(core, &id);
    Ok(json!({ "id": id }))
}

#[derive(Deserialize)]
struct PauseInput {
    id: String,
    #[serde(default)]
    note: String,
}

fn op_habit_pause(core: &Arc<Core>, input: Value) -> OpResult {
    let input: PauseInput = parse(input)?;
    core.db().execute(
        "UPDATE habits SET status = 'paused', pause_note = ?2, updated_at = ?3 WHERE id = ?1",
        (&input.id, input.note.trim(), now()),
    )?;
    habit_changed(core, &input.id);
    Ok(json!({ "status": "paused" }))
}

fn op_habit_resume(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db().execute(
        "UPDATE habits SET status = 'active', pause_note = '', updated_at = ?2 WHERE id = ?1",
        (&input.id, now()),
    )?;
    habit_changed(core, &input.id);
    Ok(json!({ "status": "active" }))
}

fn op_habit_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM habits WHERE id = ?1", [&input.id])?;
    habit_changed(core, &input.id);
    Ok(json!({ "deleted": true }))
}

#[derive(Deserialize)]
struct LogInput {
    id: String,
    date: Option<String>,
    /// False removes the record for that day.
    #[serde(default = "yes")]
    done: bool,
}

fn yes() -> bool {
    true
}

/// Records a habit as done on a day. Recording the same day twice is one record.
fn op_habit_log(core: &Arc<Core>, input: Value) -> OpResult {
    let input: LogInput = parse(input)?;
    let date = input.date.unwrap_or_else(today);
    valid_date(&date)?;
    {
        let conn = core.db();
        let exists: Option<String> = conn
            .query_row("SELECT id FROM habits WHERE id = ?1", [&input.id], |r| {
                r.get(0)
            })
            .optional()?;
        if exists.is_none() {
            return Err(OpError::not_found("The habit"));
        }
        if input.done {
            conn.execute(
                "INSERT OR IGNORE INTO habit_logs(id, habit_id, date, created_at) VALUES (?1, ?2, ?3, ?4)",
                (new_id(), &input.id, &date, now()),
            )?;
        } else {
            conn.execute(
                "DELETE FROM habit_logs WHERE habit_id = ?1 AND date = ?2",
                (&input.id, &date),
            )?;
        }
    }
    habit_changed(core, &input.id);
    Ok(json!({ "id": input.id, "date": date, "done": input.done }))
}

fn op_habit_list(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(json!(habits(&core.db(), &today())?))
}

/// Habit reminders that are due: an active habit meant for today, not yet done, whose
/// reminder time has passed. One notification per habit and day, never for a completed or
/// paused one.
pub fn fire_habit_reminders(core: &Core, at: DateTime<Utc>) -> Result<Vec<String>, OpError> {
    let local = at.with_timezone(&Local);
    let date = local.format("%Y-%m-%d").to_string();
    let clock = local.format("%H:%M").to_string();
    let conn = core.db();
    let mut notices = Vec::new();
    for habit in habits(&conn, &date)? {
        let due = habit["scheduled_today"] == true
            && habit["done_today"] == false
            && habit["remind_time"]
                .as_str()
                .is_some_and(|t| t <= clock.as_str());
        if !due {
            continue;
        }
        let id = habit["id"].as_str().unwrap_or("");
        let occurrence = format!("habit:{id}:{date}");
        if let Some(notice) = notifications::record(
            &conn,
            &Intent {
                kind: "habit",
                title: "Habit",
                body: habit["name"].as_str().unwrap_or(""),
                link: Some(("habit", id)),
                occurrence: &occurrence,
            },
        )? {
            notices.push(notice);
        }
    }
    Ok(notices)
}

// ---- wellbeing check-ins --------------------------------------------------------------

#[derive(Deserialize)]
struct CheckinInput {
    mood: Option<i64>,
    energy: Option<i64>,
    stress: Option<i64>,
    sleep_hours: Option<f64>,
    #[serde(default)]
    note: String,
}

fn scale(value: Option<i64>) -> Result<Option<i64>, OpError> {
    match value {
        Some(v) if !(1..=5).contains(&v) => Err(OpError::invalid("Ratings go from 1 to 5")),
        other => Ok(other),
    }
}

fn add_checkin(core: &Arc<Core>, input: CheckinInput, source: &str) -> OpResult {
    let (mood, energy, stress) = (
        scale(input.mood)?,
        scale(input.energy)?,
        scale(input.stress)?,
    );
    if let Some(hours) = input.sleep_hours
        && !(0.0..=24.0).contains(&hours)
    {
        return Err(OpError::invalid("Sleep is given in hours, 0 to 24"));
    }
    if mood.is_none()
        && energy.is_none()
        && stress.is_none()
        && input.sleep_hours.is_none()
        && input.note.trim().is_empty()
    {
        return Err(OpError::invalid(
            "A check-in needs at least one value or a note",
        ));
    }
    let id = new_id();
    core.db().execute(
        "INSERT INTO checkins(id, at, mood, energy, stress, sleep_hours, note, source, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?2)",
        (&id, now(), mood, energy, stress, input.sleep_hours, input.note.trim(), source),
    )?;
    core.emit("checkin.changed", json!({ "id": id }));
    Ok(json!({ "id": id, "recorded_at": now() }))
}

fn op_checkin_add(core: &Arc<Core>, input: Value) -> OpResult {
    add_checkin(core, parse(input)?, "manual")
}

fn op_checkin_record(core: &Arc<Core>, input: Value) -> OpResult {
    add_checkin(core, parse(input)?, "conversation")
}

pub fn checkins(conn: &Connection, days: i64) -> Result<Vec<Value>, OpError> {
    let since = (Utc::now() - Duration::days(days)).to_rfc3339();
    let mut stmt = conn.prepare("SELECT id, at, mood, energy, stress, sleep_hours, note, source FROM checkins WHERE at >= ?1 ORDER BY at DESC")?;
    let rows = stmt.query_map([since], |r| {
        Ok(json!({
            "id": r.get::<_, String>(0)?, "at": r.get::<_, String>(1)?, "mood": r.get::<_, Option<i64>>(2)?,
            "energy": r.get::<_, Option<i64>>(3)?, "stress": r.get::<_, Option<i64>>(4)?,
            "sleep_hours": r.get::<_, Option<f64>>(5)?, "note": r.get::<_, String>(6)?, "source": r.get::<_, String>(7)?,
        }))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

#[derive(Deserialize)]
struct DaysInput {
    days: Option<i64>,
}

fn op_checkin_list(core: &Arc<Core>, input: Value) -> OpResult {
    let input: DaysInput = parse(if input.is_null() { json!({}) } else { input })?;
    Ok(json!(checkins(
        &core.db(),
        input.days.unwrap_or(30).clamp(1, 3650)
    )?))
}

fn op_checkin_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM checkins WHERE id = ?1", [&input.id])?;
    core.emit("checkin.changed", json!({ "id": input.id }));
    Ok(json!({ "deleted": true }))
}

// ---- journal --------------------------------------------------------------------------

#[derive(Deserialize)]
struct JournalInput {
    id: Option<String>,
    #[serde(default)]
    title: String,
    body: String,
    date: Option<String>,
}

fn save_journal(core: &Arc<Core>, input: JournalInput, source: &str) -> OpResult {
    let body = input.body.trim();
    if body.is_empty() {
        return Err(OpError::invalid("An entry needs some text"));
    }
    let date = input.date.unwrap_or_else(today);
    valid_date(&date)?;
    let id = input.id.unwrap_or_else(new_id);
    core.db().execute(
        "INSERT INTO journal(id, date, title, body, source, thread_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)
         ON CONFLICT(id) DO UPDATE SET date = excluded.date, title = excluded.title, body = excluded.body, updated_at = excluded.updated_at",
        (&id, &date, input.title.trim(), body, source, ops::caller_thread(), now()),
    )?;
    core.emit("journal.changed", json!({ "id": id }));
    Ok(json!({ "id": id, "date": date }))
}

fn op_journal_save(core: &Arc<Core>, input: Value) -> OpResult {
    save_journal(core, parse(input)?, "manual")
}

/// What an approval of saving an entry shows and is bound to: its text. An entry without
/// text is refused here, before the user is asked to approve nothing.
fn journal_write_target(_core: &Core, input: &Value) -> Result<Value, OpError> {
    let body = input["body"].as_str().unwrap_or("").trim();
    if body.is_empty() {
        return Err(OpError::invalid("An entry needs some text"));
    }
    let excerpt: String = body.chars().take(140).collect();
    Ok(json!({ "name": format!("\"{excerpt}\""), "body": body }))
}

/// Offered to the character with approval: an entry is saved only when the user says so.
fn op_journal_write(core: &Arc<Core>, input: Value) -> OpResult {
    save_journal(core, parse(input)?, "conversation")
}

fn op_journal_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let conn = core.db();
    let mut stmt = conn.prepare("SELECT id, date, title, body, source, thread_id, updated_at FROM journal ORDER BY date DESC, created_at DESC LIMIT 300")?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "id": r.get::<_, String>(0)?, "date": r.get::<_, String>(1)?, "title": r.get::<_, String>(2)?,
            "body": r.get::<_, String>(3)?, "source": r.get::<_, String>(4)?,
            "thread_id": r.get::<_, Option<String>>(5)?, "updated_at": r.get::<_, String>(6)?,
        }))
    })?;
    Ok(Value::Array(rows.collect::<Result<Vec<_>, _>>()?))
}

/// The longest period one reading covers, and how much entry text it returns.
const READ_DAYS: i64 = 92;
const READ_DEFAULT_DAYS: i64 = 30;
const READ_CHARS: usize = 12_000;

#[derive(Deserialize)]
struct ReadInput {
    from: Option<String>,
    to: Option<String>,
}

/// The journal of a period, for the character: newest first and bounded, saying what was
/// left out and how many days have no entry, so that an answer can state its gaps. An
/// entry saved from a private chat, or from a chat that no longer exists, is not shown.
fn read_journal(core: &Core, input: ReadInput, today: NaiveDate) -> OpResult {
    let given = |date: Option<String>| -> Result<Option<NaiveDate>, OpError> {
        date.filter(|d| !d.trim().is_empty())
            .map(|d| valid_date(&d))
            .transpose()
    };
    let to = given(input.to)?.unwrap_or(today);
    let asked_from = given(input.from)?;
    let mut from = asked_from.unwrap_or(to - Duration::days(READ_DEFAULT_DAYS));
    if from > to {
        return Err(OpError::invalid("from must not be after to"));
    }
    let shortened = (to - from).num_days() >= READ_DAYS;
    if shortened {
        from = to - Duration::days(READ_DAYS - 1);
    }
    let day = |d: NaiveDate| d.format("%Y-%m-%d").to_string();
    let conn = core.db();
    let mut stmt = conn.prepare(
        "SELECT j.date, j.title, j.body FROM journal j
         WHERE j.date BETWEEN ?1 AND ?2
           AND (j.thread_id IS NULL
                OR EXISTS (SELECT 1 FROM threads t WHERE t.id = j.thread_id AND t.mode = 'normal'))
         ORDER BY j.date DESC, j.created_at DESC",
    )?;
    let rows: Vec<(String, String, String)> = stmt
        .query_map((day(from), day(to)), |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })?
        .collect::<Result<_, _>>()?;
    let days: std::collections::HashSet<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    let empty_days = (to - from).num_days() + 1 - days.len() as i64;
    let mut used = 0;
    let mut entries = Vec::new();
    for (date, title, body) in &rows {
        let length = body.chars().count();
        // Always the newest entry, cut if it alone is too long; then whole entries only.
        if entries.is_empty() && length > READ_CHARS {
            let cut: String = body.chars().take(READ_CHARS).collect();
            entries.push(json!({ "date": date, "title": title, "body": cut, "cut_short": true }));
            break;
        }
        if used + length > READ_CHARS {
            break;
        }
        used += length;
        entries.push(json!({ "date": date, "title": title, "body": body }));
    }
    let omitted = rows.len() - entries.len();
    let mut note = "These are the user's own journal entries. Quote what you rely on with its date, and say what is missing: days without an entry, and entries that were not read.".to_string();
    if omitted > 0 {
        note.push_str(&format!(
            " {omitted} older {} in this period not read here; ask for a shorter period ending before {} to read them.",
            if omitted == 1 { "entry was" } else { "entries were" },
            entries.last().and_then(|e| e["date"].as_str()).unwrap_or("")
        ));
    }
    if shortened {
        note.push_str(&format!(
            " One reading covers at most {READ_DAYS} days, so this one starts on {}.",
            day(from)
        ));
    }
    Ok(json!({
        "from": day(from), "to": day(to),
        "entries": entries, "omitted": omitted, "empty_days": empty_days, "note": note,
    }))
}

fn op_journal_read(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ReadInput = parse(if input.is_null() { json!({}) } else { input })?;
    crate::memory::guard_read(core)?;
    read_journal(core, input, Local::now().date_naive())
}

fn op_journal_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM journal WHERE id = ?1", [&input.id])?;
    core.emit("journal.changed", json!({ "id": input.id }));
    Ok(json!({ "deleted": true }))
}

// ---- goals and aspirations ------------------------------------------------------------

#[derive(Deserialize)]
struct GoalInput {
    id: Option<String>,
    title: String,
    #[serde(default)]
    notes: String,
    #[serde(default = "goal_kind")]
    kind: String,
    status: Option<String>,
    target_date: Option<String>,
    progress: Option<i64>,
}

fn goal_kind() -> String {
    "goal".into()
}

fn op_goal_save(core: &Arc<Core>, input: Value) -> OpResult {
    let input: GoalInput = parse(input)?;
    let title = input.title.trim();
    if title.is_empty() {
        return Err(OpError::invalid("A goal needs a title"));
    }
    if !["goal", "aspiration"].contains(&input.kind.as_str()) {
        return Err(OpError::invalid("kind is goal or aspiration"));
    }
    let status = input.status.unwrap_or_else(|| "active".into());
    if !["active", "achieved", "dropped"].contains(&status.as_str()) {
        return Err(OpError::invalid("status is active, achieved or dropped"));
    }
    let target = input.target_date.filter(|d| !d.is_empty());
    if let Some(date) = &target {
        valid_date(date)?;
    }
    let id = input.id.unwrap_or_else(new_id);
    core.db().execute(
        "INSERT INTO goals(id, title, notes, kind, status, target_date, progress, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8)
         ON CONFLICT(id) DO UPDATE SET title = excluded.title, notes = excluded.notes, kind = excluded.kind, status = excluded.status,
            target_date = excluded.target_date, progress = excluded.progress, updated_at = excluded.updated_at",
        (&id, title, input.notes.trim(), &input.kind, &status, target, input.progress.unwrap_or(0).clamp(0, 100), now()),
    )?;
    core.emit("goal.changed", json!({ "id": id }));
    Ok(json!({ "id": id, "kind": input.kind }))
}

pub fn goals(conn: &Connection) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(
        "SELECT g.id, g.title, g.notes, g.kind, g.status, g.target_date, g.progress, g.updated_at,
                (SELECT count(*) FROM tasks t WHERE t.goal_id = g.id),
                (SELECT count(*) FROM tasks t WHERE t.goal_id = g.id AND t.status = 'done')
         FROM goals g ORDER BY g.status = 'active' DESC, g.created_at",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "id": r.get::<_, String>(0)?, "title": r.get::<_, String>(1)?, "notes": r.get::<_, String>(2)?,
            "kind": r.get::<_, String>(3)?, "status": r.get::<_, String>(4)?, "target_date": r.get::<_, Option<String>>(5)?,
            "progress": r.get::<_, i64>(6)?, "updated_at": r.get::<_, String>(7)?,
            "linked_tasks": r.get::<_, i64>(8)?, "linked_done": r.get::<_, i64>(9)?,
        }))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn op_goal_list(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(json!(goals(&core.db())?))
}

fn op_goal_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    {
        let conn = core.db();
        conn.execute(
            "UPDATE tasks SET goal_id = NULL WHERE goal_id = ?1",
            [&input.id],
        )?;
        conn.execute("DELETE FROM goals WHERE id = ?1", [&input.id])?;
    }
    core.emit("goal.changed", json!({ "id": input.id }));
    core.emit("task.changed", json!({}));
    Ok(json!({ "deleted": true }))
}

// ---- outcomes: what was tried and how it went -----------------------------------------

#[derive(Deserialize)]
struct OutcomeInput {
    activity: String,
    #[serde(default)]
    situation: String,
    #[serde(default)]
    result: String,
    helped: Option<bool>,
}

fn add_outcome(core: &Arc<Core>, input: OutcomeInput, source: &str) -> OpResult {
    let activity = input.activity.trim();
    if activity.is_empty() {
        return Err(OpError::invalid("Say what was tried"));
    }
    let id = new_id();
    core.db().execute(
        "INSERT INTO outcomes(id, date, activity, situation, result, helped, source, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        (&id, today(), activity, input.situation.trim(), input.result.trim(), input.helped, source, now()),
    )?;
    core.emit("outcome.changed", json!({ "id": id }));
    Ok(json!({ "id": id }))
}

fn op_outcome_add(core: &Arc<Core>, input: Value) -> OpResult {
    add_outcome(core, parse(input)?, "manual")
}

fn op_outcome_record(core: &Arc<Core>, input: Value) -> OpResult {
    add_outcome(core, parse(input)?, "conversation")
}

pub fn outcomes(conn: &Connection) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare("SELECT id, date, activity, situation, result, helped, source FROM outcomes ORDER BY date DESC, created_at DESC LIMIT 200")?;
    let rows = stmt.query_map([], |r| {
        Ok(json!({
            "id": r.get::<_, String>(0)?, "date": r.get::<_, String>(1)?, "activity": r.get::<_, String>(2)?,
            "situation": r.get::<_, String>(3)?, "result": r.get::<_, String>(4)?,
            "helped": r.get::<_, Option<bool>>(5)?, "source": r.get::<_, String>(6)?,
        }))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// What the user reported trying before, as reported. The count says how thin the
/// evidence is; no conclusion is drawn here.
fn op_outcome_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let items = outcomes(&core.db())?;
    Ok(json!({
        "outcomes": items,
        "count": items.len(),
        "note": "These are the user's own reports of what they tried. With few entries, say that the evidence is thin and offer them as options, not conclusions.",
    }))
}

fn op_outcome_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM outcomes WHERE id = ?1", [&input.id])?;
    core.emit("outcome.changed", json!({ "id": input.id }));
    Ok(json!({ "deleted": true }))
}

/// Habits for the character's context. Belongs to the Habits module alone.
pub fn habits_for_prompt(core: &Core) -> String {
    let conn = core.db();
    let mut lines = Vec::new();
    if let Ok(list) = habits(&conn, &today()) {
        let due: Vec<&str> = list
            .iter()
            .filter(|h| h["scheduled_today"] == true && h["done_today"] == false)
            .filter_map(|h| h["name"].as_str())
            .collect();
        if !due.is_empty() {
            lines.push(format!("Habits still open today: {}.", due.join(", ")));
        }
    }
    lines.join("\n")
}

/// The latest check-in for the character's context. Belongs to the Wellbeing module
/// alone: with Wellbeing off, no check-in reaches a prompt.
pub fn wellbeing_for_prompt(core: &Core) -> String {
    let conn = core.db();
    let mut lines = Vec::new();
    if let Ok(recent) = checkins(&conn, 2)
        && let Some(latest) = recent.first()
    {
        let at = latest["at"]
            .as_str()
            .and_then(|a| DateTime::parse_from_rfc3339(a).ok())
            .map(|d| d.with_timezone(&Local).format("%a %H:%M").to_string())
            .unwrap_or_default();
        let part = |key: &str| latest[key].as_i64().map(|v| format!("{key} {v}/5"));
        let values: Vec<String> = ["mood", "energy", "stress"]
            .iter()
            .filter_map(|k| part(k))
            .collect();
        lines.push(format!(
            "Latest wellbeing check-in (the user's own report from {at}; it describes that moment, not necessarily now): {}{}",
            values.join(", "),
            latest["sleep_hours"].as_f64().map(|h| format!(", slept {h} h")).unwrap_or_default()
        ));
    }
    lines.join("\n")
}

fn empty_schema() -> Value {
    json!({ "type": "object", "properties": {} })
}

fn habit_log_schema() -> Value {
    json!({ "type": "object", "properties": { "id": { "type": "string", "description": "Habit id from habit_list" }, "date": { "type": "string", "description": "YYYY-MM-DD; today when omitted" } }, "required": ["id"] })
}

fn checkin_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "mood": { "type": "integer", "description": "1 very low to 5 very good, only if the user said so" },
            "energy": { "type": "integer", "description": "1 to 5" },
            "stress": { "type": "integer", "description": "1 calm to 5 very stressed" },
            "sleep_hours": { "type": "number" },
            "note": { "type": "string", "description": "In the user's words" }
        }
    })
}

fn journal_schema() -> Value {
    json!({ "type": "object", "properties": { "title": { "type": "string" }, "body": { "type": "string", "description": "The entry, in the user's voice" } }, "required": ["body"] })
}

fn journal_read_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "from": { "type": "string", "description": "First day, YYYY-MM-DD; 30 days before the last day when omitted" },
            "to": { "type": "string", "description": "Last day, YYYY-MM-DD; today when omitted. At most 92 days in one reading." }
        }
    })
}

fn goal_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string" },
            "notes": { "type": "string" },
            "kind": { "type": "string", "enum": ["goal", "aspiration"], "description": "aspiration for a hope or wish that is not being worked on yet" },
            "target_date": { "type": "string", "description": "YYYY-MM-DD, optional" }
        },
        "required": ["title", "kind"]
    })
}

fn outcome_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "activity": { "type": "string", "description": "What the user tried" },
            "situation": { "type": "string", "description": "What it was for" },
            "result": { "type": "string", "description": "How it went, in their words" },
            "helped": { "type": "boolean" }
        },
        "required": ["activity"]
    })
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new("habit.list", "The user's habits with today's status and recent days", Risk::Read, op_habit_list).tool(empty_schema),
        OpDef::new("habit.save", "Create or change a habit", Risk::Write, op_habit_save),
        OpDef::new("habit.log", "Record a habit as done on a day", Risk::Write, op_habit_log).tool(habit_log_schema),
        OpDef::new("habit.pause", "Pause a habit on purpose", Risk::Write, op_habit_pause),
        OpDef::new("habit.resume", "Resume a paused habit", Risk::Write, op_habit_resume),
        OpDef::new("habit.delete", "Delete a habit and its history", Risk::Confirm, op_habit_delete),
        OpDef::new("checkin.add", "Record a wellbeing check-in", Risk::Write, op_checkin_add),
        OpDef::new(
            "checkin.record",
            "Record a wellbeing check-in the user just reported (mood, energy, stress, sleep). Record only what they said; never estimate a value for them.",
            Risk::Write,
            op_checkin_record,
        )
        .tool(checkin_schema),
        OpDef::new("checkin.list", "Wellbeing check-ins of the last days, each a dated self-report", Risk::Read, op_checkin_list).tool(empty_schema),
        OpDef::new("checkin.delete", "Delete a check-in", Risk::Write, op_checkin_delete),
        OpDef::new("journal.save", "Save a journal entry", Risk::Write, op_journal_save),
        OpDef::new(
            "journal.write",
            "Save a journal entry for the user. Only when they explicitly ask to save one; they approve the text first. A conversation can stay a conversation.",
            Risk::Confirm,
            op_journal_write,
        )
        .tool(journal_schema)
        .target(journal_write_target),
        OpDef::new("journal.list", "Journal entries", Risk::Read, op_journal_list),
        OpDef::new(
            "journal.read",
            "Read the user's journal entries of a period. Use it when they ask about a stretch of time: what kept getting in the way, how a week went, what they wrote about something. Changes nothing.",
            Risk::Read,
            op_journal_read,
        )
        .tool(journal_read_schema),
        OpDef::new("journal.delete", "Delete a journal entry", Risk::Write, op_journal_delete),
        OpDef::new(
            "goal.save",
            "Record a goal or an aspiration of the user. An aspiration is a hope, not work: do not create tasks for it unless asked.",
            Risk::Write,
            op_goal_save,
        )
        .tool(goal_schema),
        OpDef::new("goal.list", "The user's goals and aspirations with progress", Risk::Read, op_goal_list).tool(empty_schema),
        OpDef::new("goal.delete", "Delete a goal", Risk::Write, op_goal_delete),
        OpDef::new("outcome.add", "Record something tried and how it went", Risk::Write, op_outcome_add),
        OpDef::new(
            "checkin.outcome",
            "Record something the user tried for their wellbeing and how it went, as they report it",
            Risk::Write,
            op_outcome_record,
        )
        .tool(outcome_schema),
        OpDef::new(
            "checkin.what_helped",
            "What the user reported trying before and how it went. Use it when they ask what helped; state uncertainty when there are few entries.",
            Risk::Read,
            op_outcome_list,
        )
        .tool(empty_schema),
        OpDef::new("outcome.delete", "Delete a reported outcome", Risk::Write, op_outcome_delete),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn at(date: &str, time: &str) -> DateTime<Utc> {
        use chrono::TimeZone;
        let naive =
            chrono::NaiveDateTime::parse_from_str(&format!("{date} {time}"), "%Y-%m-%d %H:%M")
                .unwrap();
        Local
            .from_local_datetime(&naive)
            .earliest()
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn a_habit_is_logged_once_a_day_and_pausing_is_not_failing() {
        let (core, _, _dir) = core();
        let habit = execute(&core, "habit.save", json!({ "name": "Stretch" })).unwrap();
        let id = habit["id"].as_str().unwrap();
        execute(&core, "habit.log", json!({ "id": id })).unwrap();
        execute(&core, "habit.log", json!({ "id": id })).unwrap();
        let list = execute(&core, "habit.list", Value::Null).unwrap();
        assert_eq!(list[0]["done_today"], true);
        assert_eq!(list[0]["done_last_7"], 1);
        execute(
            &core,
            "habit.pause",
            json!({ "id": id, "note": "Travelling" }),
        )
        .unwrap();
        let paused = execute(&core, "habit.list", Value::Null).unwrap();
        assert_eq!(paused[0]["status"], "paused");
        assert_eq!(paused[0]["scheduled_today"], false);
        // History is kept through the pause, and resuming needs nothing else.
        assert_eq!(paused[0]["done_last_28"], 1);
        execute(&core, "habit.resume", json!({ "id": id })).unwrap();
        execute(&core, "habit.log", json!({ "id": id, "done": false })).unwrap();
        assert_eq!(
            execute(&core, "habit.list", Value::Null).unwrap()[0]["done_today"],
            false
        );
    }

    #[test]
    fn a_habit_reminder_fires_once_and_never_for_a_done_or_paused_habit() {
        let (core, _, _dir) = core();
        let date = today();
        let a = execute(
            &core,
            "habit.save",
            json!({ "name": "Read", "remind_time": "08:00" }),
        )
        .unwrap();
        let b = execute(
            &core,
            "habit.save",
            json!({ "name": "Walk", "remind_time": "08:00" }),
        )
        .unwrap();
        let c = execute(
            &core,
            "habit.save",
            json!({ "name": "Piano", "remind_time": "08:00" }),
        )
        .unwrap();
        execute(&core, "habit.log", json!({ "id": b["id"] })).unwrap();
        execute(&core, "habit.pause", json!({ "id": c["id"] })).unwrap();
        assert!(
            fire_habit_reminders(&core, at(&date, "07:59"))
                .unwrap()
                .is_empty()
        );
        assert_eq!(
            fire_habit_reminders(&core, at(&date, "08:01"))
                .unwrap()
                .len(),
            1
        );
        assert!(
            fire_habit_reminders(&core, at(&date, "09:00"))
                .unwrap()
                .is_empty()
        );
        let _ = a;
    }

    #[test]
    fn a_checkin_is_a_dated_self_report_and_values_are_validated() {
        let (core, _, _dir) = core();
        assert!(execute(&core, "checkin.add", json!({})).is_err());
        assert!(execute(&core, "checkin.add", json!({ "mood": 9 })).is_err());
        execute(
            &core,
            "checkin.record",
            json!({ "energy": 2, "sleep_hours": 4.5, "note": "slept badly" }),
        )
        .unwrap();
        let list = execute(&core, "checkin.list", Value::Null).unwrap();
        assert_eq!(list[0]["source"], "conversation");
        assert!(list[0]["mood"].is_null());
        let summary = wellbeing_for_prompt(&core);
        assert!(
            summary.contains("the user's own report") && summary.contains("energy 2/5"),
            "{summary}"
        );
    }

    #[test]
    fn a_journal_entry_is_saved_once_and_can_be_edited_and_deleted() {
        let (core, _, _dir) = core();
        let entry = execute(
            &core,
            "journal.save",
            json!({ "body": "A good walk today." }),
        )
        .unwrap();
        execute(
            &core,
            "journal.save",
            json!({ "id": entry["id"], "body": "A good long walk today." }),
        )
        .unwrap();
        let list = execute(&core, "journal.list", Value::Null).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1);
        assert_eq!(list[0]["body"], "A good long walk today.");
        execute(&core, "journal.delete", json!({ "id": entry["id"] })).unwrap();
        assert!(
            execute(&core, "journal.list", Value::Null)
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );
        // The character's version of this operation needs approval.
        assert_eq!(
            crate::ops::find("journal.write").unwrap().risk,
            Risk::Confirm
        );
    }

    fn day(date: &str) -> NaiveDate {
        valid_date(date).unwrap()
    }

    fn read(core: &Arc<Core>, from: Option<&str>, to: Option<&str>, today: &str) -> Value {
        let input = ReadInput {
            from: from.map(str::to_string),
            to: to.map(str::to_string),
        };
        read_journal(core, input, day(today)).unwrap()
    }

    #[test]
    fn reading_the_journal_covers_a_period_newest_first_and_states_its_gaps() {
        let (core, _, _dir) = core();
        for (date, body) in [
            ("2030-01-02", "Too many meetings again."),
            ("2030-01-05", "Slept badly, got little done."),
            ("2030-01-05", "Evening: a walk helped."),
            ("2030-02-20", "Outside the month."),
        ] {
            execute(&core, "journal.save", json!({ "date": date, "body": body })).unwrap();
        }
        let out = read(&core, Some("2030-01-01"), Some("2030-01-07"), "2030-03-01");
        let dates: Vec<&str> = out["entries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["date"].as_str().unwrap())
            .collect();
        assert_eq!(dates, ["2030-01-05", "2030-01-05", "2030-01-02"]);
        assert_eq!(out["omitted"], 0);
        // Seven days, two of them with entries.
        assert_eq!(out["empty_days"], 5);
        // Without a range: the 30 days up to today.
        let recent = read(&core, None, None, "2030-03-01");
        assert_eq!(recent["from"], "2030-01-30");
        assert_eq!(recent["entries"].as_array().unwrap().len(), 1);
        // A longer period than one reading covers is shortened, and says so.
        let long = read(&core, Some("2029-01-01"), Some("2030-03-01"), "2030-03-01");
        assert_eq!(long["from"], "2029-11-30");
        assert!(long["note"].as_str().unwrap().contains("at most 92 days"));
        assert!(
            read_journal(
                &core,
                ReadInput {
                    from: Some("2030-02-01".into()),
                    to: Some("2030-01-01".into())
                },
                day("2030-03-01")
            )
            .is_err()
        );
    }

    #[test]
    fn reading_the_journal_stops_at_its_cap_and_counts_what_it_left_out() {
        let (core, _, _dir) = core();
        let long = "word ".repeat(READ_CHARS / 5 / 2 + 10);
        for date in ["2030-01-03", "2030-01-02", "2030-01-01"] {
            execute(&core, "journal.save", json!({ "date": date, "body": long })).unwrap();
        }
        let out = read(&core, Some("2030-01-01"), Some("2030-01-03"), "2030-01-03");
        assert_eq!(out["entries"].as_array().unwrap().len(), 1);
        assert_eq!(out["entries"][0]["date"], "2030-01-03");
        assert_eq!(out["omitted"], 2);
        assert!(
            out["note"]
                .as_str()
                .unwrap()
                .contains("2 older entries were")
        );
        // One entry longer than everything a reading returns is cut, not dropped.
        execute(
            &core,
            "journal.save",
            json!({ "date": "2030-01-04", "body": "x".repeat(READ_CHARS + 50) }),
        )
        .unwrap();
        let out = read(&core, Some("2030-01-04"), Some("2030-01-04"), "2030-01-04");
        assert_eq!(out["entries"][0]["cut_short"], true);
        assert_eq!(
            out["entries"][0]["body"].as_str().unwrap().len(),
            READ_CHARS
        );
    }

    #[test]
    fn the_journal_is_read_only_where_memory_may_be_read_and_never_shows_a_private_chats_entry() {
        let (core, _, _dir) = core();
        let chat = |mode: &str| {
            execute(&core, "thread.create", json!({ "mode": mode })).unwrap()["id"]
                .as_str()
                .unwrap()
                .to_string()
        };
        let (normal, private, gone) = (chat("normal"), chat("private"), chat("normal"));
        let today = today();
        execute(&core, "journal.save", json!({ "body": "Typed by me." })).unwrap();
        for (thread, body) in [
            (&normal, "From a normal chat."),
            (&private, "From a private chat."),
            (&gone, "From a chat since deleted."),
        ] {
            crate::ops::execute_for_thread(&core, thread, "journal.write", json!({ "body": body }))
                .unwrap();
        }
        execute(&core, "thread.delete", json!({ "id": gone })).unwrap();
        let bodies = |thread: &str| -> Vec<String> {
            crate::ops::execute_for_thread(&core, thread, "journal.read", json!({})).unwrap()
                ["entries"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["body"].as_str().unwrap().to_string())
                .collect()
        };
        let seen = bodies(&normal);
        assert_eq!(seen.len(), 2, "{seen:?} on {today}");
        assert!(seen.contains(&"Typed by me.".to_string()));
        assert!(seen.contains(&"From a normal chat.".to_string()));
        // A private chat that uses memory reads the same; with memory use off, nothing.
        assert_eq!(bodies(&private).len(), 2);
        execute(
            &core,
            "thread.set_memory",
            json!({ "id": private, "on": false }),
        )
        .unwrap();
        let refused =
            crate::ops::execute_for_thread(&core, &private, "journal.read", json!({})).unwrap_err();
        assert_eq!(refused.code, "memory_not_used");
        // The offer follows the same rule, and Personal being off withdraws it.
        let offered = |thread: &str| {
            crate::agent::tool_definitions_for(&core, &crate::context::flags(&core, thread))
                .iter()
                .any(|t| t["function"]["name"] == "journal_read")
        };
        assert!(offered(&normal) && !offered(&private));
        crate::settings::patch(&core, "modules", &json!({ "personal": false })).unwrap();
        assert!(!offered(&normal));
    }

    #[test]
    fn the_user_is_not_asked_to_approve_what_would_be_refused_anyway() {
        let (core, _, _dir) = core();
        let ask = |name: &str, input: Value| {
            crate::approval::request(&core, "chat", crate::ops::find(name).unwrap(), &input)
                .map(|approval| approval.summary)
                .map_err(|e| e.message)
        };
        assert_eq!(
            ask("journal.write", json!({ "body": "  " })).unwrap_err(),
            "An entry needs some text"
        );
        assert!(ask("task.create_many", json!({ "tasks": [] })).is_err());
        assert!(ask("task.create_many", json!({ "tasks": [{ "title": " " }] })).is_err());
        assert!(core.approvals.lock().unwrap().is_empty());
        assert_eq!(
            ask("journal.write", json!({ "body": "A good day." })).unwrap(),
            "Save a journal entry for the user: \"A good day.\""
        );
        assert_eq!(
            ask(
                "task.create_many",
                json!({ "tasks": [{ "title": "One" }, { "title": "Two" }] })
            )
            .unwrap(),
            "Save 2 tasks: One; Two"
        );
    }

    #[test]
    fn an_aspiration_is_recorded_without_creating_any_task() {
        let (core, _, _dir) = core();
        let hope = execute(
            &core,
            "goal.save",
            json!({ "title": "Live by the sea", "kind": "aspiration" }),
        )
        .unwrap();
        assert_eq!(hope["kind"], "aspiration");
        assert!(
            execute(&core, "task.list", Value::Null)
                .unwrap()
                .as_array()
                .unwrap()
                .is_empty()
        );
        let goal = execute(
            &core,
            "goal.save",
            json!({ "title": "Run a half marathon", "kind": "goal" }),
        )
        .unwrap();
        let task = execute(
            &core,
            "task.create",
            json!({ "title": "Long run", "goal_id": goal["id"] }),
        )
        .unwrap();
        execute(&core, "task.complete", json!({ "id": task["id"] })).unwrap();
        let goals = execute(&core, "goal.list", Value::Null).unwrap();
        let linked = goals
            .as_array()
            .unwrap()
            .iter()
            .find(|g| g["id"] == goal["id"])
            .unwrap();
        assert_eq!(linked["linked_tasks"], 1);
        assert_eq!(linked["linked_done"], 1);
    }

    #[test]
    fn what_helped_returns_reports_with_their_count() {
        let (core, _, _dir) = core();
        execute(&core, "checkin.outcome", json!({ "activity": "A walk at lunch", "situation": "afternoon slump", "result": "felt clearer", "helped": true })).unwrap();
        let out = execute(&core, "checkin.what_helped", Value::Null).unwrap();
        assert_eq!(out["count"], 1);
        assert!(out["note"].as_str().unwrap().contains("thin"));
    }
}
