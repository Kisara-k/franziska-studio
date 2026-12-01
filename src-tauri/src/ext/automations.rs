//! Automations: rules the user configured, each a trigger, conditions, one action and how
//! its result may be delivered. Rules are rows; the scheduler tick asks which occurrences
//! are due, so a normal deadline, a wake from sleep and a late start are one code path.
//!
//! The order of the checks is the policy precedence (N4): restore review pending, module
//! on, rule enabled, permission for unattended actions, conditions; then the deterministic
//! action; then delivery policy on its notification; and only for a rule that lets the
//! character speak: initiative, quiet mode and a configured model. Quiet mode never stops
//! an operation, and what it held back is not replayed.

use super::notifications::{self, Intent};
use super::personal;
use crate::capability::module_enabled;
use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{self, OpDef, Risk};
use crate::settings;
use chrono::{
    DateTime, Datelike, Duration, Local, NaiveDate, NaiveTime, SecondsFormat, TimeZone, Utc,
};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::Ordering;

/// A time trigger that is found later than this is recorded as missed and not fired.
const LATE_MINUTES: i64 = 180;
/// The local hour at which a new day starts for the day-start trigger.
const DAY_START_HOUR: u32 = 5;
/// Activity records closer together than this belong to one stretch of work.
const STRETCH_GAP_MINUTES: i64 = 5;
/// A break suggestion is not repeated sooner than this.
const BREAK_COOLDOWN_MINUTES: i64 = 60;
/// A follow-up is offered at most this often per rule.
const FOLLOW_UP_COOLDOWN_HOURS: i64 = 20;
/// Completed records one event rule handles per tick; the rest wait for the next tick.
const EVENTS_PER_TICK: usize = 5;

fn all_days() -> Vec<u32> {
    (0..7).collect()
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Trigger {
    /// A time of day (local, HH:MM) on the chosen weekdays (0 is Monday).
    Time {
        at: String,
        #[serde(default = "all_days")]
        days: Vec<u32>,
    },
    /// The first tick of a local day.
    DayStart,
    FocusCompleted,
    TaskCompleted,
    /// Continuous recorded activity for this many minutes. Needs the Activity module.
    Activity {
        minutes: i64,
    },
    /// An ongoing topic nobody touched for this many days. Needs the Memory module.
    TopicIdle {
        days: i64,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Condition {
    /// At least one task is open.
    OpenTasks,
    /// No focus session is running or paused.
    NoFocusSession,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Notify {
        title: String,
        #[serde(default)]
        body: String,
    },
    /// One operation from `RULE_OPERATIONS` with exactly this input.
    Operation {
        op: String,
        #[serde(default)]
        input: Value,
    },
    /// The day as the records have it: tasks, plan, reminders, habits, last check-in.
    Overview,
    /// An invitation to look at the day's review.
    Review,
    BreakSuggestion,
    ResumeSuggestion,
    FollowUp,
}

/// Operations a rule may run unattended: reversible ones with a plain input. Anything
/// consequential stays with the user or goes through an approval in conversation.
pub const RULE_OPERATIONS: &[(&str, &str)] = &[
    ("focus.start", "Start a focus session"),
    ("focus.stop", "Stop the focus session"),
    ("task.create", "Create a task"),
    ("reminder.create", "Set a reminder"),
    ("character.set_visible", "Show or hide the character"),
];

#[derive(Clone, Debug)]
pub struct Rule {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub trigger: Trigger,
    pub conditions: Vec<Condition>,
    pub action: Action,
    pub notify: bool,
    pub speak: bool,
    pub revision: i64,
    pub cursor: DateTime<Utc>,
}

fn ts(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Millis, true)
}

fn instant(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

fn local_instant(date: NaiveDate, time: NaiveTime) -> Option<DateTime<Utc>> {
    Local
        .from_local_datetime(&date.and_time(time))
        .earliest()
        .map(|d| d.with_timezone(&Utc))
}

fn clock(text: &str) -> Result<NaiveTime, OpError> {
    NaiveTime::parse_from_str(text, "%H:%M")
        .map_err(|_| OpError::invalid("Times are written as HH:MM"))
}

fn read_rule(r: &rusqlite::Row) -> rusqlite::Result<Option<Rule>> {
    let (trigger, conditions, action, cursor): (String, String, String, String) =
        (r.get(3)?, r.get(4)?, r.get(5)?, r.get(9)?);
    // A row this version cannot read (written by a newer one) is left alone, never guessed at.
    let (Ok(trigger), Ok(conditions), Ok(action), Some(cursor)) = (
        serde_json::from_str(&trigger),
        serde_json::from_str(&conditions),
        serde_json::from_str(&action),
        instant(&cursor),
    ) else {
        return Ok(None);
    };
    Ok(Some(Rule {
        id: r.get(0)?,
        name: r.get(1)?,
        enabled: r.get(2)?,
        trigger,
        conditions,
        action,
        notify: r.get(6)?,
        speak: r.get(7)?,
        revision: r.get(8)?,
        cursor,
    }))
}

const RULE_COLUMNS: &str =
    "id, name, enabled, trigger, conditions, action, notify, speak, revision, cursor";

fn rules(conn: &Connection, only_enabled: bool) -> Result<Vec<Rule>, OpError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {RULE_COLUMNS} FROM rules WHERE enabled >= ?1 ORDER BY created_at"
    ))?;
    let rows = stmt.query_map([only_enabled], read_rule)?;
    Ok(rows
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect())
}

fn rule(conn: &Connection, id: &str) -> Result<Rule, OpError> {
    conn.query_row(
        &format!("SELECT {RULE_COLUMNS} FROM rules WHERE id = ?1"),
        [id],
        read_rule,
    )
    .optional()?
    .flatten()
    .ok_or_else(|| OpError::not_found("The rule"))
}

/// Whether any enabled rule waits for something the user does, so a change should make
/// the scheduler look at once instead of at its next wake-up.
fn refresh_event_flag(core: &Core) {
    let any = rules(&core.db(), true)
        .map(|list| {
            list.iter()
                .any(|r| matches!(r.trigger, Trigger::FocusCompleted | Trigger::TaskCompleted))
        })
        .unwrap_or(false);
    core.event_rules.store(any, Ordering::SeqCst);
}

/// What a rule cannot do right now and why, for the interface. `None` when it can run.
fn blocked(core: &Core, rule: &Rule) -> Option<String> {
    let needs = |module: &str, name: &str| {
        (!module_enabled(core, module))
            .then(|| format!("Needs {name}, which is off (Configuration, Modules)."))
    };
    let by_trigger = match rule.trigger {
        Trigger::Activity { .. } => needs("activity", "Activity history"),
        _ => None,
    };
    by_trigger.or_else(|| match &rule.action {
        Action::Review => needs("personal", "Personal"),
        Action::Operation { .. } => (!unattended_allowed(core))
            .then(|| "Unattended actions are turned off (Configuration, Permissions).".to_string()),
        _ => None,
    })
}

fn unattended_allowed(core: &Core) -> bool {
    settings::get(core, "permissions")
        .map(|p| p["unattended_actions"].as_bool().unwrap_or(true))
        .unwrap_or(true)
}

// ---- which occurrences are due -------------------------------------------------------

/// One occurrence of a trigger: its stable id, when it was due and what it is about.
struct Due {
    occurrence: String,
    due_at: DateTime<Utc>,
    /// Words for the subject (a session's label, a task's title, a topic), when there is one.
    subject: String,
    /// Further facts the action may use (minutes worked, the topic's summary).
    extra: String,
}

/// The most recent scheduled instant at or before `at`.
fn last_scheduled(time: NaiveTime, days: &[u32], at: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let today = at.with_timezone(&Local).date_naive();
    (0..=7)
        .map(|back| today - Duration::days(back))
        .filter(|date| days.contains(&date.weekday().num_days_from_monday()))
        .filter_map(|date| local_instant(date, time))
        .find(|due| *due <= at)
}

fn next_scheduled(time: NaiveTime, days: &[u32], after: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let today = after.with_timezone(&Local).date_naive();
    (0..=7)
        .map(|ahead| today + Duration::days(ahead))
        .filter(|date| days.contains(&date.weekday().num_days_from_monday()))
        .filter_map(|date| local_instant(date, time))
        .find(|due| *due > after)
}

fn completed_records(
    conn: &Connection,
    rule: &Rule,
    at: DateTime<Utc>,
) -> Result<Vec<Due>, OpError> {
    let (sql, tag) = match rule.trigger {
        Trigger::FocusCompleted => (
            "SELECT s.id, s.finished_at, coalesce(t.title, nullif(s.label, ''), 'Focus session')
             FROM focus_sessions s LEFT JOIN tasks t ON t.id = s.task_id
             WHERE s.status = 'completed' AND s.finished_at > ?1 ORDER BY s.finished_at LIMIT ?2",
            "session",
        ),
        _ => (
            "SELECT id, completed_at, title FROM tasks
             WHERE status = 'done' AND completed_at > ?1 ORDER BY completed_at LIMIT ?2",
            "task",
        ),
    };
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map((ts(rule.cursor), EVENTS_PER_TICK as i64), |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    Ok(rows
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .filter_map(|(id, when, title)| {
            let due_at = instant(&when)?;
            (due_at <= at).then(|| Due {
                occurrence: format!("rule:{}:{tag}:{id}", rule.id),
                due_at,
                subject: title,
                extra: String::new(),
            })
        })
        .collect())
}

/// The start of the stretch of recorded activity that reaches up to `at`, if there is one.
fn stretch_start(conn: &Connection, at: DateTime<Utc>) -> Result<Option<DateTime<Utc>>, OpError> {
    let mut stmt = conn.prepare(
        "SELECT started_at, ended_at FROM activity WHERE ended_at >= ?1 ORDER BY started_at DESC LIMIT 400",
    )?;
    let since = (at - Duration::hours(12)).to_rfc3339_opts(SecondsFormat::Secs, true);
    let rows: Vec<(String, String)> = stmt
        .query_map([since], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let gap = Duration::minutes(STRETCH_GAP_MINUTES);
    let mut start: Option<DateTime<Utc>> = None;
    for (started, ended) in rows {
        let (Some(started), Some(ended)) = (instant(&started), instant(&ended)) else {
            continue;
        };
        if started > at {
            continue;
        }
        // The newest record must reach the present; each older one must touch the stretch.
        let reaches = match start {
            None => at - ended.min(at) <= gap,
            Some(current) => current - ended <= gap,
        };
        if !reaches {
            break;
        }
        start = Some(started);
    }
    Ok(start)
}

fn last_run_at(conn: &Connection, rule_id: &str) -> Option<DateTime<Utc>> {
    conn.query_row(
        "SELECT max(due_at) FROM rule_runs WHERE rule_id = ?1 AND status IN ('completed', 'running')",
        [rule_id],
        |r| r.get::<_, Option<String>>(0),
    )
    .ok()
    .flatten()
    .and_then(|t| instant(&t))
}

fn due_occurrences(conn: &Connection, rule: &Rule, at: DateTime<Utc>) -> Result<Vec<Due>, OpError> {
    let simple = |occurrence: String, due_at| Due {
        occurrence,
        due_at,
        subject: String::new(),
        extra: String::new(),
    };
    Ok(match &rule.trigger {
        Trigger::Time { at: time, days } => {
            let Ok(time) = clock(time) else {
                return Ok(Vec::new());
            };
            last_scheduled(time, days, at)
                .filter(|due| *due > rule.cursor)
                .map(|due| {
                    let date = due.with_timezone(&Local).format("%Y-%m-%d");
                    vec![simple(format!("rule:{}:{date}", rule.id), due)]
                })
                .unwrap_or_default()
        }
        Trigger::DayStart => {
            let start = NaiveTime::from_hms_opt(DAY_START_HOUR, 0, 0).unwrap_or_default();
            last_scheduled(start, &all_days(), at)
                .filter(|due| *due > rule.cursor)
                .map(|due| {
                    let date = due.with_timezone(&Local).format("%Y-%m-%d");
                    // Due now, whenever the day's first tick happens: it is never "late".
                    vec![simple(format!("rule:{}:day:{date}", rule.id), at)]
                })
                .unwrap_or_default()
        }
        Trigger::FocusCompleted | Trigger::TaskCompleted => completed_records(conn, rule, at)?,
        Trigger::Activity { minutes } => {
            let recent = last_run_at(conn, &rule.id)
                .is_some_and(|last| at - last < Duration::minutes(BREAK_COOLDOWN_MINUTES));
            match stretch_start(conn, at)? {
                Some(start) if !recent && at - start >= Duration::minutes(*minutes) => vec![Due {
                    occurrence: format!("rule:{}:stretch:{}", rule.id, ts(start)),
                    due_at: at,
                    subject: String::new(),
                    extra: (at - start).num_minutes().to_string(),
                }],
                _ => Vec::new(),
            }
        }
        Trigger::TopicIdle { days } => {
            let recent = last_run_at(conn, &rule.id)
                .is_some_and(|last| at - last < Duration::hours(FOLLOW_UP_COOLDOWN_HOURS));
            if recent {
                return Ok(Vec::new());
            }
            // First, something remembered about today or yesterday that was not raised yet:
            // a day the user wrote about comes before a topic that has merely been quiet.
            let local = at.with_timezone(&Local).date_naive();
            let day = |d: chrono::NaiveDate| d.format("%Y-%m-%d").to_string();
            let dated = conn
                .query_row(
                    "SELECT id, content, concerns_on FROM memories
                     WHERE status = 'active' AND raised_at IS NULL AND concerns_on IN (?1, ?2)
                     ORDER BY concerns_on, created_at LIMIT 1",
                    (day(local), day(local - Duration::days(1))),
                    |r| {
                        Ok((
                            r.get::<_, String>(0)?,
                            r.get::<_, String>(1)?,
                            r.get::<_, String>(2)?,
                        ))
                    },
                )
                .optional()?;
            if let Some((id, content, concerns_on)) = dated {
                let when = if concerns_on == day(local) {
                    "today"
                } else {
                    "yesterday"
                };
                return Ok(vec![Due {
                    occurrence: format!("rule:{}:memory:{id}:{concerns_on}", rule.id),
                    due_at: at,
                    subject: content,
                    extra: when.to_string(),
                }]);
            }
            // The topic that has waited longest and was not followed up in this state.
            conn.query_row(
                "SELECT t.id, t.title, t.summary, t.updated_at FROM topics t
                 WHERE t.status = 'open' AND t.updated_at <= ?1
                   AND NOT EXISTS (SELECT 1 FROM rule_runs r
                                   WHERE r.occurrence = 'rule:' || ?2 || ':topic:' || t.id || ':' || t.updated_at)
                 ORDER BY t.updated_at LIMIT 1",
                (ts(at - Duration::days(*days)), &rule.id),
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                    ))
                },
            )
            .optional()?
            .map(|(id, title, summary, updated)| {
                vec![Due {
                    occurrence: format!("rule:{}:topic:{id}:{updated}", rule.id),
                    due_at: at,
                    subject: title,
                    extra: summary,
                }]
            })
            .unwrap_or_default()
        }
    })
}

// ---- what an action does -------------------------------------------------------------

/// The result of an action's deterministic part.
struct Outcome {
    status: &'static str,
    detail: String,
    /// The notification to record, when the rule notifies: title and body.
    notice: Option<(String, String)>,
    /// What the character is told, when the rule lets it speak about the result.
    say: Option<String>,
}

impl Outcome {
    fn skipped(detail: impl Into<String>) -> Self {
        Outcome {
            status: "skipped",
            detail: detail.into(),
            notice: None,
            say: None,
        }
    }
}

fn condition_fails(
    conn: &Connection,
    condition: &Condition,
) -> Result<Option<&'static str>, OpError> {
    let count = |sql: &str| conn.query_row(sql, [], |r| r.get::<_, i64>(0));
    Ok(match condition {
        Condition::OpenTasks => (count("SELECT count(*) FROM tasks WHERE status = 'open'")? == 0)
            .then_some("No task is open."),
        Condition::NoFocusSession => {
            (count("SELECT count(*) FROM focus_sessions WHERE status IN ('running', 'paused')")?
                > 0)
            .then_some("A focus session is in progress.")
        }
    })
}

fn clock_text(text: &str) -> String {
    instant(text)
        .map(|d| d.with_timezone(&Local).format("%H:%M").to_string())
        .unwrap_or_default()
}

/// The day as the records have it, in plain sentences. Personal records take part only
/// while their module is on, and nothing is stated that is not a record.
pub fn overview(core: &Core, at: DateTime<Utc>) -> String {
    let (personal_on, wellbeing_on) = (
        module_enabled(core, "personal"),
        module_enabled(core, "wellbeing"),
    );
    let plan = super::planner::summary_for_prompt(core);
    let local = at.with_timezone(&Local);
    let today = local.format("%Y-%m-%d").to_string();
    let mut lines = Vec::new();
    let conn = core.db();
    {
        let open: i64 = conn
            .query_row(
                "SELECT count(*) FROM tasks WHERE status = 'open'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let titles: Vec<String> = conn
            .prepare(
                "SELECT title FROM tasks WHERE status = 'open' AND (planned_date = ?1 OR due_date <= ?1)
                 ORDER BY priority DESC, due_date LIMIT 4",
            )
            .and_then(|mut stmt| stmt.query_map([&today], |r| r.get(0))?.collect())
            .unwrap_or_default();
        lines.push(match (open, titles.is_empty()) {
            (0, _) => "No open tasks.".to_string(),
            (n, true) => format!(
                "{n} open {}, none planned or due today.",
                if n == 1 { "task" } else { "tasks" }
            ),
            (n, false) => format!(
                "{n} open {}. For today: {}.",
                if n == 1 { "task" } else { "tasks" },
                titles.join(", ")
            ),
        });
    }
    if !plan.is_empty() {
        lines.push(plan);
    }
    {
        let day_end =
            local_instant(local.date_naive() + Duration::days(1), NaiveTime::MIN).unwrap_or(at);
        let due: Vec<String> = conn
            .prepare(
                "SELECT text, due_at FROM reminders WHERE status = 'scheduled' AND due_at > ?1 AND due_at < ?2
                 ORDER BY due_at LIMIT 4",
            )
            .and_then(|mut stmt| {
                stmt.query_map((ts(at), ts(day_end)), |r| {
                    Ok(format!("{} at {}", r.get::<_, String>(0)?, clock_text(&r.get::<_, String>(1)?)))
                })?
                .collect()
            })
            .unwrap_or_default();
        if !due.is_empty() {
            lines.push(format!("Reminders today: {}.", due.join(", ")));
        }
    }
    if personal_on {
        let open: Vec<String> = personal::habits(&conn, &today)
            .unwrap_or_default()
            .iter()
            .filter(|h| h["scheduled_today"] == true && h["done_today"] == false)
            .filter_map(|h| h["name"].as_str().map(str::to_string))
            .collect();
        if !open.is_empty() {
            lines.push(format!("Habits open today: {}.", open.join(", ")));
        }
    }
    if wellbeing_on && let Some(latest) = personal::checkins(&conn, 1).unwrap_or_default().first() {
        let values: Vec<String> = ["mood", "energy", "stress"]
            .iter()
            .filter_map(|k| latest[*k].as_i64().map(|v| format!("{k} {v}/5")))
            .collect();
        if !values.is_empty() {
            lines.push(format!(
                "Your last check-in, at {}: {}.",
                clock_text(latest["at"].as_str().unwrap_or("")),
                values.join(", ")
            ));
        }
    }
    if lines.is_empty() {
        "Nothing is recorded for today.".to_string()
    } else {
        lines.join("\n")
    }
}

/// Something to pick up again: the task of the last focus session if it is still open,
/// otherwise the last recorded activity before today. Facts only; nothing is launched.
fn resume_point(core: &Core, at: DateTime<Utc>) -> Option<String> {
    let activity_on = super::activity::enabled(core);
    let conn = core.db();
    let day = |when: &str| {
        instant(when)
            .map(|d| d.with_timezone(&Local).format("%A").to_string())
            .unwrap_or_default()
    };
    if let Ok(Some((title, when))) = conn
            .query_row(
                "SELECT t.title, s.finished_at FROM focus_sessions s JOIN tasks t ON t.id = s.task_id
                 WHERE s.status IN ('completed', 'stopped') AND t.status = 'open' AND s.finished_at < ?1
                 ORDER BY s.finished_at DESC LIMIT 1",
                [ts(at - Duration::hours(4))],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
            )
            .optional()
    {
        return Some(format!("Your last focus session, on {}, was on \"{title}\", which is still open.", day(&when)));
    }
    if activity_on
        && let Ok(Some((app, title, when))) = conn
            .query_row(
                "SELECT app, title, ended_at FROM activity WHERE ended_at < ?1 ORDER BY ended_at DESC LIMIT 1",
                [(at - Duration::hours(4)).to_rfc3339_opts(SecondsFormat::Secs, true)],
                |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
            )
            .optional()
    {
        let what = if title.is_empty() { app } else { format!("{app}: {title}") };
        return Some(format!("The last recorded activity, on {}, was {what}.", day(&when)));
    }
    None
}

fn perform(core: &Arc<Core>, rule: &Rule, due: &Due, at: DateTime<Utc>) -> Outcome {
    let done = |title: &str, body: String, say: Option<String>| Outcome {
        status: "completed",
        detail: body.clone(),
        notice: Some((title.to_string(), body)),
        say,
    };
    let about = |subject: &str| {
        if subject.is_empty() {
            String::new()
        } else {
            format!(" ({subject})")
        }
    };
    match &rule.action {
        Action::Notify { title, body } => done(
            title,
            format!(
                "{body}{}",
                if body.is_empty() {
                    due.subject.clone()
                } else {
                    about(&due.subject)
                }
            ),
            None,
        ),
        Action::Operation { op, input } => {
            if !unattended_allowed(core) {
                return Outcome::skipped("Unattended actions are turned off in Permissions.");
            }
            let label = RULE_OPERATIONS
                .iter()
                .find(|(name, _)| name == op)
                .map_or(op.as_str(), |(_, label)| label);
            // Checked again at run time: the list or the operation may have changed since
            // the rule was saved, and a rule never widens what it was allowed.
            let allowed = RULE_OPERATIONS.iter().any(|(name, _)| name == op)
                && ops::find(op).is_some_and(|def| def.risk != Risk::Confirm);
            if !allowed {
                return Outcome {
                    status: "failed",
                    detail: format!("{op} may not be run by a rule."),
                    notice: Some((
                        format!("{} did not run", rule.name),
                        format!("{op} may not be run by a rule."),
                    )),
                    say: None,
                };
            }
            match ops::execute(core, op, input.clone()) {
                Ok(_) => done(&rule.name, format!("{label}: done."), None),
                Err(e) => Outcome {
                    status: "failed",
                    detail: format!("{label}: {}", e.message),
                    notice: Some((format!("{} did not run", rule.name), e.message)),
                    say: None,
                },
            }
        }
        Action::Overview => {
            let text = overview(core, at);
            done(
                "Your day",
                text.clone(),
                Some(format!(
                    "(The user's daily briefing is due. These are the records, already shown to them as a notification:\n{text}\nSay two or three warm sentences about the day ahead, using only these facts. Do not use any tool.)"
                )),
            )
        }
        Action::Review => {
            if !module_enabled(core, "personal") {
                return Outcome::skipped("Personal is off.");
            }
            done(
                "Your day in review",
                "Today's records are ready to look at, whenever you like.".to_string(),
                Some("(The user's daily review is due and they were notified. Offer, in one or two sentences, to look back at the day together. It is optional; do not press. Do not use any tool.)".to_string()),
            )
        }
        Action::BreakSuggestion => {
            let minutes = due.extra.parse::<i64>().unwrap_or(0);
            let strained = module_enabled(core, "wellbeing") && {
                let conn = core.db();
                personal::checkins(&conn, 1)
                    .unwrap_or_default()
                    .first()
                    .is_some_and(|c| {
                        c["energy"].as_i64().is_some_and(|v| v <= 2)
                            || c["stress"].as_i64().is_some_and(|v| v >= 4)
                    })
            };
            let text = format!(
                "You have been at it for about {minutes} minutes.{}",
                if strained {
                    " Your last check-in reported low energy or high stress."
                } else {
                    ""
                }
            );
            done(
                "Time for a break?",
                text.clone(),
                Some(format!(
                    "(Recorded activity shows: {text} Suggest a short break in one sentence, as an option. Do not use any tool.)"
                )),
            )
        }
        Action::ResumeSuggestion => match resume_point(core, at) {
            Some(text) => done(
                "Pick up where you left off?",
                text.clone(),
                Some(format!(
                    "(From the records: {text} Mention it in one sentence as something they could pick up; they decide. Do not use any tool.)"
                )),
            ),
            None => Outcome::skipped("Nothing recorded to pick up."),
        },
        Action::FollowUp if due.occurrence.contains(":memory:") => {
            // Raised once: the day will not be brought up by a rule again.
            if let Some(id) = due.occurrence.split(':').nth(3) {
                let _ = core.db().execute(
                    "UPDATE memories SET raised_at = ?2 WHERE id = ?1",
                    (id, now()),
                );
            }
            done(
                "Following up",
                due.subject.clone(),
                Some(format!(
                    "(Something you remember about the user concerns {}: \"{}\". Offer one short, optional check-in about it, in keeping with the user's support preference. Do not use any tool.)",
                    due.extra, due.subject
                )),
            )
        }
        Action::FollowUp => done(
            "Following up",
            due.subject.clone(),
            Some(format!(
                "(An ongoing topic has been quiet for a while: \"{}\". What you noted about it: {}. Offer one short, optional check-in about it, in keeping with the user's support preference. Do not use any tool.)",
                due.subject,
                if due.extra.is_empty() {
                    "nothing yet"
                } else {
                    &due.extra
                }
            )),
        ),
    }
}

/// Whether the character may say something unasked now. A refusal names the reason.
fn may_speak(core: &Core, at: DateTime<Utc>) -> Result<(), &'static str> {
    let initiative = settings::get(core, "persona")
        .ok()
        .and_then(|p| p["initiative"].as_str().map(str::to_string))
        .unwrap_or_default();
    if initiative == "off" {
        return Err("the character's initiative is off");
    }
    if notifications::quiet_now(core, at) {
        return Err("quiet mode was on");
    }
    let configured = core.provider_override.lock().unwrap().is_some()
        || crate::agent::provider_config(core)
            .map(|(url, model)| !url.is_empty() && !model.is_empty())
            .unwrap_or(false);
    if !configured {
        return Err("no model is configured");
    }
    Ok(())
}

/// Runs one occurrence: records it first, then acts, then delivers. Returns how many
/// notifications were delivered or held back by policy (recorded either way).
fn run(
    core: &Arc<Core>,
    rule: &Rule,
    due: &Due,
    at: DateTime<Utc>,
    manual: bool,
) -> Result<usize, OpError> {
    let run_id = new_id();
    {
        // The rule is checked again in the statement that claims the occurrence: one that
        // was disabled or changed since it was read claims nothing and so runs nothing.
        let claimed = core.db().execute(
            "INSERT OR IGNORE INTO rule_runs(id, rule_id, rule_name, revision, occurrence, due_at, status, created_at)
             SELECT ?1, r.id, r.name, r.revision, ?3, ?4, 'running', ?5 FROM rules r
             WHERE r.id = ?2 AND r.revision = ?6 AND (r.enabled = 1 OR ?7)",
            (&run_id, &rule.id, &due.occurrence, ts(due.due_at), now(), rule.revision, manual),
        )?;
        if claimed == 0 {
            return Ok(0);
        }
    }
    let late = matches!(rule.trigger, Trigger::Time { .. })
        && at - due.due_at > Duration::minutes(LATE_MINUTES);
    let failed_condition = {
        let conn = core.db();
        let mut failed = None;
        if !manual {
            for condition in &rule.conditions {
                if let Some(reason) = condition_fails(&conn, condition)? {
                    failed = Some(reason);
                    break;
                }
            }
        }
        failed
    };
    let outcome = if late {
        Outcome {
            status: "missed",
            detail:
                "It came due while the application was not running, too long ago to be useful now."
                    .to_string(),
            notice: None,
            say: None,
        }
    } else if let Some(reason) = failed_condition {
        Outcome::skipped(reason)
    } else {
        perform(core, rule, due, at)
    };

    let mut delivered = 0;
    let mut detail = outcome.detail.clone();
    // A failure is always recorded as a notification; delivery policy still applies to it.
    if let Some((title, body)) = outcome
        .notice
        .as_ref()
        .filter(|_| rule.notify || outcome.status == "failed")
    {
        let notice = notifications::record(
            &core.db(),
            &Intent {
                kind: "automation",
                title,
                body,
                link: Some(("rule", &rule.id)),
                occurrence: &due.occurrence,
            },
        )?;
        if let Some(id) = notice {
            notifications::deliver(core, &id, at, None);
            delivered += 1;
        }
    }
    let mut spoke = false;
    if rule.speak
        && outcome.status == "completed"
        && let Some(note) = &outcome.say
    {
        // The remark joins the latest conversation, which may be from another time of day:
        // seen live, a remark at 22:40 opened with "Morning!" after a chat that had.
        let note = format!(
            "{note} (It is {} now. Do not take a greeting or the time of day from earlier messages.)",
            at.with_timezone(&Local).format("%A, %H:%M")
        );
        match may_speak(core, at)
            .map_err(str::to_string)
            .and_then(|()| crate::agent::start_prompted_turn(core, &note).map_err(|e| e.message))
        {
            Ok(()) => spoke = true,
            Err(reason) => detail.push_str(&format!("\nThe character said nothing: {reason}.")),
        }
    }
    core.db().execute(
        "UPDATE rule_runs SET status = ?2, detail = ?3, spoke = ?4 WHERE id = ?1",
        (&run_id, outcome.status, &detail, spoke),
    )?;
    // Operations and failures also appear in Background Operations with their real status.
    if matches!(rule.action, Action::Operation { .. }) || outcome.status == "failed" {
        let job = crate::jobs::start(core, "automation", &rule.name, Some("P12"));
        crate::jobs::finish(core, &job.id, outcome.status, &detail);
    }
    core.emit(
        "automation.changed",
        json!({ "rule_id": rule.id, "run_id": run_id }),
    );
    Ok(delivered)
}

/// Finalizes every rule occurrence that is due at `at`. Called by the scheduler, which has
/// already checked that no restored backup awaits review.
pub fn tick(core: &Arc<Core>, at: DateTime<Utc>) -> usize {
    let list = match rules(&core.db(), true) {
        Ok(list) => list,
        Err(e) => {
            eprintln!("scheduler: automations: {}", e.message);
            return 0;
        }
    };
    let mut delivered = 0;
    for rule in list {
        // A trigger whose module is off, or whose permission is missing, is not evaluated.
        if blocked(core, &rule).is_some()
            && !matches!(rule.action, Action::Operation { .. } | Action::Review)
        {
            continue;
        }
        let due = match due_occurrences(&core.db(), &rule, at) {
            Ok(due) => due,
            Err(e) => {
                eprintln!("scheduler: automations: {}: {}", rule.name, e.message);
                continue;
            }
        };
        if due.is_empty() {
            continue;
        }
        for occurrence in &due {
            match run(core, &rule, occurrence, at, false) {
                Ok(count) => delivered += count,
                Err(e) => eprintln!("scheduler: automations: {}: {}", rule.name, e.message),
            }
        }
        // Everything up to now has been considered. Written only when something was due,
        // so an idle application writes nothing.
        let _ = core.db().execute(
            "UPDATE rules SET cursor = ?2 WHERE id = ?1",
            (&rule.id, ts(at)),
        );
    }
    delivered
}

/// The next instant a time rule comes due, so the scheduler wakes for it exactly. The
/// other triggers are looked at on the scheduler's ordinary wake-ups.
pub fn next_deadline(conn: &Connection, at: DateTime<Utc>) -> Option<DateTime<Utc>> {
    rules(conn, true)
        .ok()?
        .iter()
        .filter_map(|rule| match &rule.trigger {
            Trigger::Time { at: time, days } => next_scheduled(clock(time).ok()?, days, at),
            _ => None,
        })
        .min()
}

/// After a start: a run that was claimed but never finished is marked as interrupted. It
/// is not run again, because its effect is unknown.
pub fn reconcile(core: &Core) {
    let _ = core.db().execute(
        "UPDATE rule_runs SET status = 'interrupted',
                detail = 'The application stopped before this finished. It was not run again; check its effect.'
         WHERE status = 'running'",
        [],
    );
    refresh_event_flag(core);
}

// ---- operations ----------------------------------------------------------------------

fn validate(rule: &Rule) -> Result<(), OpError> {
    if rule.name.trim().is_empty() {
        return Err(OpError::invalid("A rule needs a name"));
    }
    match &rule.trigger {
        Trigger::Time { at, days } => {
            clock(at)?;
            if days.is_empty() || days.iter().any(|d| *d > 6) {
                return Err(OpError::invalid("Choose at least one day"));
            }
        }
        Trigger::Activity { minutes } if !(10..=600).contains(minutes) => {
            return Err(OpError::invalid("Prolonged activity is 10 to 600 minutes"));
        }
        Trigger::TopicIdle { days } if !(1..=90).contains(days) => {
            return Err(OpError::invalid(
                "A topic counts as quiet after 1 to 90 days",
            ));
        }
        _ => {}
    }
    match (&rule.action, &rule.trigger) {
        (Action::Notify { title, .. }, _) if title.trim().is_empty() => {
            Err(OpError::invalid("A notification needs a title"))
        }
        (Action::Operation { op, input }, _) => {
            let known = RULE_OPERATIONS.iter().any(|(name, _)| name == op)
                && ops::find(op).is_some_and(|def| def.risk != Risk::Confirm);
            if !known {
                return Err(OpError::invalid(format!("{op} cannot be run by a rule")));
            }
            if !(input.is_object() || input.is_null()) {
                return Err(OpError::invalid(
                    "The operation's input is an object of fields",
                ));
            }
            Ok(())
        }
        (Action::BreakSuggestion, trigger) if !matches!(trigger, Trigger::Activity { .. }) => Err(
            OpError::invalid("A break suggestion goes with the prolonged-activity trigger"),
        ),
        (Action::FollowUp, trigger) if !matches!(trigger, Trigger::TopicIdle { .. }) => Err(
            OpError::invalid("A follow-up goes with the quiet-topic trigger"),
        ),
        (action, Trigger::TopicIdle { .. }) if *action != Action::FollowUp => Err(
            OpError::invalid("The quiet-topic trigger goes with a follow-up"),
        ),
        _ => Ok(()),
    }
}

fn rule_json(core: &Core, rule: &Rule, last: Option<&Value>, at: DateTime<Utc>) -> Value {
    let next = match &rule.trigger {
        Trigger::Time { at: time, days } if rule.enabled => clock(time)
            .ok()
            .and_then(|t| next_scheduled(t, days, at))
            .map(ts),
        _ => None,
    };
    json!({
        "id": rule.id, "name": rule.name, "enabled": rule.enabled, "trigger": rule.trigger,
        "conditions": rule.conditions, "action": rule.action, "notify": rule.notify, "speak": rule.speak,
        "revision": rule.revision, "blocked": blocked(core, rule), "next_at": next, "last_run": last,
    })
}

fn runs(conn: &Connection, rule_id: Option<&str>, limit: i64) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(
        "SELECT id, rule_id, rule_name, revision, due_at, status, detail, spoke FROM rule_runs
         WHERE (?1 IS NULL OR rule_id = ?1) ORDER BY due_at DESC, created_at DESC LIMIT ?2",
    )?;
    let rows = stmt.query_map((rule_id, limit), |r| {
        Ok(json!({
            "id": r.get::<_, String>(0)?, "rule_id": r.get::<_, String>(1)?, "rule_name": r.get::<_, String>(2)?,
            "revision": r.get::<_, i64>(3)?, "due_at": r.get::<_, String>(4)?, "status": r.get::<_, String>(5)?,
            "detail": r.get::<_, String>(6)?, "spoke": r.get::<_, bool>(7)?,
        }))
    })?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let at = Utc::now();
    let (list, last): (Vec<Rule>, Vec<Option<Value>>) = {
        let conn = core.db();
        let list = rules(&conn, false)?;
        let last = list
            .iter()
            .map(|r| runs(&conn, Some(&r.id), 1).ok().and_then(|mut v| v.pop()))
            .collect();
        (list, last)
    };
    Ok(Value::Array(
        list.iter()
            .zip(&last)
            .map(|(rule, last)| rule_json(core, rule, last.as_ref(), at))
            .collect(),
    ))
}

#[derive(Deserialize)]
struct SaveInput {
    id: Option<String>,
    name: String,
    trigger: Trigger,
    #[serde(default)]
    conditions: Vec<Condition>,
    action: Action,
    #[serde(default = "yes")]
    notify: bool,
    #[serde(default)]
    speak: bool,
    enabled: Option<bool>,
}

fn yes() -> bool {
    true
}

/// Creates or changes a rule. Saving is the authorization: the revision bumps, and the
/// rule fires only for what happens from now on.
fn save(core: &Arc<Core>, input: SaveInput, at: DateTime<Utc>) -> OpResult {
    let existing = match &input.id {
        Some(id) => Some(rule(&core.db(), id)?),
        None => None,
    };
    let rule = Rule {
        id: input.id.unwrap_or_else(new_id),
        name: input.name.trim().to_string(),
        enabled: input
            .enabled
            .unwrap_or_else(|| existing.as_ref().is_some_and(|r| r.enabled)),
        trigger: input.trigger,
        conditions: input.conditions,
        action: input.action,
        notify: input.notify,
        speak: input.speak,
        revision: existing.as_ref().map_or(1, |r| r.revision + 1),
        cursor: at,
    };
    validate(&rule)?;
    core.db().execute(
        "INSERT INTO rules(id, name, enabled, trigger, conditions, action, notify, speak, revision, cursor, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)
         ON CONFLICT(id) DO UPDATE SET name = excluded.name, enabled = excluded.enabled, trigger = excluded.trigger,
            conditions = excluded.conditions, action = excluded.action, notify = excluded.notify, speak = excluded.speak,
            revision = excluded.revision, cursor = excluded.cursor, updated_at = excluded.updated_at",
        (
            &rule.id,
            &rule.name,
            rule.enabled,
            text(&rule.trigger),
            text(&rule.conditions),
            text(&rule.action),
            rule.notify,
            rule.speak,
            rule.revision,
            ts(at),
            now(),
        ),
    )?;
    refresh_event_flag(core);
    core.emit("automation.changed", json!({ "rule_id": rule.id }));
    core.wake_scheduler();
    Ok(json!({ "id": rule.id, "revision": rule.revision }))
}

/// A rule part as stored. These types always serialize.
fn text<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

fn op_save(core: &Arc<Core>, input: Value) -> OpResult {
    save(core, parse(input)?, Utc::now())
}

#[derive(Deserialize)]
struct EnableInput {
    id: String,
    enabled: bool,
}

/// Turns a rule on or off. Off stops every new dispatch from the next statement on; what
/// already ran stays in the record. On starts from now: nothing earlier is caught up.
fn set_enabled(core: &Arc<Core>, input: EnableInput, at: DateTime<Utc>) -> OpResult {
    let changed = core.db().execute(
        "UPDATE rules SET enabled = ?2, cursor = ?3, updated_at = ?4 WHERE id = ?1",
        (&input.id, input.enabled, ts(at), now()),
    )?;
    if changed == 0 {
        return Err(OpError::not_found("The rule"));
    }
    refresh_event_flag(core);
    core.emit("automation.changed", json!({ "rule_id": input.id }));
    core.wake_scheduler();
    Ok(json!({ "id": input.id, "enabled": input.enabled }))
}

fn op_set_enabled(core: &Arc<Core>, input: Value) -> OpResult {
    set_enabled(core, parse(input)?, Utc::now())
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

fn op_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM rules WHERE id = ?1", [&input.id])?;
    refresh_event_flag(core);
    core.emit("automation.changed", json!({ "rule_id": input.id }));
    core.wake_scheduler();
    Ok(json!({ "deleted": true }))
}

#[derive(Deserialize)]
struct RunsInput {
    rule_id: Option<String>,
}

fn op_runs(core: &Arc<Core>, input: Value) -> OpResult {
    let input: RunsInput = parse(if input.is_null() { json!({}) } else { input })?;
    Ok(json!(runs(&core.db(), input.rule_id.as_deref(), 60)?))
}

/// Runs a rule's action once, now, at the user's request: a way to see what it does. The
/// trigger and conditions are not consulted; every policy still is.
fn op_run_now(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    if super::scheduler::suspended(core) {
        return Err(OpError::conflict(
            "A restored backup awaits review; nothing runs until then.",
        ));
    }
    let at = Utc::now();
    let rule = rule(&core.db(), &input.id)?;
    let mut due = Due {
        occurrence: format!("rule:{}:manual:{}", rule.id, new_id()),
        due_at: at,
        subject: String::new(),
        extra: String::new(),
    };
    // A trigger that carries a subject is given the one it would have now.
    match rule.trigger {
        Trigger::Activity { .. } => {
            let start = stretch_start(&core.db(), at)?;
            due.extra = start.map_or(0, |s| (at - s).num_minutes()).to_string();
        }
        Trigger::TopicIdle { .. } => {
            let topic: Option<(String, String)> = core
                .db()
                .query_row(
                    "SELECT title, summary FROM topics WHERE status = 'open' ORDER BY updated_at LIMIT 1",
                    [],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let Some((title, summary)) = topic else {
                return Err(OpError::conflict(
                    "There is no ongoing topic to follow up on.",
                ));
            };
            (due.subject, due.extra) = (title, summary);
        }
        _ => {}
    }
    run(core, &rule, &due, at, true)?;
    let last = runs(&core.db(), Some(&rule.id), 1)?.pop();
    Ok(json!({ "run": last }))
}

/// Ready-made rules the interface offers, and the operations a rule may run.
fn op_templates(_core: &Arc<Core>, _input: Value) -> OpResult {
    let template = |key: &str,
                    name: &str,
                    about: &str,
                    trigger: Value,
                    action: Value,
                    speak: bool| {
        json!({ "key": key, "name": name, "about": about, "trigger": trigger, "conditions": [], "action": action, "notify": true, "speak": speak })
    };
    Ok(json!({
        "templates": [
            template("briefing", "Daily briefing", "Each morning, the day as your records have it: tasks, plan, reminders, habits.",
                json!({ "kind": "time", "at": "08:30", "days": [0, 1, 2, 3, 4] }), json!({ "kind": "overview" }), false),
            template("review", "Daily review", "In the evening, an invitation to look back at the day. You can ignore it.",
                json!({ "kind": "time", "at": "18:00", "days": [0, 1, 2, 3, 4] }), json!({ "kind": "review" }), false),
            template("break", "Break suggestion", "After a long stretch of recorded activity, one suggestion to pause. At most once an hour.",
                json!({ "kind": "activity", "minutes": 90 }), json!({ "kind": "break_suggestion" }), false),
            template("resume", "Pick up where you left off", "At the start of the day, what you were last working on. Nothing is opened.",
                json!({ "kind": "day_start" }), json!({ "kind": "resume_suggestion" }), false),
            template("follow_up", "Follow up on a topic", "When an ongoing topic has been quiet for a few days, or a day you wrote about arrives, the character may check in once.",
                json!({ "kind": "topic_idle", "days": 3 }), json!({ "kind": "follow_up" }), true),
            template("after_focus", "After a focus session", "When a focus session completes, a note of your choosing.",
                json!({ "kind": "focus_completed" }), json!({ "kind": "notify", "title": "Session done", "body": "Stand up and stretch." }), false),
        ],
        "operations": RULE_OPERATIONS.iter().map(|(op, label)| json!({ "op": op, "label": label })).collect::<Vec<_>>(),
    }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "automation.list",
            "Automation rules with their state and last run",
            Risk::Read,
            op_list,
        ),
        OpDef::new(
            "automation.templates",
            "Ready-made rules and the operations a rule may run",
            Risk::Read,
            op_templates,
        ),
        OpDef::new(
            "automation.runs",
            "Recent runs of the rules, with their real outcome",
            Risk::Read,
            op_runs,
        ),
        OpDef::new(
            "automation.save",
            "Create or change a rule",
            Risk::Write,
            op_save,
        ),
        OpDef::new(
            "automation.set_enabled",
            "Turn a rule on or off",
            Risk::Write,
            op_set_enabled,
        ),
        OpDef::new(
            "automation.run_now",
            "Run a rule's action once, now",
            Risk::Write,
            op_run_now,
        ),
        OpDef::new(
            "automation.delete",
            "Delete a rule; its past runs stay in the record",
            Risk::Write,
            op_delete,
        ),
    ]
}

#[cfg(test)]
#[path = "automations_tests.rs"]
mod tests;
