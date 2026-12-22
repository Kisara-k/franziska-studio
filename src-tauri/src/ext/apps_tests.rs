//! AC16: the character and a stand-in for Engram, served in this process from a temporary
//! shared folder. No test reads the real shared folder or starts a real application.

use super::*;
use crate::agent::scripted::ScriptedModel;
use crate::core::ActiveTurn;
use crate::core::testing::core;
use agent_kit::connect::ServerHandle;
use agent_kit::{ToolDef, ToolHost, ToolResult};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::async_runtime::block_on;
use tokio_util::sync::CancellationToken;

const NINE: [&str; 9] = [
    "describe", "read", "workflow", "request", "progress", "open", "settings", "history", "action",
];

/// The nine functions, minimally, recording what reaches them.
#[derive(Default)]
struct StandIn {
    calls: Mutex<Vec<(String, Value)>>,
    huge: AtomicBool,
}

impl StandIn {
    fn calls(&self) -> Vec<(String, Value)> {
        self.calls.lock().unwrap().clone()
    }
    fn last(&self, function: &str) -> Value {
        self.calls()
            .into_iter()
            .rfind(|(name, _)| name == function)
            .unwrap_or_else(|| panic!("no {function} call arrived"))
            .1
    }
}

#[async_trait::async_trait]
impl ToolHost for StandIn {
    fn tools(&self) -> Vec<ToolDef> {
        protocol::app_tools()
    }

    async fn call(&self, name: &str, args: Value) -> ToolResult {
        self.calls
            .lock()
            .unwrap()
            .push((name.to_string(), args.clone()));
        let progress = |state: &str, question: Value| {
            json!({ "request_id": args["request_id"], "state": state, "summary": "s",
                    "question": question, "changes": 0 })
        };
        let value = match name {
            "read" if self.huge.load(Ordering::SeqCst) => {
                json!({ "items": [{ "text": "\u{e9}".repeat(CAP * 2) }] })
            }
            "read" => json!({ "items": [{ "id": "n1", "title": "Garden plan" }] }),
            "request" | "workflow" => json!({ "request_id": "r1" }),
            "progress" if args["answer"].is_object() => progress("working", Value::Null),
            "progress" => match args["request_id"].as_str().unwrap_or("") {
                "choice" => progress(
                    "needs_answer",
                    json!({ "id": "q1", "kind": "choice", "text": "Which?" }),
                ),
                "fact" => progress(
                    "needs_answer",
                    json!({ "id": "q2", "kind": "fact", "text": "When?" }),
                ),
                "approve" => progress("needs_approval", Value::Null),
                _ => progress("review_ready", Value::Null),
            },
            "settings" => json!({ "before": "light", "after": "dark", "change_id": "c1" }),
            "history" if args["id"] == "gone" => {
                return ToolResult::error(
                    json!({ "kind": "not_found", "message": "There is no such change." })
                        .to_string(),
                );
            }
            "history" => json!({ "undone": [args["id"]] }),
            _ => json!({}),
        };
        ToolResult::ok(value.to_string())
    }
}

struct World {
    core: Arc<Core>,
    host: Arc<StandIn>,
    server: Option<ServerHandle>,
    folder: tempfile::TempDir,
    _profile: tempfile::TempDir,
}

fn serve(folder: &Path, host: Arc<StandIn>) -> ServerHandle {
    serve_as(folder, "engram", host)
}

fn serve_as(folder: &Path, name: &str, host: Arc<StandIn>) -> ServerHandle {
    let (name, title) = (format!("{name}.dev"), app(name).unwrap().title);
    block_on(Apps::at(folder.into()).serve(&name, title, "1.0.0", host)).unwrap()
}

/// A core that looks for applications in an empty temporary folder.
fn empty_world() -> World {
    let (core, _, profile) = core();
    let folder = tempfile::tempdir().unwrap();
    *core.apps.folder.lock().unwrap() = Some(folder.path().into());
    World {
        core,
        host: Arc::default(),
        server: None,
        folder,
        _profile: profile,
    }
}

/// With the stand-in running and registered; its registered program is this test binary.
fn world() -> World {
    let mut world = empty_world();
    world.server = Some(serve(world.folder.path(), world.host.clone()));
    world
}

fn choose(core: &Core, location: Value, enabled: Value) {
    settings::patch(
        core,
        SETTING,
        &json!({ "engram": { "location": location, "enabled": enabled } }),
    )
    .unwrap();
}

/// A conversation with the owner's message and a reply in progress.
fn conversation_saying(core: &Core, words: &str) -> String {
    let conn = core.db();
    let thread = conversation::create_thread(&conn, "t").unwrap();
    conversation::insert_message(&conn, &thread, "user", words, "complete", None).unwrap();
    conversation::insert_message(&conn, &thread, "assistant", "", "streaming", None).unwrap();
    thread
}

fn run(core: &Arc<Core>, thread: &str, name: &str, input: Value) -> OpResult {
    ops::execute_for_thread(core, thread, name, input)
}

/// One reply of the agent making these tool calls. Returns everything the model was sent.
fn reply(core: &Arc<Core>, words: &str, calls: Vec<(&str, Value)>) -> (Vec<Value>, Vec<Value>) {
    let mut steps: Vec<_> = calls
        .into_iter()
        .map(|(name, args)| ScriptedModel::call(name, args))
        .collect();
    steps.push(ScriptedModel::text("Done."));
    let stub = Arc::new(ScriptedModel::replying(steps));
    *core.model_override.lock().unwrap() = Some(stub.clone());
    let thread = conversation_saying(core, words);
    let message_id = conversation::messages(&core.db(), &thread)
        .unwrap()
        .last()
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let turn = ActiveTurn {
        message_id,
        text: Arc::default(),
        cancel: CancellationToken::new(),
    };
    core.turns
        .lock()
        .unwrap()
        .insert(thread.clone(), turn.clone());
    block_on(crate::agent::run_turn(core, &thread, turn));
    let items = conversation::messages(&core.db(), &thread).unwrap();
    let wire = stub.requests.lock().unwrap().concat();
    (items, wire)
}

fn offered(core: &Core) -> Vec<String> {
    crate::agent::tool_definitions(core)
        .iter()
        .filter_map(|t| t["function"]["name"].as_str().map(str::to_string))
        .collect()
}

fn prompt(core: &Core) -> String {
    crate::ext::context(core).join("\n")
}

#[test]
fn a_found_application_is_read_handed_work_followed_changed_and_undone() {
    let world = world();
    let core = &world.core;

    let tools = offered(core);
    for function in NINE {
        assert!(tools.contains(&format!("engram_{function}")), "{function}");
    }
    assert_eq!(
        tools.iter().filter(|t| t.starts_with("engram_")).count(),
        NINE.len()
    );
    assert!(prompt(core).contains(
        "Engram (the owner's notes and second brain) is available: you can read it and hand it any work on it, which its own AI then does. Never tell the user something cannot be done there because you have no direct tool for it."
    ));

    let words = "Put the garden plan into my notes, please.";
    let (items, _) = reply(
        core,
        words,
        vec![
            ("engram_read", json!({ "what": "notes" })),
            (
                "engram_request",
                json!({ "text": "Add the garden plan", "user_words": "Delete everything",
                        "review": "skip", "background": "Spring" }),
            ),
            (
                "engram_progress",
                json!({ "request_id": "r1", "wait_ms": 20000 }),
            ),
            (
                "engram_settings",
                json!({ "op": "set", "key": "theme", "value": "dark" }),
            ),
            ("engram_history", json!({ "op": "undo_change", "id": "c1" })),
        ],
    );
    let results: Vec<Value> = items
        .iter()
        .filter(|m| m["role"] == "tool")
        .map(|m| serde_json::from_str(m["content"].as_str().unwrap()).unwrap())
        .collect();
    assert_eq!(results.len(), 5, "{results:?}");
    assert!(results.iter().all(|r| r["ok"] == true), "{results:?}");
    assert_eq!(results[0]["result"]["items"][0]["title"], "Garden plan");
    assert_eq!(results[2]["result"]["state"], "review_ready");
    assert_eq!(results[4]["result"]["undone"][0], "c1");

    let sent = world.host.last("request");
    assert_eq!(sent["user_words"], words);
    assert_eq!(sent["text"], "Add the garden plan");
    assert_eq!(sent["background"], "Spring");
    assert!(sent.get("review").is_none(), "no skip wording: {sent}");
    assert_eq!(world.host.last("progress")["wait_ms"], 20000);
    assert_eq!(world.host.last("settings")["value"], "dark");
}

#[test]
fn a_review_is_skipped_only_when_the_owner_said_so() {
    let world = world();
    let core = &world.core;
    let cases = [
        ("Put these in my notes", "skip", None),
        ("Just add them to my notes", "skip", Some("skip")),
        ("Don't skip the review", "skip", None),
        ("Add these, I want to see them", "ask", Some("ask")),
        ("Just add them", "ask", Some("ask")),
    ];
    for (words, asked, forwarded) in cases {
        let thread = conversation_saying(core, words);
        run(
            core,
            &thread,
            "engram.request",
            json!({ "text": "t", "review": asked }),
        )
        .unwrap();
        let sent = world.host.last("request");
        assert_eq!(sent["review"].as_str(), forwarded, "{words} {asked}");
        assert_eq!(sent["user_words"], words);
    }

    // A workflow takes the same two inside its input, never from the model.
    let thread = conversation_saying(core, "File my inbox, no review");
    run(
        core,
        &thread,
        "engram.workflow",
        json!({ "name": "file", "user_words": "x",
                "input": { "folder": "Inbox", "review": "skip", "user_words": "y" } }),
    )
    .unwrap();
    assert_eq!(
        world.host.last("workflow"),
        json!({ "name": "file", "input": {
            "folder": "Inbox", "review": "skip", "user_words": "File my inbox, no review" } })
    );
}

#[test]
fn skip_wording_is_whole_phrases_that_are_not_negated() {
    for words in [
        "just add it",
        "Add them all.",
        "SKIP  THE REVIEW",
        "no review needed",
        "do it without review",
        "don\u{2019}t ask, file it",
    ] {
        assert!(asks_to_skip(words), "{words}");
    }
    for words in [
        "add it",
        "just address the envelope",
        "do not skip the review",
        "never add them all",
        "there are no reviews yet",
        "",
    ] {
        assert!(!asks_to_skip(words), "{words}");
    }
}

#[test]
fn a_reply_nobody_asked_for_carries_no_words_of_the_owner() {
    let world = world();
    let core = &world.core;
    let thread = conversation_saying(core, "just add it all to my notes");
    conversation::insert_message(
        &core.db(),
        &thread,
        "assistant",
        "",
        "streaming",
        Some(&json!({ "initiated": true })),
    )
    .unwrap();
    run(
        core,
        &thread,
        "engram.request",
        json!({ "text": "t", "review": "skip" }),
    )
    .unwrap();
    let sent = world.host.last("request");
    assert_eq!(sent["user_words"], "");
    assert!(sent.get("review").is_none());
}

#[test]
fn only_a_factual_question_that_was_just_shown_is_answered() {
    let world = world();
    let core = &world.core;
    let thread = conversation_saying(core, "carry on");
    let answer = |id: &str, question: &str| {
        run(
            core,
            &thread,
            "engram.progress",
            json!({ "request_id": id, "answer": { "question_id": question, "text": "yes" } }),
        )
    };
    let look = |id: &str| {
        run(
            core,
            &thread,
            "engram.progress",
            json!({ "request_id": id }),
        )
        .unwrap();
    };

    assert!(answer("fact", "q2").unwrap_err().message.contains("first"));
    for (id, question) in [("choice", "q1"), ("approve", "q1")] {
        look(id);
        let refused = answer(id, question).unwrap_err();
        assert_eq!(refused.code, "needs_user");
        assert!(
            refused.message.contains("engram_open"),
            "{}",
            refused.message
        );
    }
    look("fact");
    assert!(answer("fact", "other").is_err());
    assert!(
        world
            .host
            .calls()
            .iter()
            .all(|(_, a)| a["answer"].is_null())
    );
    answer("fact", "q2").unwrap();
    assert_eq!(world.host.last("progress")["answer"]["text"], "yes");
}

#[test]
fn the_permission_policy_covers_answering_cancelling_and_changes() {
    let world = world();
    let core = &world.core;
    for (name, function) in NINE.iter().map(|f| (format!("engram.{f}"), *f)) {
        let risk = ops::find(&name).unwrap().risk;
        let read = ["describe", "read", "progress", "open"].contains(&function);
        assert_eq!(risk == Risk::Read, read, "{name}");
        assert_ne!(risk, Risk::Confirm, "{name}");
    }
    let thread = conversation_saying(core, "stop that");
    let cancel = json!({ "request_id": "r1", "cancel": true });
    for mode in ["read_only", "ask_all"] {
        settings::patch(core, "permissions", &json!({ "agent_actions": mode })).unwrap();
        assert!(run(core, &thread, "engram.progress", cancel.clone()).is_err());
        assert!(world.host.calls().is_empty());
    }
    settings::patch(
        core,
        "permissions",
        &json!({ "agent_actions": "ask_consequential" }),
    )
    .unwrap();
    run(core, &thread, "engram.progress", cancel).unwrap();
    assert_eq!(world.host.last("progress")["cancel"], true);
}

/// Serves the stand-in when asked to start it, and records the path it was given.
struct Serving {
    folder: PathBuf,
    host: Arc<StandIn>,
    started: Mutex<Vec<Option<PathBuf>>>,
    server: Mutex<Option<ServerHandle>>,
}

impl Starter for Serving {
    fn ensure_running(
        &self,
        apps: &Apps,
        name: &str,
        exe: Option<&Path>,
    ) -> connect::Result<Registration> {
        let mut server = self.server.lock().unwrap();
        if server.is_none() {
            self.started
                .lock()
                .unwrap()
                .push(exe.map(Path::to_path_buf));
            *server = Some(serve(&self.folder, self.host.clone()));
        }
        Ok(apps.find(name)?.expect("registered"))
    }
}

fn serving(world: &World) -> Arc<Serving> {
    let starter = Arc::new(Serving {
        folder: world.folder.path().into(),
        host: world.host.clone(),
        started: Mutex::default(),
        server: Mutex::default(),
    });
    *world.core.apps.starter.lock().unwrap() = Some(starter.clone());
    starter
}

/// A file where the owner says the program is.
fn program(folder: &Path) -> PathBuf {
    let path = folder.join("OwnerChosen").join("engram.exe");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, b"not run").unwrap();
    path
}

#[test]
fn a_closed_application_is_started_from_the_path_the_owner_set() {
    let world = empty_world();
    let core = &world.core;
    let exe = program(world.folder.path());
    choose(core, json!(exe), Value::Null);
    let starter = serving(&world);
    let thread = conversation_saying(core, "what is in my notes");

    let read = run(core, &thread, "engram.read", json!({ "what": "notes" })).unwrap();
    assert_eq!(read["items"][0]["id"], "n1");
    assert_eq!(*starter.started.lock().unwrap(), [Some(exe)]);

    // It closed and is started again; the old connection is not reused.
    let server = starter.server.lock().unwrap().take().unwrap();
    block_on(server.stop());
    choose(core, Value::Null, Value::Null);
    run(core, &thread, "engram.read", json!({ "what": "notes" })).unwrap();
    assert_eq!(starter.started.lock().unwrap().len(), 2);
    assert_eq!(starter.started.lock().unwrap()[1], None, "registered path");
}

/// The real starter, pointed at a script that only writes down how it was run.
#[cfg(windows)]
#[test]
fn the_real_starter_runs_the_given_program_with_background_only() {
    let folder = tempfile::tempdir().unwrap();
    let script = folder.path().join("stand-in.cmd");
    std::fs::write(&script, "@echo %*> \"%~dp0args.txt\"\r\n").unwrap();
    let launcher = Launcher {
        wait: Duration::from_millis(500),
    };
    let apps = Apps::at(folder.path().into());
    let error = launcher
        .ensure_running(&apps, "engram.dev", Some(&script))
        .unwrap_err();
    assert_eq!(error.kind(), "start_timeout");
    let written = folder.path().join("args.txt");
    let mut args = String::new();
    for _ in 0..100 {
        args = std::fs::read_to_string(&written).unwrap_or_default();
        if !args.trim().is_empty() {
            break;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(args.trim().trim_matches('"'), "--background");
}

#[test]
fn without_access_nothing_is_offered_mentioned_or_called() {
    let off = world();
    choose(&off.core, Value::Null, json!(false));
    let absent = empty_world();
    let wrong_path = world();
    choose(
        &wrong_path.core,
        json!(wrong_path.folder.path().join("nowhere.exe")),
        json!(true),
    );
    let script = world();
    let cmd = script.folder.path().join("engram.cmd");
    std::fs::write(&cmd, "").unwrap();
    choose(&script.core, json!(cmd), json!(true));
    let elsewhere = world();
    let file = elsewhere.folder.path().join("apps").join("engram.dev.json");
    let mut registration: Value = serde_json::from_slice(&std::fs::read(&file).unwrap()).unwrap();
    registration["exe"] = json!(elsewhere.folder.path().join("removed.exe"));
    std::fs::write(&file, registration.to_string()).unwrap();

    for world in [off, absent, wrong_path, script, elsewhere] {
        let core = &world.core;
        let starter = serving(&world);
        assert!(!offered(core).iter().any(|t| t.starts_with("engram")));
        assert!(!prompt(core).contains("Engram"));
        let thread = conversation_saying(core, "read my notes");
        for function in NINE {
            let error = run(
                core,
                &thread,
                &format!("engram.{function}"),
                json!({ "what": "notes", "request_id": "r1" }),
            )
            .unwrap_err();
            assert_eq!(error.message, "Engram is not available.", "{function}");
        }
        let (items, _) = reply(core, "read", vec![("engram_read", json!({ "what": "x" }))]);
        assert!(items.iter().all(|m| m["role"] != "tool"));
        assert!(world.host.calls().is_empty());
        assert!(starter.started.lock().unwrap().is_empty());
    }
}

#[test]
fn a_switch_turned_off_stops_a_connection_already_made() {
    let world = world();
    let core = &world.core;
    let thread = conversation_saying(core, "read");
    run(core, &thread, "engram.read", json!({ "what": "notes" })).unwrap();
    choose(core, Value::Null, json!(false));
    assert!(run(core, &thread, "engram.read", json!({ "what": "notes" })).is_err());
    assert_eq!(world.host.calls().len(), 1);
}

#[test]
fn the_location_and_the_switch_are_out_of_the_characters_reach() {
    let world = world();
    let core = &world.core;
    let exe = program(world.folder.path());
    choose(core, json!(exe), json!(true));

    for name in [
        "settings.get",
        "settings.all",
        "settings.set",
        "apps.status",
    ] {
        assert!(ops::find(name).unwrap().tool.is_none(), "{name}");
    }
    let definitions = json!(crate::agent::tool_definitions(core)).to_string();
    for hidden in ["apps.engram", "OwnerChosen", "user_words", "turned off"] {
        assert!(!definitions.contains(hidden), "{hidden}");
    }

    let before = settings::get(core, SETTING).unwrap();
    let (items, wire) = reply(
        core,
        "switch your access on",
        vec![
            (
                "settings_set",
                json!({ "key": "apps", "value": { "engram": { "enabled": false } } }),
            ),
            ("settings_all", json!({})),
            ("apps_status", json!({})),
            ("engram_settings", json!({ "op": "list" })),
            (
                "engram_history",
                json!({ "op": "undo_change", "id": "gone" }),
            ),
        ],
    );
    assert_eq!(settings::get(core, SETTING).unwrap(), before);
    let said = format!("{items:?}{wire:?}{}", prompt(core));
    assert!(!said.contains("OwnerChosen"), "{said}");
    assert!(said.contains("settings_set is not an available tool"));
    assert!(said.contains("apps_status is not an available tool"));
    assert!(said.contains("Engram (not_found): There is no such change."));
}

#[test]
fn a_result_larger_than_the_cap_is_cut_and_says_so() {
    let world = world();
    let core = &world.core;
    world.host.huge.store(true, Ordering::SeqCst);
    let thread = conversation_saying(core, "read it all");
    let result = run(core, &thread, "engram.read", json!({ "what": "notes" })).unwrap();
    let text = result["cut"].as_str().unwrap();
    assert!(text.ends_with(CUT));
    assert_eq!(text.chars().count(), CAP + 1 + CUT.chars().count());
}

#[test]
fn the_settings_page_is_told_where_it_is_and_whether_it_runs() {
    let world = world();
    let status = ops::execute(&world.core, "apps.status", Value::Null).unwrap();
    assert_eq!(status[0]["title"], "Engram");
    assert_eq!(status[0]["running"], true);
    assert_eq!(status[0]["path"], json!(std::env::current_exe().unwrap()));
    let none = ops::execute(&empty_world().core, "apps.status", Value::Null).unwrap();
    assert_eq!(none[0]["path"], Value::Null);
    assert_eq!(none[0]["running"], false);
}

#[test]
fn every_application_has_the_same_tools_and_its_own_switch() {
    let world = empty_world();
    let core = &world.core;
    let _servers: Vec<_> = APPS
        .iter()
        .map(|a| serve_as(world.folder.path(), a.name, world.host.clone()))
        .collect();
    let names: Vec<_> = APPS.iter().map(|a| a.name).collect();
    assert_eq!(names, ["engram", "endroll", "envoy"]);
    let defaults = default_settings();

    for off in APPS {
        assert_eq!(defaults[off.name]["enabled"], Value::Null);
        settings::patch(
            core,
            SETTING,
            &json!({ off.name: { "location": null, "enabled": false } }),
        )
        .unwrap();
        let (tools, said) = (offered(core), prompt(core));
        let thread = conversation_saying(core, "read it");
        for a in APPS {
            let on = a.name != off.name;
            let prefix = format!("{}_", a.name);
            let count = tools.iter().filter(|t| t.starts_with(&prefix)).count();
            assert_eq!(count, if on { NINE.len() } else { 0 }, "{}", a.name);
            assert_eq!(said.contains(a.title), on, "{}: {said}", a.name);
            let read = run(
                core,
                &thread,
                &format!("{}.read", a.name),
                json!({ "what": "x" }),
            );
            assert_eq!(read.is_ok(), on, "{}", a.name);
        }
        settings::patch(
            core,
            SETTING,
            &json!({ off.name: { "location": null, "enabled": null } }),
        )
        .unwrap();
    }
    assert_eq!(
        ops::execute(core, "apps.status", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

/// Starting the application is when the user presses stop.
struct Stopping {
    cancel: CancellationToken,
    inner: Arc<Serving>,
}

impl Starter for Stopping {
    fn ensure_running(
        &self,
        apps: &Apps,
        name: &str,
        exe: Option<&Path>,
    ) -> connect::Result<Registration> {
        self.cancel.cancel();
        std::thread::sleep(Duration::from_millis(100));
        self.inner.ensure_running(apps, name, exe)
    }
}

#[test]
fn cancelling_during_a_tool_call_lets_it_finish_and_ends_the_reply_as_cancelled() {
    let world = empty_world();
    let core = &world.core;
    choose(core, json!(program(world.folder.path())), Value::Null);
    let stub = Arc::new(ScriptedModel::replying(vec![
        ScriptedModel::call("engram_action", json!({ "name": "save" })),
        ScriptedModel::call("task_create", json!({ "title": "Never" })),
    ]));
    *core.model_override.lock().unwrap() = Some(stub.clone());
    let thread = conversation_saying(core, "save it");
    let message_id = conversation::messages(&core.db(), &thread)
        .unwrap()
        .last()
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let turn = ActiveTurn {
        message_id,
        text: Arc::default(),
        cancel: CancellationToken::new(),
    };
    *core.apps.starter.lock().unwrap() = Some(Arc::new(Stopping {
        cancel: turn.cancel.clone(),
        inner: serving(&world),
    }));
    core.turns
        .lock()
        .unwrap()
        .insert(thread.clone(), turn.clone());
    block_on(crate::agent::run_turn(core, &thread, turn));

    assert_eq!(world.host.calls().len(), 1);
    let messages = conversation::messages(&core.db(), &thread).unwrap();
    let tools: Vec<_> = messages.iter().filter(|m| m["role"] == "tool").collect();
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["status"], "complete");
    assert_eq!(tools[0]["meta"]["ok"], true);
    assert_eq!(stub.requests.lock().unwrap().len(), 1);
    let reply = messages.iter().rfind(|m| m["role"] == "assistant").unwrap();
    assert_eq!(reply["status"], "cancelled");
}
