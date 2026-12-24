---
id: 2026-12-24-hidden-windows-kept-drawing
title: Hidden windows kept drawing
date: 2026-12-24
kind: finding
summary: Hiding a Tauri window leaves its WebView2 page "visible", so render loops ran on; every show and hide now switches the web view too, through one helper.
tags: [performance, windows, webview, character]
related: [2026-11-30-vrm-character-renderer]
commits: [9ce80a3]
---

# Hidden windows kept drawing

## Context
Measured on the release build of 9ce80a3 (reported by the coordinating session): with the main
window and the character hidden, WebView2 used about 7% of one core and 183 to 213 MB; with only
the main window hidden and the built-in character with the orb shown, 15%. Both hidden pages
reported `document.hidden` false, so the avatars' loops, which stop on it, never stopped.

## What happened
- Verified in the source of the locked versions: `Window::hide` in tauri-runtime-wry 2.13.0 only
  hides the native window. wry 0.58.2 calls `ICoreWebView2Controller::SetIsVisible` at creation,
  always with true because the window's `visible(false)` is not passed on, and in its own
  `set_visible`, which only Tauri's `Webview::show` and `hide` reach.
- Microsoft's reference for `IsVisible` says the host must set it beside `ShowWindow`, and that
  Chromium then throttles animations and other tasks.
- `shell::set_shown` now changes window and web view together, in one step on the main thread, for
  every window, and once for the two windows made hidden at start.

## Alternatives rejected
- `with_webview` and `SetIsVisible` by hand: `Webview::hide` already does it, without COM code.
- A visibility flag in each component: misses CSS animations and every future loop.
- `TrySuspend`: stops scripts, so a hidden page would miss events.

## Follow-up
Not verified: idle use after the change, so whether this was the whole cause is unknown. A
minimized window is not covered; Microsoft recommends the same call there.
