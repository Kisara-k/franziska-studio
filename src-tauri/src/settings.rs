//! Settings: one JSON value per known key, with defaults in code.

use crate::core::{Core, OpError, OpResult, now, parse};
use crate::ops::{OpDef, Risk};
use rusqlite::OptionalExtension;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

/// Every setting the application knows, with its default. An unknown key is rejected.
pub fn defaults() -> Vec<(&'static str, Value)> {
    vec![
        (
            "general",
            json!({ "close_to_tray": true, "show_window_on_start": true }),
        ),
        (
            "persona",
            json!({
                "name": "Franziska",
                "style": "warm",
                "custom_style": "",
                "support": "balanced",
                "initiative": "low",
                "plain": false
            }),
        ),
        (
            "character",
            json!({
                "visible": true, "pack": "builtin", "x": null, "y": null, "scale": 1.0,
                "framing": "full", "follow_cursor": true, "fps": 30,
                "orb": "with", "orb_intensity": 1.0, "orb_motion": "system"
            }),
        ),
        ("provider", json!({ "base_url": "", "model": "" })),
        (
            "notifications",
            json!({
                "enabled": true, "focus": true, "reminders": true, "habits": true,
                "quiet": false, "quiet_schedule": false, "quiet_from": "22:00", "quiet_to": "07:00",
                "quiet_allows_requested": true, "missed_policy": "notify", "character_comment": false,
                "automations": true
            }),
        ),
        (
            "modules",
            json!({
                "memory": true, "tasks": true, "focus": true, "reminders": true, "planner": true,
                "habits": true, "wellbeing": true, "journal": true, "goals": true, "reviews": true,
                "activity": true, "shortcuts": true, "automations": true
            }),
        ),
        (
            "permissions",
            json!({
                "agent_actions": "ask_consequential", "activity_context": false,
                "unattended_actions": true
            }),
        ),
        (
            "planner",
            json!({ "day_start": "09:00", "day_end": "18:00" }),
        ),
        (
            "widgets",
            json!({ "timer": false, "next": false, "habits": false }),
        ),
        (
            "shortcuts",
            json!({ "wheel_hotkey": "Ctrl+Alt+Space", "quick_hotkey": "Ctrl+Shift+Space" }),
        ),
        (
            "memory",
            json!({
                "new_chats_update": true, "background_learning": true,
                "learn_window": false, "learn_from": "22:00", "learn_to": "07:00"
            }),
        ),
        ("surfaces", json!({ "positions": {} })),
        ("activity", json!({ "paused": false })),
        (
            "voice",
            json!({
                "input_enabled": true, "output_enabled": true, "speak": "voice",
                "voice": 1, "speed": 1.0, "auto_stop": true
            }),
        ),
        (
            "restore",
            json!({ "review_pending": false, "kept_file": null }),
        ),
    ]
}

pub fn default_for(key: &str) -> Option<Value> {
    defaults()
        .into_iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| v)
}

/// Stored value merged over the default, so a setting added later has its default.
pub fn get(core: &Core, key: &str) -> Result<Value, OpError> {
    let default =
        default_for(key).ok_or_else(|| OpError::invalid(format!("unknown setting {key}")))?;
    let stored: Option<String> = core
        .db()
        .query_row("SELECT value FROM settings WHERE key = ?1", [key], |r| {
            r.get(0)
        })
        .optional()?;
    let mut value = default;
    if let Some(text) = stored
        && let Ok(Value::Object(saved)) = serde_json::from_str::<Value>(&text)
        && let Value::Object(target) = &mut value
    {
        for (k, v) in saved {
            target.insert(k, v);
        }
    }
    Ok(value)
}

/// Merges `patch` into the setting and stores it. Returns the new value.
pub fn patch(core: &Core, key: &str, patch: &Value) -> Result<Value, OpError> {
    let mut value = get(core, key)?;
    let (Value::Object(target), Value::Object(changes)) = (&mut value, patch) else {
        return Err(OpError::invalid(
            "a setting is changed with an object of fields",
        ));
    };
    for (k, v) in changes {
        if !target.contains_key(k) {
            return Err(OpError::invalid(format!(
                "unknown field {k} in setting {key}"
            )));
        }
        target.insert(k.clone(), v.clone());
    }
    core.db().execute(
        "INSERT INTO settings(key, value, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
        (key, value.to_string(), now()),
    )?;
    core.emit("settings.changed", json!({ "key": key, "value": value }));
    Ok(value)
}

#[derive(Deserialize)]
struct KeyInput {
    key: String,
}

#[derive(Deserialize)]
struct SetInput {
    key: String,
    value: Value,
}

fn op_get(core: &Arc<Core>, input: Value) -> OpResult {
    let input: KeyInput = parse(input)?;
    get(core, &input.key)
}

fn op_set(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SetInput = parse(input)?;
    patch(core, &input.key, &input.value)
}

fn op_all(core: &Arc<Core>, _input: Value) -> OpResult {
    let mut all = serde_json::Map::new();
    for (key, _) in defaults() {
        all.insert(key.to_string(), get(core, key)?);
    }
    Ok(Value::Object(all))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new("settings.get", "Read one setting", Risk::Read, op_get),
        OpDef::new("settings.all", "Read all settings", Risk::Read, op_all),
        OpDef::new(
            "settings.set",
            "Change fields of one setting",
            Risk::Write,
            op_set,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;

    #[test]
    fn defaults_then_patch_persist_and_emit() {
        let (core, events, _dir) = core();
        assert_eq!(get(&core, "persona").unwrap()["style"], "warm");
        patch(&core, "persona", &json!({ "style": "dry" })).unwrap();
        let persona = get(&core, "persona").unwrap();
        assert_eq!(persona["style"], "dry");
        assert_eq!(persona["support"], "balanced");
        assert_eq!(events.lock().unwrap()[0].0, "settings.changed");
    }

    #[test]
    fn unknown_key_or_field_is_rejected() {
        let (core, _, _dir) = core();
        assert!(get(&core, "nope").is_err());
        assert!(patch(&core, "persona", &json!({ "permissions": "all" })).is_err());
    }
}
