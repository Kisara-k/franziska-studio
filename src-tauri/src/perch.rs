//! Sitting on other windows. When the character is dropped with its seat on the top edge of
//! a window, it stays seated there and follows that window; when the window is closed,
//! minimized or leaves no room, the character falls to the bottom of the screen. Nothing
//! here reads what a window shows: only where its edges are.

use crate::shell::CHARACTER;
use serde_json::json;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition};

/// A rectangle on the screen in physical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    fn holds(&self, x: i32, y: i32) -> bool {
        x >= self.left && x < self.right && y >= self.top && y < self.bottom
    }
}

/// How far above or below an edge the seat may be dropped and still land on it, in pixels.
const REACH: i32 = 28;
/// The seat must be this far in from the window's corners.
const INSET: i32 = 12;
/// A window narrower or lower than this is not something to sit on (tool tips, badges).
const MIN_SIZE: (i32, i32) = (200, 60);
/// Downward acceleration of a fall, in pixels per second squared.
const GRAVITY: f64 = 4200.0;

/// The window to sit on: the first in front-to-back order whose top edge is within reach of
/// the seat and is not covered there by a window in front of it.
pub fn find_seat(windows: &[Rect], seat: (i32, i32)) -> Option<usize> {
    let (x, y) = seat;
    windows.iter().enumerate().position(|(i, w)| {
        x >= w.left + INSET
            && x < w.right - INSET
            && (y - w.top).abs() <= REACH
            && !windows[..i].iter().any(|front| front.holds(x, w.top))
    })
}

/// Where the character sits: on which window, and how far from its left edge.
#[derive(Clone, Copy)]
struct Perch {
    window: isize,
    /// The character window's left edge relative to the seat window's left edge.
    dx: i32,
    /// The seat's distance below the top of the character window.
    seat: i32,
    /// The head's distance below the top of the character window: it must stay on screen.
    head: i32,
}

static PERCH: Mutex<Option<Perch>> = Mutex::new(None);
/// Counts every sitting down and getting up, so a follower of an earlier seat stops.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// Whether the character is seated on a window right now. Its place is then not remembered:
/// it belongs to that window, not to the screen.
pub fn active() -> bool {
    PERCH.lock().unwrap().is_some()
}

fn emit(app: &AppHandle, state: &str) {
    let _ = app.emit(
        "core",
        json!({ "topic": "character.perch", "payload": { "state": state } }),
    );
}

/// Called when the character has been set down. `seat` and `head` are the heights of its
/// seat and of the top of its head, as fractions of the window's height from the top.
/// Returns whether it now sits on a window.
#[tauri::command]
pub fn character_drop(app: AppHandle, seat: f64, head: f64) -> bool {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    *PERCH.lock().unwrap() = None;
    let Some(window) = app.get_webview_window(CHARACTER) else {
        return false;
    };
    let (Ok(at), Ok(size)) = (window.outer_position(), window.outer_size()) else {
        return false;
    };
    if !(0.0..=1.0).contains(&seat) || !(0.0..=1.0).contains(&head) {
        return false;
    }
    let seat_px = (seat * size.height as f64) as i32;
    let head_px = (head * size.height as f64) as i32;
    let point = (at.x + size.width as i32 / 2, at.y + seat_px);
    let targets = native::windows();
    let rects: Vec<Rect> = targets.iter().map(|t| t.1).collect();
    let Some(found) = find_seat(&rects, point) else {
        return false;
    };
    let (target, rect) = targets[found];
    // Sitting there must leave the head on the screen.
    let top = window
        .current_monitor()
        .ok()
        .flatten()
        .map(|m| m.position().y)
        .unwrap_or(0);
    if rect.top - seat_px + head_px < top {
        return false;
    }
    let perch = Perch {
        window: target,
        dx: at.x - rect.left,
        seat: seat_px,
        head: head_px,
    };
    *PERCH.lock().unwrap() = Some(perch);
    let _ = window.set_position(PhysicalPosition::new(at.x, rect.top - seat_px));
    follow(app, perch, GENERATION.load(Ordering::SeqCst));
    true
}

/// Called when the character is picked up: it no longer belongs to the window it sat on.
#[tauri::command]
pub fn character_lift() {
    GENERATION.fetch_add(1, Ordering::SeqCst);
    *PERCH.lock().unwrap() = None;
}

/// Keeps the seated character on its window until it gets up, then lets it fall if the
/// window has gone.
fn follow(app: AppHandle, perch: Perch, generation: u64) {
    std::thread::spawn(move || {
        let current = || GENERATION.load(Ordering::SeqCst) == generation;
        let mut last = None;
        loop {
            std::thread::sleep(Duration::from_millis(16));
            if !current() {
                return;
            }
            let Some(window) = app.get_webview_window(CHARACTER) else {
                return;
            };
            let top = window
                .current_monitor()
                .ok()
                .flatten()
                .map(|m| m.position().y)
                .unwrap_or(0);
            let rect = native::rect(perch.window)
                .filter(|r| r.top - perch.seat + perch.head >= top)
                .filter(|_| window.is_visible().unwrap_or(false));
            let Some(rect) = rect else {
                break;
            };
            if last != Some(rect) {
                last = Some(rect);
                // The window may have become narrower than where the character sat.
                let width = window.outer_size().map(|s| s.width as i32).unwrap_or(0);
                let lowest = rect.left + INSET - width / 2;
                let highest = rect.right - INSET - width / 2;
                let x = (rect.left + perch.dx).min(highest).max(lowest);
                let _ = window.set_position(PhysicalPosition::new(x, rect.top - perch.seat));
            }
        }
        // The seat is gone: fall to the bottom of the screen the character is on.
        if !current() {
            return;
        }
        *PERCH.lock().unwrap() = None;
        emit(&app, "falling");
        fall(&app, current);
        emit(&app, "landed");
    });
}

fn fall(app: &AppHandle, current: impl Fn() -> bool) {
    let Some(window) = app.get_webview_window(CHARACTER) else {
        return;
    };
    let (Ok(at), Ok(size), Ok(Some(monitor))) = (
        window.outer_position(),
        window.outer_size(),
        window.current_monitor(),
    ) else {
        return;
    };
    let area = monitor.work_area();
    let floor = area.position.y + area.size.height as i32 - size.height as i32;
    let step = Duration::from_millis(16);
    let (mut y, mut speed) = (at.y as f64, 0.0);
    while y < floor as f64 && current() {
        std::thread::sleep(step);
        speed += GRAVITY * step.as_secs_f64();
        y = (y + speed * step.as_secs_f64()).min(floor as f64);
        let _ = window.set_position(PhysicalPosition::new(at.x, y as i32));
    }
}

/// Whether the main mouse button is held down, wherever the pointer is. The character's
/// window cannot tell from its own events while the system drags it.
pub fn button_down() -> bool {
    native::button_down()
}

#[cfg(windows)]
mod native {
    use super::{MIN_SIZE, Rect};
    use windows::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows::Win32::Graphics::Dwm::{
        DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute,
    };
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON, VK_RBUTTON};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GWL_EXSTYLE, GetClassNameW, GetSystemMetrics, GetWindowLongW,
        GetWindowTextLengthW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
        SM_SWAPBUTTON, WS_EX_TRANSPARENT,
    };
    use windows::core::BOOL;

    fn handle(window: isize) -> HWND {
        HWND(window as *mut core::ffi::c_void)
    }

    /// The visible bounds of a window that is on screen and not minimized or hidden away
    /// (on another virtual desktop, or a suspended application).
    pub fn rect(window: isize) -> Option<Rect> {
        let hwnd = handle(window);
        unsafe {
            if !IsWindow(Some(hwnd)).as_bool()
                || !IsWindowVisible(hwnd).as_bool()
                || IsIconic(hwnd).as_bool()
            {
                return None;
            }
            let mut cloaked = 0u32;
            let _ = DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                (&raw mut cloaked).cast(),
                size_of::<u32>() as u32,
            );
            if cloaked != 0 {
                return None;
            }
            let mut r = RECT::default();
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                (&raw mut r).cast(),
                size_of::<RECT>() as u32,
            )
            .ok()?;
            Some(Rect {
                left: r.left,
                top: r.top,
                right: r.right,
                bottom: r.bottom,
            })
        }
    }

    /// Other applications' windows that can be sat on, front to back.
    pub fn windows() -> Vec<(isize, Rect)> {
        unsafe extern "system" fn each(hwnd: HWND, found: LPARAM) -> BOOL {
            let found = unsafe { &mut *(found.0 as *mut Vec<(isize, Rect)>) };
            let window = hwnd.0 as isize;
            let mut pid = 0u32;
            let mut class = [0u16; 64];
            let (own, titled, desktop) = unsafe {
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                let len = GetClassNameW(hwnd, &mut class).max(0) as usize;
                let class = String::from_utf16_lossy(&class[..len]);
                (
                    pid == GetCurrentProcessId(),
                    GetWindowTextLengthW(hwnd) > 0,
                    // The desktop itself, and overlays that let clicks through (another
                    // application's on-screen companion, a screen ruler): neither is a
                    // window to sit on, nor does it cover one.
                    class == "Progman"
                        || class == "WorkerW"
                        || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT.0 != 0,
                )
            };
            if own || !titled || desktop {
                return true.into();
            }
            if let Some(r) = rect(window)
                && r.right - r.left >= MIN_SIZE.0
                && r.bottom - r.top >= MIN_SIZE.1
            {
                found.push((window, r));
            }
            true.into()
        }
        let mut found: Vec<(isize, Rect)> = Vec::new();
        unsafe {
            let _ = EnumWindows(Some(each), LPARAM(&raw mut found as isize));
        }
        found
    }

    pub fn button_down() -> bool {
        unsafe {
            // The main button is the right one when the user has swapped them.
            let key = if GetSystemMetrics(SM_SWAPBUTTON) != 0 {
                VK_RBUTTON
            } else {
                VK_LBUTTON
            };
            (GetAsyncKeyState(key.0 as i32) as u16 & 0x8000) != 0
        }
    }
}

#[cfg(not(windows))]
mod native {
    use super::Rect;
    pub fn rect(_window: isize) -> Option<Rect> {
        None
    }
    pub fn windows() -> Vec<(isize, Rect)> {
        Vec::new()
    }
    pub fn button_down() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
        Rect {
            left,
            top,
            right,
            bottom,
        }
    }

    #[test]
    fn sits_on_a_top_edge_within_reach_and_nowhere_else() {
        let windows = [rect(100, 300, 900, 800)];
        assert_eq!(find_seat(&windows, (500, 300)), Some(0));
        assert_eq!(find_seat(&windows, (500, 300 - REACH)), Some(0));
        assert_eq!(find_seat(&windows, (500, 300 + REACH)), Some(0));
        // Too far above, in the middle of the window, on its bottom edge, beside it, on a corner.
        assert_eq!(find_seat(&windows, (500, 300 - REACH - 1)), None);
        assert_eq!(find_seat(&windows, (500, 550)), None);
        assert_eq!(find_seat(&windows, (500, 800)), None);
        assert_eq!(find_seat(&windows, (950, 300)), None);
        assert_eq!(find_seat(&windows, (104, 300)), None);
    }

    #[test]
    fn prefers_the_window_in_front_and_skips_an_edge_that_is_covered() {
        // Front to back: a small window in front of a large one, both with an edge in reach.
        let both = [rect(400, 310, 700, 600), rect(100, 300, 900, 800)];
        assert_eq!(find_seat(&both, (500, 305)), Some(0));
        // Beside the front window only the back one is there.
        assert_eq!(find_seat(&both, (200, 305)), Some(1));
        // The back window's edge runs behind a window in front of it: nothing to sit on there.
        let covered = [rect(400, 100, 700, 600), rect(100, 300, 900, 800)];
        assert_eq!(find_seat(&covered, (500, 300)), None);
        assert_eq!(find_seat(&covered, (200, 300)), Some(1));
    }
}
