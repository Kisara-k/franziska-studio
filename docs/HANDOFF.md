---
updated: 2026-12-01
branch: main
history: [2026-11-30-vrm-character-renderer, 2026-12-01-interface-text-policy, 2026-12-01-config-window-and-titlebar]
plan: docs/PLAN.md
---

# Handoff

Current development state, written so that work can continue from the repository alone. Overwrite it
at each handoff (git keeps earlier versions). Durable decisions go to `docs/history/`, not here.

## Goal
Deliver what [SPEC.md](SPEC.md) specifies. M1 to M7 are built; next is M8 (automations and proactive
interaction), see [PLAN.md](PLAN.md).

## Constraints
- Requirements and criteria are in [SPEC.md](SPEC.md); design in [ARCHITECTURE.md](ARCHITECTURE.md)
  ("As built" describes the code) and [DESIGN.md](DESIGN.md); scenarios in [SCENARIOS.md](SCENARIOS.md).
- Every state change goes through an operation in the registry (`src-tauri/src/ops.rs`); the
  frontend never touches the database. `src/config/` imports nothing from `src/main/`.
- The dev and test profiles are the only ones checks may touch.

## State
- [verified, dev profile, 2026-12-01] Configuration opens in its own non-modal window; links
  between the windows, close (hides) and Ctrl+, reopen at the same section, maximize and restore;
  both windows are undecorated with the theme's title bar and keep edge resizing
  ([record](history/records/2026-12-01-config-window-and-titlebar.md)). Not verified: dragging and
  resizing with a real mouse. Since then the M1 AC13 check below ("switching to configuration and
  back") describes the old single-window design and should be rerun as two windows.
- [verified] `pnpm verify` passes: type-check, ESLint, Prettier, 13 Vitest tests, `cargo fmt`,
  `cargo clippy -D warnings`, 95 Rust tests (1 ignored: the speech round trip, which needs the
  models).
- [verified] `pnpm app:build` produces `src-tauri/target/release/franziska-studio.exe` and an NSIS
  installer (9.2 MB). The packaged build needs no development server.
- [verified, live in the dev profile against the owner's local endpoint, model `gpt-6-luna`]
  - M1: streaming conversation; cancellation; history after restart; a second launch exits and
    leaves one process; switching to configuration and back during a reply keeps the conversation
    and the reply (AC13); backup, staged restore with restart, and the review-pending state.
  - M2: speech models install as a background job; a spoken reply plays and the state goes
    thinking, speaking, idle; the microphone opens and closes.
  - M3: both sample VRM models download and render with transparency in the character window and
    the previews; expression and mouth movement during speech seen on captures.
  - M4: the character saved a stated fact and an aspiration through its tools, used no tool for
    small talk, and recalled the fact in a new conversation.
  - M5: the character created a task and a linked one-minute session; the session completed once
    with its notification; it answered about the timer and tasks from tool results.
  - M6: a plan proposal waited for approval and then appeared in the plan; a global key combination
    registered; the quick surface and widgets opened.
  - M7: a reported check-in was recorded as a self-report and the plan left unchanged; a journal
    entry was saved only after approval; a habit was logged; its reminder fired once.
- [verified] Idle resource use (AC10), release build in the test profile, `scripts/measure-idle.ps1`,
  5 runs of 8 s each, process tree of 8 processes, Windows 11, laptop with an RTX 5060, display
  scaling 125%: character hidden 0% of one core, 520 MB working set; built-in character visible 0%,
  526 MB; 3D character visible and idle 11.1% (8.6 to 13.5), 944 MB; 3D selected but hidden 0%,
  762 MB. The memory figure is the sum of working sets and counts shared pages more than once.
- [not verified] Recognition of a real voice through the microphone; pointer following, gestures
  and dragging in motion (only still captures were examined); the shortcut wheel and a launch
  shortcut opening an external target; system notifications appearing on screen (the request is
  made and recorded); a real sleep and wake of the computer (covered by tests with an explicit
  clock); the installer; keyboard-only operation and narrow window sizes.
- [deferred, not built] S31 to S42 branches that need rules (M8), scheduled memory maintenance
  (S38), proactive follow-ups (S39), reconciliation of newer execution records on restore.
  S43 stays deferred until those exist.

## In progress
- Nothing.

## Working tree
- Branch `main`, clean after the configuration-window commit. `src/design/` is tracked in every
  commit since M1; only the root `/design/` folder is ignored. Nothing is pushed.
- The dev profile (`%APPDATA%\studio.franziska.desktop.dev`) holds test conversations, tasks, the
  speech models and the two sample characters. The test profile holds one sample character. The
  dev profile's provider key is in the Windows credential store under `franziska-studio.dev`.
- A git-ignored shortcut `Franziska Studio.lnk` in the project root points at the release build.
- The unmerged branch `design/m0-openpencil` predates this structure. Do not merge it.

## Next steps
1. Use the packaged build and note what breaks or annoys (the unverified items above first).
2. Write the detailed plan for M8 in `docs/plans/` before starting it: rules (trigger, conditions,
   authorized action, delivery), the Automations destination, follow-ups and memory maintenance.
3. Consider generated TypeScript bindings if hand-written result types cause defects.

## Blockers and open questions
- None blocking. Open by choice: which voices and languages matter, whether a better character
  model with authored animations should replace the samples.

## Relevant files and records
- Plan: [PLAN.md](PLAN.md), archived [plans/archive/m1-character-core.md](plans/archive/m1-character-core.md).
  M2 to M7 were built from the gates in PLAN.md without separate detailed plans.
- Decisions: [history/INDEX.md](history/INDEX.md).

## Run and verify
Commands are under Commands in [../AGENTS.md](../AGENTS.md); project specifics (profiles, driving
the running app, the speech test) are in [DEVELOPMENT.md](DEVELOPMENT.md), "This project".
Last verification run: 2026-12-01, `pnpm verify`, passed.

## Gotchas
- Vite's watcher sometimes misses a file rewritten by a script followed by Prettier; touch the file
  if a change does not appear in the running dev app.
- A new window label needs a capability file in `src-tauri/capabilities/`, or it cannot receive
  events or call `op`. `main` and `config` share `default.json`.
- `nav.openConfig` in the primary window and `nav.openMain` in the configuration window go through
  `shell.open` to the other window; they do not change local state.
- The speech library forces the static C runtime (`src-tauri/.cargo/config.toml`); a new native
  dependency must link with it.
- Identifier scheme: [README.md](README.md). Ids are permanent; N3 and AC4 are retired.
