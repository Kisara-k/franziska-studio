//! The native shell: windows, tray and lifecycle. It reacts to core events and calls
//! operations; it holds no application state of its own.

use crate::core::Core;
use crate::launch::Launch;
use crate::{character, ops, settings, theme};
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, Window, WindowEvent};

pub const MAIN: &str = "main";
pub const CHARACTER: &str = "character";
pub const CONFIG: &str = "config";

const CHARACTER_SIZE: (f64, f64) = (260.0, 380.0);

/// Shows or hides a window together with its web view. Every show and hide goes through here:
/// hiding a window alone (Tauri 2.13, wry 0.58) leaves WebView2 believing it is on screen, so
/// its page keeps drawing; hiding the web view makes the page `document.hidden`. A hidden page
/// still receives events. Both changes are one step on the main thread, because two callers on
/// other threads could otherwise leave a shown window with a hidden page.
fn set_shown(window: &tauri::WebviewWindow, shown: bool) {
    let target = window.clone();
    let _ = window.run_on_main_thread(move || {
        let page: &tauri::Webview = target.as_ref();
        if shown {
            let _ = page.show();
            let _ = target.show();
        } else {
            let _ = target.hide();
            let _ = page.hide();
        }
    });
}

fn bring_forward(window: &tauri::WebviewWindow) {
    let _ = window.unminimize();
    set_shown(window, true);
    let _ = window.set_focus();
}

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN) {
        bring_forward(&window);
    }
}

/// Does what a later launch asked for, while the application is already running. That
/// request arrives on the main thread, where a window must not be created, so Studio is asked
/// for through the same operation as a link to it.
pub fn open(app: &AppHandle, launch: Launch) {
    match launch {
        Launch::Agent => show_main(app),
        Launch::Studio => run_op(app, "shell.open", studio_request()),
        Launch::Quit => app.exit(0),
    }
}

/// A request for Studio at the place it was last left.
fn studio_request() -> Value {
    json!({ "workspace": "config" })
}

/// Whether one of the two full windows other than `except` is on screen.
fn other_window_shown(app: &AppHandle, except: &str) -> bool {
    [MAIN, CONFIG]
        .into_iter()
        .filter(|label| *label != except)
        .filter_map(|label| app.get_webview_window(label))
        .any(|window| window.is_visible().unwrap_or(false))
}

/// Whether a `shell.open` request is for the configuration workspace: named so, or its target
/// is a configuration section.
fn is_config_request(payload: &Value) -> bool {
    payload["workspace"] == "config"
        || payload["target"]
            .as_str()
            .is_some_and(|t| t.starts_with('C'))
}

/// Brings the Studio window (label `config`) forward, creating it at the requested place the
/// first time. An existing window moves there itself, from the `shell.open` event it also
/// receives.
fn show_config(app: &AppHandle, request: &Value) {
    if let Some(window) = app.get_webview_window(CONFIG) {
        bring_forward(&window);
        return;
    }
    let suffix = app
        .try_state::<Arc<Core>>()
        .map(|core| profile_suffix(&core.profile.name))
        .unwrap_or_default();
    let window =
        tauri::WebviewWindowBuilder::new(app, CONFIG, tauri::WebviewUrl::App("index.html".into()))
            .title(format!("Franziska Studio{suffix}"))
            .inner_size(1000.0, 720.0)
            .min_inner_size(640.0, 480.0)
            .decorations(false)
            .initialization_script(format!("window.__FRANZISKA_OPEN__ = {request};"))
            .visible(false);
    match theme::prepare(app, window, false).build() {
        Ok(window) => {
            theme::dress(&window);
            crate::taskbar::mark_studio(&window, &app.config().identifier);
            bring_forward(&window);
        }
        Err(e) => eprintln!("could not create the Studio window: {e}"),
    }
}

fn profile_suffix(profile: &str) -> String {
    if profile == "personal" {
        String::new()
    } else {
        format!(" [{profile} profile]")
    }
}

/// Forwards every core event to the windows and performs the native part of a few.
pub fn on_event(app: &AppHandle, topic: &str, payload: &Value) {
    let _ = app.emit("core", json!({ "topic": topic, "payload": payload }));
    match topic {
        "shell.open" if is_config_request(payload) => show_config(app, payload),
        "shell.open" => show_main(app),
        "shell.hide" => {
            if let Some(window) = app.get_webview_window(MAIN) {
                set_shown(&window, false);
            }
        }
        "shell.quit" => app.exit(0),
        "notify.os" => {
            use tauri_plugin_notification::NotificationExt;
            let _ = app
                .notification()
                .builder()
                .title(payload["title"].as_str().unwrap_or("Franziska"))
                .body(payload["body"].as_str().unwrap_or(""))
                .show();
        }
        "theme.changed" => dress_full_windows(app),
        "character.changed" => apply_character(app, payload),
        "surface.changed" => apply_surface(
            app,
            payload["surface"].as_str().unwrap_or(""),
            payload["visible"].as_bool().unwrap_or(false),
        ),
        "shortcuts.changed" => apply_hotkeys(app),
        "settings.changed" if payload["key"] == "shortcuts" => apply_hotkeys(app),
        // Personal switched off takes the habits widget with it.
        "settings.changed" if payload["key"] == "modules" => apply_widgets(app),
        "shell.launch" => {
            use tauri_plugin_opener::OpenerExt;
            let target = payload["target"].as_str().unwrap_or("");
            // Addresses open in the browser; anything else is a path on this computer.
            let result = if target.contains("://") {
                app.opener().open_url(target, None::<&str>)
            } else {
                app.opener().open_path(target, None::<&str>)
            };
            if let Err(e) = result {
                let _ = app.emit(
                    "core",
                    json!({ "topic": "shell.launch_failed", "payload": { "target": target, "message": e.to_string() } }),
                );
            }
        }
        _ => {}
    }
}

/// The small windows have no background of their own, so only the two full ones follow the look.
fn dress_full_windows(app: &AppHandle) {
    for label in [MAIN, CONFIG] {
        if let Some(window) = app.get_webview_window(label) {
            theme::dress(&window);
        }
    }
}

fn apply_character(app: &AppHandle, state: &Value) {
    let Some(window) = app.get_webview_window(CHARACTER) else {
        return;
    };
    let scale = state["scale"].as_f64().unwrap_or(1.0);
    let factor = window.scale_factor().unwrap_or(1.0);
    let logical = character_size(state);
    let size = PhysicalSize::new(
        (logical.0 * scale * factor) as u32,
        (logical.1 * scale * factor) as u32,
    );
    let before = window.outer_size().ok();
    let shown = window.is_visible().unwrap_or(false);
    let _ = window.set_size(size);
    if state["visible"].as_bool().unwrap_or(true) {
        match (shown, before, window.outer_position()) {
            // A size change while it is on screen (full body, the orb, the scale) keeps
            // the character standing where it stands: the bottom centre stays put.
            (true, Some(old), Ok(at)) if old != size => {
                let anchored = PhysicalPosition::new(
                    at.x + (old.width as i32 - size.width as i32) / 2,
                    at.y + old.height as i32 - size.height as i32,
                );
                let _ = window.set_position(fit_on_screen(&window, anchored, size));
            }
            (true, ..) => {}
            _ => place_character(app, &window, size),
        }
        set_shown(&window, true);
    } else {
        set_shown(&window, false);
        // A hidden window must not keep swallowing or passing clicks in a stale state.
        let _ = window.set_ignore_cursor_events(false);
    }
}

/// Size of the character window in logical pixels at scale 1, from what it shows: the orb
/// alone is small, a full body is tall, and the orb above a character needs headroom.
fn character_size(state: &Value) -> (f64, f64) {
    let orb = state["orb"].as_str().unwrap_or("off");
    let model = state["pack"]["kind"] == "model";
    let full = model && state["framing"] == "full";
    match (orb, full) {
        ("only", _) => (200.0, 230.0),
        ("with", true) => (300.0, 700.0),
        (_, true) => (280.0, 580.0),
        ("with", false) => (CHARACTER_SIZE.0, CHARACTER_SIZE.1 + 110.0),
        _ => CHARACTER_SIZE,
    }
}

/// Where the pointer is relative to the character window, as fractions of its width and
/// height (0 to 1 inside it, beyond that outside). One call serves both following the
/// pointer and deciding where clicks belong, so the window asks only once per tick. The
/// third value says whether the main mouse button is down: while the system drags the
/// window, the page gets no pointer events and cannot tell when it is let go.
#[tauri::command]
pub fn character_pointer(app: AppHandle) -> Option<(f64, f64, bool)> {
    let window = app.get_webview_window(CHARACTER)?;
    let cursor = app.cursor_position().ok()?;
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    if size.width == 0 || size.height == 0 {
        return None;
    }
    Some((
        (cursor.x - position.x as f64) / size.width as f64,
        (cursor.y - position.y as f64) / size.height as f64,
        crate::perch::button_down(),
    ))
}

/// Lets clicks on the empty parts of the character window reach what is behind it. The
/// window itself decides where the character is and tells the shell.
#[tauri::command]
pub fn character_passthrough(app: AppHandle, ignore: bool) {
    if let Some(window) = app.get_webview_window(CHARACTER) {
        let _ = window.set_ignore_cursor_events(ignore);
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
    if let Some(position) = position.map(|p| fit_on_screen(window, p, size))
        && window.outer_position().ok() != Some(position)
    {
        let _ = window.set_position(position);
    }
}

/// Moves a position so that a window of this size lies wholly inside the work area of the
/// screen it is on. A place remembered for a small character would otherwise leave the
/// feet of a full-body one below the edge of the screen.
fn fit_on_screen(
    window: &tauri::WebviewWindow,
    position: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let monitors = window.available_monitors().unwrap_or_default();
    let centre = (
        position.x + size.width as i32 / 2,
        position.y + size.height as i32 / 2,
    );
    let holds = |m: &&tauri::Monitor| {
        let (p, s) = (m.position(), m.size());
        centre.0 >= p.x
            && centre.0 < p.x + s.width as i32
            && centre.1 >= p.y
            && centre.1 < p.y + s.height as i32
    };
    let Some(monitor) = monitors.iter().find(holds).or(monitors.first()) else {
        return position;
    };
    let area = monitor.work_area();
    let (left, top) = (area.position.x, area.position.y);
    let right = left + area.size.width as i32 - size.width as i32;
    let bottom = top + area.size.height as i32 - size.height as i32;
    PhysicalPosition::new(
        position.x.min(right).max(left),
        position.y.min(bottom).max(top),
    )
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
        // Closing either full window hides it and leaves the other alone: Franziska does not
        // need Studio open, and a change not yet applied in Studio is still there next time.
        (MAIN | CONFIG, WindowEvent::CloseRequested { api, .. }) => {
            api.prevent_close();
            if let Some(window) = app.get_webview_window(window.label()) {
                set_shown(&window, false);
            }
            let to_tray = app
                .try_state::<Arc<Core>>()
                .and_then(|core| settings::get(&core, "general").ok())
                .and_then(|g| g["close_to_tray"].as_bool())
                .unwrap_or(true);
            // Kept in the tray, the application and the character go on running. Otherwise
            // it ends with the last of the two windows, not with whichever closes first.
            if !to_tray && !other_window_shown(app, window.label()) {
                app.exit(0);
            }
        }
        (MAIN | CONFIG, WindowEvent::ThemeChanged(_)) => dress_full_windows(app),
        // A place on another window is that window's, not one to come back to.
        (CHARACTER, WindowEvent::Moved(position)) if !crate::perch::active() => {
            remember_position(app, *position)
        }
        (label, WindowEvent::Moved(position))
            if label.starts_with("widget-") || label == "quick" =>
        {
            remember_surface_position(app, label, *position)
        }
        // The wheel is transient: it closes as soon as attention leaves it.
        ("wheel", WindowEvent::Focused(false)) => {
            if let Some(window) = app.get_webview_window("wheel") {
                set_shown(&window, false);
            }
        }
        (label, WindowEvent::CloseRequested { api, .. })
            if label.starts_with("widget-") || label == "quick" || label == "wheel" =>
        {
            api.prevent_close();
            run_op(
                app,
                "surface.show",
                json!({ "surface": label, "visible": false }),
            );
        }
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

pub fn setup(app: &mut tauri::App, core: &Arc<Core>, launch: Launch) -> tauri::Result<()> {
    let handle = app.handle().clone();
    let suffix = profile_suffix(&core.profile.name);
    // The character is made here and not in the configuration file, because only a window
    // made with an owner stays out of Alt+Tab.
    crate::taskbar::prepare_small_windows();
    small_window(&handle, CHARACTER, CHARACTER_SIZE)
        .maximizable(false)
        .minimizable(false)
        .build()
        .map(|window| set_shown(&window, false))?;
    // The main window is described in the configuration file but made here, so that its page
    // starts with the look.
    let main = app.config().app.windows.iter().find(|w| w.label == MAIN);
    let main = main.expect("tauri.conf.json describes the main window");
    let main = tauri::WebviewWindowBuilder::from_config(&handle, main)?
        .title(format!("Franziska{suffix}"));
    let main = theme::prepare(&handle, main, false).build()?;
    theme::dress(&main);
    // Made hidden, but its page starts out as shown.
    set_shown(&main, false);
    let show_at_start = settings::get(core, "general")
        .ok()
        .and_then(|g| g["show_window_on_start"].as_bool())
        .unwrap_or(true);
    match launch {
        // Started for Studio: the agent window stays away until it is asked for.
        Launch::Studio => show_config(&handle, &studio_request()),
        Launch::Agent if show_at_start => show_main(&handle),
        // Quit has already ended this process, before any window (`lib.rs`).
        Launch::Agent | Launch::Quit => {}
    }

    let open = MenuItem::with_id(app, "open", "Open Franziska", true, None::<&str>)?;
    let talk = MenuItem::with_id(app, "talk", "Talk", true, None::<&str>)?;
    let toggle = MenuItem::with_id(
        app,
        "character",
        "Show or hide character",
        true,
        None::<&str>,
    )?;
    let config = MenuItem::with_id(app, "config", "Open Franziska Studio", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &config, &talk, &toggle, &separator, &quit])?;

    let mut tray = TrayIconBuilder::with_id("tray")
        .tooltip(format!("Franziska{suffix}"))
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
            "config" => run_op(app, "shell.open", studio_request()),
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
                        set_shown(&w, false);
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
    // Widgets that were shown stay shown across restarts.
    apply_widgets(&handle);
    apply_hotkeys(&handle);
    Ok(())
}

// ---- lightweight surfaces: quick interaction, the wheel and widgets -----------------

/// Size in logical pixels of each lightweight surface.
fn surface_size(label: &str) -> (f64, f64) {
    match label {
        "quick" => (460.0, 300.0),
        "wheel" => (360.0, 360.0),
        "widget-timer" => (230.0, 96.0),
        "widget-next" => (280.0, 110.0),
        _ => (260.0, 170.0),
    }
}

fn surface_window(app: &AppHandle, label: &str) -> Option<tauri::WebviewWindow> {
    if let Some(window) = app.get_webview_window(label) {
        return Some(window);
    }
    small_window(app, label, surface_size(label))
        .build()
        .map_err(|e| eprintln!("could not create the {label} surface: {e}"))
        .ok()
}

/// What the character and the lightweight surfaces share: a frameless, transparent window
/// above the others, on neither the taskbar nor Alt+Tab, hidden until it is asked for.
fn small_window<'a>(
    app: &'a AppHandle,
    label: &str,
    (width, height): (f64, f64),
) -> tauri::WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    let window =
        tauri::WebviewWindowBuilder::new(app, label, tauri::WebviewUrl::App("index.html".into()))
            .title("Franziska")
            .inner_size(width, height)
            .transparent(true)
            .decorations(false)
            .shadow(false)
            .always_on_top(true)
            .resizable(false)
            .visible(false);
    crate::taskbar::small_window(theme::prepare(app, window, true))
}

/// The module a lightweight surface belongs to; most belong to none and are always allowed.
fn surface_module(label: &str) -> Option<&'static str> {
    match label {
        "widget-habits" => Some("personal"),
        _ => None,
    }
}

fn surface_allowed(app: &AppHandle, label: &str) -> bool {
    match (surface_module(label), app.try_state::<Arc<Core>>()) {
        (Some(module), Some(core)) => crate::capability::module_enabled(&core, module),
        _ => true,
    }
}

/// Shows each widget the user chose to show whose module is on, and hides the others. The
/// choice itself is kept, so a widget returns with its module.
fn apply_widgets(app: &AppHandle) {
    let Some(core) = app.try_state::<Arc<Core>>() else {
        return;
    };
    if let Ok(Value::Object(widgets)) = settings::get(&core, "widgets") {
        for (name, shown) in widgets {
            let label = format!("widget-{name}");
            let visible = shown.as_bool().unwrap_or(false) && surface_allowed(app, &label);
            if visible || app.get_webview_window(&label).is_some() {
                apply_surface(app, &label, visible);
            }
        }
    }
}

fn apply_surface(app: &AppHandle, label: &str, visible: bool) {
    let visible = visible && surface_allowed(app, label);
    if !visible {
        if let Some(window) = app.get_webview_window(label) {
            set_shown(&window, false);
        }
        return;
    }
    let Some(window) = surface_window(app, label) else {
        return;
    };
    if label == "wheel" {
        // The wheel opens around the pointer.
        if let (Ok(cursor), Ok(size)) = (app.cursor_position(), window.outer_size()) {
            let _ = window.set_position(PhysicalPosition::new(
                cursor.x as i32 - size.width as i32 / 2,
                cursor.y as i32 - size.height as i32 / 2,
            ));
        }
    } else if let Some(core) = app.try_state::<Arc<Core>>() {
        let remembered = settings::get(&core, "surfaces").ok().and_then(|s| {
            let p = &s["positions"][label];
            Some(PhysicalPosition::new(
                p[0].as_i64()? as i32,
                p[1].as_i64()? as i32,
            ))
        });
        match remembered {
            Some(position) => {
                let _ = window.set_position(position);
            }
            None if label == "quick" => {
                let _ = window.center();
            }
            None => {}
        }
    }
    set_shown(&window, true);
    if label == "quick" || label == "wheel" {
        let _ = window.set_focus();
    }
}

fn remember_surface_position(app: &AppHandle, label: &str, position: PhysicalPosition<i32>) {
    let generation = MOVE_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let (app, label) = (app.clone(), label.to_string());
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(600)).await;
        if MOVE_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        if let Some(core) = app.try_state::<Arc<Core>>() {
            let core = core.inner().clone();
            let _ = tauri::async_runtime::spawn_blocking(move || {
                let mut positions = settings::get(&core, "surfaces")
                    .map(|s| s["positions"].clone())
                    .unwrap_or(json!({}));
                positions[label.as_str()] = json!([position.x, position.y]);
                settings::patch(&core, "surfaces", &json!({ "positions": positions }))
            })
            .await;
        }
    });
}

/// Registers the global key combinations: the wheel, quick interaction and every enabled
/// shortcut that has one. A combination that cannot be registered (taken by another
/// program, or not a valid combination) is reported on its shortcut instead of failing
/// silently.
fn apply_hotkeys(app: &AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let Some(core) = app.try_state::<Arc<Core>>() else {
        return;
    };
    let core = core.inner().clone();
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    let mut errors = std::collections::HashMap::new();

    let built_in = settings::get(&core, "shortcuts").unwrap_or(Value::Null);
    for (key, surface) in [("wheel_hotkey", "wheel"), ("quick_hotkey", "quick")] {
        let Some(combo) = built_in[key].as_str().filter(|c| !c.trim().is_empty()) else {
            continue;
        };
        let result = shortcuts.on_shortcut(combo, move |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                let shown = app
                    .get_webview_window(surface)
                    .and_then(|w| w.is_visible().ok())
                    .unwrap_or(false);
                run_op(
                    app,
                    "surface.show",
                    json!({ "surface": surface, "visible": !shown }),
                );
            }
        });
        if let Err(e) = result {
            errors.insert(
                key.to_string(),
                format!("{combo} could not be registered: {e}"),
            );
        }
    }

    let configured = crate::ext::shortcuts::list(&core.db()).unwrap_or_default();
    for shortcut in configured {
        let (Some(id), Some(combo)) = (shortcut["id"].as_str(), shortcut["hotkey"].as_str()) else {
            continue;
        };
        if !shortcut["enabled"].as_bool().unwrap_or(false) {
            continue;
        }
        let run_id = id.to_string();
        let result = shortcuts.on_shortcut(combo, move |app, _shortcut, event| {
            if event.state == ShortcutState::Pressed {
                run_op_owned(app, "shortcut.run", json!({ "id": run_id }));
            }
        });
        if let Err(e) = result {
            errors.insert(
                id.to_string(),
                format!("{combo} could not be registered: {e}"),
            );
        }
    }
    *core.hotkey_errors.lock().unwrap() = errors;
    let _ = app.emit("core", json!({ "topic": "hotkeys.changed", "payload": {} }));
}

fn run_op_owned(app: &AppHandle, name: &'static str, input: Value) {
    run_op(app, name, input);
}
