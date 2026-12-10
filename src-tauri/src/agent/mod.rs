//! Agent orchestration: one bounded loop per user message. It proposes, the operation
//! registry disposes; the agent is never a source of application state.

mod args;
pub mod provider;
#[cfg(test)]
mod resilience_tests;
#[cfg(test)]
mod tool_tests;

use crate::conversation;
use crate::core::{ActiveTurn, Core, OpError, OpResult, parse};
use crate::ops::{self, OpDef, Risk};
use crate::presentation;
use crate::settings;
use provider::{ChatProvider, ChatRequest, OpenAiCompatible, ProviderError, ToolCall};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio_util::sync::CancellationToken;

/// Upper bound on model requests for one user message.
const MAX_STEPS: usize = 6;
/// How many stored items are sent as history.
const HISTORY_ITEMS: usize = 40;
/// The pause before the one retry of a request that could not be completed. Only a request
/// that has shown no text yet is retried, so nothing is ever said twice.
const RETRY_DELAY: std::time::Duration =
    std::time::Duration::from_millis(if cfg!(test) { 5 } else { 800 });
/// The same failing call this many times in one reply gets a note with its result.
const REPEAT_NOTE_AT: u32 = 2;
/// And this many times ends the use of tools for the reply: the model is asked to answer in
/// words, and a further tool call is not run. The request itself stays as it always is
/// (tools still listed), so no provider sees a shape it did not see before.
const REPEAT_STOP_AT: u32 = 3;
const REPEAT_NOTE: &str = "This exact call already failed with the same arguments. Do not send it again unchanged: correct the arguments, use a different tool, or tell the user what went wrong.";
const REPEAT_STOP: &str = "This call has now failed repeatedly with the same arguments. Do not call a tool again in this reply: tell the user plainly what could not be done and why.";
const REPEAT_GAVE_UP: &str = "(I could not do that: the same step kept failing.)";

/// What makes two tool calls the same call: the tool and its arguments, however spaced.
fn fingerprint(call: &ToolCall) -> String {
    let arguments = serde_json::from_str::<Value>(&call.arguments)
        .map(|v| v.to_string())
        .unwrap_or_else(|_| call.arguments.trim().to_string());
    format!("{}\n{arguments}", call.name)
}

const KEY_NAME: &str = "provider_api_key";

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

pub fn provider_config(core: &Core) -> Result<(String, String), OpError> {
    let config = settings::get(core, "provider")?;
    Ok((
        config["base_url"].as_str().unwrap_or("").trim().to_string(),
        config["model"].as_str().unwrap_or("").trim().to_string(),
    ))
}

pub(crate) fn resolve_provider(core: &Core) -> Result<Arc<dyn ChatProvider>, String> {
    if let Some(provider) = core.provider_override.lock().unwrap().clone() {
        return Ok(provider);
    }
    let (base_url, model) = provider_config(core).map_err(|e| e.message)?;
    if base_url.is_empty() || model.is_empty() {
        return Err("No model provider is configured.".into());
    }
    Ok(Arc::new(OpenAiCompatible::new(
        &base_url,
        &model,
        core.secrets.get(KEY_NAME),
    )))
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

/// Rebuilds the wire-format history from the stored thread.
fn history(core: &Core, thread_id: &str, skip_message: &str) -> Result<Vec<Value>, OpError> {
    let items = conversation::messages(&core.db(), thread_id)?;
    let start = items.len().saturating_sub(HISTORY_ITEMS);
    let mut wire: Vec<Value> = Vec::new();
    let mut pending_tools: Vec<&Value> = Vec::new();

    fn flush(wire: &mut Vec<Value>, pending: &mut Vec<&Value>) {
        if pending.is_empty() {
            return;
        }
        let calls: Vec<Value> = pending
            .iter()
            .map(|item| {
                json!({
                    "id": item["meta"]["call_id"],
                    "type": "function",
                    "function": {
                        "name": item["meta"]["tool"],
                        "arguments": item["meta"]["input"].to_string(),
                    }
                })
            })
            .collect();
        wire.push(json!({ "role": "assistant", "content": null, "tool_calls": calls }));
        for item in pending.drain(..) {
            wire.push(json!({
                "role": "tool",
                "tool_call_id": item["meta"]["call_id"],
                "content": item["content"],
            }));
        }
    }

    for item in &items[start..] {
        if item["id"] == skip_message {
            continue;
        }
        let content = item["content"].as_str().unwrap_or("");
        match item["role"].as_str().unwrap_or("") {
            "tool" => {
                // A tool item still waiting for approval has no result to send.
                if item["status"] == "complete" {
                    pending_tools.push(item);
                }
            }
            role @ ("user" | "assistant") => {
                flush(&mut wire, &mut pending_tools);
                if !content.is_empty() {
                    wire.push(json!({ "role": role, "content": content }));
                }
            }
            _ => {}
        }
    }
    flush(&mut wire, &mut pending_tools);
    Ok(wire)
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
        Err(ProviderError::Cancelled) => ("cancelled", None),
        Err(ProviderError::Unavailable(message)) => (
            "failed",
            Some(json!({ "code": "provider_unavailable", "message": message })),
        ),
        Err(ProviderError::Rejected(message)) => (
            "failed",
            Some(json!({ "code": "provider_error", "message": message })),
        ),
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

async fn drive(core: &Arc<Core>, thread_id: &str, turn: &ActiveTurn) -> Result<(), ProviderError> {
    let provider = resolve_provider(core).map_err(ProviderError::Unavailable)?;
    let persona = settings::get(core, "persona").unwrap_or(Value::Null);
    let tools = tool_definitions_for(core, &crate::context::flags(core, thread_id));
    let now_local = chrono::Local::now().format("%A %Y-%m-%d %H:%M").to_string();
    let context = crate::context::for_prompt(core, thread_id);
    let system = crate::persona::system_prompt(&persona, !tools.is_empty(), &now_local, &context);
    let mut wire = vec![json!({ "role": "system", "content": system })];
    wire.extend(
        history(core, thread_id, &turn.message_id)
            .map_err(|e| ProviderError::Rejected(e.message))?,
    );
    // A triggered interaction carries its occasion as an instruction for this reply only.
    if let Some(note) = core.turn_notes.lock().unwrap().remove(thread_id) {
        wire.push(json!({ "role": "system", "content": note }));
    }
    crate::trace::begin(core, thread_id, &turn.message_id, &wire, &tools);

    // Failed calls of this reply by fingerprint; any success clears them.
    let mut failed_calls: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let mut words_only = false;
    for _step in 0..MAX_STEPS {
        let mut retried = false;
        let outcome = loop {
            let mut filter = MoodFilter::default();
            let mut shown_any = false;
            let attempt = {
                let mut on_text = |chunk: &str| {
                    let shown = filter.push(chunk);
                    if let Some(mood) = filter.mood.take() {
                        presentation::set(core, None, Some(&mood));
                    }
                    if !shown.is_empty() {
                        shown_any = true;
                        presentation::set(core, Some("speaking"), None);
                        turn.text.lock().unwrap().push_str(&shown);
                        crate::voice::on_reply_text(core, &shown);
                        core.emit(
                            "agent.delta",
                            json!({ "thread_id": thread_id, "message_id": turn.message_id, "text": shown }),
                        );
                    }
                };
                provider
                    .stream(
                        ChatRequest {
                            messages: wire.clone(),
                            tools: tools.clone(),
                        },
                        &mut on_text,
                        turn.cancel.clone(),
                    )
                    .await
            };
            match attempt {
                // A connection that failed or broke before anything was shown is tried once
                // more. Tools run only after a complete response, so none can run twice.
                Err(ProviderError::Unavailable(_)) if !retried && !shown_any => {
                    retried = true;
                    tokio::select! {
                        _ = turn.cancel.cancelled() => return Err(ProviderError::Cancelled),
                        _ = tokio::time::sleep(RETRY_DELAY) => {}
                    }
                }
                other => {
                    let outcome = other?;
                    let rest = filter.finish();
                    if !rest.is_empty() {
                        turn.text.lock().unwrap().push_str(&rest);
                    }
                    break outcome;
                }
            }
        };
        if outcome.tool_calls.is_empty() {
            return Ok(());
        }
        if words_only {
            // Asked for words and given another call: it is not run, and the reply says why.
            let mut text = turn.text.lock().unwrap();
            if !text.trim().is_empty() {
                text.push_str("\n\n");
            }
            text.push_str(REPEAT_GAVE_UP);
            return Ok(());
        }

        presentation::set(core, Some("thinking"), None);
        let calls: Vec<Value> = outcome
            .tool_calls
            .iter()
            .map(|c| {
                json!({
                    "id": c.id, "type": "function",
                    "function": { "name": c.name, "arguments": c.arguments }
                })
            })
            .collect();
        wire.push(json!({ "role": "assistant", "content": null, "tool_calls": calls }));
        for call in &outcome.tool_calls {
            if turn.cancel.is_cancelled() {
                return Err(ProviderError::Cancelled);
            }
            let mut result = run_tool_call(core, thread_id, call, &turn.cancel).await;
            crate::trace::operation(core, &turn.message_id, &call.name, &call.arguments, &result);
            if result["ok"] == false {
                let times = failed_calls.entry(fingerprint(call)).or_insert(0);
                *times += 1;
                // Said to the model only: the stored result stays what the operation returned.
                if *times >= REPEAT_STOP_AT {
                    words_only = true;
                    result["note"] = json!(REPEAT_STOP);
                } else if *times >= REPEAT_NOTE_AT {
                    result["note"] = json!(REPEAT_NOTE);
                }
            } else {
                failed_calls.clear();
            }
            wire.push(
                json!({ "role": "tool", "tool_call_id": call.id, "content": result.to_string() }),
            );
        }
        // A sentence before a tool call and the one after it should not run together.
        let mut text = turn.text.lock().unwrap();
        if !text.is_empty() && !text.ends_with('\n') {
            text.push_str("\n\n");
        }
    }
    turn.text
        .lock()
        .unwrap()
        .push_str("\n\n(I stopped here: this took more steps than I am allowed in one go.)");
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

#[derive(Deserialize)]
struct KeyInput {
    key: String,
}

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

fn op_provider_status(core: &Arc<Core>, _input: Value) -> OpResult {
    let (base_url, model) = provider_config(core)?;
    Ok(json!({
        "configured": !base_url.is_empty() && !model.is_empty(),
        "base_url": base_url,
        "model": model,
        "has_key": core.secrets.get(KEY_NAME).is_some(),
    }))
}

fn op_provider_set_key(core: &Arc<Core>, input: Value) -> OpResult {
    let input: KeyInput = parse(input)?;
    if input.key.trim().is_empty() {
        return Err(OpError::invalid("The key is empty"));
    }
    core.secrets
        .set(KEY_NAME, input.key.trim())
        .map_err(|e| OpError::internal(format!("The credential store refused the key: {e}")))?;
    core.emit("provider.changed", json!({}));
    Ok(json!({ "has_key": true }))
}

fn op_provider_clear_key(core: &Arc<Core>, _input: Value) -> OpResult {
    core.secrets.delete(KEY_NAME).map_err(OpError::internal)?;
    core.emit("provider.changed", json!({}));
    Ok(json!({ "has_key": false }))
}

/// Asks the endpoint for its model list. Reports what happened; never a false success.
fn op_provider_test(core: &Arc<Core>, _input: Value) -> OpResult {
    let (base_url, model) = provider_config(core)?;
    if base_url.is_empty() {
        return Ok(json!({ "ok": false, "message": "No address is set." }));
    }
    let client = OpenAiCompatible::new(&base_url, &model, core.secrets.get(KEY_NAME));
    match tauri::async_runtime::block_on(client.models()) {
        Ok(models) => {
            let known = models.contains(&model);
            let message = if model.is_empty() {
                "Connected. Choose a model.".to_string()
            } else if known || models.is_empty() {
                "Connected.".to_string()
            } else {
                format!("Connected, but the endpoint does not list the model {model}.")
            };
            Ok(json!({ "ok": true, "message": message, "models": models, "model_listed": known }))
        }
        Err(ProviderError::Unavailable(m)) | Err(ProviderError::Rejected(m)) => {
            Ok(json!({ "ok": false, "message": m }))
        }
        Err(ProviderError::Cancelled) => Ok(json!({ "ok": false, "message": "Cancelled." })),
    }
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
    let provider = resolve_provider(core).map_err(|m| OpError::new("provider_unavailable", m))?;
    let now_local = chrono::Local::now().format("%A %Y-%m-%d %H:%M").to_string();
    let system = crate::persona::system_prompt(&input.persona, false, &now_local, "");
    let request = ChatRequest {
        messages: vec![
            json!({ "role": "system", "content": system }),
            json!({ "role": "user", "content": input.text }),
        ],
        tools: vec![],
    };
    let mut filter = MoodFilter::default();
    let mut text = String::new();
    let outcome = {
        let mut on_text = |chunk: &str| text.push_str(&filter.push(chunk));
        tauri::async_runtime::block_on(provider.stream(
            request,
            &mut on_text,
            CancellationToken::new(),
        ))
    };
    match outcome {
        Ok(_) => {
            text.push_str(&filter.finish());
            Ok(json!({ "text": text.trim() }))
        }
        Err(ProviderError::Unavailable(m)) => Err(OpError::new("provider_unavailable", m)),
        Err(ProviderError::Rejected(m)) => Err(OpError::new("provider_error", m)),
        Err(ProviderError::Cancelled) => Err(OpError::new("cancelled", "Cancelled.")),
    }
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
            "Model connection settings and whether a key is stored",
            Risk::Read,
            op_provider_status,
        ),
        OpDef::new(
            "provider.set_key",
            "Store the provider key in the credential store",
            Risk::Write,
            op_provider_set_key,
        ),
        OpDef::new(
            "provider.clear_key",
            "Remove the stored provider key",
            Risk::Write,
            op_provider_clear_key,
        ),
        OpDef::new(
            "provider.test",
            "Check the model connection",
            Risk::Read,
            op_provider_test,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use provider::StubProvider;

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
        let stub = Arc::new(StubProvider::replying(vec![StubProvider::text(
            "[mood:happy] Good morning!",
        )]));
        *core.provider_override.lock().unwrap() = Some(stub.clone());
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
        *core.provider_override.lock().unwrap() = Some(Arc::new(StubProvider {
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
        let stub = Arc::new(StubProvider::replying(vec![
            StubProvider::text("one"),
            StubProvider::text("two"),
        ]));
        *core.provider_override.lock().unwrap() = Some(stub.clone());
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
        let stub = Arc::new(StubProvider::replying(vec![
            StubProvider::call("settings_set", json!({ "key": "persona", "value": {} })),
            StubProvider::text("I cannot do that."),
        ]));
        *core.provider_override.lock().unwrap() = Some(stub.clone());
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

    #[test]
    fn provider_key_goes_to_the_secret_store_only() {
        let (core, _, _dir) = core();
        ops::execute(&core, "provider.set_key", json!({ "key": "sk-test-value" })).unwrap();
        let status = ops::execute(&core, "provider.status", Value::Null).unwrap();
        assert_eq!(status["has_key"], true);
        assert!(!status.to_string().contains("sk-test-value"));
        let stored: i64 = core
            .db()
            .query_row(
                "SELECT count(*) FROM settings WHERE value LIKE '%sk-test-value%'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(stored, 0);
    }
}
