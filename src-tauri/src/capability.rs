//! Which operations the agent may be offered and how far it may act. Modules can be
//! switched off, which removes their operations from the agent; the permission policy
//! decides which of the remaining ones need the user's approval.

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
    /// Modules this one cannot work without.
    pub needs: &'static [&'static str],
}

/// Every module the user can switch. The interface maps these keys to what it shows.
pub const MODULES: &[Module] = &[
    Module {
        key: "memory",
        name: "Memory",
        summary: "Remembers what matters and recalls it in later conversations.",
        needs: &[],
    },
    Module {
        key: "tasks",
        name: "Tasks",
        summary: "Tasks and projects.",
        needs: &[],
    },
    Module {
        key: "focus",
        name: "Focus",
        summary: "Focus sessions and the timer.",
        needs: &[],
    },
    Module {
        key: "reminders",
        name: "Reminders",
        summary: "Reminders that come due at a time you set.",
        needs: &[],
    },
    Module {
        key: "planner",
        name: "Planner",
        summary: "Day and week plans built from your tasks.",
        needs: &["tasks"],
    },
    Module {
        key: "habits",
        name: "Habits",
        summary: "Routines, their recurrence and their reminders.",
        needs: &[],
    },
    Module {
        key: "wellbeing",
        name: "Wellbeing",
        summary: "Check-ins on sleep, mood, energy and stress.",
        needs: &[],
    },
    Module {
        key: "journal",
        name: "Journal",
        summary: "Reflections you choose to save.",
        needs: &[],
    },
    Module {
        key: "goals",
        name: "Goals",
        summary: "Goals and aspirations.",
        needs: &[],
    },
    Module {
        key: "reviews",
        name: "Reviews",
        summary: "Summaries of what the records show over time.",
        needs: &[],
    },
    Module {
        key: "activity",
        name: "Activity",
        summary: "Recent application activity, when you allow it.",
        needs: &[],
    },
    Module {
        key: "shortcuts",
        name: "Shortcuts",
        summary: "Key combinations and the shortcut wheel.",
        needs: &[],
    },
    Module {
        key: "automations",
        name: "Automations",
        summary: "Rules that act or suggest at a time or after an event.",
        needs: &[],
    },
];

/// The module an operation belongs to, by the prefix of its name.
pub fn module_of(op_name: &str) -> Option<&'static str> {
    Some(match op_name.split('.').next().unwrap_or("") {
        "task" => "tasks",
        "focus" => "focus",
        "reminder" => "reminders",
        "memory" | "topic" | "exclusion" => "memory",
        "plan" => "planner",
        "habit" => "habits",
        "checkin" | "outcome" => "wellbeing",
        "journal" => "journal",
        "goal" => "goals",
        "review" => "reviews",
        "activity" => "activity",
        "shortcut" => "shortcuts",
        "automation" => "automations",
        _ => return None,
    })
}

pub fn module_enabled(core: &Core, module: &str) -> bool {
    settings::get(core, "modules")
        .ok()
        .and_then(|m| m[module].as_bool())
        .unwrap_or(true)
}

/// Whether the agent is offered this operation at all.
pub fn available(core: &Core, op: &OpDef) -> bool {
    module_of(op.name).is_none_or(|module| module_enabled(core, module))
}

/// Refuses a change to a module that is switched off, whoever asks. Reading stays
/// possible, so a view that is still open shows what is there instead of failing.
pub fn check_module(core: &Core, op: &OpDef) -> Result<(), OpError> {
    if op.risk == Risk::Read {
        return Ok(());
    }
    match module_of(op.name) {
        Some(key) if !module_enabled(core, key) => {
            let name = MODULES
                .iter()
                .find(|m| m.key == key)
                .map_or(key, |m| m.name);
            Err(OpError::new(
                "module_off",
                format!("{name} is turned off. Turn it on in Configuration, Modules."),
            ))
        }
        _ => Ok(()),
    }
}

fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(Value::Array(
        MODULES
            .iter()
            .map(|m| {
                json!({
                    "key": m.key, "name": m.name, "summary": m.summary, "needs": m.needs,
                    "enabled": module_enabled(core, m.key),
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

/// Switches one module. Turning a module on also turns on what it needs; turning one off
/// also turns off what needs it. Returns every module whose state changed.
fn op_set(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SetInput = parse(input)?;
    if !MODULES.iter().any(|m| m.key == input.module) {
        return Err(OpError::invalid(format!("unknown module {}", input.module)));
    }
    let mut targets = vec![input.module.clone()];
    let mut i = 0;
    while i < targets.len() {
        let current = targets[i].clone();
        for m in MODULES {
            let linked = if input.enabled {
                MODULES
                    .iter()
                    .any(|c| c.key == current && c.needs.contains(&m.key))
            } else {
                m.needs.contains(&current.as_str())
            };
            if linked && !targets.iter().any(|t| t == m.key) {
                targets.push(m.key.to_string());
            }
        }
        i += 1;
    }
    let changed: Vec<String> = targets
        .into_iter()
        .filter(|key| module_enabled(core, key) != input.enabled)
        .collect();
    if changed.is_empty() {
        return Ok(json!({ "changed": [] }));
    }
    let at = chrono::Utc::now();
    // A running session cannot outlive its module: it is stopped, with its time kept.
    if !input.enabled && changed.iter().any(|k| k == "focus") {
        crate::ext::focus::stop_if_active(core, at)?;
    }
    let patch: serde_json::Map<String, Value> = changed
        .iter()
        .map(|key| (key.clone(), Value::Bool(input.enabled)))
        .collect();
    settings::patch(core, "modules", &Value::Object(patch))?;
    if input.enabled && changed.iter().any(|k| k == "reminders") {
        crate::ext::reminders::catch_up_after_off(core, at)?;
    }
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

    #[test]
    fn a_disabled_module_is_not_offered_to_the_agent() {
        let (core, _, _dir) = core();
        let has = |core: &Core, name: &str| {
            crate::agent::tool_definitions(core)
                .iter()
                .any(|t| t["function"]["name"] == name)
        };
        assert!(has(&core, "task_create") && has(&core, "focus_start"));
        settings::patch(&core, "modules", &json!({ "tasks": false })).unwrap();
        assert!(!has(&core, "task_create") && has(&core, "focus_start"));
    }

    #[test]
    fn with_memory_off_nothing_remembered_reaches_the_prompt() {
        let (core, _, _dir) = core();
        crate::ops::execute(
            &core,
            "memory.add",
            json!({ "kind": "fact", "content": "The cat is called Miso" }),
        )
        .unwrap();
        assert!(crate::context::for_prompt(&core, "none").contains("Miso"));
        settings::patch(&core, "modules", &json!({ "memory": false })).unwrap();
        assert!(!crate::context::for_prompt(&core, "none").contains("Miso"));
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
