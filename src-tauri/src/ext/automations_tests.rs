//! Tests of the rule engine, with an explicit clock. 2030-01-07 is a Monday.

use super::*;
use crate::agent::scripted::ScriptedModel;
use crate::core::testing::{Events, core};
use crate::ops::execute;

fn at(date: &str, time: &str) -> DateTime<Utc> {
    let naive =
        chrono::NaiveDateTime::parse_from_str(&format!("{date} {time}"), "%Y-%m-%d %H:%M").unwrap();
    Local
        .from_local_datetime(&naive)
        .earliest()
        .unwrap()
        .with_timezone(&Utc)
}

fn add(core: &Arc<Core>, when: DateTime<Utc>, rule: Value) -> String {
    let mut rule = rule;
    rule["enabled"] = json!(true);
    save(core, parse(rule).unwrap(), when).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn morning(action: Value) -> Value {
    json!({ "name": "Morning", "trigger": { "kind": "time", "at": "08:00" }, "action": action })
}

fn create_task(title: &str) -> Value {
    json!({ "kind": "operation", "op": "task.create", "input": { "title": title } })
}

fn statuses(core: &Core) -> Vec<String> {
    runs(&core.db(), None, 50)
        .unwrap()
        .iter()
        .map(|r| r["status"].as_str().unwrap().to_string())
        .collect()
}

fn toasts(events: &Events) -> usize {
    events
        .lock()
        .unwrap()
        .iter()
        .filter(|e| e.0 == "notify.os")
        .count()
}

fn task_titles(core: &Arc<Core>) -> Vec<String> {
    execute(core, "task.list", Value::Null)
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["title"].as_str().unwrap().to_string())
        .collect()
}

fn enable(core: &Arc<Core>, id: &str, enabled: bool, when: DateTime<Utc>) {
    set_enabled(
        core,
        EnableInput {
            id: id.to_string(),
            enabled,
        },
        when,
    )
    .unwrap();
}

fn stub(core: &Core, reply: &str) {
    *core.model_override.lock().unwrap() = Some(Arc::new(ScriptedModel::replying(vec![
        ScriptedModel::text(reply),
    ])));
}

#[test]
fn a_time_rule_fires_once_per_day_and_never_twice_for_one_occurrence() {
    let (core, events, _dir) = core();
    add(
        &core,
        at("2030-01-07", "07:00"),
        morning(json!({ "kind": "notify", "title": "Stand-up" })),
    );
    assert_eq!(tick(&core, at("2030-01-07", "07:59")), 0);
    assert_eq!(tick(&core, at("2030-01-07", "08:00")), 1);
    // A second tick, a restart or a wake from sleep finds the occurrence already claimed.
    assert_eq!(tick(&core, at("2030-01-07", "08:00")), 0);
    reconcile(&core);
    assert_eq!(tick(&core, at("2030-01-07", "09:30")), 0);
    assert_eq!(tick(&core, at("2030-01-08", "08:01")), 1);
    assert_eq!(statuses(&core), ["completed", "completed"]);
    assert_eq!(toasts(&events), 2);
}

#[test]
fn a_rule_fires_only_for_times_after_it_was_saved() {
    let (core, _, _dir) = core();
    add(
        &core,
        at("2030-01-07", "10:00"),
        morning(json!({ "kind": "notify", "title": "Late setup" })),
    );
    assert_eq!(tick(&core, at("2030-01-07", "10:01")), 0);
    assert!(statuses(&core).is_empty());
    assert_eq!(tick(&core, at("2030-01-08", "08:00")), 1);
}

#[test]
fn a_time_missed_by_hours_or_days_is_recorded_once_and_not_fired() {
    let (core, events, _dir) = core();
    add(
        &core,
        at("2030-01-07", "07:00"),
        morning(create_task("Water plants")),
    );
    // The application was off for three days and starts in the afternoon.
    assert_eq!(tick(&core, at("2030-01-10", "15:00")), 0);
    assert_eq!(statuses(&core), ["missed"]);
    assert!(task_titles(&core).is_empty());
    assert_eq!(toasts(&events), 0);
    // Found a little late, it still runs.
    assert_eq!(tick(&core, at("2030-01-11", "09:10")), 1);
    assert_eq!(task_titles(&core), ["Water plants"]);
}

#[test]
fn quiet_mode_holds_back_the_notification_and_the_remark_but_not_the_operation() {
    let (core, events, _dir) = core();
    stub(&core, "Good morning");
    settings::patch(&core, "notifications", &json!({ "quiet": true })).unwrap();
    settings::patch(&core, "persona", &json!({ "initiative": "high" })).unwrap();
    add(
        &core,
        at("2030-01-07", "07:00"),
        morning(create_task("Stretch")),
    );
    let mut briefing = morning(json!({ "kind": "overview" }));
    briefing["speak"] = json!(true);
    add(&core, at("2030-01-07", "07:00"), briefing);
    tick(&core, at("2030-01-07", "08:00"));
    assert_eq!(task_titles(&core), ["Stretch"]);
    assert_eq!(toasts(&events), 0);
    let all = runs(&core.db(), None, 10).unwrap();
    assert!(
        all.iter()
            .all(|r| r["status"] == "completed" && r["spoke"] == false),
        "{all:?}"
    );
    assert!(
        all.iter()
            .any(|r| r["detail"].as_str().unwrap().contains("quiet mode was on"))
    );
    let held: i64 = core
        .db()
        .query_row(
            "SELECT count(*) FROM notifications WHERE suppressed = 'Quiet mode was on.'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(held, 2);
    // Nothing held back is released when quiet mode ends.
    settings::patch(&core, "notifications", &json!({ "quiet": false })).unwrap();
    assert_eq!(tick(&core, at("2030-01-07", "08:05")), 0);
    assert_eq!(toasts(&events), 0);
}

#[test]
fn a_disabled_rule_a_denied_permission_and_a_module_that_is_off_run_nothing() {
    let (core, _, _dir) = core();
    let id = add(&core, at("2030-01-07", "07:00"), morning(create_task("X")));
    enable(&core, &id, false, at("2030-01-07", "07:30"));
    assert_eq!(tick(&core, at("2030-01-07", "08:00")), 0);
    assert!(statuses(&core).is_empty());

    // Enabled again, but unattended actions are not permitted: recorded, nothing done.
    // High initiative changes nothing about that.
    enable(&core, &id, true, at("2030-01-07", "08:30"));
    settings::patch(
        &core,
        "permissions",
        &json!({ "unattended_actions": false }),
    )
    .unwrap();
    settings::patch(&core, "persona", &json!({ "initiative": "high" })).unwrap();
    tick(&core, at("2030-01-08", "08:00"));
    assert_eq!(statuses(&core), ["skipped"]);
    assert!(task_titles(&core).is_empty());
}

#[test]
fn a_review_rule_is_blocked_while_personal_is_off() {
    let (core, _, _dir) = core();
    add(
        &core,
        at("2030-01-07", "07:00"),
        morning(json!({ "kind": "review" })),
    );
    execute(
        &core,
        "modules.set",
        json!({ "module": "personal", "enabled": false }),
    )
    .unwrap();
    let rule = &rules(&core.db(), true).unwrap()[0];
    assert!(blocked(&core, rule).unwrap().contains("Personal"));
    tick(&core, at("2030-01-07", "08:00"));
    assert_eq!(statuses(&core), ["skipped"]);
}

#[test]
fn a_rule_changed_after_it_was_read_claims_nothing() {
    let (core, _, _dir) = core();
    let id = add(
        &core,
        at("2030-01-07", "07:00"),
        morning(create_task("Old")),
    );
    let stale = rule(&core.db(), &id).unwrap();
    let mut changed = morning(create_task("New"));
    changed["id"] = json!(id);
    add(&core, at("2030-01-07", "07:30"), changed);
    let due = Due {
        occurrence: "rule:x:2030-01-07".into(),
        due_at: at("2030-01-07", "08:00"),
        subject: String::new(),
        extra: String::new(),
    };
    let delivered = run(&core, &stale, &due, at("2030-01-07", "08:00"), false).unwrap();
    assert_eq!(delivered, 0);
    assert!(task_titles(&core).is_empty() && statuses(&core).is_empty());
}

#[test]
fn a_failed_operation_is_recorded_as_failed_with_its_reason_and_not_retried() {
    let (core, events, _dir) = core();
    add(
        &core,
        at("2030-01-07", "07:00"),
        morning(json!({ "kind": "operation", "op": "focus.start", "input": { "minutes": 25 } })),
    );
    // A session the user started is still running when the rule wants to start one.
    execute(&core, "focus.start", json!({ "minutes": 600 })).unwrap();
    assert_eq!(tick(&core, at("2030-01-07", "08:00")), 1);
    let all = runs(&core.db(), None, 10).unwrap();
    assert_eq!(all[0]["status"], "failed");
    assert!(
        all[0]["detail"]
            .as_str()
            .unwrap()
            .contains("already running"),
        "{all:?}"
    );
    let jobs = execute(&core, "job.list", Value::Null).unwrap();
    assert_eq!(jobs[0]["status"], "failed");
    assert_eq!(jobs[0]["kind"], "automation");
    assert_eq!(toasts(&events), 1);
    assert_eq!(tick(&core, at("2030-01-07", "08:10")), 0);
    assert_eq!(statuses(&core).len(), 1);
}

#[test]
fn an_interrupted_run_is_marked_and_never_run_again() {
    let (core, _, _dir) = core();
    let id = add(
        &core,
        at("2030-01-07", "07:00"),
        morning(create_task("Once")),
    );
    core.db()
        .execute(
            "INSERT INTO rule_runs(id, rule_id, rule_name, revision, occurrence, due_at, status, created_at)
             VALUES ('r1', ?1, 'Morning', 1, ?2, ?3, 'running', ?3)",
            (
                &id,
                format!("rule:{id}:2030-01-07"),
                ts(at("2030-01-07", "08:00")),
            ),
        )
        .unwrap();
    reconcile(&core);
    assert_eq!(tick(&core, at("2030-01-07", "08:01")), 0);
    assert_eq!(statuses(&core), ["interrupted"]);
    assert!(task_titles(&core).is_empty());
}

#[test]
fn a_completed_task_triggers_its_rule_once_and_earlier_ones_do_not() {
    let (core, events, _dir) = core();
    let pause = || std::thread::sleep(std::time::Duration::from_millis(5));
    let before = execute(&core, "task.create", json!({ "title": "Earlier" })).unwrap();
    execute(&core, "task.complete", json!({ "id": before["id"] })).unwrap();
    pause();
    add(
        &core,
        Utc::now(),
        json!({ "name": "Done", "trigger": { "kind": "task_completed" },
                "action": { "kind": "notify", "title": "Nice", "body": "Finished" } }),
    );
    assert!(core.event_rules.load(Ordering::SeqCst));
    pause();
    let task = execute(&core, "task.create", json!({ "title": "Report" })).unwrap();
    execute(&core, "task.complete", json!({ "id": task["id"] })).unwrap();
    let later = Utc::now() + Duration::seconds(1);
    assert_eq!(tick(&core, later), 1);
    assert_eq!(tick(&core, later + Duration::seconds(30)), 0);
    let toast = events
        .lock()
        .unwrap()
        .iter()
        .rev()
        .find(|e| e.0 == "notify.os")
        .unwrap()
        .1
        .clone();
    assert!(
        toast["body"].as_str().unwrap().contains("Report"),
        "{toast}"
    );
}

#[test]
fn a_condition_that_does_not_hold_skips_the_run() {
    let (core, _, _dir) = core();
    let mut rule = morning(json!({ "kind": "notify", "title": "Plan the day" }));
    rule["conditions"] = json!([{ "kind": "open_tasks" }]);
    add(&core, at("2030-01-07", "07:00"), rule);
    assert_eq!(tick(&core, at("2030-01-07", "08:00")), 0);
    assert_eq!(statuses(&core), ["skipped"]);
    execute(&core, "task.create", json!({ "title": "Something" })).unwrap();
    assert_eq!(tick(&core, at("2030-01-08", "08:00")), 1);
}

#[test]
fn the_overview_states_only_records_of_modules_that_are_on() {
    let (core, _, _dir) = core();
    execute(&core, "task.create", json!({ "title": "Write report" })).unwrap();
    execute(&core, "habit.save", json!({ "name": "Walk" })).unwrap();
    let text = overview(&core, Utc::now());
    assert!(
        text.contains("1 open task") && text.contains("Walk"),
        "{text}"
    );
    execute(
        &core,
        "modules.set",
        json!({ "module": "personal", "enabled": false }),
    )
    .unwrap();
    let text = overview(&core, Utc::now());
    assert!(
        !text.contains("Walk") && text.contains("1 open task"),
        "{text}"
    );
}

#[test]
fn the_briefing_is_written_for_the_person_and_the_character_still_gets_the_ids() {
    let (core, _, _dir) = core();
    let today = Local::now().format("%Y-%m-%d").to_string();
    let task = execute(
        &core,
        "task.create",
        json!({ "title": "Write the outline", "planned_date": today, "estimate_minutes": 215 }),
    )
    .unwrap();
    let id = task["id"].as_str().unwrap();
    let text = overview(&core, Utc::now());
    assert!(!text.contains(id) && !text.contains("(id"), "{text}");
    // The task is named once.
    assert_eq!(text.matches("Write the outline").count(), 1, "{text}");
    assert!(
        text.contains("1 task planned, 5 h 25 min free of 9 h."),
        "{text}"
    );
    let context = crate::ext::context(&core).join("\n");
    assert!(
        context.contains(&format!("- Write the outline (id {id})")),
        "{context}"
    );
    // More planned than the day has.
    execute(
        &core,
        "task.create",
        json!({ "title": "Tax", "planned_date": today, "estimate_minutes": 385 }),
    )
    .unwrap();
    let text = overview(&core, Utc::now());
    assert!(
        text.contains("2 tasks planned, over by 1 h of 9 h."),
        "{text}"
    );
}

#[test]
fn the_character_speaks_only_when_the_rule_and_initiative_allow_it() {
    let (core, _, _dir) = core();
    stub(&core, "Good morning");
    let mut briefing = morning(json!({ "kind": "overview" }));
    briefing["speak"] = json!(true);
    add(&core, at("2030-01-07", "07:00"), briefing);
    settings::patch(&core, "persona", &json!({ "initiative": "off" })).unwrap();
    assert_eq!(tick(&core, at("2030-01-07", "08:00")), 1);
    settings::patch(&core, "persona", &json!({ "initiative": "low" })).unwrap();
    assert_eq!(tick(&core, at("2030-01-08", "08:00")), 1);
    let all = runs(&core.db(), None, 10).unwrap();
    assert_eq!(all[0]["spoke"], true);
    assert_eq!(all[1]["spoke"], false);
    assert!(
        all[1]["detail"]
            .as_str()
            .unwrap()
            .contains("initiative is off")
    );
    let initiated: i64 = core
        .db()
        .query_row(
            "SELECT count(*) FROM messages WHERE role = 'assistant'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(initiated, 1);
}

#[test]
fn a_quiet_topic_is_followed_up_once() {
    let (core, _, _dir) = core();
    core.db()
        .execute(
            "INSERT INTO topics(id, title, summary, status, created_at, updated_at)
             VALUES ('t1', 'The move', 'Flat hunting', 'open', ?1, ?1)",
            [ts(at("2030-01-01", "10:00"))],
        )
        .unwrap();
    add(
        &core,
        at("2030-01-02", "09:00"),
        json!({ "name": "Follow up", "trigger": { "kind": "topic_idle", "days": 3 },
                "action": { "kind": "follow_up" } }),
    );
    assert_eq!(tick(&core, at("2030-01-03", "09:00")), 0);
    assert_eq!(tick(&core, at("2030-01-05", "09:00")), 1);
    // The same topic in the same state is never brought up again.
    assert_eq!(tick(&core, at("2030-01-07", "09:00")), 0);
    assert_eq!(tick(&core, at("2030-01-20", "09:00")), 0);
    assert_eq!(statuses(&core), ["completed"]);
}

#[test]
fn a_remembered_day_is_raised_once_on_the_day_or_the_day_after() {
    let (core, _, _dir) = core();
    let remember = |content: &str, day: &str| {
        crate::memory::add(
            &core,
            crate::memory::AddInput {
                kind: "circumstance".into(),
                content: content.into(),
                tentative: false,
                source_excerpt: None,
                concerns_on: Some(day.into()),
                source_journal: None,
            },
            "background",
            None,
        )
        .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let dentist = remember(
        "The user has a dentist appointment they dread",
        "2030-01-10",
    );
    remember("The user gives a talk at the meetup", "2030-01-20");
    add(
        &core,
        at("2030-01-07", "09:00"),
        json!({ "name": "Follow up", "trigger": { "kind": "topic_idle", "days": 3 },
                "action": { "kind": "follow_up" } }),
    );
    let raised = |id: &str| -> Option<String> {
        core.db()
            .query_row("SELECT raised_at FROM memories WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap()
    };
    // Not before its day.
    assert_eq!(tick(&core, at("2030-01-09", "09:00")), 0);
    assert!(raised(&dentist).is_none());
    // On the day: once, with what was remembered as the notification's text.
    assert_eq!(tick(&core, at("2030-01-10", "09:00")), 1);
    assert!(raised(&dentist).is_some());
    let body: String = core
        .db()
        .query_row(
            "SELECT body FROM notifications WHERE kind = 'automation'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(body.contains("dentist"), "{body}");
    assert_eq!(tick(&core, at("2030-01-11", "09:00")), 0);
    // A day that was missed is still raised the day after, and not later than that.
    assert_eq!(tick(&core, at("2030-01-21", "09:00")), 1);
    assert_eq!(tick(&core, at("2030-01-23", "09:00")), 0);
    assert_eq!(statuses(&core), ["completed", "completed"]);
    // Raising a day makes no task.
    assert!(task_titles(&core).is_empty());
}

#[test]
fn a_break_is_suggested_once_per_long_stretch_and_needs_permission() {
    let (core, _, _dir) = core();
    let secs = |t: DateTime<Utc>| t.to_rfc3339_opts(SecondsFormat::Secs, true);
    let now = at("2030-01-07", "11:00");
    for (i, (from, to)) in [(100, 60), (59, 20), (19, 0)].iter().enumerate() {
        core.db()
            .execute(
                "INSERT INTO activity(id, started_at, ended_at, app, title) VALUES (?1, ?2, ?3, 'Editor', '')",
                (
                    format!("a{i}"),
                    secs(now - Duration::minutes(*from)),
                    secs(now - Duration::minutes(*to)),
                ),
            )
            .unwrap();
    }
    add(
        &core,
        at("2030-01-07", "08:00"),
        json!({ "name": "Break", "trigger": { "kind": "activity", "minutes": 90 },
                "action": { "kind": "break_suggestion" } }),
    );
    // Activity context is not permitted: the rule stays idle.
    assert_eq!(tick(&core, now), 0);
    settings::patch(&core, "modules", &json!({ "activity": true })).unwrap();
    assert_eq!(tick(&core, now), 1);
    assert_eq!(tick(&core, now + Duration::minutes(1)), 0);
    let body: String = core
        .db()
        .query_row(
            "SELECT body FROM notifications WHERE kind = 'automation'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(body.contains("about 1 h 40 min"), "{body}");
}

#[test]
fn a_rule_cannot_name_a_consequential_or_unlisted_operation() {
    let (core, _, _dir) = core();
    for op in ["task.delete", "settings.set", "no.such"] {
        let err = execute(
            &core,
            "automation.save",
            morning(json!({ "kind": "operation", "op": op })),
        )
        .unwrap_err();
        assert_eq!(err.code, "invalid_input", "{op}");
    }
    assert!(
        execute(
            &core,
            "automation.save",
            morning(json!({ "kind": "follow_up" }))
        )
        .is_err()
    );
    assert!(
        ops().iter().all(|op| op.tool.is_none()),
        "rules are saved by the user only"
    );
    let saved = execute(
        &core,
        "automation.save",
        morning(json!({ "kind": "overview" })),
    )
    .unwrap();
    assert_eq!(saved["revision"], 1);
    let mut again = morning(json!({ "kind": "review" }));
    again["id"] = saved["id"].clone();
    assert_eq!(
        execute(&core, "automation.save", again).unwrap()["revision"],
        2
    );
    let list = execute(&core, "automation.list", Value::Null).unwrap();
    assert_eq!(list[0]["enabled"], false);
}

#[test]
fn memory_maintenance_keeps_to_its_window_when_one_is_set() {
    let (core, _, _dir) = core();
    assert!(crate::learn::in_window(&core, at("2030-01-07", "12:00")));
    settings::patch(&core, "memory", &json!({ "learn_window": true })).unwrap();
    assert!(!crate::learn::in_window(&core, at("2030-01-07", "12:00")));
    assert!(crate::learn::in_window(&core, at("2030-01-07", "23:30")));
    assert!(crate::learn::in_window(&core, at("2030-01-07", "03:00")));
}
