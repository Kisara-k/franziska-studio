//! A reply that survives small failures: a call repeated after it failed, arguments of
//! the wrong shape, and a connection that drops before anything was said.

use super::scripted::ScriptedModel;
use super::tool_tests::{script, tool_items, turn_for};
use super::*;
use crate::core::testing::core;
use crate::ops::execute;
use agent_kit::models::Error as ModelError;

fn last_assistant(core: &Core, thread: &str) -> Value {
    conversation::messages(&core.db(), thread)
        .unwrap()
        .into_iter()
        .rfind(|m| m["role"] == "assistant")
        .unwrap()
}

/// What the model was told about its latest tool call in request number `index`.
fn fed_back(stub: &ScriptedModel, index: usize) -> Value {
    let requests = stub.requests.lock().unwrap();
    let text = requests[index].last().unwrap()["content"].as_str().unwrap();
    serde_json::from_str(text).unwrap()
}

fn missing_task() -> Result<scripted::Step, ModelError> {
    ScriptedModel::call("task_complete", json!({ "id": "does-not-exist" }))
}

#[test]
fn a_call_that_keeps_failing_gets_a_note_and_then_no_more_tools() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            missing_task(),
            missing_task(),
            missing_task(),
            ScriptedModel::text("I could not find that task."),
        ],
    );
    let (thread, turn) = turn_for(&core, "complete the report task");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));

    // The first failure is only reported; the second is marked; the third ends tool use.
    assert!(fed_back(&stub, 1)["note"].is_null());
    assert_eq!(fed_back(&stub, 2)["note"], REPEAT_NOTE);
    assert_eq!(fed_back(&stub, 3)["note"], REPEAT_STOP);
    // Every request has the usual shape, and the reply ended before the step limit.
    let tools = stub.tools_seen.lock().unwrap().clone();
    assert_eq!(tools.len(), 4, "{tools:?}");
    assert!(tools.iter().all(|n| *n == tools[0] && *n > 0), "{tools:?}");
    let reply = last_assistant(&core, &thread);
    assert_eq!(reply["status"], "complete");
    assert_eq!(reply["content"], "I could not find that task.");
    // The note is for the model: the stored result is what the operation returned.
    for item in tool_items(&core, &thread) {
        assert!(!item["content"].as_str().unwrap().contains("already failed"));
    }
}

#[test]
fn a_model_that_calls_again_anyway_is_stopped_with_an_explanation() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            missing_task(),
            missing_task(),
            missing_task(),
            missing_task(),
        ],
    );
    let (thread, turn) = turn_for(&core, "complete the report task");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    assert_eq!(stub.requests.lock().unwrap().len(), 4);
    let reply = last_assistant(&core, &thread);
    assert_eq!(reply["status"], "complete");
    assert_eq!(reply["content"], REPEAT_GAVE_UP);
    // The fourth call was not run, and no further request was made.
    assert_eq!(tool_items(&core, &thread).len(), 3);
}

#[test]
fn a_success_or_different_arguments_start_the_count_again() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            missing_task(),
            ScriptedModel::call("task_complete", json!({ "id": "another-one" })),
            missing_task(),
            ScriptedModel::call("task_create", json!({ "title": "Report" })),
            missing_task(),
            ScriptedModel::text("Added it instead."),
        ],
    );
    let (thread, turn) = turn_for(&core, "complete the report task");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    // Different arguments are a different call.
    assert!(fed_back(&stub, 2)["note"].is_null());
    // The same call a second time is marked, with another call in between.
    assert_eq!(fed_back(&stub, 3)["note"], REPEAT_NOTE);
    // After something worked, the earlier failures no longer count.
    assert_eq!(fed_back(&stub, 4)["ok"], true);
    assert!(fed_back(&stub, 5)["note"].is_null());
    assert!(stub.tools_seen.lock().unwrap().iter().all(|n| *n > 0));
}

#[test]
fn arguments_of_the_wrong_plain_type_are_converted_before_the_operation_runs() {
    let (core, _, _dir) = core();
    script(
        &core,
        vec![
            ScriptedModel::call(
                "task_create",
                json!({ "title": "Call the dentist", "priority": "2", "estimate_minutes": "15" }),
            ),
            ScriptedModel::text("Added."),
        ],
    );
    let (thread, turn) = turn_for(&core, "add a task");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let tasks = execute(&core, "task.list", Value::Null).unwrap();
    assert_eq!(tasks[0]["priority"], 2);
    assert_eq!(tasks[0]["estimate_minutes"], 15);
    // What is stored as the call is the corrected input.
    assert_eq!(
        tool_items(&core, &thread)[0]["meta"]["input"]["priority"],
        2
    );
}

#[test]
fn arguments_that_do_not_fit_are_named_to_the_model_and_nothing_runs() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            ScriptedModel::call("task_create", json!({ "priority": "urgent" })),
            ScriptedModel::call("task_create", json!({ "title": "Call the dentist" })),
            ScriptedModel::text("Added."),
        ],
    );
    let (thread, turn) = turn_for(&core, "add a task");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let told = fed_back(&stub, 1);
    assert_eq!(told["ok"], false);
    let message = told["error"].as_str().unwrap();
    assert!(message.contains("title is required"), "{message}");
    assert!(message.contains("priority must be integer"), "{message}");
    // Only the corrected call ran and is shown in the conversation.
    let tasks = execute(&core, "task.list", Value::Null).unwrap();
    assert_eq!(tasks.as_array().unwrap().len(), 1);
    assert_eq!(tool_items(&core, &thread).len(), 1);
}

#[test]
fn every_tool_schema_is_one_the_check_understands() {
    let (core, _, _dir) = core();
    for tool in tool_definitions(&core) {
        let name = tool["function"]["name"].as_str().unwrap().to_string();
        let schema = &tool["function"]["parameters"];
        assert_eq!(schema["type"], "object", "{name}");
        // With nothing given, the only complaint can be a required field.
        let mut nothing = json!({});
        if let Err(message) = args::check(schema, &mut nothing) {
            let required = schema["required"].as_array().map_or(0, Vec::len);
            assert_eq!(
                message.matches("is required").count(),
                required,
                "{name}: {message}"
            );
            assert!(!message.contains("must be"), "{name}: {message}");
        }
        // Every required field is one the schema describes.
        for field in schema["required"].as_array().into_iter().flatten() {
            assert!(
                schema["properties"][field.as_str().unwrap()].is_object(),
                "{name} requires {field} without describing it"
            );
        }
    }
}

#[test]
fn a_connection_that_fails_before_anything_was_said_is_tried_once_more() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            Err(ModelError::NotConnected("offline".into())),
            ScriptedModel::text("Good morning!"),
        ],
    );
    let (thread, turn) = turn_for(&core, "hello");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let reply = last_assistant(&core, &thread);
    assert_eq!(reply["status"], "complete");
    assert_eq!(reply["content"], "Good morning!");
    assert_eq!(stub.requests.lock().unwrap().len(), 2);
}

#[test]
fn a_second_failure_is_reported_and_not_tried_again() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            Err(ModelError::NotConnected("offline".into())),
            Err(ModelError::NotConnected("still offline".into())),
            ScriptedModel::text("never reached"),
        ],
    );
    let (thread, turn) = turn_for(&core, "hello");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let reply = last_assistant(&core, &thread);
    assert_eq!(reply["status"], "failed");
    assert_eq!(reply["meta"]["error"]["code"], "provider_unavailable");
    assert_eq!(reply["meta"]["error"]["message"], "still offline");
    assert_eq!(stub.requests.lock().unwrap().len(), 2);
}

#[test]
fn a_refusal_by_the_provider_is_not_tried_again() {
    let (core, _, _dir) = core();
    let stub = script(
        &core,
        vec![
            Err(ModelError::Provider("bad request".into())),
            ScriptedModel::text("never reached"),
        ],
    );
    let (thread, turn) = turn_for(&core, "hello");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    assert_eq!(last_assistant(&core, &thread)["status"], "failed");
    assert_eq!(stub.requests.lock().unwrap().len(), 1);
}

#[test]
fn a_connection_that_breaks_after_text_was_shown_is_not_tried_again() {
    let (core, _, _dir) = core();
    let stub = Arc::new(ScriptedModel {
        said_before_failing: "Good mor",
        ..ScriptedModel::replying(vec![
            Err(ModelError::NotConnected("the connection broke".into())),
            ScriptedModel::text("Good morning!"),
        ])
    });
    *core.model_override.lock().unwrap() = Some(stub.clone());
    let (thread, turn) = turn_for(&core, "hello");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let reply = last_assistant(&core, &thread);
    // What was shown stays, once, with the failure reported.
    assert_eq!(reply["status"], "failed");
    assert_eq!(reply["content"], "Good mor");
    assert_eq!(stub.requests.lock().unwrap().len(), 1);
}

#[test]
fn a_call_is_the_same_call_however_its_arguments_are_spaced() {
    let call = |arguments: &str| ToolCall {
        id: "c".into(),
        name: "task_complete".into(),
        arguments: arguments.into(),
    };
    assert_eq!(
        fingerprint(&call("{\"id\":\"a\"}")),
        fingerprint(&call("{ \"id\": \"a\" }"))
    );
    assert_ne!(
        fingerprint(&call("{\"id\":\"a\"}")),
        fingerprint(&call("{\"id\":\"b\"}"))
    );
}
