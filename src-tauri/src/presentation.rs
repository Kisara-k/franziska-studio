//! Presentation state: what the character is doing right now, derived from the actual
//! interaction. Text, the character surface and voice all read this one state.

use crate::core::{Core, OpResult};
use crate::ops::{OpDef, Risk};
use serde::Serialize;
use serde_json::{Value, json};
use std::sync::Arc;

pub const MODES: &[&str] = &["idle", "listening", "thinking", "speaking"];
pub const EXPRESSIONS: &[&str] = &["neutral", "happy", "sad", "surprised", "angry", "relaxed"];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct State {
    pub mode: String,
    pub expression: String,
}

impl Default for State {
    fn default() -> Self {
        State {
            mode: "idle".into(),
            expression: "neutral".into(),
        }
    }
}

/// Changes the given parts and publishes the state when something actually changed.
pub fn set(core: &Core, mode: Option<&str>, expression: Option<&str>) {
    let snapshot = {
        let mut state = core.presentation.lock().unwrap();
        let before = state.clone();
        if let Some(mode) = mode.filter(|m| MODES.contains(m)) {
            state.mode = mode.to_string();
        }
        if let Some(expression) = expression.filter(|e| EXPRESSIONS.contains(e)) {
            state.expression = expression.to_string();
        }
        if *state == before {
            return;
        }
        state.clone()
    };
    core.emit("presentation.changed", json!(snapshot));
}

fn op_get(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(json!(core.presentation.lock().unwrap().clone()))
}

pub fn ops() -> Vec<OpDef> {
    vec![OpDef::new(
        "presentation.get",
        "Read what the character is doing now",
        Risk::Read,
        op_get,
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;

    #[test]
    fn publishes_only_real_changes_and_ignores_unknown_values() {
        let (core, events, _dir) = core();
        set(&core, Some("thinking"), None);
        set(&core, Some("thinking"), None);
        set(&core, Some("dancing"), Some("smug"));
        assert_eq!(events.lock().unwrap().len(), 1);
        assert_eq!(core.presentation.lock().unwrap().mode, "thinking");
    }
}
