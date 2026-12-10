//! Which operations the agent may be offered and how far it may act. A few optional parts
//! of the application are modules the user can switch off: the character is then not
//! offered their operations and the interface hides them. Everything else is always on.
//! The permission policy decides which offered operations need the user's approval.

use crate::core::{Core, OpError, OpResult, parse};
use crate::ops::{OpDef, Risk};
use crate::settings;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

pub struct Module {
    pub key: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    /// A part of another module: on only while that module is on as well.
    pub parent: Option<&'static str>,
}

/// Every module the user can switch. The interface maps these keys to what it shows.
pub const MODULES: &[Module] = &[
    Module {
        key: "personal",
        name: "Personal",
        summary: "Habits, the journal, goals and reviews.",
        parent: None,
    },
    Module {
        key: "wellbeing",
        name: "Wellbeing tracking",
        summary: "Check-ins on sleep, mood, energy and stress, and what helped.",
        parent: Some("personal"),
    },
    Module {
        key: "activity",
        name: "Activity history",
        summary: "Records which application and window are in front, so the character can tell what you were doing and suggest breaks. Never screen content.",
        parent: None,
    },
];

/// The module an operation belongs to, by the prefix of its name. `None`: always on.
pub fn module_of(op_name: &str) -> Option<&'static str> {
    Some(match op_name.split('.').next().unwrap_or("") {
        "habit" | "journal" | "goal" | "review" => "personal",
        "checkin" | "outcome" => "wellbeing",
        "activity" => "activity",
        _ => return None,
    })
}

fn own_switch(core: &Core, module: &str) -> bool {
    settings::get(core, "modules")
        .ok()
        .and_then(|s| s[module].as_bool())
        .unwrap_or(true)
}

/// Whether a module is on: its own switch, and the switch of the module it belongs to.
/// A key that names no module is always on.
pub fn module_enabled(core: &Core, module: &str) -> bool {
    let Some(m) = MODULES.iter().find(|m| m.key == module) else {
        return true;
    };
    own_switch(core, module) && m.parent.is_none_or(|parent| module_enabled(core, parent))
}

/// Whether the agent is offered this operation at all.
pub fn available(core: &Core, op: &OpDef) -> bool {
    module_of(op.name).is_none_or(|module| module_enabled(core, module))
}

/// The character cannot change what belongs to a module that is off, also not through an
/// approval given before it was switched off. The user can: the records are theirs, and
/// a page or shortcut that still reaches them may change them.
pub fn check_module(core: &Core, op: &OpDef) -> Result<(), OpError> {
    if op.risk == Risk::Read || crate::ops::caller_thread().is_none() {
        return Ok(());
    }
    match module_of(op.name) {
        Some(key) if !module_enabled(core, key) => Err(module_off(key)),
        _ => Ok(()),
    }
}

/// The refusal for a module that is off, naming it.
pub fn module_off(key: &str) -> OpError {
    let name = MODULES
        .iter()
        .find(|m| m.key == key)
        .map_or(key, |m| m.name);
    OpError::new(
        "module_off",
        format!("{name} is turned off. Turn it on in Configuration, Modules."),
    )
}

fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(Value::Array(
        MODULES
            .iter()
            .map(|m| {
                json!({
                    "key": m.key, "name": m.name, "summary": m.summary, "parent": m.parent,
                    "enabled": module_enabled(core, m.key), "own": own_switch(core, m.key),
                })
            })
            .collect(),
    ))
}

#[derive(Deserialize)]
struct SetInput {
    module: String,
    enabled: bool,
}

/// Switches one module. Turning on a part also turns on the module it belongs to; turning
/// a module off leaves its parts' own switches as they are, for when it comes back.
/// Returns every module whose state changed.
fn op_set(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SetInput = parse(input)?;
    let Some(module) = MODULES.iter().find(|m| m.key == input.module) else {
        return Err(OpError::invalid(format!("unknown module {}", input.module)));
    };
    let mut targets = vec![module.key];
    if input.enabled
        && let Some(parent) = module.parent
    {
        targets.push(parent);
    }
    let before: Vec<bool> = MODULES
        .iter()
        .map(|m| module_enabled(core, m.key))
        .collect();
    let patch: serde_json::Map<String, Value> = targets
        .iter()
        .map(|key| (key.to_string(), Value::Bool(input.enabled)))
        .collect();
    settings::patch(core, "modules", &Value::Object(patch))?;
    let changed: Vec<&str> = MODULES
        .iter()
        .zip(before)
        .filter(|(m, was)| module_enabled(core, m.key) != *was)
        .map(|(m, _)| m.key)
        .collect();
    core.wake_scheduler();
    Ok(json!({ "changed": changed }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "modules.list",
            "List the modules and whether each is on",
            Risk::Read,
            op_list,
        ),
        OpDef::new(
            "modules.set",
            "Switch a module on or off",
            Risk::Write,
            op_set,
        ),
    ]
}

pub enum Gate {
    Allow,
    NeedsApproval,
    Refuse(&'static str),
}

/// What the permission policy says about the agent running this operation.
pub fn gate(core: &Core, op: &OpDef) -> Gate {
    let mode = settings::get(core, "permissions")
        .ok()
        .and_then(|p| p["agent_actions"].as_str().map(str::to_string))
        .unwrap_or_else(|| "ask_consequential".into());
    match (op.risk, mode.as_str()) {
        (Risk::Read, _) => Gate::Allow,
        (_, "read_only") => Gate::Refuse(
            "The user has set the character to read-only: it may look things up but not change anything. They can do this themselves in the application, or change the setting in Permissions.",
        ),
        (Risk::Write, "ask_all") | (Risk::Confirm, _) => Gate::NeedsApproval,
        (Risk::Write, _) => Gate::Allow,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::find;
    use serde_json::json;

    fn has(core: &Core, name: &str) -> bool {
        crate::agent::tool_definitions(core)
            .iter()
            .any(|t| t["function"]["name"] == name)
    }

    #[test]
    fn a_disabled_module_is_not_offered_to_the_agent() {
        let (core, _, _dir) = core();
        assert!(
            has(&core, "habit_log") && has(&core, "checkin_record") && has(&core, "task_create")
        );
        settings::patch(&core, "modules", &json!({ "wellbeing": false })).unwrap();
        assert!(has(&core, "habit_log") && !has(&core, "checkin_record"));
        settings::patch(&core, "modules", &json!({ "personal": false })).unwrap();
        assert!(!has(&core, "habit_log") && !has(&core, "journal_write"));
        assert!(has(&core, "task_create") && has(&core, "memory_search"));
    }

    #[test]
    fn a_part_is_off_with_its_module_and_comes_back_with_it() {
        let (core, _, _dir) = core();
        let set = |module: &str, enabled: bool| {
            crate::ops::execute(
                &core,
                "modules.set",
                json!({ "module": module, "enabled": enabled }),
            )
            .unwrap()
        };
        let out = set("personal", false);
        assert_eq!(out["changed"], json!(["personal", "wellbeing"]));
        assert!(!module_enabled(&core, "wellbeing"));
        set("personal", true);
        assert!(module_enabled(&core, "wellbeing"));
        // Turning the part on brings back the module it belongs to.
        set("wellbeing", false);
        set("personal", false);
        let out = set("wellbeing", true);
        assert_eq!(out["changed"], json!(["personal", "wellbeing"]));
    }

    #[test]
    fn the_user_may_change_records_of_a_module_that_is_off_and_the_character_may_not() {
        let (core, _, _dir) = core();
        settings::patch(&core, "modules", &json!({ "personal": false })).unwrap();
        let entry = json!({ "body": "A quiet day." });
        crate::ops::execute(&core, "journal.save", entry.clone()).unwrap();
        let thread = crate::conversation::create_thread(&core.db(), "A chat").unwrap();
        let err =
            crate::ops::execute_for_thread(&core, &thread, "journal.save", entry).unwrap_err();
        assert_eq!(err.code, "module_off");
    }

    /// Membership comes from the name's prefix, so a new operation with a new prefix
    /// would silently escape every switch. Each prefix is therefore listed here, either
    /// under a module or as deliberately always available.
    #[test]
    fn every_operation_prefix_is_under_a_module_or_listed_as_always_available() {
        const ALWAYS: &[&str] = &[
            "settings",
            "modules",
            "thread",
            "conversation",
            "persona",
            "agent",
            "provider",
            "approval",
            "presentation",
            "character",
            "shell",
            "backup",
            "restore",
            "diagnostics",
            "job",
            "voice",
            "notification",
            "quiet",
            "surface",
            "memory",
            "topic",
            "exclusion",
            "task",
            "focus",
            "reminder",
            "plan",
            "shortcut",
            "automation",
            "history",
            "trace",
        ];
        for op in crate::ops::registry() {
            let prefix = op.name.split('.').next().unwrap();
            match module_of(op.name) {
                Some(key) => assert!(MODULES.iter().any(|m| m.key == key), "{}", op.name),
                None => assert!(
                    ALWAYS.contains(&prefix),
                    "{} is under no module: map its prefix in module_of, or list it here",
                    op.name
                ),
            }
        }
    }

    #[test]
    fn the_permission_policy_gates_by_risk() {
        let (core, _, _dir) = core();
        let (read, write, confirm) = (
            find("task.list").unwrap(),
            find("task.create").unwrap(),
            find("task.delete").unwrap(),
        );
        assert!(matches!(gate(&core, read), Gate::Allow));
        assert!(matches!(gate(&core, write), Gate::Allow));
        assert!(matches!(gate(&core, confirm), Gate::NeedsApproval));
        settings::patch(&core, "permissions", &json!({ "agent_actions": "ask_all" })).unwrap();
        assert!(matches!(gate(&core, write), Gate::NeedsApproval));
        settings::patch(
            &core,
            "permissions",
            &json!({ "agent_actions": "read_only" }),
        )
        .unwrap();
        assert!(matches!(gate(&core, read), Gate::Allow));
        assert!(matches!(gate(&core, write), Gate::Refuse(_)));
        assert!(matches!(gate(&core, confirm), Gate::Refuse(_)));
    }
}
