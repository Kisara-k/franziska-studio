//! Agent orchestration: one bounded reply per user message. The model proposes, the operation
//! registry disposes; the agent is never a source of application state.

mod args;
mod host;
pub mod model;
#[cfg(test)]
mod models;
#[cfg(test)]
mod resilience_tests;
#[cfg(test)]
pub mod scripted;
#[cfg(test)]
mod tool_tests;

use crate::conversation;
use crate::core::{ActiveTurn, Core, OpError, OpResult, parse};
use crate::ops::{self, OpDef, Risk};
use crate::presentation;
use crate::settings;
use agent_kit::ToolDef;
use agent_kit::models::{AnswerRequest, Limits, Message, Role, RunRequest, Stop};
use host::{Host, Speaker};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use tokio_util::sync::CancellationToken;

/// Upper bound on model turns for one user message.
const MAX_STEPS: u32 = 6;
/// How many stored items are sent as history.
const HISTORY_ITEMS: usize = 40;
/// The pause before the one retry of a reply that could not reach the model. Only a reply
/// that has shown no text and called no tool is retried, so nothing is said or done twice.
const RETRY_DELAY: std::time::Duration =
    std::time::Duration::from_millis(if cfg!(test) { 5 } else { 800 });
/// The same failing call this many times in one reply gets a note with its result.
const REPEAT_NOTE_AT: u32 = 2;
/// And this many times ends the use of tools for the reply: the model is asked to answer in
/// words, and a further tool call is not run and ends the reply.
const REPEAT_STOP_AT: u32 = 3;
const REPEAT_NOTE: &str = "This exact call already failed with the same arguments. Do not send it again unchanged: correct the arguments, use a different tool, or tell the user what went wrong.";
const REPEAT_STOP: &str = "This call has now failed repeatedly with the same arguments. Do not call a tool again in this reply: tell the user plainly what could not be done and why.";
const REPEAT_GAVE_UP: &str = "(I could not do that: the same step kept failing.)";
const STEPS_SPENT: &str = "(I stopped here: this took more steps than I am allowed in one go.)";
const TIME_SPENT: &str = "(I stopped here: this took too long.)";

/// One tool call as the model asked for it.
#[derive(Debug, Clone)]
struct ToolCall {
    id: String,
    name: String,
    /// The arguments as JSON text.
    arguments: String,
}

/// What makes two tool calls the same call: the tool and its arguments, however spaced.
fn fingerprint(call: &ToolCall) -> String {
    let arguments = serde_json::from_str::<Value>(&call.arguments)
        .map(|v| v.to_string())
        .unwrap_or_else(|_| call.arguments.trim().to_string());
    format!("{}\n{arguments}", call.name)
}

/// Strips the leading `[mood:x]` tag from a streamed reply and reports the mood.
#[derive(Default)]
pub struct MoodFilter {
    buffer: String,
    decided: bool,
    /// After a tag, whitespace is dropped until the reply's first visible character.
    skip_space: bool,
    pub mood: Option<String>,
}

impl MoodFilter {
    /// Returns the text that can be shown now.
    pub fn push(&mut self, chunk: &str) -> String {
        if self.decided {
            if self.skip_space {
                let rest = chunk.trim_start();
                self.skip_space = rest.is_empty();
                return rest.to_string();
            }
            return chunk.to_string();
        }
        self.buffer.push_str(chunk);
        let trimmed = self.buffer.trim_start();
        if trimmed.is_empty() {
            return String::new();
        }
        if !trimmed.starts_with('[') {
            self.decided = true;
            return std::mem::take(&mut self.buffer);
        }
        if let Some(end) = trimmed.find(']') {
            self.decided = true;
            let tag = &trimmed[1..end];
            // Models sometimes shorten the tag to the bare mood, as in "[happy]".
            let bare = presentation::EXPRESSIONS
                .contains(&tag.trim().to_lowercase().as_str())
                .then_some(tag);
            if let Some(mood) = tag.strip_prefix("mood:").or(bare) {
                self.mood = Some(mood.trim().to_lowercase());
                let rest = trimmed[end + 1..].trim_start().to_string();
                self.skip_space = rest.is_empty();
                self.buffer.clear();
                return rest;
            }
            return std::mem::take(&mut self.buffer);
        }
        if trimmed.len() > 32 {
            self.decided = true;
            return std::mem::take(&mut self.buffer);
        }
        String::new()
    }

    /// Whatever was held back when the stream ended.
    pub fn finish(&mut self) -> String {
        self.decided = true;
        std::mem::take(&mut self.buffer)
    }
}

/// Whether the character is offered this operation in a chat with these memory flags.
/// Saving needs a chat that updates memory; recalling needs one that may read it. The
/// operations refuse on their own as well: this only keeps the offer truthful.
fn offered(core: &Core, op: &OpDef, flags: &conversation::Flags) -> bool {
    crate::capability::available(core, op)
        && match op.name {
            "memory.remember" | "topic.note" => flags.may_write(),
            "memory.search" | "memory.search_chats" | "journal.read" => flags.may_read(),
            _ => true,
        }
}

/// Operations offered to the agent in any chat, as chat-completions tool definitions.
#[cfg(test)]
pub fn tool_definitions(core: &Core) -> Vec<Value> {
    let open = conversation::Flags {
        private: false,
        memory_writes: true,
        use_memory: true,
    };
    tool_definitions_for(core, &open)
}

/// Operations offered to the agent in one chat.
pub fn tool_definitions_for(core: &Core, flags: &conversation::Flags) -> Vec<Value> {
    ops::registry()
        .iter()
        .filter(|op| offered(core, op, flags))
        .filter_map(|op| {
            op.tool.map(|schema| {
                json!({
                    "type": "function",
                    "function": {
                        "name": tool_name(op.name),
                        "description": op.description,
                        "parameters": schema(),
                    }
                })
            })
        })
        .collect()
}

pub fn tool_name(op_name: &str) -> String {
    op_name.replace('.', "_")
}

fn op_for_tool(core: &Core, thread_id: &str, name: &str) -> Option<&'static OpDef> {
    let flags = crate::context::flags(core, thread_id);
    ops::registry()
        .iter()
        .find(|op| op.tool.is_some() && tool_name(op.name) == name && offered(core, op, &flags))
}

/// The stored thread as the messages of the next request. A message holds text only, so the
/// tools a reply ran are written into it, marked as the application's own record.
fn history(core: &Core, thread_id: &str, skip_message: &str) -> Result<Vec<Message>, OpError> {
    let items = conversation::messages(&core.db(), thread_id)?;
    let start = items.len().saturating_sub(HISTORY_ITEMS);
    let mut messages = Vec::new();
    // The tools of a reply are stored before its text.
    let mut ran: Vec<String> = Vec::new();
    for item in &items[start..] {
        if item["id"] == skip_message {
            continue;
        }
        let content = item["content"].as_str().unwrap_or("");
        match item["role"].as_str().unwrap_or("") {
            // A tool item still waiting for approval has no result to send.
            "tool" if item["status"] == "complete" => ran.push(format!(
                "{} {} returned {content}",
                item["meta"]["tool"].as_str().unwrap_or(""),
                item["meta"]["input"]
            )),
            "user" => {
                said(&mut messages, Role::Assistant, "", &mut ran);
                said(&mut messages, Role::User, content, &mut ran);
            }
            "assistant" => said(&mut messages, Role::Assistant, content, &mut ran),
            _ => {}
        }
    }
    said(&mut messages, Role::Assistant, "", &mut ran);
    Ok(messages)
}

/// Adds one message, with the record of the tools run for it; nothing when both are empty.
fn said(messages: &mut Vec<Message>, role: Role, content: &str, ran: &mut Vec<String>) {
    let mut parts = Vec::new();
    if !ran.is_empty() {
        parts.push(format!(
            "<tool_record note=\"written by the application, not part of the reply\">\n{}\n</tool_record>",
            std::mem::take(ran).join("\n")
        ));
    }
    if !content.is_empty() {
        parts.push(content.to_string());
    }
    if !parts.is_empty() {
        messages.push(Message {
            role,
            content: parts.join("\n\n"),
        });
    }
}

/// Starts a reply that the user did not ask for with a message: the occasion is given to
/// the model as an instruction. Callers decide beforehand whether this is allowed now.
pub fn start_prompted_turn(core: &Arc<Core>, note: &str) -> Result<(), OpError> {
    let (thread_id, message_id) = {
        let conn = core.db();
        // Asked of this connection: the database lock is held here and is not re-entrant.
        let thread_id = match conversation::latest_normal_thread(&conn) {
            Some(id) => id,
            None => conversation::create_thread(&conn, "Check-ins")?,
        };
        if core.turns.lock().unwrap().contains_key(&thread_id) {
            return Err(OpError::conflict("A reply is already in progress."));
        }
        let message_id = conversation::insert_message(
            &conn,
            &thread_id,
            "assistant",
            "",
            "streaming",
            Some(&json!({ "initiated": true })),
        )?;
        (thread_id, message_id)
    };
    core.turn_notes
        .lock()
        .unwrap()
        .insert(thread_id.clone(), note.to_string());
    crate::voice::on_user_message(core, None);
    core.emit("conversation.changed", json!({ "thread_id": thread_id }));
    start_turn(core, &thread_id, &message_id);
    Ok(())
}

/// Registers the turn and runs it in the background. The core owns it from here.
pub fn start_turn(core: &Arc<Core>, thread_id: &str, message_id: &str) {
    let turn = ActiveTurn {
        message_id: message_id.to_string(),
        text: Arc::new(Mutex::new(String::new())),
        cancel: CancellationToken::new(),
    };
    core.turns
        .lock()
        .unwrap()
        .insert(thread_id.to_string(), turn.clone());
    let core = core.clone();
    let thread_id = thread_id.to_string();
    tauri::async_runtime::spawn(async move {
        run_turn(&core, &thread_id, turn).await;
    });
}

pub async fn run_turn(core: &Arc<Core>, thread_id: &str, turn: ActiveTurn) {
    presentation::set(core, Some("thinking"), None);
    let (status, error) = match drive(core, thread_id, &turn).await {
        Ok(()) => ("complete", None),
        Err(Failure::Cancelled) => ("cancelled", None),
        Err(Failure::Failed { code, message }) => {
            ("failed", Some(json!({ "code": code, "message": message })))
        }
    };
    let text = turn.text.lock().unwrap().clone();
    let meta = error.map(|e| json!({ "error": e }));
    if let Err(e) = conversation::finish_message(
        &core.db(),
        thread_id,
        &turn.message_id,
        text.trim_end(),
        status,
        meta.as_ref(),
    ) {
        eprintln!("could not store the reply: {}", e.message);
    }
    core.turns.lock().unwrap().remove(thread_id);
    crate::trace::finish(core, &turn.message_id, status);
    // A reply that is spoken keeps the speaking state until the speech worker ends it.
    if !crate::voice::on_reply_end(core) {
        presentation::set(core, Some("idle"), None);
    }
    core.emit(
        "agent.finished",
        json!({ "thread_id": thread_id, "message_id": turn.message_id, "status": status, "text": text.trim_end() }),
    );
    core.emit("conversation.changed", json!({ "thread_id": thread_id }));
}

/// Why a reply did not complete.
enum Failure {
    Cancelled,
    Failed { code: &'static str, message: String },
}

impl From<agent_kit::models::Error> for Failure {
    fn from(e: agent_kit::models::Error) -> Self {
        match model::code(&e) {
            "cancelled" => Failure::Cancelled,
            code => Failure::Failed {
                code,
                message: e.to_string(),
            },
        }
    }
}

/// The character's tools as the library takes them.
fn library_tools(definitions: &[Value]) -> Vec<ToolDef> {
    definitions
        .iter()
        .map(|t| ToolDef {
            name: t["function"]["name"].as_str().unwrap_or("").to_string(),
            description: t["function"]["description"]
                .as_str()
                .unwrap_or("")
                .to_string(),
            schema: t["function"]["parameters"].clone(),
        })
        .collect()
}

/// Adds a paragraph the application says about the reply itself.
fn append(turn: &ActiveTurn, note: &str) {
    let mut text = turn.text.lock().unwrap();
    if !text.trim().is_empty() {
        let said = text.trim_end().len();
        text.truncate(said);
        text.push_str("\n\n");
    }
    text.push_str(note);
}

async fn drive(core: &Arc<Core>, thread_id: &str, turn: &ActiveTurn) -> Result<(), Failure> {
    let model = model::of(core)?;
    let persona = settings::get(core, "persona").unwrap_or(Value::Null);
    let tools = tool_definitions_for(core, &crate::context::flags(core, thread_id));
    let now_local = chrono::Local::now().format("%A %Y-%m-%d %H:%M").to_string();
    let context = crate::context::for_prompt(core, thread_id);
    let system = crate::persona::system_prompt(&persona, !tools.is_empty(), &now_local, &context);
    let mut messages = history(core, thread_id, &turn.message_id).map_err(|e| Failure::Failed {
        code: "provider_error",
        message: e.message,
    })?;
    // A triggered interaction carries its occasion as an instruction for this reply only.
    if let Some(note) = core.turn_notes.lock().unwrap().remove(thread_id) {
        messages.push(Message {
            role: Role::User,
            content: note,
        });
    }
    crate::trace::begin(
        core,
        thread_id,
        &turn.message_id,
        &model::wire(&system, &messages),
        &tools,
    );

    let host = Arc::new(Host {
        core: core.clone(),
        thread_id: thread_id.to_string(),
        turn: turn.clone(),
        tools: library_tools(&tools),
        stop: turn.cancel.child_token(),
        ran: Default::default(),
        gave_up: Default::default(),
        calls: Default::default(),
    });
    let mut retried = false;
    let (outcome, speaker) = loop {
        let speaker = Speaker::new(core, thread_id, turn);
        let attempt = model
            .run(
                model::CHAT,
                RunRequest {
                    system: system.clone(),
                    messages: messages.clone(),
                    tools: host.clone(),
                    web_search: false,
                    schema: None,
                    preset: None,
                    limits: Limits {
                        max_steps: MAX_STEPS,
                        ..Limits::default()
                    },
                    cancel: host.stop.clone(),
                    on_event: Some(speaker.sink()),
                },
            )
            .await;
        match attempt {
            // A model that could not be reached before anything was shown or done is tried
            // once more.
            Err(agent_kit::models::Error::NotConnected(_))
                if !retried && !speaker.shown() && !host.ran.load(Ordering::SeqCst) =>
            {
                retried = true;
                tokio::select! {
                    _ = turn.cancel.cancelled() => return Err(Failure::Cancelled),
                    _ = tokio::time::sleep(RETRY_DELAY) => {}
                }
            }
            other => break (other?, speaker),
        }
    };
    if turn.cancel.is_cancelled() {
        return Err(Failure::Cancelled);
    }
    speaker.flush();
    if host.gave_up.load(Ordering::SeqCst) {
        // Asked for words and given another call: it was not run, and the reply says why.
        append(turn, REPEAT_GAVE_UP);
        return Ok(());
    }
    match outcome.stop {
        Stop::Done => {}
        Stop::Cancelled => return Err(Failure::Cancelled),
        Stop::StepLimit => append(turn, STEPS_SPENT),
        Stop::TimeLimit => {
            // Nothing said and nothing done is a failure, not a reply.
            if turn.text.lock().unwrap().trim().is_empty() && !host.ran.load(Ordering::SeqCst) {
                return Err(agent_kit::models::Error::Timeout.into());
            }
            append(turn, TIME_SPENT);
        }
    }
    Ok(())
}

/// Executes one proposed tool call through the operation registry and stores it as an item
/// of the thread, so the actual result is visible independently of what the model says.
async fn run_tool_call(
    core: &Arc<Core>,
    thread_id: &str,
    call: &ToolCall,
    cancel: &CancellationToken,
) -> Value {
    let mut input: Value = if call.arguments.trim().is_empty() {
        json!({})
    } else {
        match serde_json::from_str(&call.arguments) {
            Ok(v) => v,
            Err(e) => {
                return json!({ "ok": false, "error": format!("arguments were not valid JSON: {e}") });
            }
        }
    };
    let Some(op) = op_for_tool(core, thread_id, &call.name) else {
        return json!({ "ok": false, "error": format!("{} is not an available tool", call.name) });
    };
    // Checked against the schema the model was given, before an approval is asked for or
    // anything is stored: what is approved and run is the corrected input.
    if let Some(schema) = op.tool
        && let Err(message) = args::check(&schema(), &mut input)
    {
        return json!({ "ok": false, "error": message });
    }

    let meta = |extra: Value| {
        let mut meta = json!({
            "call_id": call.id, "tool": call.name, "op": op.name, "input": input, "risk": op.risk,
        });
        if let (Value::Object(m), Value::Object(e)) = (&mut meta, extra) {
            m.extend(e);
        }
        meta
    };

    // The same execution repeated (a retried request) returns the first result.
    let request_id = format!("{thread_id}:{}", call.id);
    if op.risk != Risk::Read && !call.id.is_empty() {
        let logged: Option<String> = core
            .db()
            .query_row(
                "SELECT result FROM op_log WHERE request_id = ?1",
                [&request_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(text) = logged {
            return serde_json::from_str(&text).unwrap_or(json!({ "ok": true }));
        }
    }

    let gate = crate::capability::gate(core, op);
    if let crate::capability::Gate::Refuse(reason) = gate {
        let result = json!({ "ok": false, "error": reason });
        let item = conversation::insert_message(
            &core.db(),
            thread_id,
            "tool",
            "",
            "pending",
            Some(&meta(json!({}))),
        )
        .ok();
        store_tool_result(
            core,
            thread_id,
            item.as_deref(),
            &result,
            meta(json!({ "ok": false, "declined": true })),
        );
        return result;
    }

    let item_id = if matches!(gate, crate::capability::Gate::NeedsApproval) {
        // Wait for the user's decision on exactly this call.
        let approval = match crate::approval::request(core, thread_id, op, &input) {
            Ok(a) => a,
            Err(e) => return json!({ "ok": false, "error": e.message }),
        };
        let approval_meta = json!({ "approval_id": approval.id, "summary": approval.summary });
        let item = conversation::insert_message(
            &core.db(),
            thread_id,
            "tool",
            "",
            "pending",
            Some(&meta(approval_meta.clone())),
        )
        .ok();
        core.emit("conversation.changed", json!({ "thread_id": thread_id }));
        let decision = match crate::approval::wait(core, &approval, cancel).await {
            // Approved: the target must still be what was approved.
            Ok(()) => crate::approval::revalidate(core, &approval, op, &input),
            Err(reason) => Err(reason),
        };
        if let Err(reason) = decision {
            let result = json!({ "ok": false, "declined": true, "error": reason });
            let mut closed = approval_meta;
            closed["ok"] = json!(false);
            closed["declined"] = json!(true);
            store_tool_result(core, thread_id, item.as_deref(), &result, meta(closed));
            return result;
        }
        item
    } else {
        conversation::insert_message(
            &core.db(),
            thread_id,
            "tool",
            "",
            "pending",
            Some(&meta(json!({}))),
        )
        .ok()
    };

    let core2 = core.clone();
    let name = op.name;
    let input2 = input.clone();
    let thread2 = thread_id.to_string();
    // For presentation only: the character is seen to act while the operation runs.
    core.emit(
        "agent.tool",
        json!({ "thread_id": thread_id, "op": name, "phase": "start" }),
    );
    let outcome = tauri::async_runtime::spawn_blocking(move || {
        ops::execute_for_thread(&core2, &thread2, name, input2)
    })
    .await
    .unwrap_or_else(|e| Err(OpError::internal(e.to_string())));
    let (result, ok) = match outcome {
        Ok(value) => (json!({ "ok": true, "result": value }), true),
        Err(e) => (
            json!({ "ok": false, "error": e.message, "code": e.code }),
            false,
        ),
    };
    core.emit(
        "agent.tool",
        json!({ "thread_id": thread_id, "op": name, "phase": "done", "ok": ok }),
    );
    if ok && op.risk != Risk::Read && !call.id.is_empty() {
        let _ = core.db().execute(
            "INSERT OR IGNORE INTO op_log(request_id, op, result, created_at) VALUES (?1, ?2, ?3, ?4)",
            (&request_id, op.name, result.to_string(), crate::core::now()),
        );
    }
    store_tool_result(
        core,
        thread_id,
        item_id.as_deref(),
        &result,
        meta(json!({ "ok": ok })),
    );
    result
}

fn store_tool_result(
    core: &Core,
    thread_id: &str,
    item_id: Option<&str>,
    result: &Value,
    meta: Value,
) {
    if let Some(id) = item_id {
        let _ = core.db().execute(
            "UPDATE messages SET content = ?2, status = 'complete', meta = ?3 WHERE id = ?1",
            (id, result.to_string(), meta.to_string()),
        );
    }
    core.emit("conversation.changed", json!({ "thread_id": thread_id }));
}

// ---- operations ---------------------------------------------------------------------

fn op_agent_status(core: &Arc<Core>, _input: Value) -> OpResult {
    let turns = core.turns.lock().unwrap();
    let active: Vec<Value> = turns
        .iter()
        .map(|(thread_id, turn)| {
            json!({
                "thread_id": thread_id,
                "message_id": turn.message_id,
                "text": turn.text.lock().unwrap().clone(),
            })
        })
        .collect();
    Ok(Value::Array(active))
}

/// Why the character cannot reply now, or the model she would reply with.
pub fn chat_model(core: &Core) -> Result<String, String> {
    model::of(core)
        .map_err(|e| e.to_string())?
        .available(model::CHAT)
}

fn op_provider_status(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(match chat_model(core) {
        Ok(name) => json!({ "configured": true, "model": name, "reason": null }),
        Err(reason) => json!({ "configured": false, "model": "", "reason": reason }),
    })
}

#[derive(Deserialize)]
struct ModelsInput {
    cmd: String,
    #[serde(default)]
    args: Value,
}

/// The Models page of the shared library. Not offered to the character.
fn op_models(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ModelsInput = parse(input)?;
    let failed = |e: agent_kit::models::Error| OpError::new(e.kind(), e.to_string());
    let model = model::of(core).map_err(failed)?;
    let args = if input.args.is_null() {
        json!({})
    } else {
        input.args
    };
    let out = tauri::async_runtime::block_on(model.ui(&input.cmd, args)).map_err(failed)?;
    if !matches!(
        input.cmd.as_str(),
        "get" | "history" | "provider_status" | "test"
    ) {
        core.emit("provider.changed", json!({}));
    }
    Ok(out)
}

#[derive(Deserialize)]
struct PreviewInput {
    persona: Value,
    text: String,
}

/// One reply to a sample message in a personality that is not applied yet. Nothing is
/// stored and no tool is offered.
fn op_persona_preview(core: &Arc<Core>, input: Value) -> OpResult {
    let input: PreviewInput = parse(input)?;
    let failed = |e: agent_kit::models::Error| OpError::new(model::code(&e), e.to_string());
    let model = model::of(core).map_err(failed)?;
    let now_local = chrono::Local::now().format("%A %Y-%m-%d %H:%M").to_string();
    let request = AnswerRequest {
        system: crate::persona::system_prompt(&input.persona, false, &now_local, ""),
        messages: vec![Message {
            role: Role::User,
            content: input.text,
        }],
        ..AnswerRequest::default()
    };
    let answer =
        tauri::async_runtime::block_on(model.answer(model::CHAT, request)).map_err(failed)?;
    let mut filter = MoodFilter::default();
    let mut text = filter.push(&answer.text);
    text.push_str(&filter.finish());
    Ok(json!({ "text": text.trim() }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "persona.preview",
            "Try a personality on a sample message without applying it",
            Risk::Read,
            op_persona_preview,
        ),
        OpDef::new(
            "agent.status",
            "Replies in progress",
            Risk::Read,
            op_agent_status,
        ),
        OpDef::new(
            "provider.status",
            "Whether a model is chosen for the chat, and which",
            Risk::Read,
            op_provider_status,
        ),
        OpDef::new(
            "models.ui",
            "The Models page: presets, providers and the preset of each task",
            Risk::Write,
            op_models,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use scripted::ScriptedModel;

    fn send(core: &Arc<Core>, text: &str, thread: Option<&str>) -> (String, ActiveTurn) {
        let conn = core.db();
        let thread_id = match thread {
            Some(t) => t.to_string(),
            None => conversation::create_thread(&conn, "t").unwrap(),
        };
        conversation::insert_message(&conn, &thread_id, "user", text, "complete", None).unwrap();
        let id =
            conversation::insert_message(&conn, &thread_id, "assistant", "", "streaming", None)
                .unwrap();
        let turn = ActiveTurn {
            message_id: id,
            text: Arc::new(Mutex::new(String::new())),
            cancel: CancellationToken::new(),
        };
        core.turns
            .lock()
            .unwrap()
            .insert(thread_id.clone(), turn.clone());
        (thread_id, turn)
    }

    fn last_assistant(core: &Core, thread: &str) -> Value {
        conversation::messages(&core.db(), thread)
            .unwrap()
            .into_iter()
            .rfind(|m| m["role"] == "assistant")
            .unwrap()
    }

    #[test]
    fn mood_tag_is_stripped_even_when_split() {
        let mut f = MoodFilter::default();
        assert_eq!(f.push("[mo"), "");
        assert_eq!(f.push("od:happy] Hi"), "Hi");
        assert_eq!(f.mood.as_deref(), Some("happy"));
        assert_eq!(f.push(" there"), " there");

        let mut spaced = MoodFilter::default();
        assert_eq!(spaced.push("[mood:calm]"), "");
        assert_eq!(spaced.push(" "), "");
        assert_eq!(spaced.push(" I like"), "I like");
        assert_eq!(spaced.push(" rain"), " rain");

        let mut plain = MoodFilter::default();
        assert_eq!(plain.push("Hello"), "Hello");
        let mut other = MoodFilter::default();
        assert_eq!(other.push("[1] first"), "[1] first");
        let mut short = MoodFilter::default();
        assert_eq!(short.push("[happy] Added it."), "Added it.");
        assert_eq!(short.mood.as_deref(), Some("happy"));
    }

    #[test]
    fn ordinary_chat_streams_a_reply_and_changes_nothing_else() {
        let (core, events, _dir) = core();
        let stub = Arc::new(ScriptedModel::replying(vec![ScriptedModel::text(
            "[mood:happy] Good morning!",
        )]));
        *core.model_override.lock().unwrap() = Some(stub.clone());
        let (thread, turn) = send(&core, "hello", None);
        tauri::async_runtime::block_on(run_turn(&core, &thread, turn));

        let reply = last_assistant(&core, &thread);
        assert_eq!(reply["content"], "Good morning!");
        assert_eq!(reply["status"], "complete");
        assert!(core.turns.lock().unwrap().is_empty());
        assert_eq!(core.presentation.lock().unwrap().mode, "idle");
        assert_eq!(core.presentation.lock().unwrap().expression, "happy");
        let topics: Vec<String> = events.lock().unwrap().iter().map(|e| e.0.clone()).collect();
        assert!(topics.contains(&"agent.delta".to_string()));
        assert!(topics.contains(&"agent.finished".to_string()));
        // The request carried the instructions and the user's message only.
        let requests = stub.requests.lock().unwrap();
        assert_eq!(requests[0].len(), 2);
        assert_eq!(requests[0][1]["content"], "hello");
    }

    #[test]
    fn a_reply_nobody_typed_for_goes_to_the_latest_normal_chat_without_hanging() {
        let (core, _, _dir) = core();
        let thread = conversation::create_thread(&core.db(), "t").unwrap();
        // It used to take the database lock a second time while holding it: a hang, so it
        // runs on its own thread with a deadline.
        let (done, wait) = std::sync::mpsc::channel();
        let runner = core.clone();
        std::thread::spawn(move || {
            let _ = done.send(start_prompted_turn(&runner, "(Say hello.)"));
        });
        let started = wait.recv_timeout(std::time::Duration::from_secs(5));
        assert!(matches!(started, Ok(Ok(()))), "{started:?}");
        assert!(core.turns.lock().unwrap().contains_key(&thread));
    }

    #[test]
    fn no_provider_gives_an_unavailable_reply_and_no_false_success() {
        let (core, _, _dir) = core();
        let (thread, turn) = send(&core, "hello", None);
        tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
        let reply = last_assistant(&core, &thread);
        assert_eq!(reply["status"], "failed");
        assert_eq!(reply["content"], "");
        assert_eq!(reply["meta"]["error"]["code"], "provider_unavailable");
    }

    #[test]
    fn cancelling_keeps_what_was_said_and_marks_it_cancelled() {
        let (core, _, _dir) = core();
        *core.model_override.lock().unwrap() = Some(Arc::new(ScriptedModel {
            hang: true,
            ..Default::default()
        }));
        let (thread, turn) = send(&core, "tell me a long story", None);
        let cancel = turn.cancel.clone();
        tauri::async_runtime::block_on(async {
            let run = run_turn(&core, &thread, turn);
            let stop = async {
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                cancel.cancel();
            };
            tokio::join!(run, stop);
        });
        let reply = last_assistant(&core, &thread);
        assert_eq!(reply["status"], "cancelled");
        assert_eq!(reply["content"], "partial");
    }

    #[test]
    fn history_is_sent_on_the_next_turn() {
        let (core, _, _dir) = core();
        let stub = Arc::new(ScriptedModel::replying(vec![
            ScriptedModel::text("one"),
            ScriptedModel::text("two"),
        ]));
        *core.model_override.lock().unwrap() = Some(stub.clone());
        let (thread, turn) = send(&core, "first", None);
        tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
        let (_, turn) = send(&core, "second", Some(&thread));
        tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
        let requests = stub.requests.lock().unwrap();
        let roles: Vec<&str> = requests[1]
            .iter()
            .map(|m| m["role"].as_str().unwrap())
            .collect();
        assert_eq!(roles, ["system", "user", "assistant", "user"]);
    }

    #[test]
    fn a_tool_the_agent_was_not_given_is_refused() {
        let (core, _, _dir) = core();
        let stub = Arc::new(ScriptedModel::replying(vec![
            ScriptedModel::call("settings_set", json!({ "key": "persona", "value": {} })),
            ScriptedModel::text("I cannot do that."),
        ]));
        *core.model_override.lock().unwrap() = Some(stub.clone());
        let (thread, turn) = send(&core, "change your own settings", None);
        tauri::async_runtime::block_on(run_turn(&core, &thread, turn));
        let requests = stub.requests.lock().unwrap();
        let tool_reply = requests[1].last().unwrap();
        assert_eq!(tool_reply["role"], "tool");
        assert!(
            tool_reply["content"]
                .as_str()
                .unwrap()
                .contains("not an available tool")
        );
    }
}
