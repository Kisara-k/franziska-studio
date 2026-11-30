//! Approval of one consequential agent action. An approval is bound to the exact operation
//! and input it was asked for and is consumed by the decision; it authorizes nothing else.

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
    receiver: Mutex<Option<oneshot::Receiver<bool>>>,
}

pub fn request(
    core: &Core,
    thread_id: &str,
    op: &OpDef,
    input: &Value,
) -> Result<Approval, OpError> {
    let id = new_id();
    let (sender, receiver) = oneshot::channel();
    core.approvals.lock().unwrap().insert(id.clone(), sender);
    let summary = format!("{}: {}", op.description, input);
    core.emit(
        "approval.requested",
        json!({ "id": id, "thread_id": thread_id, "op": op.name, "input": input, "summary": summary }),
    );
    Ok(Approval {
        id,
        summary,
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
}
