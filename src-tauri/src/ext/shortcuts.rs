//! Shortcuts and the lightweight surfaces. A shortcut is a configured, scoped action: a
//! named internal operation with fixed input, a launch target the user entered, or a text
//! sent to the character. Internal and launch shortcuts are deterministic and need no
//! model. Nothing here gives the character or a rule arbitrary access.

use crate::core::{Core, OpError, OpResult, new_id, now, parse};
use crate::ops::{self, OpDef, Risk};
use crate::settings;
use rusqlite::{Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

/// The internal actions a shortcut may run: (id, label, operation, input).
pub fn actions() -> Vec<(&'static str, &'static str, &'static str, Value)> {
    vec![
        (
            "focus.start25",
            "Start a 25 minute focus session",
            "focus.start",
            json!({ "minutes": 25 }),
        ),
        (
            "focus.start50",
            "Start a 50 minute focus session",
            "focus.start",
            json!({ "minutes": 50 }),
        ),
        (
            "focus.toggle",
            "Pause or resume the focus session",
            "focus.toggle",
            json!({}),
        ),
        (
            "focus.stop",
            "Stop the focus session",
            "focus.stop",
            json!({}),
        ),
        (
            "character.toggle",
            "Show or hide the desktop character",
            "character.toggle",
            json!({}),
        ),
        (
            "window.open",
            "Open the primary window",
            "shell.open",
            json!({ "workspace": "main" }),
        ),
        (
            "window.today",
            "Open Today",
            "shell.open",
            json!({ "workspace": "main", "target": "P01" }),
        ),
        (
            "window.talk",
            "Open Conversations",
            "shell.open",
            json!({ "workspace": "main", "target": "P03" }),
        ),
        (
            "window.tasks",
            "Open Tasks",
            "shell.open",
            json!({ "workspace": "main", "target": "P05" }),
        ),
        (
            "quick.open",
            "Open quick interaction",
            "surface.show",
            json!({ "surface": "quick", "visible": true }),
        ),
        (
            "voice.listen",
            "Start listening",
            "voice.listen_start",
            json!({}),
        ),
        (
            "voice.stop",
            "Stop speaking",
            "voice.stop_speaking",
            json!({}),
        ),
        (
            "quiet.toggle",
            "Turn quiet mode on or off",
            "quiet.toggle",
            json!({}),
        ),
    ]
}

const COLUMNS: &str = "id, name, kind, payload, hotkey, in_wheel, enabled, position";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Value> {
    let payload: String = r.get(3)?;
    Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "kind": r.get::<_, String>(2)?,
        "payload": serde_json::from_str::<Value>(&payload).unwrap_or(Value::Null),
        "hotkey": r.get::<_, Option<String>>(4)?, "in_wheel": r.get::<_, bool>(5)?,
        "enabled": r.get::<_, bool>(6)?, "position": r.get::<_, i64>(7)?,
    }))
}

pub fn list(conn: &Connection) -> Result<Vec<Value>, OpError> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM shortcuts ORDER BY position, created_at"
    ))?;
    let rows = stmt.query_map([], row)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

fn get(conn: &Connection, id: &str) -> Result<Value, OpError> {
    conn.query_row(
        &format!("SELECT {COLUMNS} FROM shortcuts WHERE id = ?1"),
        [id],
        row,
    )
    .optional()?
    .ok_or_else(|| OpError::not_found("The shortcut"))
}

fn op_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let errors = core.hotkey_errors.lock().unwrap().clone();
    let mut all = list(&core.db())?;
    for shortcut in &mut all {
        let id = shortcut["id"].as_str().unwrap_or("").to_string();
        shortcut["hotkey_error"] = json!(errors.get(&id));
    }
    Ok(json!(all))
}

fn op_actions(_core: &Arc<Core>, _input: Value) -> OpResult {
    Ok(json!(
        actions()
            .into_iter()
            .map(|(id, label, _, _)| json!({ "id": id, "label": label }))
            .collect::<Vec<_>>()
    ))
}

#[derive(Deserialize)]
struct SaveInput {
    id: Option<String>,
    name: String,
    kind: String,
    payload: Value,
    hotkey: Option<String>,
    #[serde(default = "yes")]
    in_wheel: bool,
    #[serde(default = "yes")]
    enabled: bool,
}

fn yes() -> bool {
    true
}

fn op_save(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SaveInput = parse(input)?;
    let name = input.name.trim();
    if name.is_empty() {
        return Err(OpError::invalid("A shortcut needs a name"));
    }
    match input.kind.as_str() {
        "internal" => {
            let action = input.payload["action"].as_str().unwrap_or("");
            if !actions().iter().any(|a| a.0 == action) {
                return Err(OpError::invalid("Choose one of the listed actions"));
            }
        }
        "launch" => {
            if input.payload["target"]
                .as_str()
                .unwrap_or("")
                .trim()
                .is_empty()
            {
                return Err(OpError::invalid(
                    "Enter the application, file, folder or address to open",
                ));
            }
        }
        "agent" => {
            if input.payload["prompt"]
                .as_str()
                .unwrap_or("")
                .trim()
                .is_empty()
            {
                return Err(OpError::invalid("Enter what to say to the character"));
            }
        }
        // Points at a rule by id; the rule itself is defined and edited in Automations.
        "automation" => {
            if input.payload["rule_id"].as_str().unwrap_or("").is_empty() {
                return Err(OpError::invalid("Choose the rule to run"));
            }
        }
        _ => return Err(OpError::invalid("Unknown kind of shortcut")),
    }
    let hotkey = input
        .hotkey
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty());
    let id = input.id.unwrap_or_else(new_id);
    {
        let conn = core.db();
        // Two shortcuts cannot share a key combination.
        if let Some(hotkey) = &hotkey {
            let clash: Option<String> = conn
                .query_row(
                    "SELECT name FROM shortcuts WHERE lower(hotkey) = lower(?1) AND id != ?2",
                    (hotkey, &id),
                    |r| r.get(0),
                )
                .optional()?;
            if let Some(other) = clash {
                return Err(OpError::conflict(format!(
                    "{hotkey} is already assigned to \"{other}\"."
                )));
            }
        }
        let position: i64 = conn.query_row(
            "SELECT coalesce(max(position), 0) + 1 FROM shortcuts",
            [],
            |r| r.get(0),
        )?;
        conn.execute(
            "INSERT INTO shortcuts(id, name, kind, payload, hotkey, in_wheel, enabled, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)
             ON CONFLICT(id) DO UPDATE SET name = excluded.name, kind = excluded.kind, payload = excluded.payload,
                hotkey = excluded.hotkey, in_wheel = excluded.in_wheel, enabled = excluded.enabled, updated_at = excluded.updated_at",
            (&id, name, &input.kind, input.payload.to_string(), &hotkey, input.in_wheel, input.enabled, position, now()),
        )?;
    }
    core.emit("shortcuts.changed", json!({ "id": id }));
    get(&core.db(), &id)
}

#[derive(Deserialize)]
struct IdInput {
    id: String,
}

fn op_delete(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    core.db()
        .execute("DELETE FROM shortcuts WHERE id = ?1", [&input.id])?;
    core.emit("shortcuts.changed", json!({ "id": input.id }));
    Ok(json!({ "deleted": true }))
}

/// Runs a shortcut. The outcome names what was done, or why nothing was.
fn op_run(core: &Arc<Core>, input: Value) -> OpResult {
    let input: IdInput = parse(input)?;
    let shortcut = get(&core.db(), &input.id)?;
    let name = shortcut["name"].as_str().unwrap_or("").to_string();
    if !shortcut["enabled"].as_bool().unwrap_or(false) {
        return Err(OpError::new(
            "disabled",
            format!("The shortcut \"{name}\" is turned off. Turn it on in Shortcuts."),
        ));
    }
    let payload = &shortcut["payload"];
    match shortcut["kind"].as_str().unwrap_or("") {
        "internal" => {
            let action = payload["action"].as_str().unwrap_or("");
            let (_, _, op, input) =
                actions()
                    .into_iter()
                    .find(|a| a.0 == action)
                    .ok_or_else(|| {
                        OpError::new(
                            "unavailable",
                            "This action no longer exists. Edit the shortcut.",
                        )
                    })?;
            let result = ops::execute(core, op, input)?;
            Ok(json!({ "ran": name, "kind": "internal", "result": result }))
        }
        "launch" => {
            let target = payload["target"].as_str().unwrap_or("").trim().to_string();
            core.emit("shell.launch", json!({ "target": target }));
            Ok(json!({ "ran": name, "kind": "launch", "target": target }))
        }
        "agent" => {
            let sent = ops::execute(
                core,
                "conversation.send",
                json!({ "text": payload["prompt"], "thread_id": crate::voice::latest_thread(core) }),
            )?;
            core.emit(
                "surface.changed",
                json!({ "surface": "quick", "visible": true }),
            );
            Ok(json!({ "ran": name, "kind": "agent", "thread_id": sent["thread_id"] }))
        }
        // Runs the rule's action once through the rule's own path, so its permissions,
        // quiet mode and run record apply exactly as when its trigger fires.
        "automation" => {
            let out = ops::execute(
                core,
                "automation.run_now",
                json!({ "id": payload["rule_id"] }),
            )
            .map_err(|e| match e.code.as_str() {
                "not_found" => OpError::new(
                    "unavailable",
                    "The rule this shortcut runs no longer exists. Edit the shortcut.",
                ),
                _ => e,
            })?;
            Ok(json!({ "ran": name, "kind": "automation", "run": out["run"] }))
        }
        _ => Err(OpError::internal("Unknown kind of shortcut")),
    }
}

fn op_focus_toggle(core: &Arc<Core>, _input: Value) -> OpResult {
    let current = ops::execute(core, "focus.current", Value::Null)?;
    match current["status"].as_str() {
        Some("running") => ops::execute(core, "focus.pause", Value::Null),
        Some("paused") => ops::execute(core, "focus.resume", Value::Null),
        _ => Err(OpError::new(
            "no_session",
            "No focus session is running or paused.",
        )),
    }
}

fn op_quiet_toggle(core: &Arc<Core>, _input: Value) -> OpResult {
    let quiet = settings::get(core, "notifications")?["quiet"]
        .as_bool()
        .unwrap_or(false);
    settings::patch(core, "notifications", &json!({ "quiet": !quiet }))?;
    Ok(json!({ "quiet": !quiet }))
}

#[derive(Deserialize)]
struct SurfaceInput {
    surface: String,
    visible: bool,
}

pub const SURFACES: &[&str] = &[
    "quick",
    "wheel",
    "widget-timer",
    "widget-next",
    "widget-habits",
];

/// Shows or hides one lightweight surface. A widget's visibility is a setting and is
/// restored at the next start; quick interaction and the wheel are transient.
fn op_surface_show(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SurfaceInput = parse(input)?;
    if !SURFACES.contains(&input.surface.as_str()) {
        return Err(OpError::invalid("Unknown surface"));
    }
    if let Some(widget) = input.surface.strip_prefix("widget-") {
        settings::patch(core, "widgets", &json!({ widget: input.visible }))?;
    }
    core.emit(
        "surface.changed",
        json!({ "surface": input.surface, "visible": input.visible }),
    );
    Ok(json!({ "surface": input.surface, "visible": input.visible }))
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new("shortcut.list", "Configured shortcuts", Risk::Read, op_list),
        OpDef::new(
            "shortcut.actions",
            "Internal actions a shortcut can run",
            Risk::Read,
            op_actions,
        ),
        OpDef::new(
            "shortcut.save",
            "Create or change a shortcut",
            Risk::Write,
            op_save,
        ),
        OpDef::new(
            "shortcut.delete",
            "Delete a shortcut",
            Risk::Write,
            op_delete,
        ),
        OpDef::new("shortcut.run", "Run a shortcut", Risk::Write, op_run),
        OpDef::new(
            "focus.toggle",
            "Pause or resume the focus session",
            Risk::Write,
            op_focus_toggle,
        ),
        OpDef::new(
            "quiet.toggle",
            "Turn quiet mode on or off",
            Risk::Write,
            op_quiet_toggle,
        ),
        OpDef::new(
            "surface.show",
            "Show or hide a lightweight surface",
            Risk::Write,
            op_surface_show,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    fn save(core: &Arc<Core>, input: Value) -> OpResult {
        execute(core, "shortcut.save", input)
    }

    #[test]
    fn an_internal_shortcut_runs_its_operation_without_a_model() {
        let (core, _, _dir) = core();
        let s = save(&core, json!({ "name": "Focus", "kind": "internal", "payload": { "action": "focus.start25" } })).unwrap();
        let out = execute(&core, "shortcut.run", json!({ "id": s["id"] })).unwrap();
        assert_eq!(out["kind"], "internal");
        assert_eq!(
            execute(&core, "focus.current", Value::Null).unwrap()["planned_ms"],
            25 * 60_000
        );
        // Running it again reports the real refusal instead of a silent success.
        assert_eq!(
            execute(&core, "shortcut.run", json!({ "id": s["id"] }))
                .unwrap_err()
                .code,
            "conflict"
        );
    }

    #[test]
    fn a_shortcut_runs_a_rule_through_the_rules_own_path_and_says_when_it_is_gone() {
        let (core, _, _dir) = core();
        let rule = execute(
            &core,
            "automation.save",
            json!({ "name": "Stretch", "trigger": { "kind": "day_start" },
                    "action": { "kind": "operation", "op": "task.create", "input": { "title": "Stretch" } } }),
        )
        .unwrap();
        let s = save(
            &core,
            json!({ "name": "Stretch now", "kind": "automation", "payload": { "rule_id": rule["id"] } }),
        )
        .unwrap();
        let out = execute(&core, "shortcut.run", json!({ "id": s["id"] })).unwrap();
        assert_eq!(out["run"]["status"], "completed");
        assert_eq!(
            execute(&core, "task.list", Value::Null).unwrap()[0]["title"],
            "Stretch"
        );
        // The rule's own policy applies: with unattended actions off it is skipped, not run.
        crate::settings::patch(
            &core,
            "permissions",
            &json!({ "unattended_actions": false }),
        )
        .unwrap();
        let out = execute(&core, "shortcut.run", json!({ "id": s["id"] })).unwrap();
        assert_eq!(out["run"]["status"], "skipped");
        execute(&core, "automation.delete", json!({ "id": rule["id"] })).unwrap();
        let err = execute(&core, "shortcut.run", json!({ "id": s["id"] })).unwrap_err();
        assert_eq!(err.code, "unavailable");
    }

    #[test]
    fn a_launch_shortcut_asks_the_shell_to_open_exactly_the_configured_target() {
        let (core, events, _dir) = core();
        let s = save(
            &core,
            json!({ "name": "Notes", "kind": "launch", "payload": { "target": "C:\\Notes" } }),
        )
        .unwrap();
        execute(&core, "shortcut.run", json!({ "id": s["id"] })).unwrap();
        let events = events.lock().unwrap();
        let launch = events.iter().find(|e| e.0 == "shell.launch").unwrap();
        assert_eq!(launch.1["target"], "C:\\Notes");
    }

    #[test]
    fn a_disabled_shortcut_says_why_and_runs_nothing() {
        let (core, _, _dir) = core();
        let s = save(&core, json!({ "name": "Focus", "kind": "internal", "payload": { "action": "focus.start25" }, "enabled": false })).unwrap();
        let err = execute(&core, "shortcut.run", json!({ "id": s["id"] })).unwrap_err();
        assert_eq!(err.code, "disabled");
        assert!(
            execute(&core, "focus.current", Value::Null)
                .unwrap()
                .is_null()
        );
    }

    #[test]
    fn configuration_is_validated_and_key_combinations_cannot_clash() {
        let (core, _, _dir) = core();
        assert!(
            save(
                &core,
                json!({ "name": "x", "kind": "internal", "payload": { "action": "format.disk" } })
            )
            .is_err()
        );
        assert!(
            save(
                &core,
                json!({ "name": "x", "kind": "launch", "payload": { "target": " " } })
            )
            .is_err()
        );
        save(&core, json!({ "name": "A", "kind": "internal", "payload": { "action": "focus.stop" }, "hotkey": "Ctrl+Alt+F" })).unwrap();
        let clash = save(&core, json!({ "name": "B", "kind": "internal", "payload": { "action": "focus.toggle" }, "hotkey": "ctrl+alt+f" })).unwrap_err();
        assert_eq!(clash.code, "conflict");
    }

    #[test]
    fn a_widget_setting_is_remembered() {
        let (core, _, _dir) = core();
        execute(
            &core,
            "surface.show",
            json!({ "surface": "widget-timer", "visible": true }),
        )
        .unwrap();
        assert_eq!(settings::get(&core, "widgets").unwrap()["timer"], true);
        assert!(
            execute(
                &core,
                "surface.show",
                json!({ "surface": "desktop", "visible": true })
            )
            .is_err()
        );
    }
}
