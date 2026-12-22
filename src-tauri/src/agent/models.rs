//! AC17: the character's tasks in the shared models library, on a temporary shared folder.
//! No test reads the real shared folder or credential store, and none calls a model.

use super::model::{CHAT, REMEMBER, test_models};
use super::tool_tests::turn_for;
use super::*;
use crate::core::testing::core;
use crate::ops::execute;

fn ui(core: &Arc<Core>, cmd: &str, args: Value) -> Value {
    execute(core, "models.ui", json!({ "cmd": cmd, "args": args })).unwrap()
}

/// The library on the folder this core's tasks use.
fn library(core: &Core) -> agent_kit::models::Models {
    test_models(core.profile.dir.join("shared")).unwrap()
}

#[test]
fn both_tasks_are_listed_with_their_starting_presets() {
    let (core, _, _dir) = core();
    let data = ui(&core, "get", json!({}));
    let tasks = data["tasks"].as_object().unwrap();
    assert_eq!(tasks.len(), 2);
    for (id, name, starts_at, needs) in [
        (CHAT, "Chat", "standard", "tools"),
        (REMEMBER, "Remember", "quick", "schema"),
    ] {
        assert_eq!(tasks[id]["app"], "franziska");
        assert_eq!(tasks[id]["name"], name);
        assert_eq!(tasks[id]["starts_at"], starts_at);
        assert_eq!(tasks[id]["preset"], starts_at);
        assert_eq!(tasks[id]["needs"], json!([needs]));
    }
}

#[test]
fn a_task_follows_the_preset_chosen_for_it() {
    let (core, events, _dir) = core();
    ui(&core, "get", json!({}));
    ui(
        &core,
        "save_preset",
        json!({ "id": "deep", "name": "Deep", "provider": "claude", "model": "a-model", "reasoning": null }),
    );
    assert!(library(&core).resolve(CHAT, None).is_err());
    ui(&core, "set_task", json!({ "task": CHAT, "preset": "deep" }));

    let resolved = library(&core).resolve(CHAT, None).unwrap();
    assert_eq!(resolved.preset, "deep");
    assert_eq!(resolved.model, "a-model");
    assert_eq!(chat_model(&core), Ok("a-model".to_string()));
    let status = execute(&core, "provider.status", Value::Null).unwrap();
    assert_eq!(status["configured"], true);
    assert_eq!(status["model"], "a-model");
    // The other task is left where it was, and registering again keeps the choice.
    assert!(library(&core).resolve(REMEMBER, None).is_err());
    ui(&core, "get", json!({}));
    assert_eq!(library(&core).resolve(CHAT, None).unwrap().preset, "deep");
    assert!(
        events
            .lock()
            .unwrap()
            .iter()
            .any(|e| e.0 == "provider.changed")
    );
}

#[test]
fn an_error_of_the_library_keeps_its_kind() {
    let (core, _, _dir) = core();
    let error = execute(
        &core,
        "models.ui",
        json!({ "cmd": "delete_preset", "args": { "id": "nothing" } }),
    )
    .unwrap_err();
    assert_eq!(error.code, "conflict");
}

#[test]
fn with_no_model_chosen_a_chat_turn_says_so_and_claims_nothing() {
    let (core, _, _dir) = core();
    let (thread, turn) = turn_for(&core, "add a task to water the plants");
    tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
    let items = conversation::messages(&core.db(), &thread).unwrap();
    let reply = items.iter().rfind(|m| m["role"] == "assistant").unwrap();
    assert_eq!(reply["status"], "failed");
    assert_eq!(reply["content"], "");
    assert_eq!(reply["meta"]["error"]["code"], "provider_unavailable");
    assert_eq!(
        reply["meta"]["error"]["message"],
        "No model is chosen for Chat."
    );
    assert!(items.iter().all(|m| m["role"] != "tool"));
    assert_eq!(
        chat_model(&core),
        Err("No model is chosen for Chat.".to_string())
    );
    assert_eq!(
        execute(&core, "provider.status", Value::Null).unwrap()["configured"],
        false
    );
}
