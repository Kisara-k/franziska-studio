---
updated: 2026-12-01
branch: main
history: [2026-12-01-module-switches, 2026-12-01-chat-memory-modes, 2026-12-01-layered-memory, 2026-12-01-full-body-and-orb]
plan: docs/PLAN.md
---

# Handoff

Current development state, written so that work can continue from the repository alone. Overwrite it
at each handoff (git keeps earlier versions). Durable decisions go to `docs/history/`, not here.

## Goal
Deliver what [SPEC.md](SPEC.md) specifies. M1 to M7 and M11 to M13 are built; next is M8
(automations and proactive interaction), see [PLAN.md](PLAN.md).

## Constraints
- Requirements and criteria are in [SPEC.md](SPEC.md); design in [ARCHITECTURE.md](ARCHITECTURE.md)
  ("As built" describes the code) and [DESIGN.md](DESIGN.md); scenarios in [SCENARIOS.md](SCENARIOS.md).
- Every state change goes through an operation in the registry (`src-tauri/src/ops.rs`); the
  frontend never touches the database. `src/config/` imports nothing from `src/main/`.
- The dev and test profiles are the only ones checks may touch.
- Memory is written by two paths only, both through `memory::add`; anything that reads across
  chats filters `mode = 'normal'` and never indexes a private chat.

## State
- [verified, 2026-12-01] `pnpm verify` passes: type-check, ESLint, Prettier, 18 Vitest tests,
  `cargo fmt`, `cargo clippy -D warnings`, 114 Rust tests (2 ignored: the speech and the embedding
  round trips, which need their models).
- [verified, dev profile] **M11 modular interface (S44).** With Tasks off: Tasks and Planner left
  the navigation, Today kept its other parts, `task.create` was refused with `module_off`, the
  next-task widget window was hidden and came back with the module; the Companion and Everything
  presets. In tests: a module that is off dispatches nothing, the scheduler does not spin, and
  reminders that came due meanwhile are reported in one notification
  ([record](history/records/2026-12-01-module-switches.md)).
- [verified, tests and dev profile] **M12 chat memory modes (S45, S46).** All four rows of the
  mode table hold with a stub model that tries to save anyway. Live: what was said in a chat with
  memory off was found from another chat by keyword and by meaning; what was said in a private
  chat was not found by either. The embedding model runs in this binary beside the speech library
  (load 0.95 s, about 3 ms per text); 34 items were indexed in the dev profile. Background
  learning with the provider unreachable reported it and waited
  ([modes](history/records/2026-12-01-chat-memory-modes.md),
  [memory](history/records/2026-12-01-layered-memory.md)).
- [verified, dev profile] **M13 full-body character and orb (S47).** Sendagaya Shino (CC0)
  downloaded and rendered in full body with the orb; thinking pose and weight shift on captures;
  the orb alone, above the built-in character and with upper-body framing;
  `scripts/check-clickthrough.ps1` reported click-through beside the character and none on the
  orb, chest and legs ([record](history/records/2026-12-01-full-body-and-orb.md)). After the
  pointer was changed to one shared call, that check passed in three runs of four: the first run,
  seconds after the app started, reported click-through everywhere. The cause was not
  established (the pointer may have been moved during the run); watch for clicks falling through
  the character right after start.
- [verified] Idle resource use (AC10), release build in the test profile, `scripts/measure-idle.ps1`,
  5 runs of 8 s, Windows 11, laptop with an RTX 5060, display scaling 125%, model
  `sample-vrm1`, share of one core (median, min to max) and working set: hidden 0% (0 to 0.2),
  757 MB; upper body 5.9% (2.7 to 8.2) and 8.8% (5.7 to 13.3) on a second pass, 909 to 949 MB; full
  body 8.4% (6.5 to 8.8), 933 MB; full body with the orb 12.9% (11.9 to 17.0), 905 MB; the orb
  alone 1.6% (1.4 to 3.3), 740 MB. The M3 figure for upper body was 11.1%. A first version that
  read the pointer in two separate loops measured 15 to 25%; one shared call fixed it.
- [not verified] **Anything that needs a live model for M12**: the character's replies in each
  chat mode, and what background learning extracts. The owner's local endpoint
  (`127.0.0.1:8317`) was not running. To check: start it, then
  `node scripts/say.mjs "Please remember that my sister is called Ilse" --memory on` and the same
  with `--memory off` and `--mode private`; then Personal Memory, "Learn now".
- [not verified] Motion in motion (only still captures were examined); the orb on a bright
  wallpaper, where additive light is faint; dragging and resizing with a real mouse; the
  download job for the search model from the interface (the files were fetched by hand into the
  dev profile; the job's code path was not run); recognition of a real voice; a real sleep and
  wake; the installer; keyboard-only operation and narrow window sizes.
- [deferred, not built] S31 to S42 branches that need rules (M8), proactive follow-ups (S39),
  reconciliation of newer execution records on restore. S43 stays deferred until those exist.
  S38 (memory maintenance) exists as background learning; M8 adds its scheduling policy.

## In progress
- Nothing.

## Working tree
- Branch `main`, clean. Nothing is pushed. The branches `feat/m11-modular-interface`,
  `feat/m12-chat-memory` and `feat/m13-fullbody-orb` were merged with merge commits and deleted.
- The dev profile (`%APPDATA%\studio.franziska.desktop.dev`) holds test conversations (among them
  one private chat and one with memory off, from the M12 check), the speech models, the embedding
  model with ONNX Runtime 1.24.4 in `models\embedding`, and three characters. Its 16 chats are
  all waiting for background learning, which runs as soon as the provider answers.
- A git-ignored shortcut `Franziska Studio.lnk` in the project root points at the release build.
- The unmerged branch `design/m0-openpencil` predates this structure. Do not merge it.

## Next steps
1. With the model endpoint running, do the live M12 checks above and read what background learning
   saved; tune `INSTRUCTIONS` in `learn.rs` if it saves too much or too little.
2. Run the search-model download from Configuration, Data in the test profile.
3. Use the packaged build and note what breaks or annoys.
4. Write the detailed plan for M8 in `docs/plans/` before starting it.

## Blockers and open questions
- None blocking. Open by choice: whether the orb needs a variant for bright wallpapers; whether a
  better model with authored animations should become the suggested character.

## Relevant files and records
- Plan: [PLAN.md](PLAN.md); [plans/m11-modules-memory-character.md](plans/m11-modules-memory-character.md)
  stays active until the live-model checks of M12 are done, then moves to the archive.
- Decisions: [history/INDEX.md](history/INDEX.md).

## Run and verify
Commands are under Commands in [../AGENTS.md](../AGENTS.md); project specifics (profiles, driving
the running app, the speech and embedding tests, the scripts) are in
[DEVELOPMENT.md](DEVELOPMENT.md), "This project".
Last verification run: 2026-12-01, `pnpm verify`, passed.

## Gotchas
- The core's database is one connection behind a mutex that is not re-entrant: read settings
  before taking `core.db()`, never while holding it.
- `ort` needs ONNX Runtime 1.24 or newer; the DLL's source is pinned in `embed.rs`. A static
  ONNX Runtime cannot be linked beside the speech library's.
- A VRM 0.x model mirrors bone x and z; set generated rotations through `turn` in `VrmAvatar.tsx`.
- A release build for the test profile (`pnpm tauri build --config src-tauri/tauri.test.conf.json
  --no-bundle`) overwrites the personal release executable; run `pnpm app:build` afterwards.
- Vite's watcher sometimes misses a file rewritten by a script followed by Prettier; touch the file
  if a change does not appear in the running dev app.
- A new window label needs a capability file in `src-tauri/capabilities/`, or it cannot receive
  events or call `op`. `main` and `config` share `default.json`.
- Identifier scheme: [README.md](README.md). Ids are permanent; N3 and AC4 are retired.
