//! The agent acting through operations: real results, shared state, approvals.

use super::scripted::ScriptedModel;
use super::*;
use crate::core::testing::core;
use crate::ops::execute;
use agent_kit::models::Error as ModelError;

pub(super) fn turn_for(core: &Arc<Core>, text: &str) -> (String, ActiveTurn) {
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

pub(super) fn script(
    core: &Arc<Core>,
    steps: Vec<Result<scripted::Step, ModelError>>,
) -> Arc<ScriptedModel> {
    let stub = Arc::new(ScriptedModel::replying(steps));
    *core.model_override.lock().unwrap() = Some(stub.clone());
    stub
}

pub(super) fn tool_items(core: &Core, thread: &str) -> Vec<Value> {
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
            ScriptedModel::call("task_create", json!({ "title": "Book dentist" })),
            ScriptedModel::text("Done, it is on your list."),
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
    let call = || ScriptedModel::call("task_create", json!({ "title": "Water plants" }));
    // The provider repeats the identical call (same call id) in one conversation.
    script(&core, vec![call(), call(), ScriptedModel::text("ok")]);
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
            ScriptedModel::call("task_complete", json!({ "id": "does-not-exist" })),
            ScriptedModel::text("I could not find that task."),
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
            ScriptedModel::call("task_delete", json!({ "id": task["id"] })),
            ScriptedModel::text("Left as it is."),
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
            ScriptedModel::call("task_delete", json!({ "id": task["id"] })),
            ScriptedModel::text("Deleted."),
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
            ScriptedModel::call("focus_start", json!({ "minutes": 25 })),
            ScriptedModel::text("I am not allowed to start it."),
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
        vec![ScriptedModel::text("About 25 minutes are left.")],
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

// ---- chat memory modes (S45, S46), path 1: saving during the chat --------------------

/// A chat of the given kind with one message from the user and a reply about to start.
fn turn_in(core: &Arc<Core>, mode: &str, memory: bool, text: &str) -> (String, ActiveTurn) {
    let thread = execute(core, "thread.create", json!({ "mode": mode })).unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    execute(
        core,
        "thread.set_memory",
        json!({ "id": thread, "on": memory }),
    )
    .unwrap();
    let conn = core.db();
    conversation::insert_message(&conn, &thread, "user", text, "complete", None).unwrap();
    let id =
        conversation::insert_message(&conn, &thread, "assistant", "", "streaming", None).unwrap();
    drop(conn);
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

fn offered_tools(core: &Core, thread: &str) -> Vec<String> {
    tool_definitions_for(core, &crate::context::flags(core, thread))
        .iter()
        .map(|t| t["function"]["name"].as_str().unwrap().to_string())
        .collect()
}

fn count(core: &Arc<Core>, op: &str) -> usize {
    execute(core, op, Value::Null)
        .unwrap()
        .as_array()
        .unwrap()
        .len()
}

#[test]
fn only_a_normal_chat_with_memory_on_saves_even_when_the_model_tries_anyway() {
    // (mode, memory switch, saves, error of the core's own guard)
    let rows = [
        ("normal", true, true, ""),
        ("normal", false, false, "memory_off"),
        ("private", true, false, "private_chat"),
        ("private", false, false, "private_chat"),
    ];
    for (mode, memory, saves, guard_error) in rows {
        let (core, _, _dir) = core();
        script(
            &core,
            vec![
                ScriptedModel::call(
                    "memory_remember",
                    json!({ "kind": "fact", "content": "The user's cat is called Miso" }),
                ),
                ScriptedModel::call("topic_note", json!({ "title": "House move" })),
                ScriptedModel::text("Noted."),
            ],
        );
        let (thread, turn) = turn_in(&core, mode, memory, "my cat is called Miso and I am moving");
        let tools = offered_tools(&core, &thread);
        assert_eq!(
            tools.contains(&"memory_remember".to_string()),
            saves,
            "{mode} {memory}"
        );
        assert_eq!(
            tools.contains(&"topic_note".to_string()),
            saves,
            "{mode} {memory}"
        );
        tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
        let expected = if saves { 1 } else { 0 };
        assert_eq!(count(&core, "memory.list"), expected, "{mode} {memory}");
        assert_eq!(count(&core, "topic.list"), expected, "{mode} {memory}");

        // The core refuses on its own, whatever was offered.
        for (op, input) in [
            (
                "memory.remember",
                json!({ "kind": "fact", "content": "The user likes tea" }),
            ),
            ("topic.note", json!({ "title": "Job search" })),
        ] {
            let direct = ops::execute_for_thread(&core, &thread, op, input);
            match guard_error {
                "" => assert!(direct.is_ok()),
                code => assert_eq!(direct.unwrap_err().code, code, "{mode} {memory} {op}"),
            }
        }

        // Path 2 reads only what is marked eligible when it is sent.
        let eligible: bool = core
            .db()
            .query_row(
                "SELECT memory_eligible FROM messages WHERE thread_id = ?1 AND role = 'user'",
                [&thread],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(eligible, saves, "{mode} {memory}");
    }
}

#[test]
fn a_private_chat_reads_memory_only_while_its_switch_is_on() {
    let (core, _, _dir) = core();
    execute(
        &core,
        "memory.add",
        json!({ "kind": "fact", "content": "The user's cat is called Miso" }),
    )
    .unwrap();
    let (private, _) = turn_in(&core, "private", true, "how is my cat?");
    let prompt = crate::context::for_prompt(&core, &private);
    assert!(prompt.contains("Miso") && prompt.contains("private chat"));
    assert!(offered_tools(&core, &private).contains(&"memory_search".to_string()));

    execute(
        &core,
        "thread.set_memory",
        json!({ "id": private, "on": false }),
    )
    .unwrap();
    let prompt = crate::context::for_prompt(&core, &private);
    assert!(!prompt.contains("Miso") && prompt.contains("does not use memory"));
    let tools = offered_tools(&core, &private);
    assert!(!tools.contains(&"memory_search".to_string()));
    assert!(!tools.contains(&"memory_search_chats".to_string()));
    let refused =
        ops::execute_for_thread(&core, &private, "memory.search", json!({ "query": "cat" }));
    assert_eq!(refused.unwrap_err().code, "memory_not_used");
    // Its own tools for the day still work: a task is application state, not memory.
    assert!(
        ops::execute_for_thread(&core, &private, "task.create", json!({ "title": "Vet" })).is_ok()
    );
}

#[test]
fn a_normal_chat_with_memory_off_still_recalls_and_can_be_found() {
    let (core, _, _dir) = core();
    execute(
        &core,
        "memory.add",
        json!({ "kind": "fact", "content": "The user's cat is called Miso" }),
    )
    .unwrap();
    let (off, _) = turn_in(
        &core,
        "normal",
        false,
        "the garden fence needs painting before winter",
    );
    let prompt = crate::context::for_prompt(&core, &off);
    assert!(prompt.contains("Miso") && prompt.contains("Memory is switched off"));
    let (other, _) = turn_in(&core, "normal", true, "did I paint the garden fence?");
    assert!(crate::context::for_prompt(&core, &other).contains("fence needs painting"));
}

#[test]
fn speech_and_unprompted_remarks_never_go_to_a_private_chat() {
    let (core, _, _dir) = core();
    let (normal, _) = turn_in(&core, "normal", true, "hello");
    core.turns.lock().unwrap().clear();
    std::thread::sleep(std::time::Duration::from_millis(5));
    let (_private, _) = turn_in(&core, "private", true, "something private");
    core.turns.lock().unwrap().clear();
    assert_eq!(crate::voice::latest_thread(&core), Some(normal));
}

fn trace_of(core: &Arc<Core>, turn: &ActiveTurn) -> Value {
    execute(core, "trace.get", json!({ "message_id": turn.message_id })).unwrap()
}

#[test]
fn what_a_reply_was_given_and_ran_can_be_looked_into_afterwards() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            ScriptedModel::call("task_create", json!({ "title": "Book dentist" })),
            ScriptedModel::text("Done."),
        ],
    );
    let (thread, turn) = turn_for(&core, "add a task to book the dentist");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn.clone()));

    let trace = trace_of(&core, &turn);
    assert_eq!(trace["status"], "complete");
    // Exactly the first request, not what tool use added to it later.
    assert_eq!(trace["messages"], json!(stub.requests.lock().unwrap()[0]));
    assert!(
        trace["tools"]
            .as_array()
            .unwrap()
            .contains(&json!("task_create"))
    );
    assert_eq!(trace["operations"][0]["tool"], "task_create");
    assert_eq!(trace["operations"][0]["input"]["title"], "Book dentist");
    assert_eq!(trace["operations"][0]["result"]["ok"], true);

    let list = execute(&core, "trace.list", Value::Null).unwrap();
    assert_eq!(list[0]["thread_title"], "t");
    assert_eq!(list[0]["operations"], 1);
}

#[test]
fn a_failed_and_a_stopped_reply_are_kept_too_and_go_with_their_chat() {
    let (core, _, _dir) = core();
    script(&core, vec![Err(ModelError::Provider("no".into()))]);
    let (failed_thread, failed) = turn_for(&core, "hello");
    tauri::async_runtime::block_on(run_turn(&core, &failed_thread, failed.clone()));
    assert_eq!(trace_of(&core, &failed)["status"], "failed");

    *core.model_override.lock().unwrap() = Some(Arc::new(ScriptedModel {
        hang: true,
        ..Default::default()
    }));
    let (stopped_thread, stopped) = turn_for(&core, "tell me a long story");
    let cancel = stopped.cancel.clone();
    tauri::async_runtime::block_on(async {
        let run = run_turn(&core, &stopped_thread, stopped.clone());
        let stop = async {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            cancel.cancel();
        };
        tokio::join!(run, stop);
    });
    assert_eq!(trace_of(&core, &stopped)["status"], "cancelled");

    execute(&core, "thread.delete", json!({ "id": stopped_thread })).unwrap();
    let left = execute(&core, "trace.list", Value::Null).unwrap();
    assert_eq!(left.as_array().unwrap().len(), 1);
    assert_eq!(left[0]["message_id"], failed.message_id);
    let gone = execute(
        &core,
        "trace.get",
        json!({ "message_id": stopped.message_id }),
    );
    assert_eq!(gone.unwrap_err().code, "not_found");
}

// ---- tools in sequence through the tool host -----------------------------------------

/// What the model was told by the tool call before its request number `index`.
fn told(stub: &ScriptedModel, index: usize) -> Value {
    let requests = stub.requests.lock().unwrap();
    serde_json::from_str(requests[index].last().unwrap()["content"].as_str().unwrap()).unwrap()
}

/// Decides the first approval that is asked for.
async fn decide(core: &Arc<Core>, approve: bool) {
    for _ in 0..200 {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        let pending = execute(core, "approval.pending", Value::Null).unwrap();
        if let Some(id) = pending[0].as_str() {
            // Nothing has run while the decision is open.
            let tasks = execute(core, "task.list", Value::Null).unwrap();
            assert_eq!(tasks.as_array().unwrap().len(), 1);
            execute(
                core,
                "approval.decide",
                json!({ "id": id, "approve": approve }),
            )
            .unwrap();
            return;
        }
    }
    panic!("no approval was requested");
}

#[test]
fn two_tools_in_sequence_are_stored_and_a_refusal_reaches_the_model() {
    let (core, _, _dir) = core();
    settings::patch(
        &core,
        "permissions",
        &json!({ "agent_actions": "read_only" }),
    )
    .unwrap();
    let stub = script(
        &core,
        vec![
            ScriptedModel::call("memory_search", json!({ "query": "dentist" })),
            ScriptedModel::call("task_create", json!({ "title": "Book dentist" })),
            ScriptedModel::text("I may not add it."),
        ],
    );
    let (thread, turn) = turn_for(&core, "add a task to book the dentist");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));

    let items = tool_items(&core, &thread);
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["meta"]["ok"], true);
    assert_eq!(items[1]["meta"]["declined"], true);
    assert_eq!(told(&stub, 2)["ok"], false);
    assert!(told(&stub, 2)["error"].is_string());
    let tasks = execute(&core, "task.list", Value::Null).unwrap();
    assert!(tasks.as_array().unwrap().is_empty());
}

#[test]
fn a_call_that_needs_approval_waits_and_then_runs() {
    let (core, _, _dir) = core();
    let task = execute(&core, "task.create", json!({ "title": "Old" })).unwrap();
    let stub = script(
        &core,
        vec![
            ScriptedModel::call("task_delete", json!({ "id": task["id"] })),
            ScriptedModel::call("task_create", json!({ "title": "New" })),
            ScriptedModel::text("Replaced."),
        ],
    );
    let (thread, turn) = turn_for(&core, "replace the old task");
    tauri::async_runtime::block_on(async {
        tokio::join!(run_turn(&core, &thread, turn), decide(&core, true));
    });

    let items = tool_items(&core, &thread);
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|i| i["meta"]["ok"] == true), "{items:?}");
    assert_eq!(told(&stub, 1)["ok"], true);
    let tasks = execute(&core, "task.list", Value::Null).unwrap();
    assert_eq!(tasks.as_array().unwrap().len(), 1);
    assert_eq!(tasks[0]["title"], "New");

    // The next reply is told what this one ran, inside the text.
    let next = script(&core, vec![ScriptedModel::text("Yes.")]);
    let message = {
        let conn = core.db();
        conversation::insert_message(&conn, &thread, "user", "done?", "complete", None).unwrap();
        conversation::insert_message(&conn, &thread, "assistant", "", "streaming", None).unwrap()
    };
    let turn = ActiveTurn {
        message_id: message,
        text: Arc::default(),
        cancel: CancellationToken::new(),
    };
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let sent = next.requests.lock().unwrap()[0].clone();
    let earlier = sent[2]["content"].as_str().unwrap();
    assert_eq!(sent[2]["role"], "assistant");
    assert!(earlier.starts_with("<tool_record"), "{earlier}");
    assert!(earlier.contains("task_create {\"title\":\"New\"} returned {"));
    assert!(earlier.ends_with("Replaced."), "{earlier}");
}

#[test]
fn cancelling_during_a_tool_call_lets_it_finish_and_ends_the_reply_as_cancelled() {
    use crate::ext::endroll::{Output, RunError, Runner};
    use std::sync::atomic::{AtomicBool, Ordering};

    /// Endroll's program, with the user pressing stop while it runs.
    struct Stopping {
        cancel: CancellationToken,
        finished: Arc<AtomicBool>,
    }
    impl Runner for Stopping {
        fn run(
            &self,
            _: &std::path::Path,
            args: &[String],
            _: std::time::Duration,
        ) -> Result<Output, RunError> {
            if args[3] != "timer_start" {
                return Err(RunError::NotFound);
            }
            self.cancel.cancel();
            std::thread::sleep(std::time::Duration::from_millis(100));
            self.finished.store(true, Ordering::SeqCst);
            Ok(Output {
                code: Some(0),
                stdout: "{\"timer\":null,\"stopped\":null}".into(),
                stderr: String::new(),
            })
        }
    }

    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            ScriptedModel::call("endroll_timer_start", json!({})),
            ScriptedModel::call("task_create", json!({ "title": "Never" })),
        ],
    );
    let (thread, turn) = turn_for(&core, "start tracking");
    let finished = Arc::new(AtomicBool::new(false));
    *core.endroll.runner.lock().unwrap() = Some(Arc::new(Stopping {
        cancel: turn.cancel.clone(),
        finished: finished.clone(),
    }));
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));

    assert!(finished.load(Ordering::SeqCst));
    let items = tool_items(&core, &thread);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["status"], "complete");
    assert_eq!(items[0]["meta"]["ok"], true);
    assert_eq!(stub.requests.lock().unwrap().len(), 1);
    let reply = conversation::messages(&core.db(), &thread)
        .unwrap()
        .into_iter()
        .rfind(|m| m["role"] == "assistant")
        .unwrap();
    assert_eq!(reply["status"], "cancelled");
}
