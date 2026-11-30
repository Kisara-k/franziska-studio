//! The character's desktop presence: visibility, which visual is used and where it sits.
//! Appearance only. Nothing here touches personality, conversation or permissions.

use crate::core::{Core, OpError, OpResult, parse};
use crate::ops::{OpDef, Risk};
use crate::settings;
use serde::Deserialize;
use serde_json::{Value, json};
use std::fs;
use std::sync::Arc;

pub const BUILTIN: &str = "builtin";
const IMAGE_TYPES: &[&str] = &["png", "webp", "gif", "svg", "jpg", "jpeg"];
const MODEL_TYPES: &[&str] = &["vrm"];

/// Reads one character folder. A folder is usable when it holds an idle image or a model.
fn read_pack(core: &Core, name: &str) -> Option<Value> {
    let dir = core.profile.characters_dir().join(name);
    let mut images = serde_json::Map::new();
    let mut model = None;
    for entry in fs::read_dir(&dir).ok()?.flatten() {
        let path = entry.path();
        let stem = path.file_stem()?.to_string_lossy().to_lowercase();
        let ext = path.extension()?.to_string_lossy().to_lowercase();
        if IMAGE_TYPES.contains(&ext.as_str()) {
            images.insert(stem, json!(path.to_string_lossy()));
        } else if MODEL_TYPES.contains(&ext.as_str()) && model.is_none() {
            model = Some(path.to_string_lossy().to_string());
        }
    }
    if model.is_none() && !images.contains_key("idle") {
        return None;
    }
    Some(
        json!({ "id": name, "name": name, "kind": if model.is_some() { "model" } else { "images" },
                 "images": images, "model": model }),
    )
}

pub fn packs(core: &Core) -> Vec<Value> {
    let mut all = vec![json!({ "id": BUILTIN, "name": "Built-in", "kind": "builtin" })];
    if let Ok(entries) = fs::read_dir(core.profile.characters_dir()) {
        let mut names: Vec<String> = entries
            .flatten()
            .filter(|e| e.path().is_dir())
            .map(|e| e.file_name().to_string_lossy().to_string())
            .collect();
        names.sort();
        all.extend(names.iter().filter_map(|n| read_pack(core, n)));
    }
    all
}

/// The current character with its resolved visual. A missing or broken folder is reported
/// in `problem` and the built-in visual is used, so the application stays usable.
pub fn state(core: &Core) -> Result<Value, OpError> {
    let setting = settings::get(core, "character")?;
    let wanted = setting["pack"].as_str().unwrap_or(BUILTIN).to_string();
    let all = packs(core);
    let found = all.iter().find(|p| p["id"] == wanted.as_str()).cloned();
    let problem = found.is_none().then(|| {
        format!("The character folder '{wanted}' is missing or has no usable visual. The built-in character is shown instead.")
    });
    Ok(json!({
        "visible": setting["visible"],
        "scale": setting["scale"],
        "pack": found.unwrap_or_else(|| all[0].clone()),
        "selected": wanted,
        "problem": problem,
        "folder": core.profile.characters_dir().to_string_lossy(),
    }))
}

#[derive(Deserialize)]
struct VisibleInput {
    visible: bool,
}

#[derive(Deserialize)]
struct SelectInput {
    pack: String,
}

#[derive(Deserialize)]
struct ScaleInput {
    scale: f64,
}

fn changed(core: &Core) -> OpResult {
    let state = state(core)?;
    core.emit("character.changed", state.clone());
    Ok(state)
}

fn op_state(core: &Arc<Core>, _input: Value) -> OpResult {
    state(core)
}

fn op_packs(core: &Arc<Core>, _input: Value) -> OpResult {
    let _ = fs::create_dir_all(core.profile.characters_dir());
    Ok(Value::Array(packs(core)))
}

fn op_set_visible(core: &Arc<Core>, input: Value) -> OpResult {
    let input: VisibleInput = parse(input)?;
    settings::patch(core, "character", &json!({ "visible": input.visible }))?;
    changed(core)
}

fn op_toggle(core: &Arc<Core>, _input: Value) -> OpResult {
    let visible = settings::get(core, "character")?["visible"]
        .as_bool()
        .unwrap_or(true);
    settings::patch(core, "character", &json!({ "visible": !visible }))?;
    changed(core)
}

fn op_select(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SelectInput = parse(input)?;
    if !packs(core).iter().any(|p| p["id"] == input.pack.as_str()) {
        return Err(OpError::not_found("That character"));
    }
    settings::patch(core, "character", &json!({ "pack": input.pack }))?;
    changed(core)
}

fn op_scale(core: &Arc<Core>, input: Value) -> OpResult {
    let input: ScaleInput = parse(input)?;
    if !(0.5..=2.5).contains(&input.scale) {
        return Err(OpError::invalid("Size must be between 0.5 and 2.5"));
    }
    settings::patch(core, "character", &json!({ "scale": input.scale }))?;
    changed(core)
}

fn op_reset_position(core: &Arc<Core>, _input: Value) -> OpResult {
    settings::patch(core, "character", &json!({ "x": null, "y": null }))?;
    changed(core)
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "character.state",
            "The current character and its visibility",
            Risk::Read,
            op_state,
        ),
        OpDef::new(
            "character.packs",
            "Available characters",
            Risk::Read,
            op_packs,
        ),
        OpDef::new(
            "character.set_visible",
            "Show or hide the desktop character",
            Risk::Write,
            op_set_visible,
        ),
        OpDef::new(
            "character.toggle",
            "Toggle the desktop character",
            Risk::Write,
            op_toggle,
        ),
        OpDef::new(
            "character.select",
            "Use another character",
            Risk::Write,
            op_select,
        ),
        OpDef::new(
            "character.set_scale",
            "Change the character's size",
            Risk::Write,
            op_scale,
        ),
        OpDef::new(
            "character.reset_position",
            "Move the character back to its default place",
            Risk::Write,
            op_reset_position,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::execute;

    #[test]
    fn hiding_changes_visibility_only() {
        let (core, _, _dir) = core();
        let persona_before = settings::get(&core, "persona").unwrap();
        let state = execute(&core, "character.set_visible", json!({ "visible": false })).unwrap();
        assert_eq!(state["visible"], false);
        assert_eq!(settings::get(&core, "persona").unwrap(), persona_before);
    }

    #[test]
    fn a_folder_with_an_idle_image_is_a_character_and_a_missing_one_falls_back() {
        let (core, _, _dir) = core();
        let dir = core.profile.characters_dir().join("mine");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("idle.png"), b"x").unwrap();
        fs::write(dir.join("speaking.png"), b"x").unwrap();
        fs::create_dir_all(core.profile.characters_dir().join("empty")).unwrap();

        let all = execute(&core, "character.packs", Value::Null).unwrap();
        assert_eq!(all.as_array().unwrap().len(), 2);
        execute(&core, "character.select", json!({ "pack": "mine" })).unwrap();
        assert_eq!(state(&core).unwrap()["pack"]["kind"], "images");

        fs::remove_dir_all(&dir).unwrap();
        let fallback = state(&core).unwrap();
        assert_eq!(fallback["pack"]["id"], BUILTIN);
        assert!(fallback["problem"].is_string());
    }
}
