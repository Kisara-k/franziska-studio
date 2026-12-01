//! Approval of one consequential agent action. An approval is bound to the exact operation,
//! its input and the state of its target when it was asked for. It is consumed by the
//! decision, expires on its own, and is checked against the target again before the
//! operation runs: if the target changed in the meantime, it authorizes nothing.

use crate::core::{Core, OpError, OpResult, new_id, parse};
use crate::ops::{OpDef, Risk};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

/// How long a request for approval stays valid.
pub const EXPIRY: std::time::Duration = std::time::Duration::from_secs(300);

pub struct Approval {
    pub id: String,
    pub summary: String,
    /// What the target looked like when approval was asked.
    target: Option<Value>,
    receiver: Mutex<Option<oneshot::Receiver<bool>>>,
}

fn describe(op: &OpDef, input: &Value, target: &Option<Value>) -> String {
    let mut text = op
        .description
        .split('.')
        .next()
        .unwrap_or(op.description)
        .split(" (")
        .next()
        .unwrap_or(op.description)
        // Descriptions are written for the character; this text is read by the user.
        .replace("the user's", "your")
        .replace(" for the user", " for you");
    if let Some(items) = input["tasks"].as_array() {
        let titles: Vec<&str> = items.iter().filter_map(|t| t["title"].as_str()).collect();
        text = format!("Save {} tasks: {}", titles.len(), titles.join("; "));
    } else if let Some(Value::Object(fields)) = target
        && let Some(name) = fields.get("name")
    {
        text.push_str(&format!(": {}", name.as_str().unwrap_or("")));
    } else if let Some(body) = input["body"].as_str() {
        let excerpt: String = body.chars().take(140).collect();
        text.push_str(&format!(": \"{excerpt}\""));
    } else if input.as_object().is_some_and(|o| !o.is_empty()) {
        text.push_str(&format!(" ({input})"));
    }
    text
}

pub fn request(
    core: &Core,
    thread_id: &str,
    op: &OpDef,
    input: &Value,
) -> Result<Approval, OpError> {
    // A target that does not exist, or input the operation would refuse anyway, cannot be
    // approved; the agent gets the reason instead and the user is not asked.
    let target = match op.target {
        Some(snapshot) => Some(snapshot(core, input)?),
        None => None,
    };
    let id = new_id();
    let (sender, receiver) = oneshot::channel();
    core.approvals.lock().unwrap().insert(id.clone(), sender);
    let summary = describe(op, input, &target);
    core.emit(
        "approval.requested",
        json!({ "id": id, "thread_id": thread_id, "op": op.name, "input": input, "summary": summary }),
    );
    Ok(Approval {
        id,
        summary,
        target,
        receiver: Mutex::new(Some(receiver)),
    })
}

/// Waits for the decision. Anything but an explicit approval authorizes nothing.
pub async fn wait(
    core: &Core,
    approval: &Approval,
    cancel: &CancellationToken,
) -> Result<(), String> {
    let receiver = approval.receiver.lock().unwrap().take();
    let Some(receiver) = receiver else {
        return Err("This approval was already used.".into());
    };
    let outcome = tokio::select! {
        _ = cancel.cancelled() => Err("The request was cancelled before a decision.".to_string()),
        _ = tokio::time::sleep(EXPIRY) => Err("The approval request expired without a decision.".to_string()),
        decision = receiver => match decision {
            Ok(true) => Ok(()),
            Ok(false) => Err("The user declined.".to_string()),
            Err(_) => Err("The approval was withdrawn.".to_string()),
        },
    };
    core.approvals.lock().unwrap().remove(&approval.id);
    core.emit(
        "approval.closed",
        json!({ "id": approval.id, "approved": outcome.is_ok() }),
    );
    outcome
}

/// Checks, immediately before execution, that what was approved is still what would
/// happen. A changed or vanished target needs a fresh approval.
pub fn revalidate(
    core: &Core,
    approval: &Approval,
    op: &OpDef,
    input: &Value,
) -> Result<(), String> {
    let Some(snapshot) = op.target else {
        return Ok(());
    };
    match snapshot(core, input) {
        Ok(now) if Some(&now) == approval.target.as_ref() => Ok(()),
        Ok(_) => Err("The item changed after the approval was given, so the approval no longer applies. Nothing was done; ask again if it is still wanted.".into()),
        Err(e) => Err(format!("{} Nothing was done.", e.message)),
    }
}

#[derive(Deserialize)]
struct DecideInput {
    id: String,
    approve: bool,
}

fn op_decide(core: &Arc<Core>, input: Value) -> OpResult {
    let input: DecideInput = parse(input)?;
    let sender = core.approvals.lock().unwrap().remove(&input.id);
    match sender {
        Some(sender) => {
            let _ = sender.send(input.approve);
            Ok(json!({ "decided": true, "approved": input.approve }))
        }
        None => Err(OpError::conflict(
            "This approval has expired or was already used.",
        )),
    }
}

fn op_pending(core: &Arc<Core>, _input: Value) -> OpResult {
    let ids: Vec<String> = core.approvals.lock().unwrap().keys().cloned().collect();
    Ok(json!(ids))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "approval.decide",
            "Approve or decline one requested action",
            Risk::Write,
            op_decide,
        ),
        OpDef::new(
            "approval.pending",
            "Approvals awaiting a decision",
            Risk::Read,
            op_pending,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::{execute, find};

    #[test]
    fn approval_is_single_use_and_decline_authorizes_nothing() {
        let (core, _, _dir) = core();
        let op = find("thread.delete").unwrap();
        let cancel = CancellationToken::new();

        let a = request(&core, "t", op, &json!({ "id": "x" })).unwrap();
        execute(
            &core,
            "approval.decide",
            json!({ "id": a.id, "approve": true }),
        )
        .unwrap();
        assert!(tauri::async_runtime::block_on(wait(&core, &a, &cancel)).is_ok());
        // Reuse is rejected both by the decision operation and by waiting again.
        assert!(
            execute(
                &core,
                "approval.decide",
                json!({ "id": a.id, "approve": true })
            )
            .is_err()
        );
        assert!(tauri::async_runtime::block_on(wait(&core, &a, &cancel)).is_err());

        let b = request(&core, "t", op, &json!({ "id": "x" })).unwrap();
        execute(
            &core,
            "approval.decide",
            json!({ "id": b.id, "approve": false }),
        )
        .unwrap();
        assert!(tauri::async_runtime::block_on(wait(&core, &b, &cancel)).is_err());
    }

    #[test]
    fn cancelling_the_request_withdraws_the_approval() {
        let (core, _, _dir) = core();
        let op = find("thread.delete").unwrap();
        let cancel = CancellationToken::new();
        let a = request(&core, "t", op, &json!({})).unwrap();
        cancel.cancel();
        assert!(tauri::async_runtime::block_on(wait(&core, &a, &cancel)).is_err());
        assert!(
            execute(
                &core,
                "approval.decide",
                json!({ "id": a.id, "approve": true })
            )
            .is_err()
        );
    }

    #[test]
    fn an_approval_names_its_target_and_lapses_when_the_target_changes() {
        let (core, _, _dir) = core();
        let op = find("task.delete").unwrap();
        let task = execute(&core, "task.create", json!({ "title": "Old notes" })).unwrap();
        let input = json!({ "id": task["id"] });
        let a = request(&core, "t", op, &input).unwrap();
        assert!(a.summary.contains("Old notes"), "{}", a.summary);
        assert!(revalidate(&core, &a, op, &input).is_ok());
        // The task is edited between approval and execution.
        std::thread::sleep(std::time::Duration::from_millis(3));
        execute(
            &core,
            "task.update",
            json!({ "id": task["id"], "title": "Important notes" }),
        )
        .unwrap();
        assert!(revalidate(&core, &a, op, &input).is_err());
        // An approval cannot even be requested for something that does not exist.
        assert!(request(&core, "t", op, &json!({ "id": "missing" })).is_err());
    }
}
