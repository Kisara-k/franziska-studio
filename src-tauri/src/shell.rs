//! The native shell: windows, tray and lifecycle. It reacts to core events and calls
//! operations; it holds no application state of its own.

use crate::core::Core;
use crate::{character, ops, settings};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Window, WindowEvent};

pub const MAIN: &str = "main";
pub const CHARACTER: &str = "character";

const CHARACTER_SIZE: (f64, f64) = (260.0, 380.0);

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Forwards every core event to the windows and performs the native part of a few.
pub fn on_event(app: &AppHandle, topic: &str, payload: &Value) {
    let _ = app.emit("core", json!({ "topic": topic, "payload": payload }));
    match topic {
        "shell.open" => show_main(app),
        "shell.hide" => {
            if let Some(window) = app.get_webview_window(MAIN) {
                let _ = window.hide();
            }
        }
        "shell.quit" => app.exit(0),
        "notify.os" => {
            use tauri_plugin_notification::NotificationExt;
            let _ = app
                .notification()
                .builder()
                .title(payload["title"].as_str().unwrap_or("Franziska Studio"))
                .body(payload["body"].as_str().unwrap_or(""))
                .show();
        }
        "character.changed" => apply_character(app, payload),
        _ => {}
    }
}

fn apply_character(app: &AppHandle, state: &Value) {
    let Some(window) = app.get_webview_window(CHARACTER) else {
        return;
    };
    let scale = state["scale"].as_f64().unwrap_or(1.0);
    let factor = window.scale_factor().unwrap_or(1.0);
    let size = PhysicalSize::new(
        (CHARACTER_SIZE.0 * scale * factor) as u32,
        (CHARACTER_SIZE.1 * scale * factor) as u32,
    );
    let _ = window.set_size(size);
    if state["visible"].as_bool().unwrap_or(true) {
        place_character(app, &window, size);
        let _ = window.show();
    } else {
        let _ = window.hide();
    }
}

/// Puts the character at its remembered place, or the lower right of the primary monitor
/// when there is none or the remembered place is no longer on a screen.
fn place_character(app: &AppHandle, window: &tauri::WebviewWindow, size: PhysicalSize<u32>) {
    let Some(core) = app.try_state::<Arc<Core>>() else {
        return;
    };
    let setting = settings::get(&core, "character").unwrap_or(Value::Null);
    let remembered = match (setting["x"].as_i64(), setting["y"].as_i64()) {
        (Some(x), Some(y)) => Some(PhysicalPosition::new(x as i32, y as i32)),
        _ => None,
    };
    let monitors = window.available_monitors().unwrap_or_default();
    let on_screen = |p: &PhysicalPosition<i32>| {
        monitors.iter().any(|m| {
            let (mp, ms) = (m.position(), m.size());
            p.x + 40 >= mp.x
                && p.y + 40 >= mp.y
                && p.x + 40 <= mp.x + ms.width as i32
                && p.y + 40 <= mp.y + ms.height as i32
        })
    };
    let position = remembered.filter(on_screen).or_else(|| {
        let monitor = window.primary_monitor().ok().flatten()?;
        let area = monitor.work_area();
        Some(PhysicalPosition::new(
            area.position.x + area.size.width as i32 - size.width as i32 - 24,
            area.position.y + area.size.height as i32 - size.height as i32 - 8,
        ))
    });
    if let Some(position) = position
        && window.outer_position().ok() != Some(position)
    {
        let _ = window.set_position(position);
    }
}

static MOVE_GENERATION: AtomicU64 = AtomicU64::new(0);

/// Remembers where the character was dragged to, once the dragging has settled.
fn remember_position(app: &AppHandle, position: PhysicalPosition<i32>) {
    let generation = MOVE_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        if MOVE_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        if let Some(core) = app.try_state::<Arc<Core>>() {
            let core = core.inner().clone();
            let _ = tauri::async_runtime::spawn_blocking(move || {
                settings::patch(
                    &core,
                    "character",
                    &json!({ "x": position.x, "y": position.y }),
                )
            })
            .await;
        }
    });
}

pub fn on_window_event(window: &Window, event: &WindowEvent) {
    let app = window.app_handle();
    match (window.label(), event) {
        (MAIN, WindowEvent::CloseRequested { api, .. }) => {
            let to_tray = app
                .try_state::<Arc<Core>>()
                .and_then(|core| settings::get(&core, "general").ok())
                .and_then(|g| g["close_to_tray"].as_bool())
                .unwrap_or(true);
            if to_tray {
                // The application and the character keep running; the tray brings it back.
                api.prevent_close();
                let _ = window.hide();
            } else {
                app.exit(0);
            }
        }
        (CHARACTER, WindowEvent::Moved(position)) => remember_position(app, *position),
        (CHARACTER, WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            if let Some(core) = app.try_state::<Arc<Core>>() {
                let _ = ops::execute(&core, "character.set_visible", json!({ "visible": false }));
            }
        }
        _ => {}
    }
}

fn run_op(app: &AppHandle, name: &'static str, input: Value) {
    if let Some(core) = app.try_state::<Arc<Core>>() {
        let core = core.inner().clone();
        tauri::async_runtime::spawn_blocking(move || {
            if let Err(e) = ops::execute(&core, name, input) {
                eprintln!("{name} failed: {}", e.message);
            }
        });
    }
}

pub fn setup(app: &mut tauri::App, core: &Arc<Core>) -> tauri::Result<()> {
    let handle = app.handle().clone();
    let profile = core.profile.name.clone();
    let suffix = if profile == "personal" {
        String::new()
    } else {
        format!(" [{profile} profile]")
    };
    if let Some(window) = app.get_webview_window(MAIN) {
        let _ = window.set_title(&format!("Franziska Studio{suffix}"));
    }
    let show_at_start = settings::get(core, "general")
        .ok()
        .and_then(|g| g["show_window_on_start"].as_bool())
        .unwrap_or(true);
    if show_at_start {
        show_main(&handle);
    }

    let open = MenuItem::with_id(app, "open", "Open Franziska Studio", true, None::<&str>)?;
    let talk = MenuItem::with_id(app, "talk", "Talk", true, None::<&str>)?;
    let toggle = MenuItem::with_id(
        app,
        "character",
        "Show or hide character",
        true,
        None::<&str>,
    )?;
    let config = MenuItem::with_id(app, "config", "Configuration", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &talk, &toggle, &config, &separator, &quit])?;

    let mut tray = TrayIconBuilder::with_id("tray")
        .tooltip(format!("Franziska Studio{suffix}"))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_main(app),
            "talk" => run_op(
                app,
                "shell.open",
                json!({ "workspace": "main", "target": "P03" }),
            ),
            "character" => run_op(app, "character.toggle", Value::Null),
            "config" => run_op(app, "shell.open", json!({ "workspace": "config" })),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                match app.get_webview_window(MAIN) {
                    Some(w)
                        if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) =>
                    {
                        let _ = w.hide();
                    }
                    _ => show_main(app),
                }
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;

    if let Ok(state) = character::state(core) {
        apply_character(&handle, &state);
    }
    Ok(())
}
