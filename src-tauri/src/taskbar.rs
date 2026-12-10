//! Gives the Studio window its own place on the Windows taskbar. Both windows belong to one
//! process, which Windows would otherwise group under one button that relaunches the host. A
//! window-level application id separates them, and the relaunch properties make pinning that
//! button start the Studio launcher.
//! Reference: "Application User Model IDs", learn.microsoft.com/windows/win32/shell/appids.
//!
//! It also keeps the small windows (the character, quick interaction, the wheel, widgets) out
//! of Alt+Tab. Skipping the taskbar does not do that: the windowing library (tao 0.38) gives
//! every window without an owner the application-window style, which Alt+Tab lists, and writes
//! its own styles again on each change, so a style set here would not last. A window with an
//! owner gets no such style, so the small windows are owned by one window that is never shown.
//! Reference: "Window Features", owned windows, learn.microsoft.com/windows/win32/winmsg.

use crate::launch;

/// Builds a small window: one that is on neither the taskbar nor Alt+Tab. Call it on the main
/// thread during setup first, so the window owning them is made where messages are handled.
pub fn small_window<'a, R: tauri::Runtime, M: tauri::Manager<R>>(
    builder: tauri::WebviewWindowBuilder<'a, R, M>,
) -> tauri::WebviewWindowBuilder<'a, R, M> {
    let builder = builder.skip_taskbar(true);
    #[cfg(windows)]
    let builder = match imp::owner() {
        Some(owner) => builder.owner_raw(owner),
        None => builder,
    };
    builder
}

/// Makes the window that owns the small ones. Without it they still work and only show in
/// Alt+Tab.
pub fn prepare_small_windows() {
    #[cfg(windows)]
    if imp::owner().is_none() {
        eprintln!("the small windows have no owner and will show in Alt+Tab");
    }
}

/// Marks a window as Franziska Studio. `identifier` is the application's, so each data profile
/// has its own taskbar identity. Failure is reported and otherwise harmless: the window then
/// shares the host's button.
pub fn mark_studio(window: &tauri::WebviewWindow, identifier: &str) {
    #[cfg(windows)]
    if let Err(e) = imp::mark(window, &format!("{identifier}.studio")) {
        eprintln!("the Studio window has no taskbar identity of its own: {e}");
    }
    #[cfg(not(windows))]
    let _ = (window, identifier);
}

/// The launcher beside the running host, if it is there.
fn studio_launcher() -> Option<std::path::PathBuf> {
    let path = std::env::current_exe()
        .ok()?
        .with_file_name(launch::executable(launch::STUDIO_BINARY));
    path.is_file().then_some(path)
}

#[cfg(windows)]
mod imp {
    use std::mem::ManuallyDrop;
    use windows::Win32::Foundation::{HWND, PROPERTYKEY};
    use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
    use windows::Win32::System::Variant::VT_LPWSTR;
    use windows::Win32::UI::Shell::PropertiesSystem::{
        IPropertyStore, SHGetPropertyStoreForWindow,
    };
    use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WS_EX_TOOLWINDOW, WS_POPUP};
    use windows::core::w;
    use windows::core::{GUID, PWSTR};

    /// System.AppUserModel.*: the format id they share and each property's number.
    const APP_USER_MODEL: GUID = GUID::from_u128(0x9F4C2855_9F79_4B39_A8D0_E1D42DE1D5F3);
    const RELAUNCH_COMMAND: u32 = 2;
    const RELAUNCH_ICON_RESOURCE: u32 = 3;
    const RELAUNCH_DISPLAY_NAME_RESOURCE: u32 = 4;
    const ID: u32 = 5;

    /// The never-shown window that owns the small ones, made on first use. Zero means it
    /// could not be made.
    static OWNER: std::sync::OnceLock<isize> = std::sync::OnceLock::new();

    pub fn owner() -> Option<HWND> {
        let raw = *OWNER.get_or_init(|| {
            unsafe {
                CreateWindowExW(
                    WS_EX_TOOLWINDOW,
                    w!("STATIC"),
                    w!("Franziska"),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    None,
                    None,
                    None,
                    None,
                )
            }
            .map(|hwnd| hwnd.0 as isize)
            .unwrap_or(0)
        });
        (raw != 0).then_some(HWND(raw as *mut std::ffi::c_void))
    }

    pub fn mark(window: &tauri::WebviewWindow, id: &str) -> Result<(), String> {
        let hwnd = window.hwnd().map_err(|e| e.to_string())?;
        let store: IPropertyStore =
            unsafe { SHGetPropertyStoreForWindow(hwnd) }.map_err(|e| e.to_string())?;
        // The relaunch properties need the id, and a relaunch command needs a display name.
        set(&store, ID, id)?;
        if let Some(launcher) = super::studio_launcher() {
            let launcher = launcher.to_string_lossy();
            set(&store, RELAUNCH_COMMAND, &format!("\"{launcher}\""))?;
            set(&store, RELAUNCH_DISPLAY_NAME_RESOURCE, "Franziska Studio")?;
            set(&store, RELAUNCH_ICON_RESOURCE, &format!("{launcher},0"))?;
        }
        unsafe { store.Commit() }.map_err(|e| e.to_string())
    }

    fn set(store: &IPropertyStore, property: u32, value: &str) -> Result<(), String> {
        let key = PROPERTYKEY {
            fmtid: APP_USER_MODEL,
            pid: property,
        };
        let mut text: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
        // The value borrows `text`, so it is never cleared as an owning variant would be;
        // the store copies it.
        let mut variant = ManuallyDrop::new(PROPVARIANT::default());
        unsafe {
            let inner = &mut *variant.Anonymous.Anonymous;
            inner.vt = VT_LPWSTR;
            inner.Anonymous.pwszVal = PWSTR(text.as_mut_ptr());
            store
                .SetValue(&key, &*variant)
                .map_err(|e| format!("property {property}: {e}"))
        }
    }
}
