mod agent;
mod approval;
mod capability;
mod character;
mod context;
mod conversation;
mod core;
mod embed;
mod ext;
mod extensions;
mod history;
mod jobs;
mod launch;
mod learn;
mod memory;
mod ops;
mod perch;
mod persona;
mod presentation;
mod profile;
mod recall;
mod settings;
mod shell;
mod store;
mod system;
mod taskbar;
mod theme;
mod trace;
mod voice;

use crate::core::{Core, OpError};
use serde_json::{Value, json};
use std::sync::Arc;
use tauri::Manager;

/// The single command every surface uses: run one named operation.
#[tauri::command]
async fn op(
    core: tauri::State<'_, Arc<Core>>,
    name: String,
    input: Option<Value>,
) -> Result<Value, OpError> {
    let core = core.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        ops::execute(&core, &name, input.unwrap_or(Value::Null))
    })
    .await
    .map_err(|e| OpError::internal(e.to_string()))?
}

/// Restarts the process; used after a restore has been staged.
#[tauri::command]
fn app_restart(app: tauri::AppHandle) {
    app.restart();
}

fn start(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let identifier = app.config().identifier.clone();
    let name = profile::profile_name(&identifier);
    let dir = app.path().app_data_dir()?;
    // Owning the profile comes before anything reads or writes it.
    let profile = profile::Profile::open(name, &dir)?;
    let restored = store::apply_pending_restore(&dir)?;
    let conn = store::open(&profile.db_path())?;
    conversation::reconcile_interrupted(&conn)?;

    let handle = app.handle().clone();
    let core = Core::new(
        profile,
        conn,
        Box::new(move |topic, payload| shell::on_event(&handle, topic, payload)),
    );
    if let Some(kept) = restored {
        settings::patch(
            &core,
            "restore",
            &json!({ "review_pending": true, "kept_file": kept.to_string_lossy() }),
        )
        .map_err(|e| e.message)?;
    }
    app.manage(core.clone());
    agent::model::register();
    extensions::start(&core);
    learn::start(&core);
    // Follows changes to the look for as long as the application runs.
    app.manage(theme::watch(&core));
    shell::setup(app, &core, launch::requested(std::env::args()))?;
    Ok(())
}

/// Ends a process started only to quit a running application when none was running. Plugins are
/// set up in the order they are added and before any window exists, so right after the
/// single-instance plugin, which has by then handed the request to a running application and
/// ended this process, nothing has been started or opened yet.
fn quit_without_instance() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    tauri::plugin::Builder::new("quit-without-instance")
        .setup(|_, _| {
            if launch::requested(std::env::args()) == launch::Launch::Quit {
                std::process::exit(0);
            }
            Ok(())
        })
        .build()
}

/// The dev and test builds of the owner's applications share a folder of their own, so that
/// they find each other and never write the personal one's model or appearance presets.
fn share_apart_from_personal(identifier: &str) {
    let development = identifier.ends_with(".dev") || identifier.ends_with(".test");
    let Some(roaming) = std::env::var_os("APPDATA").filter(|_| development) else {
        return;
    };
    let shared = std::path::Path::new(&roaming).join("Agentic.dev");
    for (name, folder) in [
        ("AGENTIC_PRESETS_DIR", shared.join("presets")),
        (agent_kit::paths::SHARED_DIR_ENV, shared),
    ] {
        if std::env::var_os(name).is_none() {
            // SAFETY: called first thing in `run`, before any other thread exists.
            unsafe { std::env::set_var(name, folder) };
        }
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let context = tauri::generate_context!();
    share_apart_from_personal(&context.config().identifier);
    tauri::Builder::default()
        // Must be the first plugin: a second launch in the same profile ends at once and this
        // instance does what that launch asked for.
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            shell::open(app, launch::requested(args));
        }))
        .plugin(quit_without_instance())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            op,
            app_restart,
            shell::character_passthrough,
            shell::character_pointer,
            perch::character_drop,
            perch::character_lift
        ])
        .setup(|app| {
            if let Err(e) = start(app) {
                eprintln!("Franziska could not start: {e}");
                std::process::exit(1);
            }
            Ok(())
        })
        .on_window_event(shell::on_window_event)
        .run(context)
        .expect("error while running the application");
}
