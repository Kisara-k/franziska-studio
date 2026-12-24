//! The application's appearance: settings and presets from the shared library `theme-kit`, given
//! to every window as a stylesheet and to the full windows as their background.

use crate::core::{Core, OpError, OpResult, parse};
use crate::ops::{OpDef, Risk};
use crate::profile::Profile;
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;
use tauri::window::Color;
use tauri::{AppHandle, Manager, Theme, WebviewWindow, WebviewWindowBuilder};
use theme_kit::{Error, Store, service, watch};

/// The application's name for the library and its first look.
const MANIFEST: &str = include_str!("../../theme-kit.json");

/// The settings lie in the profile, so each profile has its own look.
pub fn open(profile: &Profile) -> Store {
    // A test never reads the presets the user's applications share.
    let store = if cfg!(test) {
        Store::with_dirs(MANIFEST, &profile.dir, profile.dir.join("presets"))
    } else {
        Store::with_dir(MANIFEST, &profile.dir)
    };
    store.expect("theme-kit.json is part of the program")
}

/// Follows every change to the look, also one made by another application or by hand, for as
/// long as the returned watcher lives.
pub fn watch(core: &Arc<Core>) -> Option<watch::Watcher> {
    let changed = core.clone();
    let emit = move |_, version: &str| changed.emit("theme.changed", json!({ "version": version }));
    watch::start(vec![core.theme.clone()], emit)
        .map_err(|e| eprintln!("changes to the appearance made elsewhere are not followed: {e}"))
        .ok()
}

/// Puts the look on the page before anything of it is drawn. `see_through` marks a window that
/// shows the desktop behind its content and so gets no page background.
fn first_paint(css: &service::Css, see_through: bool) -> String {
    let (style, version) = (json!(css.css), json!(css.version));
    format!(
        r#"(() => {{
  const style = document.createElement("style");
  style.id = "theme-kit-css";
  style.dataset.version = {version};
  style.textContent = {style};
  const put = () => {{
    const root = document.documentElement;
    if (!root) return false;
    root.prepend(style);
    if ({see_through}) root.dataset.seeThrough = "";
    const mode = getComputedStyle(root).getPropertyValue("--t-mode").trim();
    root.dataset.theme = mode === "light" ? "light" : "dark";
    return true;
  }};
  if (!put()) new MutationObserver((_, seen) => put() && seen.disconnect()).observe(document, {{ childList: true }});
}})();"#
    )
}

type Builder<'a> = WebviewWindowBuilder<'a, tauri::Wry, AppHandle>;

/// Gives a window that is about to be created the look for its first paint.
pub fn prepare<'a>(app: &AppHandle, builder: Builder<'a>, see_through: bool) -> Builder<'a> {
    let css = service::css(&app.state::<Arc<Core>>().theme);
    builder.initialization_script(first_paint(&css, see_through))
}

/// Matches the colour behind the page of a full window to the look.
pub fn dress(window: &WebviewWindow) {
    let system_dark = window.theme().is_ok_and(|theme| theme == Theme::Dark);
    let core = window.state::<Arc<Core>>();
    if let Some(color) = color(&service::background(&core.theme, system_dark)) {
        let _ = window.set_background_color(Some(color));
    }
}

/// `#rrggbb` as a window colour.
fn color(hex: &str) -> Option<Color> {
    let value = u32::from_str_radix(hex.strip_prefix('#')?, 16).ok()?;
    let [_, r, g, b] = value.to_be_bytes();
    Some(Color(r, g, b, 255))
}

#[derive(Deserialize)]
struct UiInput {
    op: String,
    #[serde(default)]
    args: Value,
}

/// One operation of the Appearance page; the answer is the new state.
fn op_ui(core: &Arc<Core>, input: Value) -> OpResult {
    let input: UiInput = parse(input)?;
    service::handle(&core.theme, &input.op, &input.args).map_err(|e| match e {
        Error::Invalid(message) => OpError::invalid(message),
        Error::Refused(message) => OpError::conflict(message),
        Error::Io(_) => OpError::internal(e.to_string()),
    })
}

pub fn ops() -> Vec<OpDef> {
    vec![OpDef::new(
        "theme.ui",
        "The Appearance page: the settings of the look and its presets",
        Risk::Write,
        op_ui,
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::testing::core;
    use crate::ops::{execute, find};

    fn ui(core: &Arc<Core>, op: &str, args: Value) -> OpResult {
        execute(core, "theme.ui", json!({ "op": op, "args": args }))
    }

    #[test]
    fn the_look_is_kept_in_the_profile_and_starts_as_the_manifest_says() {
        let (core, _, dir) = core();
        let state = ui(&core, "state", Value::Null).unwrap();
        assert_eq!(state["settings"]["accent"], "#5fe0a8");
        assert_eq!(state["settings"]["mode"], "dark");
        assert_eq!(state["modified"], false);
        assert_eq!(state["warnings"], json!([]));

        let state = ui(&core, "patch", json!({ "settings": { "mode": "light" } })).unwrap();
        assert_eq!(state["settings"]["mode"], "light");
        assert!(dir.path().join("appearance.toml").is_file());
        assert!(core.theme.presets_dir().starts_with(dir.path()));
    }

    #[test]
    fn a_refused_change_says_why() {
        let (core, _, _dir) = core();
        let wrong = ui(&core, "patch", json!({ "settings": { "radius": 900 } })).unwrap_err();
        assert_eq!(wrong.code, "invalid_input");
        let built_in = ui(&core, "delete_preset", json!({ "preset": "graphite" })).unwrap_err();
        assert_eq!(built_in.code, "conflict");
        assert!(find("theme.ui").unwrap().tool.is_none());
    }

    #[test]
    fn a_change_made_elsewhere_is_announced() {
        let (core, events, _dir) = core();
        let _watcher = watch(&core).unwrap();
        let elsewhere = Store::with_dirs(MANIFEST, &core.profile.dir, core.theme.presets_dir());
        let change = json!({ "settings": { "radius": 3 } });
        elsewhere.unwrap().patch(&change).unwrap();
        let version = service::css(&core.theme).version;
        let announced = || {
            let events = events.lock().unwrap();
            events
                .iter()
                .any(|e| e.0 == "theme.changed" && e.1["version"] == version.as_str())
        };
        for _ in 0..100 {
            if announced() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("the change was not announced");
    }

    #[test]
    fn the_background_and_first_paint_follow_the_mode() {
        let (core, _, _dir) = core();
        let dark = color(&service::background(&core.theme, false)).unwrap();
        assert_eq!(dark, Color(0x0d, 0x14, 0x11, 255));
        ui(&core, "patch", json!({ "settings": { "mode": "light" } })).unwrap();
        let light = color(&service::background(&core.theme, true)).unwrap();
        assert!(light.0.min(light.1).min(light.2) > 200);
        let css = service::css(&core.theme);
        assert!(first_paint(&css, false).contains(&css.version));
        assert!(first_paint(&css, true).contains("if (true) root.dataset.seeThrough"));
    }
}
