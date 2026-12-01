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
    let mut animations = serde_json::Map::new();
    let mut license = None;
    for entry in fs::read_dir(&dir).ok()?.flatten() {
        let path = entry.path();
        let stem = path.file_stem()?.to_string_lossy().to_lowercase();
        let ext = path.extension()?.to_string_lossy().to_lowercase();
        if IMAGE_TYPES.contains(&ext.as_str()) {
            images.insert(stem, json!(path.to_string_lossy()));
        } else if MODEL_TYPES.contains(&ext.as_str()) && model.is_none() {
            model = Some(path.to_string_lossy().to_string());
        } else if ext == "vrma" {
            // An animation named after a state replaces the built-in motion for that state.
            animations.insert(stem, json!(path.to_string_lossy()));
        } else if stem == "license" {
            license = fs::read_to_string(&path).ok();
        }
    }
    if model.is_none() && !images.contains_key("idle") {
        return None;
    }
    let display = SAMPLES
        .iter()
        .find(|s| s.id == name)
        .map(|s| s.name)
        .unwrap_or(name);
    Some(
        json!({ "id": name, "name": display, "kind": if model.is_some() { "model" } else { "images" },
                 "images": images, "model": model, "animations": animations, "license": license }),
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
        "framing": setting["framing"],
        "follow_cursor": setting["follow_cursor"],
        "fps": setting["fps"],
        "orb": setting["orb"],
        "orb_intensity": setting["orb_intensity"],
        "orb_motion": setting["orb_motion"],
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

#[derive(Deserialize)]
struct RenderInput {
    framing: Option<String>,
    follow_cursor: Option<bool>,
    fps: Option<u32>,
    /// "off", "with" (beside the character) or "only" (in its place).
    orb: Option<String>,
    orb_intensity: Option<f64>,
    /// "system" (the system's reduced-motion setting decides), "lively", "gentle" or "still".
    orb_motion: Option<String>,
}

fn op_set_rendering(core: &Arc<Core>, input: Value) -> OpResult {
    let input: RenderInput = parse(input)?;
    let mut patch = serde_json::Map::new();
    if let Some(framing) = input.framing {
        if framing != "upper" && framing != "full" {
            return Err(OpError::invalid("Framing is upper or full"));
        }
        patch.insert("framing".into(), json!(framing));
    }
    if let Some(follow) = input.follow_cursor {
        patch.insert("follow_cursor".into(), json!(follow));
    }
    if let Some(fps) = input.fps {
        patch.insert("fps".into(), json!(fps.clamp(10, 60)));
    }
    if let Some(orb) = input.orb {
        if !["off", "with", "only"].contains(&orb.as_str()) {
            return Err(OpError::invalid("The orb is off, with or only"));
        }
        patch.insert("orb".into(), json!(orb));
    }
    if let Some(intensity) = input.orb_intensity {
        patch.insert("orb_intensity".into(), json!(intensity.clamp(0.3, 1.5)));
    }
    if let Some(motion) = input.orb_motion {
        if !["system", "lively", "gentle", "still"].contains(&motion.as_str()) {
            return Err(OpError::invalid(
                "The orb's motion is system, lively, gentle or still",
            ));
        }
        patch.insert("orb_motion".into(), json!(motion));
    }
    settings::patch(core, "character", &Value::Object(patch))?;
    changed(core)
}

/// A sample character that can be fetched from its publisher. Samples are downloaded on
/// request and never shipped with the application.
struct Sample {
    id: &'static str,
    name: &'static str,
    url: &'static str,
    license: &'static str,
    credit: &'static str,
    size_mb: u32,
}

const SAMPLES: &[Sample] = &[
    Sample {
        id: "sendagaya-shino",
        name: "Sendagaya Shino",
        url: "https://raw.githubusercontent.com/madjin/vrm-samples/master/vroid/beta/Sendagaya_Shino.vrm",
        license: "CC0 1.0 (https://creativecommons.org/publicdomain/zero/1.0/); stated by pixiv at https://vroid.pixiv.help/hc/en-us/articles/360013482714-Sendagaya-Shino and in the file's own metadata",
        credit: "Sendagaya Shino, a VRoid Studio sample model by pixiv Inc., who waived all rights to it. Downloaded from the mirror github.com/madjin/vrm-samples",
        size_mb: 15,
    },
    Sample {
        id: "sample-vrm1",
        name: "VRM 1.0 sample",
        url: "https://raw.githubusercontent.com/vrm-c/vrm-specification/master/samples/VRM1_Constraint_Twist_Sample/vrm/VRM1_Constraint_Twist_Sample.vrm",
        license: "VRM Public License 1.0 (https://vrm.dev/licenses/1.0/)",
        credit: "VRM1_Constraint_Twist_Sample, (c) 2022 pixiv Inc., from the VRM Consortium specification samples",
        size_mb: 11,
    },
    Sample {
        id: "seed-san",
        name: "Seed-san",
        url: "https://raw.githubusercontent.com/vrm-c/vrm-specification/master/samples/Seed-san/vrm/Seed-san.vrm",
        license: "VRM Public License 1.0 (https://vrm.dev/licenses/1.0/)",
        credit: "Seed-san model by VirtualCast, Inc., from the VRM Consortium specification samples",
        size_mb: 11,
    },
];

fn op_samples(core: &Arc<Core>, _input: Value) -> OpResult {
    let dir = core.profile.characters_dir();
    let list: Vec<Value> = SAMPLES
        .iter()
        .map(|s| {
            json!({
                "id": s.id, "name": s.name, "license": s.license, "credit": s.credit,
                "size_mb": s.size_mb, "installed": dir.join(s.id).join("model.vrm").exists(),
            })
        })
        .collect();
    Ok(json!(list))
}

#[derive(Deserialize)]
struct SampleInput {
    id: String,
}

async fn download_sample(
    core: &Arc<Core>,
    job: &crate::jobs::Job,
    sample: &Sample,
) -> Result<(), String> {
    use futures_util::StreamExt;
    use std::io::Write;
    let dir = core.profile.characters_dir().join(sample.id);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let response = reqwest::Client::new()
        .get(sample.url)
        .send()
        .await
        .map_err(|_| "The character could not be downloaded: no connection.".to_string())?;
    if !response.status().is_success() {
        return Err(format!(
            "The character could not be downloaded ({}).",
            response.status()
        ));
    }
    let total = response.content_length();
    let part = dir.join("model.vrm.part");
    let mut file = fs::File::create(&part).map_err(|e| e.to_string())?;
    let mut stream = response.bytes_stream();
    let mut received = 0u64;
    let mut last = std::time::Instant::now();
    while let Some(chunk) = stream.next().await {
        if job.cancel.is_cancelled() {
            drop(file);
            let _ = fs::remove_file(&part);
            return Err("cancelled".into());
        }
        let chunk = chunk.map_err(|_| "The download was interrupted.".to_string())?;
        file.write_all(&chunk).map_err(|e| e.to_string())?;
        received += chunk.len() as u64;
        if last.elapsed().as_millis() > 300 {
            last = std::time::Instant::now();
            let fraction = total.map(|t| received as f64 / t as f64);
            crate::jobs::progress(core, &job.id, fraction, "Downloading");
        }
    }
    drop(file);
    fs::rename(&part, dir.join("model.vrm")).map_err(|e| e.to_string())?;
    let notice = format!(
        "{}\n\nLicense: {}\nSource: {}\n",
        sample.credit, sample.license, sample.url
    );
    fs::write(dir.join("LICENSE.txt"), notice).map_err(|e| e.to_string())
}

fn op_install_sample(core: &Arc<Core>, input: Value) -> OpResult {
    let input: SampleInput = parse(input)?;
    let sample = SAMPLES
        .iter()
        .find(|s| s.id == input.id)
        .ok_or_else(|| OpError::not_found("That sample character"))?;
    let title = format!("Download the character {}", sample.name);
    let job = crate::jobs::start(core, "character.install", &title, Some("C02"));
    let core2 = core.clone();
    let job_id = job.id.clone();
    tauri::async_runtime::spawn(async move {
        match download_sample(&core2, &job, sample).await {
            Ok(()) => crate::jobs::finish(
                &core2,
                &job.id,
                "completed",
                "The character is available in Character Setup.",
            ),
            Err(e) if e == "cancelled" => crate::jobs::finish(
                &core2,
                &job.id,
                "cancelled",
                "Cancelled. Nothing was installed.",
            ),
            Err(e) => crate::jobs::finish(&core2, &job.id, "failed", &e),
        }
        if let Ok(state) = state(&core2) {
            core2.emit("character.changed", state);
        }
    });
    Ok(json!({ "job_id": job_id }))
}

fn op_reset_position(core: &Arc<Core>, _input: Value) -> OpResult {
    settings::patch(core, "character", &json!({ "x": null, "y": null }))?;
    changed(core)
}

pub fn ops() -> Vec<OpDef> {
    vec![
        OpDef::new(
            "character.set_rendering",
            "Change framing, cursor following and frame rate",
            Risk::Write,
            op_set_rendering,
        ),
        OpDef::new(
            "character.samples",
            "Sample characters that can be downloaded",
            Risk::Read,
            op_samples,
        ),
        OpDef::new(
            "character.install_sample",
            "Download a sample character",
            Risk::Write,
            op_install_sample,
        ),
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
    fn the_orbs_motion_follows_the_system_until_chosen_and_rejects_unknown_values() {
        let (core, _, _dir) = core();
        assert_eq!(state(&core).unwrap()["orb_motion"], "system");
        let changed = execute(
            &core,
            "character.set_rendering",
            json!({ "orb_motion": "gentle" }),
        )
        .unwrap();
        assert_eq!(changed["orb_motion"], "gentle");
        assert!(
            execute(
                &core,
                "character.set_rendering",
                json!({ "orb_motion": "wild" })
            )
            .is_err()
        );
        assert_eq!(state(&core).unwrap()["orb_motion"], "gentle");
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
