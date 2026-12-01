//! The scheduler: the one place where time turns into state changes. The process that
//! holds the profile lock is the only owner, so a second launch or another profile never
//! dispatches for this one. It keeps no timers of its own: every tick reads what is due
//! from the database, which makes sleep, restart and late wake-ups the same case.

use super::{focus, notifications, reminders};
use crate::capability::module_enabled;
use crate::core::Core;
use crate::settings;
use chrono::{DateTime, Utc};
use std::sync::Arc;
use std::time::Duration;

/// Upper bound on one sleep. After the computer sleeps or the clock changes, the next
/// check happens at most this late. One wake-up per interval is the whole idle cost.
const MAX_SLEEP: Duration = Duration::from_secs(30);

/// Finalizes everything that is due at `at`. Deterministic and model-free. While a
/// restored backup awaits review, nothing is dispatched.
pub fn tick(core: &Arc<Core>, at: DateTime<Utc>) -> usize {
    if suspended(core) {
        return 0;
    }
    let mut delivered = 0;
    // A module that is switched off dispatches nothing; its records wait unchanged.
    if module_enabled(core, "focus") {
        match focus::complete_due(core, at) {
            Ok(notices) => {
                for id in notices {
                    notifications::deliver(core, &id, at, None);
                    delivered += 1;
                    super::comment_on_completion(core, at);
                }
            }
            Err(e) => eprintln!("scheduler: focus: {}", e.message),
        }
    }
    if module_enabled(core, "reminders") {
        match reminders::fire_due(core, at) {
            Ok(notices) => {
                for (id, forced) in notices {
                    notifications::deliver(core, &id, at, forced);
                    delivered += 1;
                }
            }
            Err(e) => eprintln!("scheduler: reminders: {}", e.message),
        }
    }
    delivered += super::tick_more(core, at);
    // Last, so that a session or task finished in this tick can trigger a rule in it.
    delivered += super::automations::tick(core, at);
    delivered
}

pub fn suspended(core: &Core) -> bool {
    settings::get(core, "restore")
        .map(|r| r["review_pending"].as_bool().unwrap_or(false))
        .unwrap_or(false)
}

/// The next instant something comes due. Modules that are off are left out, or an overdue
/// record nobody finalizes would keep the loop awake.
pub fn next_deadline(core: &Core) -> Option<DateTime<Utc>> {
    let (focus_on, reminders_on, automations_on) = (
        module_enabled(core, "focus"),
        module_enabled(core, "reminders"),
        module_enabled(core, "automations"),
    );
    let conn = core.db();
    [
        focus_on.then(|| focus::next_deadline(&conn)).flatten(),
        reminders_on
            .then(|| reminders::next_deadline(&conn))
            .flatten(),
        automations_on
            .then(|| super::automations::next_deadline(&conn, Utc::now()))
            .flatten(),
    ]
    .into_iter()
    .flatten()
    .min()
}

/// Starts the loop. The first tick is the reconciliation after a start: whatever came due
/// while no process was running is finalized once, by the same code as everything else.
pub fn start(core: &Arc<Core>) {
    let core = core.clone();
    tauri::async_runtime::spawn(async move {
        loop {
            tick(&core, Utc::now());
            let wait = next_deadline(&core)
                .map(|due| {
                    (due - Utc::now()).to_std().unwrap_or(Duration::ZERO)
                        + Duration::from_millis(20)
                })
                .unwrap_or(MAX_SLEEP)
                .min(MAX_SLEEP);
            tokio::select! {
                _ = tokio::time::sleep(wait) => {}
                _ = core.scheduler_wake.notified() => {}
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;
    use serde_json::{Value, json};

    #[test]
    fn after_a_restore_nothing_is_dispatched_until_the_review_is_done() {
        let (core, events, _dir) = core();
        execute(
            &core,
            "reminder.create",
            json!({ "text": "Later", "in_minutes": 0.001 }),
        )
        .unwrap();
        settings::patch(&core, "restore", &json!({ "review_pending": true })).unwrap();
        let later = Utc::now() + chrono::Duration::minutes(5);
        assert_eq!(tick(&core, later), 0);
        assert_eq!(
            execute(&core, "reminder.list", Value::Null).unwrap()[0]["status"],
            "scheduled"
        );
        execute(&core, "restore.review_done", Value::Null).unwrap();
        assert_eq!(tick(&core, later), 1);
        assert_eq!(tick(&core, later), 0);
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
    fn a_module_that_is_off_dispatches_nothing_and_reports_once_when_turned_on() {
        let (core, events, _dir) = core();
        for text in ["Tea", "Call"] {
            execute(
                &core,
                "reminder.create",
                json!({ "text": text, "in_minutes": 1 }),
            )
            .unwrap();
        }
        execute(&core, "focus.start", json!({ "minutes": 1 })).unwrap();
        // Turning Focus off stops the running session; Reminders keeps its records.
        for module in ["reminders", "focus"] {
            execute(
                &core,
                "modules.set",
                json!({ "module": module, "enabled": false }),
            )
            .unwrap();
        }
        assert!(
            execute(&core, "focus.current", Value::Null)
                .unwrap()
                .is_null()
        );
        let later = Utc::now() + chrono::Duration::minutes(5);
        assert_eq!(tick(&core, later), 0);
        // Nothing overdue keeps the loop awake while the module is off.
        assert_eq!(next_deadline(&core), None);
        assert_eq!(
            execute(&core, "reminder.list", Value::Null).unwrap()[0]["status"],
            "scheduled"
        );
        let err = execute(
            &core,
            "reminder.create",
            json!({ "text": "x", "in_minutes": 1 }),
        )
        .unwrap_err();
        assert_eq!(err.code, "module_off");

        let before = events.lock().unwrap().len();
        // Both came due "meanwhile": make them overdue, then turn the module on.
        core.db()
            .execute(
                "UPDATE reminders SET due_at = '2020-01-01T00:00:00.000Z'",
                [],
            )
            .unwrap();
        execute(
            &core,
            "modules.set",
            json!({ "module": "reminders", "enabled": true }),
        )
        .unwrap();
        let list = execute(&core, "reminder.list", Value::Null).unwrap();
        assert!(
            list.as_array()
                .unwrap()
                .iter()
                .all(|r| r["status"] == "due")
        );
        let os: Vec<_> = events.lock().unwrap()[before..]
            .iter()
            .filter(|e| e.0 == "notify.os")
            .cloned()
            .collect();
        assert_eq!(os.len(), 1, "one summary, not one per reminder");
        assert!(os[0].1["title"].as_str().unwrap().contains("2 reminders"));
        assert_eq!(tick(&core, Utc::now()), 0);
    }

    #[test]
    fn a_module_brings_along_what_it_needs_and_takes_along_what_needs_it() {
        let (core, _, _dir) = core();
        let set = |module: &str, enabled: bool| {
            execute(
                &core,
                "modules.set",
                json!({ "module": module, "enabled": enabled }),
            )
            .unwrap()["changed"]
                .clone()
        };
        assert_eq!(set("tasks", false), json!(["tasks", "planner"]));
        assert_eq!(set("planner", true), json!(["planner", "tasks"]));
        assert_eq!(set("planner", true), json!([]));
    }

    #[test]
    fn a_due_timer_and_a_due_reminder_each_finish_with_their_own_result() {
        let (core, _, _dir) = core();
        execute(&core, "focus.start", json!({ "minutes": 1 })).unwrap();
        execute(
            &core,
            "reminder.create",
            json!({ "text": "Tea", "in_minutes": 1 }),
        )
        .unwrap();
        let later = Utc::now() + chrono::Duration::minutes(2);
        assert_eq!(tick(&core, later), 2);
        assert!(
            execute(&core, "focus.current", Value::Null)
                .unwrap()
                .is_null()
        );
        let kinds: Vec<String> = execute(&core, "notification.list", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["kind"].as_str().unwrap().to_string())
            .collect();
        assert!(kinds.contains(&"focus".to_string()) && kinds.contains(&"reminder".to_string()));
    }
}
