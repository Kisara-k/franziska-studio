//! Which operations the agent may be offered and how far it may act. Modules can be
//! switched off, which removes their operations from the agent; the permission policy
//! decides which of the remaining ones need the user's approval.

use crate::core::Core;
use crate::ops::{OpDef, Risk};
use crate::settings;

/// The module an operation belongs to, by the prefix of its name.
pub fn module_of(op_name: &str) -> Option<&'static str> {
    Some(match op_name.split('.').next().unwrap_or("") {
        "task" => "tasks",
        "focus" => "focus",
        "reminder" => "reminders",
        "memory" | "topic" => "memory",
        "plan" => "planner",
        "habit" => "habits",
        "checkin" => "wellbeing",
        "journal" => "journal",
        "goal" => "goals",
        "review" => "reviews",
        "activity" => "activity",
        "shortcut" => "shortcuts",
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
            "The user has set the character to read-only: it may look things up but not change anything. They can do this themselves in the application, or change the setting in Permissions & Context.",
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
