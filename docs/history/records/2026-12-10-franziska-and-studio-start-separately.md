---
id: 2026-12-10-franziska-and-studio-start-separately
title: Franziska and Franziska Studio start separately, in one process
date: 2026-12-10
kind: decision
summary: The primary window is named Franziska and the configuration window Franziska Studio; each has its own executable, and the Studio one is a launcher that hands its request to the single host process.
tags: [ui, windows, tauri, architecture, packaging]
decided-by: agent
---

# Franziska and Franziska Studio start separately, in one process

## Context
The owner asked for two windows with different purposes, each startable on its own: Franziska for
conversation and everyday use, Franziska Studio for configuring and managing the agent and looking
into its workings. Until now one executable opened the primary window (titled "Franziska Studio"),
and the configuration window could only be opened from inside it or from the tray. Separate
executables were allowed "if appropriate", as parts of one application that share data and services.

## Decision
By the owner: the two windows, their names and purposes, and that each is launchable on its own.

By the assistant, from that:
- **Which window is which.** Franziska is the primary window (main workspace, label `main`);
  Franziska Studio is the configuration window (configuration workspace, label `config`). This
  replaces the assistant's earlier reading in
  [2026-12-10-personal-use-open-workings](2026-12-10-personal-use-open-workings.md) that the Studio
  window was the primary window and the agent window the desktop character. Labels, workspace names
  and ids (P.., C..) stay as they are.
- **One host process, a launcher for Studio.** `franziska.exe` is the application.
  `franziska-studio.exe` is a small launcher with no application code: it starts the host beside it
  with `--studio`. The host opens Studio alone, or, when the application already runs, the
  single-instance plugin forwards the arguments and the running process brings Studio forward.
- **One frontend, one crate.** Both windows keep loading the same bundle and the window label picks
  the root, so the design system, components and styles exist once. Both executables are `[[bin]]`
  targets of the same crate.
- **Taskbar.** The Studio window gets a window-level AppUserModelID with relaunch command, name and
  icon, so Windows shows it as an entry apart from Franziska and pinning it pins the launcher.
- **Closing.** Either window closes to hidden. With "keep running" off, the application ends when
  the last of the two is closed, not when the primary window is.
- The product name becomes "Franziska" (installer, start menu); the identifier and so the data
  folder, credentials and single-instance scope are unchanged.

## Alternatives considered
- **Two full applications, each with its own backend.** Rejected: the core is single by design (one
  SQLite connection, one scheduler owner per profile, `profile.lock`); two processes would need a
  service and a protocol between them for no gain to one user.
- **Two full Tauri executables of the same crate** (both link the whole application, whichever
  starts first becomes the host). Works through the single-instance plugin, which is keyed by the
  identifier, but doubles link time and size and leaves the process named after whichever started
  first.
- **One executable and two shortcuts** (`franziska.exe` and `franziska.exe --studio`). The least
  code, and what the launcher does internally. Not chosen alone because a shortcut is not something
  the taskbar, the start menu search or "open with" treat as a program of its own; the launcher
  costs about forty lines.
- **Two frontends or two HTML entries.** Rejected: it would duplicate the shell of the page for no
  benefit; the label already selects the root.

## Consequences
- The host binary is `franziska.exe`, no longer `franziska-studio.exe`: scripts that find the
  process by name default to `franziska`, and the project root keeps two shortcuts.
- `tauri dev` builds only the host. With a dev build running, `src-tauri\target\debug\franziska.exe
  --studio` opens Studio in it.
- A window must not be created from the single-instance callback (it runs on the main thread, where
  Tauri documents a deadlock on Windows), so a later launch asks for Studio through `shell.open`.
- M18 (open workings) was designed with workings shown beside what they explain in the primary
  window. R18 now places them in Franziska Studio; DESIGN.md marks the placement open for M18's plan.
- The NSIS installer packs only the main binary, so it does not carry the launcher. Not addressed
  while the application is built for the owner's use from the release folder.
- Both windows still use the same icon. A separate Studio icon needs a drawn asset.

## Sources
- Tauri single-instance plugin 2.5.5, `src/platform_impl/windows.rs`: named mutex and message
  window from the identifier, arguments forwarded by `WM_COPYDATA`. https://v2.tauri.app/plugin/single-instance/
- Microsoft, "Application User Model IDs": window-level ids through `SHGetPropertyStoreForWindow`,
  relaunch properties. https://learn.microsoft.com/windows/win32/shell/appids
