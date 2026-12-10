//! Franziska Studio's own executable. It holds no application code: it starts the host
//! beside it with the Studio flag and ends. The host either becomes the application and opens
//! Studio, or finds the application already running and hands the request to it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[allow(dead_code)]
#[path = "launch.rs"]
mod launch;

use std::process::Command;

fn main() {
    let host = match std::env::current_exe() {
        Ok(path) => path.with_file_name(launch::executable(launch::HOST_BINARY)),
        Err(e) => fail(&format!("Its own location could not be read: {e}")),
    };
    let started = Command::new(&host)
        .arg(launch::STUDIO_FLAG)
        .args(std::env::args_os().skip(1))
        .spawn();
    if let Err(e) = started {
        fail(&format!("{} could not be started: {e}", host.display()));
    }
}

/// A release build has no console, so the reason is shown in a message box.
fn fail(reason: &str) -> ! {
    eprintln!("Franziska Studio could not start. {reason}");
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW};
        use windows::core::HSTRING;
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(reason),
                &HSTRING::from("Franziska Studio could not start"),
                MB_OK | MB_ICONERROR,
            );
        }
    }
    std::process::exit(1);
}
