//! Application-level operations: opening the window at a place, backup and restore,
//! diagnostics.

use crate::core::{Core, OpError, OpResult, parse};
use crate::ops::{OpDef, Risk};
use crate::{settings, store};
use serde::Deserialize;
use serde_json::{Value, json};
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Deserialize)]
struct OpenInput {
    /// "main" or "config".
    workspace: Option<String>,
    /// Destination or section id, such as "P03" or "C05".
    target: Option<String>,
    /// An item inside the destination, such as a conversation id.
    item: Option<String>,
}

/// Brings the primary window forward at a destination. The shell shows the window; the
/// window's own navigation moves to the place.
fn op_open(core: &Arc<Core>, input: Value) -> OpResult {
    let input: OpenInput = parse(input)?;
    let payload =
        json!({ "workspace": input.workspace, "target": input.target, "item": input.item });
    core.emit("shell.open", payload.clone());
    Ok(payload)
}

fn op_hide_window(core: &Arc<Core>, _input: Value) -> OpResult {
    core.emit("shell.hide", json!({}));
    Ok(json!({}))
}

fn op_quit(core: &Arc<Core>, _input: Value) -> OpResult {
    core.emit("shell.quit", json!({}));
    Ok(json!({}))
}

#[derive(Deserialize)]
struct BackupInput {
    /// Folder to create the backup in. Defaults to the profile's backup folder.
    location: Option<String>,
}

#[derive(Deserialize)]
struct PathInput {
    path: String,
}

fn op_backup_create(core: &Arc<Core>, input: Value) -> OpResult {
    let input: BackupInput = parse(input)?;
    let base = input
        .location
        .filter(|l| !l.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| core.profile.backups_dir());
    let name = format!(
        "franziska-backup-{}",
        chrono::Local::now().format("%Y%m%d-%H%M%S")
    );
    let dest = base.join(name);
    let manifest = store::backup(&core.db(), &core.profile.characters_dir(), &dest)
        .map_err(|e| OpError::new("backup_failed", e))?;
    core.emit("backup.changed", json!({}));
    Ok(json!({ "path": dest.to_string_lossy(), "manifest": manifest }))
}

fn op_backup_list(core: &Arc<Core>, _input: Value) -> OpResult {
    let mut found = Vec::new();
    if let Ok(entries) = fs::read_dir(core.profile.backups_dir()) {
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(text) = fs::read_to_string(path.join("manifest.json")) else {
                continue;
            };
            let manifest: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
            found.push(json!({ "path": path.to_string_lossy(), "manifest": manifest }));
        }
    }
    found.sort_by(|a, b| {
        b["manifest"]["created_at"]
            .as_str()
            .cmp(&a["manifest"]["created_at"].as_str())
    });
    Ok(Value::Array(found))
}

/// Verifies the backup and stages it. The data is replaced at the next start, before
/// anything runs; the caller restarts the application.
fn op_backup_restore(core: &Arc<Core>, input: Value) -> OpResult {
    let input: PathInput = parse(input)?;
    let summary = store::stage_restore(&core.profile.dir, &PathBuf::from(&input.path))
        .map_err(|e| OpError::new("restore_failed", e))?;
    Ok(json!({ "staged": true, "summary": summary, "restart_required": true }))
}

fn op_restore_review_done(core: &Arc<Core>, _input: Value) -> OpResult {
    settings::patch(core, "restore", &json!({ "review_pending": false }))?;
    core.emit("restore.reviewed", json!({}));
    Ok(json!({ "review_pending": false }))
}

fn op_diagnostics(core: &Arc<Core>, _input: Value) -> OpResult {
    let model = match crate::agent::chat_model(core) {
        Ok(name) => json!({ "configured": true, "name": name, "reason": null }),
        Err(reason) => json!({ "configured": false, "name": "", "reason": reason }),
    };
    let conn = core.db();
    let count = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0))
            .unwrap_or(0)
    };
    Ok(json!({
        "version": env!("CARGO_PKG_VERSION"),
        "profile": core.profile.name,
        "data_dir": core.profile.dir.to_string_lossy(),
        "schema_version": store::schema_version(&conn),
        "model": model,
        "counts": { "conversations": count("threads"), "messages": count("messages") },
        "active_replies": core.turns.lock().unwrap().len(),
        "operations": crate::ops::registry().len(),
        "pid": std::process::id(),
    }))
}

pub fn ops() -> Vec<OpDef> {
    let mut all = vec![
        OpDef::new(
            "shell.open",
            "Show the primary window at a destination",
            Risk::Write,
            op_open,
        ),
        OpDef::new(
            "shell.hide",
            "Hide the primary window",
            Risk::Write,
            op_hide_window,
        ),
        OpDef::new("shell.quit", "Quit the application", Risk::Write, op_quit),
        OpDef::new(
            "backup.create",
            "Create and verify a backup",
            Risk::Write,
            op_backup_create,
        ),
        OpDef::new(
            "backup.list",
            "Backups in the profile's backup folder",
            Risk::Read,
            op_backup_list,
        ),
        OpDef::new(
            "backup.restore",
            "Stage a backup to be restored at the next start",
            Risk::Confirm,
            op_backup_restore,
        ),
        OpDef::new(
            "restore.review_done",
            "Confirm the review after a restore",
            Risk::Write,
            op_restore_review_done,
        ),
        OpDef::new(
            "diagnostics.get",
            "Version, profile and health",
            Risk::Read,
            op_diagnostics,
        ),
    ];
    all.extend(crate::approval::ops());
    all
}

#[cfg(test)]
mod tests {
    use crate::core::testing::core;
    use crate::ops::execute;
    use serde_json::{Value, json};

    #[test]
    fn backup_is_created_listed_and_verified() {
        let (core, _, _dir) = core();
        execute(&core, "thread.create", Value::Null).unwrap();
        let made = execute(&core, "backup.create", json!({})).unwrap();
        assert_eq!(made["manifest"]["summary"]["threads"], 1);
        let list = execute(&core, "backup.list", Value::Null).unwrap();
        assert_eq!(list.as_array().unwrap().len(), 1);
        let staged = execute(&core, "backup.restore", json!({ "path": made["path"] })).unwrap();
        assert_eq!(staged["staged"], true);
    }

    #[test]
    fn diagnostics_name_the_profile() {
        let (core, _, _dir) = core();
        assert_eq!(
            execute(&core, "diagnostics.get", Value::Null).unwrap()["profile"],
            "test"
        );
    }
}
