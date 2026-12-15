---
id: 2026-12-01-config-window-and-titlebar
title: Configuration in its own window, and custom title bars
date: 2026-12-01
kind: decision
summary: The configuration workspace moves to its own non-modal window; both full windows drop the system title bar for one drawn in the theme.
tags: [ui, windows, navigation, tauri]
decided-by: owner
owner-words: "allow configuration to open a separate window and not in the same window as normal (don't lock the other window when this is open), and in both windows remove the windows title bar" (2026-11-30)
---

# Configuration in its own window, and custom title bars

## Context
Configuration replaced the main workspace inside the primary window, so the two could not be used
side by side. The owner asked for configuration in a separate window that does not lock the other,
and for both windows to carry the application's theme up to the top edge. SPEC R18 and its
constraint required one primary window; they were changed at the owner's request.

## Decision
- Two windows of one frontend, `main` and `config`; the window label selects the root. Each window
  has its own navigation store. A link to the other workspace runs `shell.open`; the shell brings
  that window forward (creating `config` on first use, with the request in an initialization
  script) and the target window applies the request from the broadcast event.
- Closing the configuration window hides it, so unapplied changes stay; Ctrl+, opens it from the
  primary window and closes it from itself.
- Both windows use `decorations: false` and `app/TitleBar.tsx` (drag regions, minimize, maximize or
  restore, close). The status bar is the title bar. A development or test profile is shown as a
  chip because the system title that named it is no longer visible.

## Alternatives considered
- Keep configuration in the primary window: rejected by the owner.
- Create the configuration window at start, hidden: costs a second webview for every session.
- Destroy the configuration window on close: loses unapplied changes.

## Evidence
- Verified in the dev profile: the main window opens configuration in a second window and keeps
  its destination; links in both directions move only the target window; closing hides the window
  and Ctrl+, brings it back at the same section; maximize and restore toggle; `is_decorated` is
  false for both, a screen capture shows no system title bar, and both windows keep `WS_THICKFRAME`
  (edge resizing, snap). `pnpm verify` passed.
- Not verified: dragging and edge resizing with a real mouse (desktop control could not reach the
  development build), and first creation of the configuration window with a section target (the
  same path was exercised without a target).
