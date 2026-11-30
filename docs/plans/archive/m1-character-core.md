---
status: completed
milestone: M1
updated: 2026-11-30
---

# M1: character core

Implementation plan for M1 in [../PLAN.md](../../PLAN.md): the desktop foundation, text conversation
with the character, personality, and the character's presence on the desktop with a temporary
visual. Requirements and criteria are in [../SPEC.md](../../SPEC.md) (R10 conversation, R11
conversation and support preferences, R12 personality and character, R17 provider, R18 part, N1,
N6, N7, N9, AC13), the design in [../ARCHITECTURE.md](../../ARCHITECTURE.md), the interface in
[../DESIGN.md](../../DESIGN.md).

At the end of M1 the user can launch the application, see the character on the desktop, talk with
it in text in the primary window, watch it react (idle, thinking, speaking, expression), change its
personality and support style, show, hide or swap its visual, and find conversation and settings
intact after a restart. No voice, no rendered 3D character, no memory beyond conversation history,
and no productivity extension yet.

## Context
- [verified 2026-11-30] No application code. Toolchain on this machine: rustc and cargo 1.100.0
  (`stable-x86_64-pc-windows-msvc`), Node 26.13.0, pnpm 12.16.1, Visual Studio Community 2022
  17.14 with the C++ x64 tools, WebView2 runtime 158. `cargo tauri` is not installed; the CLI comes
  from the `@tauri-apps/cli` package.
- [reported, tauri.app/release read 2026-11-30] Current stable: tauri 2.13.0, `@tauri-apps/cli` and
  `@tauri-apps/api` 2.13.0, plugins single-instance 2.6.0, window-state 2.6.0, tauri-driver 2.2.0.
  The tray is a core feature (`tray-icon`), not a plugin.
- [reported, tauri.app/start/create-project] In an existing directory: `pnpm create vite .`, then
  `pnpm add -D @tauri-apps/cli@latest`, then `pnpm tauri init`; run with `pnpm tauri dev`. Add
  `server.watch.ignored: ["**/src-tauri/**"]` to the Vite config.
- [reported, tauri.app/develop/tests] A mock runtime exists for Rust-side tests; WebDriver end-to-end
  tests work on Windows.
- [reported, Tauri 2 docs read 2026-11-30; pages under References] Facts the design relies on:
  - Windows are declared in `app.windows[]`, each with a unique `label`, and support `transparent`,
    `decorations`, `alwaysOnTop`, `skipTaskbar`, `shadow`, `resizable` and `focusable`. Click-through
    is set at run time with `setIgnoreCursorEvents`; no configuration key for it was found. On
    Windows an undecorated window with shadow shows a 1 px border.
  - Permissions are granted per window label in `src-tauri/capabilities/`; a window matching no
    capability has no access to commands, and every window setter needs its own permission.
  - `tauri dev` and `tauri build` accept `--config <file>`, merged as a JSON Merge Patch; overriding
    `identifier` and `productName` this way is the documented approach for build flavors. Arrays
    such as `app.windows` are replaced whole, not merged.
  - The single-instance plugin must be the first plugin registered; its callback receives the app
    handle, the arguments and the working directory.
  - Channels (`tauri::ipc::Channel`) are the recommended way to stream from Rust to the frontend;
    events are for small notifications to several listeners.
  - There is no official plugin for the operating system's credential store.
- [unknown] Whether single-instance is keyed on the identifier on Windows (the docs state it only
  for Linux); how reliable hit testing and focus are for a transparent always-on-top window.
- Prior decisions: `2026-11-30-initial-stack`, `2026-11-30-modular-monolith`,
  `2026-11-30-text-agent-first`. Open contracts come from
  [../reviews/2026-11-30-architecture-critic.md](../../reviews/2026-11-30-architecture-critic.md); F3,
  F6 and F7 concern tool calls, due times and timers and are settled in the M5 plan; F2 is set aside
  with its topic in [../DEFERRED.md](../../DEFERRED.md).

## Settled decisions
Proposed defaults. Each can be changed before its task starts; later ones cost more to change.

| Topic | Decision for M1 | Rejected |
|---|---|---|
| One operation path (F8) | Every state change and query goes through one registry of typed operations in the Rust core (name, input, output, error, risk class, handler), exposed to the frontend as Tauri commands and, from M5, to the agent as tools. TypeScript types are generated from the Rust types; the generator is chosen in T3 from what supports tauri 2.13 (candidates: tauri-specta, ts-rs). | Hand-written duplicate types; database access from the frontend. |
| Risk class (F1) | Each operation carries a static risk class from M1, although M1 operations (send or cancel a message, change a setting, show or hide the character) need no confirmation. The approval record arrives with the first consequential tools in M5. | Deciding confirmation per call site later. |
| Agent loop | Rust only, in the core: streaming requests, cancellation, bounded steps. No Python. One provider adapter behind a small trait; the first provider is chosen with the owner (see Assumptions). The request is the conversation as stored; nothing filters what is sent (see [../DEFERRED.md](../../DEFERRED.md)). Replies stream to the frontend over a Tauri channel. Credentials are kept in the Windows credential store through a Rust crate chosen in T5 (Tauri has no official plugin for it) and never written to the database, logs or prompts. | A Python sidecar; the Stronghold plugin (a separate password-protected vault, not the OS store); several providers at once. |
| Personality | Stored as data (style, support preference, listening versus advising, initiative) and composed into the single response request. Changing it never touches permissions, history or the character visual. | A separate model call for personality. |
| Presentation state | The core publishes one small state (idle, thinking, speaking, expression) derived from the actual interaction; text, the character surface and later voice all consume it. | The character surface inferring state from text. |
| Character surface | A second, small, frameless, transparent, always-on-top window of the same frontend, draggable, with its position remembered, declared with its own label and its own minimal capability. It shows a temporary 2D visual with one image or simple animation per state, loaded from a character folder so that replacing the folder replaces the character. Clicking it opens the conversation; it can be hidden without stopping anything. | A 3D renderer now (M3); drawing the character inside the primary window only. |
| Profiles and single instance (F4) | Three profiles: personal (release identifier), dev and test (own identifier and product name through a `--config` overlay file), each with its own data directory. An exclusive lock file in the profile directory; a second launch in the same profile focuses the running instance (single-instance plugin). | One identifier with a data-directory switch. |
| Backup and restore (F5) | Backup with SQLite `VACUUM INTO` plus settings and the character folder into a chosen location, verified by opening the copy. Restore runs before the core starts. Credentials are not in a backup. | Designing the newer-record store now (M4). |
| Persistence | `rusqlite` with bundled SQLite in the core, migrations as ordered SQL files applied by schema version in one transaction each. | A database server; an ORM. |
| Frontend | React, TypeScript and Vite. Design tokens as CSS custom properties and a small set of own components; no component library until a need shows. Navigation state in one small store (workspace, destination per workspace, per-destination view state) so return-to-previous is exact. Core state through subscriptions to core events. | A UI kit chosen before any screen exists; a global state framework. |
| Tests and Verify | `cargo test` for operations, migrations, backup, profile paths and the agent loop against a stub provider; Vitest for navigation and view-state logic; AC13 and the scenario gate by manual steps. One `pnpm verify` script runs type-check, lint, frontend tests, `cargo fmt --check`, `cargo clippy` and `cargo test`. | A UI automation framework before there is UI to automate. |

Assumptions to confirm:
- First model provider. Proposed: the Anthropic Messages API with streaming, with the adapter kept
  narrow enough to add another provider later.
- The temporary character visual is supplied by the owner or is a neutral placeholder drawn for
  the purpose; no third-party asset is used without a license.
- Closing the primary window keeps the application and the character running in the tray.

## Design for this milestone
- `src-tauri/src/`: `ops` (registry, execute), `agent` (loop, provider trait and
  adapter), `conversation` (threads and items), `persona` (personality and support
  settings), `presentation` (state derivation and events), `settings`, `store` (connection,
  migrations, backup), `profile` (identity, paths, lock), `events`, `shell` (windows, tray,
  lifecycle). Only `ops` is reachable from commands.
- `src/`: `design/` (tokens, components), `app/` (window shell, navigation store, shared status
  area), `main/` (Character and Conversations; planned placeholders for the rest), `config/`
  (General, Character Setup, Personality & Behaviour, AI Providers, Data &
  Backups, Diagnostics as far as M1 needs them), `character/` (the desktop character window),
  `core/` (generated bindings, event subscriptions). `config/` imports from `design/` and `core/`
  only, never from `main/`.
- Events are published after commit; views re-read through queries on the events they subscribe to.
  A response in progress belongs to the core, so closing or switching a view never stops it.

## Tasks
Sequential; each leaves the application running and Verify passing.

- T1 Bootstrap: scaffold per the official steps above, pin versions, add lint and format, the
  `verify` script and a first passing test on each side. Done when `pnpm tauri dev` shows a window
  and `pnpm verify` passes. Then fill Commands in AGENTS.md and the README quick start, and extend
  `.gitignore` for build output.
- T2 Profiles and lifecycle (needs T1): identifiers, data directories, lock, single instance, tray
  with show, hide and quit, close-to-tray. Verify: second launch in one profile focuses the first;
  dev and personal profiles use different directories (unit test on path resolution, manual launch).
- T3 Store and operations (needs T2): SQLite, migrations, registry, generated bindings, event
  publication, settings operations. Verify: migration test from an empty and from a previous schema.
- T4 Window shell (needs T3): design tokens and base components, both workspaces with their
  navigation, switch and return with restored view state, direct link to a section, shared status
  area, destinations and sections not yet built shown as planned. Load the interface guidance
  before writing UI code. Verify: Vitest on the navigation store.
- T5 Conversation (needs T4): threads and items, the agent loop with the stub provider, streaming
  to the Conversations destination, cancellation, unavailable state, then the real provider
  adapter, the AI Providers section and credential storage. Verify: S01, S28 (unavailable), S29
  (cancel); loop tests against the stub; one live exchange if credentials are available; AC13.
- T6 Personality (needs T5): persona settings, the Personality & Behaviour section with preview,
  composition into the request. Verify: S06 and S17 manually; test that persona changes alter only
  the composed instructions.
- T7 Character presence (needs T5): presentation state, the character window, the character
  folder, show and hide, the Character destination and the Character Setup section. Verify: S04,
  S05 character part; renderer failure (missing folder) leaves conversation usable.
- T8 Backup, restore and remaining configuration (needs T7): Data & Backups with backup and
  restore; General; Diagnostics with version, profile and provider status. Verify: backup and
  restore of representative data in the test profile.
- T9 Gate (needs T8): run the M1 gate scenarios, record the idle CPU and memory baseline with the
  character hidden and visible and its environment, produce a packaged build and the project-root
  shortcut to it, update ARCHITECTURE.md with the actual stack, commands and mechanisms.

T6 and T7 are independent of each other after T5 and could run in parallel worktrees; the gain is
small at this size, so the default is sequential.

## Verification
| Criterion | Check |
|---|---|
| AC2 (N1), part | No provider configured: conversation shows the unavailable state, settings and history stay usable (T5). |
| AC7 (N6) | Restore into the test profile (T8). |
| AC8 (N7) | Path and identity tests in T2; manual check that a dev reset leaves the personal profile untouched. |
| AC10 (N9) | Measurement record in T9: at least five runs, median and spread, environment recorded. |
| AC13 | Manual steps from the M1 gate (T5). |
| R12 independence | S04 to S06 manually: each of character, personality and (absent) voice changes alone (T6, T7). |

Not verifiable in M1: voice, the rendered character, memory, tool execution and approvals, timers,
reminders, widgets and rules.

## Open questions and risks
- Transparent always-on-top window behavior (hit testing, focus stealing, multi-monitor placement)
  is the main technical unknown; if it cannot be made reliable in T7, fall back to a small opaque
  frameless window and record the finding.
- Binding generator support for tauri 2.13 is unverified until T3; fallback is hand-written types
  with a test that fails on drift.
- Per-profile identifiers through `--config` overlays are documented; that single instance then
  separates profiles on Windows must be confirmed by running two profiles side by side in T2. The
  lock file in the profile directory covers the case either way.
- Streaming and cancellation details depend on the chosen provider; confirm against its current
  API documentation in T5.

## References
Official documentation the tasks rely on; re-read the page for the installed version before using a
detail.

| Topic | Page | Used in |
|---|---|---|
| Prerequisites on Windows | https://tauri.app/start/prerequisites/ | T1 |
| Creating a project, existing directory | https://tauri.app/start/create-project/ | T1 |
| Releases and versions | https://tauri.app/release/ | T1 |
| Configuration reference, window options | https://tauri.app/reference/config/ | T2, T7 |
| Configuration files and merging | https://tauri.app/develop/configuration-files/ | T2 |
| Command-line interface, `--config` | https://tauri.app/reference/cli/ | T2 |
| Single-instance plugin | https://tauri.app/plugin/single-instance/ | T2 |
| System tray | https://tauri.app/learn/system-tray/ | T2 |
| Calling Rust, channels | https://tauri.app/develop/calling-rust/ | T3, T5 |
| Calling the frontend, events | https://tauri.app/develop/calling-frontend/ | T3, T5 |
| Capabilities | https://tauri.app/security/capabilities/ | T4, T7 |
| Window API, cursor events | https://tauri.app/reference/javascript/api/namespacewindow/ | T7 |
| Tests, mock runtime, WebDriver | https://tauri.app/develop/tests/ | T1, T9 |

Project documents: requirements R10 to R12, R17, R18 and criteria AC2, AC7, AC8, AC10, AC13 in
[../SPEC.md](../../SPEC.md); scenarios S01, S04 to S06, S17, S26, S28, S29, S40, S42 in
[../SCENARIOS.md](../../SCENARIOS.md); surfaces U1, U2, U8, destinations P02, P03 and sections C01 to
C03, C05, C11, C12 in [../DESIGN.md](../../DESIGN.md); the M1 gate in [../PLAN.md](../../PLAN.md).

## Outcome (2026-11-30)
Built as planned, with these differences, each recorded in
`docs/history/records/2026-11-30-operation-registry-and-provider.md`: one `op` command over the
registry instead of one typed command per operation, hand-written TypeScript types instead of
generated bindings, an OpenAI-compatible provider instead of the Anthropic Messages API (owner's
request), and events instead of Tauri channels for streaming. Single instance does separate
profiles on Windows when the identifier differs (verified by a second launch of the dev build).
The gate checks that were run and those that were not are listed in `docs/HANDOFF.md`.
