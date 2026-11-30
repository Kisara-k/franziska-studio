//! The agent acting through operations: real results, shared state, approvals.

use super::provider::StubProvider;
use super::*;
use crate::core::testing::core;
use crate::ops::execute;

fn turn_for(core: &Arc<Core>, text: &str) -> (String, ActiveTurn) {
    let conn = core.db();
    let thread = conversation::create_thread(&conn, "t").unwrap();
    conversation::insert_message(&conn, &thread, "user", text, "complete", None).unwrap();
    let id =
        conversation::insert_message(&conn, &thread, "assistant", "", "streaming", None).unwrap();
    let turn = ActiveTurn {
        message_id: id,
        text: Arc::new(Mutex::new(String::new())),
        cancel: CancellationToken::new(),
    };
    core.turns
        .lock()
        .unwrap()
        .insert(thread.clone(), turn.clone());
    (thread, turn)
}

fn script(
    core: &Arc<Core>,
    steps: Vec<Result<provider::ChatOutcome, ProviderError>>,
) -> Arc<StubProvider> {
    let stub = Arc::new(StubProvider::replying(steps));
    *core.provider_override.lock().unwrap() = Some(stub.clone());
    stub
}

fn tool_items(core: &Core, thread: &str) -> Vec<Value> {
    conversation::messages(&core.db(), thread)
        .unwrap()
        .into_iter()
        .filter(|m| m["role"] == "tool")
        .collect()
}

#[test]
fn the_agent_creates_a_task_through_the_same_operation_as_the_interface() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            StubProvider::call("task_create", json!({ "title": "Book dentist" })),
            StubProvider::text("Done, it is on your list."),
        ],
    );
    let (thread, turn) = turn_for(&core, "add a task to book the dentist");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));

    let tasks = execute(&core, "task.list", Value::Null).unwrap();
    assert_eq!(tasks.as_array().unwrap().len(), 1);
    assert_eq!(tasks[0]["title"], "Book dentist");
    let items = tool_items(&core, &thread);
    assert_eq!(items[0]["meta"]["op"], "task.create");
    assert_eq!(items[0]["meta"]["ok"], true);
    // The model was given the real result before it answered.
    let second = &stub.requests.lock().unwrap()[1];
    assert!(
        second.last().unwrap()["content"]
            .as_str()
            .unwrap()
            .contains("Book dentist")
    );
    // The actual result is stored before the reply that talks about it.
    let all = conversation::messages(&core.db(), &thread).unwrap();
    assert_eq!(all.last().unwrap()["role"], "assistant");
}

#[test]
fn repeating_the_same_execution_creates_no_duplicate() {
    let (core, _, _dir) = core();
    let call = || StubProvider::call("task_create", json!({ "title": "Water plants" }));
    // The provider repeats the identical call (same call id) in one conversation.
    script(&core, vec![call(), call(), StubProvider::text("ok")]);
    let (thread, turn) = turn_for(&core, "add water plants");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    assert_eq!(
        execute(&core, "task.list", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn a_failed_operation_is_reported_as_failed() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            StubProvider::call("task_complete", json!({ "id": "does-not-exist" })),
            StubProvider::text("I could not find that task."),
        ],
    );
    let (thread, turn) = turn_for(&core, "complete the report task");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let items = tool_items(&core, &thread);
    assert_eq!(items[0]["meta"]["ok"], false);
    let fed_back = stub.requests.lock().unwrap()[1].last().unwrap()["content"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(fed_back.contains("\"ok\":false"));
}

#[test]
fn a_consequential_action_waits_for_approval_and_declining_changes_nothing() {
    let (core, _, _dir) = core();
    let task = execute(&core, "task.create", json!({ "title": "Keep me" })).unwrap();
    script(
        &core,
        vec![
            StubProvider::call("task_delete", json!({ "id": task["id"] })),
            StubProvider::text("Left as it is."),
        ],
    );
    let (thread, turn) = turn_for(&core, "delete that task");
    tauri::async_runtime::block_on(async {
        let run = run_turn(&core, &thread, turn);
        let decide = async {
            // The approval appears as a pending item; the user declines it.
            for _ in 0..200 {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                let pending = execute(&core, "approval.pending", Value::Null).unwrap();
                if let Some(id) = pending[0].as_str() {
                    execute(
                        &core,
                        "approval.decide",
                        json!({ "id": id, "approve": false }),
                    )
                    .unwrap();
                    return;
                }
            }
            panic!("no approval was requested");
        };
        tokio::join!(run, decide);
    });
    assert_eq!(
        execute(&core, "task.list", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let items = tool_items(&core, &thread);
    assert_eq!(items[0]["meta"]["declined"], true);
    assert!(
        items[0]["meta"]["summary"]
            .as_str()
            .unwrap()
            .contains("Keep me")
    );
}

#[test]
fn an_approved_action_runs_once_and_only_for_the_approved_target() {
    let (core, _, _dir) = core();
    let task = execute(&core, "task.create", json!({ "title": "Remove me" })).unwrap();
    execute(&core, "task.create", json!({ "title": "Stay" })).unwrap();
    script(
        &core,
        vec![
            StubProvider::call("task_delete", json!({ "id": task["id"] })),
            StubProvider::text("Deleted."),
        ],
    );
    let (thread, turn) = turn_for(&core, "delete the task Remove me");
    tauri::async_runtime::block_on(async {
        let run = run_turn(&core, &thread, turn);
        let decide = async {
            for _ in 0..200 {
                tokio::time::sleep(std::time::Duration::from_millis(10)).await;
                let pending = execute(&core, "approval.pending", Value::Null).unwrap();
                if let Some(id) = pending[0].as_str() {
                    execute(
                        &core,
                        "approval.decide",
                        json!({ "id": id, "approve": true }),
                    )
                    .unwrap();
                    // The same approval cannot be used a second time.
                    assert!(
                        execute(
                            &core,
                            "approval.decide",
                            json!({ "id": id, "approve": true })
                        )
                        .is_err()
                    );
                    return;
                }
            }
        };
        tokio::join!(run, decide);
    });
    let left = execute(&core, "task.list", Value::Null).unwrap();
    assert_eq!(left.as_array().unwrap().len(), 1);
    assert_eq!(left[0]["title"], "Stay");
}

#[test]
fn in_read_only_mode_the_agent_may_look_but_not_change() {
    let (core, _, _dir) = core();
    settings::patch(
        &core,
        "permissions",
        &json!({ "agent_actions": "read_only" }),
    )
    .unwrap();
    script(
        &core,
        vec![
            StubProvider::call("focus_start", json!({ "minutes": 25 })),
            StubProvider::text("I am not allowed to start it."),
        ],
    );
    let (thread, turn) = turn_for(&core, "start a timer");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    assert!(
        execute(&core, "focus.current", Value::Null)
            .unwrap()
            .is_null()
    );
    assert_eq!(tool_items(&core, &thread)[0]["meta"]["ok"], false);
}

#[test]
fn the_context_states_the_real_timer_so_the_agent_need_not_guess() {
    let (core, _, _dir) = core();
    execute(
        &core,
        "focus.start",
        json!({ "minutes": 25, "label": "Deep work" }),
    )
    .unwrap();
    let stub = script(
        &core,
        vec![StubProvider::text("About 25 minutes are left.")],
    );
    let (thread, turn) = turn_for(&core, "how long is left on my timer?");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let system = stub.requests.lock().unwrap()[0][0]["content"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        system.contains("Focus timer: running with 25 minutes left"),
        "{system}"
    );
    // Asking about the timer did not create another one.
    let count: i64 = core
        .db()
        .query_row("SELECT count(*) FROM focus_sessions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 1);
}

#[test]
fn with_no_model_direct_operations_still_work() {
    let (core, _, _dir) = core();
    let (thread, turn) = turn_for(&core, "start a timer");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let reply = conversation::messages(&core.db(), &thread)
        .unwrap()
        .pop()
        .unwrap();
    assert_eq!(reply["status"], "failed");
    // Nothing was started on the model's behalf, and the direct path is unaffected.
    assert!(
        execute(&core, "focus.current", Value::Null)
            .unwrap()
            .is_null()
    );
    assert!(execute(&core, "focus.start", json!({ "minutes": 10 })).is_ok());
    assert!(execute(&core, "task.create", json!({ "title": "Offline task" })).is_ok());
    assert!(
        execute(
            &core,
            "reminder.create",
            json!({ "text": "Offline", "in_minutes": 5 })
        )
        .is_ok()
    );
}
