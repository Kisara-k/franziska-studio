//! A look into recent replies (R18): what the character was given and the operations it ran.
//! Kept in memory only, for the last few replies: nothing is written to disk and all of it
//! is gone after a restart. Not offered to the character.

use crate::core::{Core, OpError, OpResult, now, parse};
use crate::ops::{OpDef, Risk};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

/// How many replies are kept.
pub const KEPT: usize = 20;

pub struct Trace {
    pub thread_id: String,
    /// The reply's own message: there is one trace per reply.
    pub message_id: String,
    pub at: String,
    /// `running` until the reply ends as `complete`, `failed` or `cancelled`.
    pub status: String,
    /// The messages of the first request, as sent.
    pub messages: Vec<Value>,
    /// Names of the tools the model was offered.
    pub tools: Vec<String>,
    pub operations: Vec<Value>,
}

/// Records what a reply is about to be given, dropping the oldest beyond `KEPT`.
pub fn begin(core: &Core, thread_id: &str, message_id: &str, messages: &[Value], tools: &[Value]) {
    let mut traces = core.traces.lock().unwrap();
    traces.push_back(Trace {
        thread_id: thread_id.to_string(),
        message_id: message_id.to_string(),
        at: now(),
        status: "running".to_string(),
        messages: messages.to_vec(),
        tools: tools
            .iter()
            .filter_map(|t| t["function"]["name"].as_str().map(str::to_string))
            .collect(),
        operations: Vec::new(),
    });
    while traces.len() > KEPT {
        traces.pop_front();
    }
}

/// Adds an operation the reply ran, with what it was asked and what it actually returned.
pub fn operation(core: &Core, message_id: &str, tool: &str, arguments: &str, result: &Value) {
    let mut traces = core.traces.lock().unwrap();
    if let Some(trace) = traces.iter_mut().find(|t| t.message_id == message_id) {
        let input = serde_json::from_str::<Value>(arguments).unwrap_or_else(|_| json!(arguments));
        trace
            .operations
            .push(json!({ "tool": tool, "input": input, "result": result }));
    }
}

pub fn finish(core: &Core, message_id: &str, status: &str) {
    let mut traces = core.traces.lock().unwrap();
    if let Some(trace) = traces.iter_mut().find(|t| t.message_id == message_id) {
        trace.status = status.to_string();
    }
}

/// A deleted conversation takes the look into its replies with it.
pub fn forget_thread(core: &Core, thread_id: &str) {
    core.traces
        .lock()
        .unwrap()
        .retain(|t| t.thread_id != thread_id);
}

/// The kept replies, newest first, without their prompts.
fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let mut list: Vec<Value> = core
        .traces
        .lock()
        .unwrap()
        .iter()
        .rev()
        .map(|t| {
            json!({
                "thread_id": t.thread_id, "message_id": t.message_id, "at": t.at,
                "status": t.status, "operations": t.operations.len(),
            })
        })
        .collect();
    let conn = core.db();
    for item in &mut list {
        let title: Option<String> = conn
            .query_row(
                "SELECT title FROM threads WHERE id = ?1",
                [item["thread_id"].as_str()],
                |r| r.get(0),
            )
            .ok();
        item["thread_title"] = json!(title);
    }
    Ok(json!(list))
}

#[derive(Deserialize)]
struct GetInput {
    message_id: String,
}

fn op_get(core: &Arc<Core>, input: Value) -> OpResult {
    let input: GetInput = parse(input)?;
    let traces = core.traces.lock().unwrap();
    let trace = traces
        .iter()
        .find(|t| t.message_id == input.message_id)
        .ok_or_else(|| OpError::not_found("The look into that reply"))?;
    Ok(json!({
        "thread_id": trace.thread_id, "message_id": trace.message_id, "at": trace.at,
        "status": trace.status, "messages": trace.messages, "tools": trace.tools,
        "operations": trace.operations,
    }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "trace.list",
            "Recent replies that can be looked into",
            Risk::Read,
            op_list,
        ),
        OpDef::new(
            "trace.get",
            "What a recent reply was given and the operations it ran",
            Risk::Read,
            op_get,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_trace_operation_is_offered_to_the_character() {
        assert!(ops().iter().all(|op| op.tool.is_none()));
    }

    #[test]
    fn only_the_newest_replies_are_kept() {
        let (core, _, _dir) = crate::core::testing::core();
        for i in 0..KEPT + 5 {
            begin(
                &core,
                "t",
                &format!("m{i}"),
                &[json!({ "role": "system" })],
                &[],
            );
        }
        let list = crate::ops::execute(&core, "trace.list", Value::Null).unwrap();
        let list = list.as_array().unwrap();
        assert_eq!(list.len(), KEPT);
        assert_eq!(list[0]["message_id"], format!("m{}", KEPT + 4));
        let gone = crate::ops::execute(&core, "trace.get", json!({ "message_id": "m0" }));
        assert_eq!(gone.unwrap_err().code, "not_found");
    }
}
