//! The one operation path. Every state change and query, from any window, the tray, a
//! shortcut or the agent, is a named operation in this registry.

use crate::core::{Core, OpError, OpResult};
use serde::Serialize;
use serde_json::Value;
use std::sync::{Arc, OnceLock};

/// Static risk class of an operation. It decides what the agent may do unasked.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Risk {
    /// Reads state only.
    Read,
    /// Changes state in a way the user can see and reverse.
    Write,
    /// Consequential or destructive: the agent needs an approval bound to the exact call.
    Confirm,
}

/// Describes the target of a call as it is now: its `name` and whatever would make an
/// earlier approval stale if it changed.
pub type TargetFn = fn(&Core, &Value) -> Result<Value, OpError>;

pub struct OpDef {
    pub name: &'static str,
    pub description: &'static str,
    pub risk: Risk,
    /// JSON schema of the input when the operation is offered to the agent as a tool.
    pub tool: Option<fn() -> Value>,
    /// Describes the target of a consequential call; an approval is bound to it.
    pub target: Option<TargetFn>,
    pub handler: fn(&Arc<Core>, Value) -> OpResult,
}

impl OpDef {
    pub const fn new(
        name: &'static str,
        description: &'static str,
        risk: Risk,
        handler: fn(&Arc<Core>, Value) -> OpResult,
    ) -> Self {
        OpDef {
            name,
            description,
            risk,
            tool: None,
            target: None,
            handler,
        }
    }
    pub const fn tool(mut self, schema: fn() -> Value) -> Self {
        self.tool = Some(schema);
        self
    }
    pub const fn target(mut self, snapshot: TargetFn) -> Self {
        self.target = Some(snapshot);
        self
    }
}

pub fn registry() -> &'static [OpDef] {
    static REGISTRY: OnceLock<Vec<OpDef>> = OnceLock::new();
    REGISTRY.get_or_init(|| {
        let mut all = Vec::new();
        all.extend(crate::settings::ops());
        all.extend(crate::capability::ops());
        all.extend(crate::conversation::ops());
        all.extend(crate::agent::ops());
        all.extend(crate::presentation::ops());
        all.extend(crate::character::ops());
        all.extend(crate::system::ops());
        all.extend(crate::theme::ops());
        all.extend(crate::jobs::ops());
        all.extend(crate::voice::ops());
        all.extend(crate::memory::ops());
        all.extend(crate::learn::ops());
        all.extend(crate::history::ops());
        all.extend(crate::trace::ops());
        all.extend(crate::extensions::ops());
        all
    })
}

thread_local! {
    /// The conversation an agent-initiated operation belongs to, set while it executes.
    static CALLER_THREAD: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// The conversation the running operation was proposed in, when the agent proposed it.
pub fn caller_thread() -> Option<String> {
    CALLER_THREAD.with(|c| c.borrow().clone())
}

/// Executes an operation on behalf of the agent, recording which conversation asked.
pub fn execute_for_thread(core: &Arc<Core>, thread_id: &str, name: &str, input: Value) -> OpResult {
    CALLER_THREAD.with(|c| *c.borrow_mut() = Some(thread_id.to_string()));
    let result = execute(core, name, input);
    CALLER_THREAD.with(|c| *c.borrow_mut() = None);
    result
}

pub fn find(name: &str) -> Option<&'static OpDef> {
    registry().iter().find(|op| op.name == name)
}

pub fn execute(core: &Arc<Core>, name: &str, input: Value) -> OpResult {
    let op = find(name).ok_or_else(|| OpError::new("unknown_operation", name.to_string()))?;
    crate::capability::check_module(core, op)?;
    let result = (op.handler)(core, input);
    // A rule that waits for something the user does is looked at right after a change,
    // not at the scheduler's next wake-up. One atomic read when no such rule exists.
    if op.risk != Risk::Read
        && result.is_ok()
        && core.event_rules.load(std::sync::atomic::Ordering::Relaxed)
    {
        core.wake_scheduler();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn operation_names_are_unique_and_tools_have_object_schemas() {
        let mut seen = HashSet::new();
        for op in registry() {
            assert!(seen.insert(op.name), "duplicate operation {}", op.name);
            if let Some(schema) = op.tool {
                assert_eq!(schema()["type"], "object", "{} schema", op.name);
            }
        }
    }

    #[test]
    fn unknown_operation_is_an_error() {
        let (core, _, _dir) = crate::core::testing::core();
        let err = execute(&core, "no.such", Value::Null).unwrap_err();
        assert_eq!(err.code, "unknown_operation");
    }
}
