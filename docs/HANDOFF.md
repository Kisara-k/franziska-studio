---
updated: 2026-12-01
branch: main
history: [2026-12-01-automation-rules, 2026-12-01-modularity-assessed, 2026-12-01-milestone-status-in-plan]
plan: docs/PLAN.md
---

# Handoff

Current development state, written so that work can continue from the repository alone. Overwrite it
at each handoff (git keeps earlier versions). Durable decisions go to `docs/history/`, not here.

## Goal
Deliver what [SPEC.md](SPEC.md) specifies. Milestone status is in the table in
[PLAN.md](PLAN.md): M1 to M8 built (gates not recorded one by one), M11 to M13 done, M9 active
(recording those gates: [plans/m9-integrated-alpha.md](plans/m9-integrated-alpha.md)), M10 ongoing
([ISSUES.md](ISSUES.md)). M14 (profiles) was built and set aside; see [DEFERRED.md](DEFERRED.md).

## Constraints
- Requirements and criteria are in [SPEC.md](SPEC.md); design in [ARCHITECTURE.md](ARCHITECTURE.md)
  ("As built" describes the code) and [DESIGN.md](DESIGN.md); scenarios in [SCENARIOS.md](SCENARIOS.md).
- Every state change goes through an operation in the registry (`src-tauri/src/ops.rs`); the
  frontend never touches the database. `src/config/` imports nothing from `src/main/`.
- The dev and test data profiles are the only ones checks may touch. How to test as a user
  without touching personal data: [DEVELOPMENT.md](DEVELOPMENT.md), "This project".
- Memory is written by two paths only, both through `memory::add`; anything that reads across
  chats filters `mode = 'normal'` and never indexes a private chat.

## State
- [verified, 2026-12-01] `pnpm verify` passes: type-check, ESLint, Prettier, 23 Vitest tests,
  `cargo fmt`, `cargo clippy -D warnings`, 135 Rust tests (2 ignored: the speech and the embedding
  round trips, which need their models).
- [verified, tests and dev build] **M8**: automation rules, the Automations destination (P12), the
  learning window, unattended-action permission and a shortcut that runs a rule
  ([record](history/records/2026-12-01-automation-rules.md)). In the running dev build a rule made
  from the daily briefing template, run once, listed the real records; with the live model its
  spoken remark used only those facts. Not looked at running: the rule editor beyond the briefing
  template, the new settings switches, the shortcut editor's "Run a rule".
- [verified, tests] **Module leaks**: a module that is off no longer reaches the prompt or the
  review, and Reflection hides Wellbeing when it is off
  ([record](history/records/2026-12-01-modularity-assessed.md)). Not looked at in the running app.
- [verified, live model, dev data] S01, S02 and S10 through the character (three requests).
- [verified, live model, dev data] **M12, what was open**: the reply in each chat mode, cross-chat
  search, background learning and "Learn now"; the search-model download from Configuration, Data
  in the test data ([record](history/records/2026-12-01-live-memory-checks-and-orb-backing.md)).
  These runs used the profiles build; the code they exercise is the same on `main`.
- [verified] **M13, what was open**: the orb on a bright background (nearly invisible; it now has
  a dark backing), motion across captures a second apart, click-through in two runs started the
  moment the character window appeared.
- [verified, dev build] **Motion fixes**: the wave shows the open palm with the forearm upright,
  the hop keeps the feet planted except in the air, resting hands clear the skirt; the orb has a
  motion setting (system, lively, gentle, still) and floats, ripples and follows the head on a
  spring. It looked static here because Windows animation effects are off
  ([record](history/records/2026-12-01-wave-hop-and-orb-motion.md)). The dev profile's orb motion
  is set to lively.
- [verified, test] An unprompted reply (the remark after a completed focus session) took the
  database lock twice and hung the core; fixed, and the new test timed out on the old code.
- [verified, earlier] M11 (S44), M13 (S47) and idle resource use, as recorded in
  [module switches](history/records/2026-12-01-module-switches.md) and
  [full body and orb](history/records/2026-12-01-full-body-and-orb.md). Idle use was not measured
  again after the orb's backing sprite was added.
- [not verified] Dragging and resizing the character with a real mouse; the quality of motion
  watched live; recognition of a real voice; a real sleep and wake; the installer; keyboard-only
  operation and narrow window sizes.
- [deferred, not built] Reconciliation of newer exclusions and execution records when an older
  backup is restored (a branch of S42). S43 stays deferred until it is run end to end.

## In progress
- **M9**: the first pass of the scenario record is written from the automated tests and a short
  dev-build run. 9 scenarios are recorded as passed, 2 blocked, the rest partial with the branch
  left out named. Tasks T1 to T5 in [plans/m9-integrated-alpha.md](plans/m9-integrated-alpha.md).

## Working tree
- Branch `main`. The local branch `feat/m14-profiles` (tip `190ceb0`) holds profiles; do not
  merge it without the owner (see [DEFERRED.md](DEFERRED.md)). Nothing was pushed; `git status`
  reports `main` ahead of and behind `origin/main`, which was not investigated.
- The dev data is at schema 7 (the automation tables of migration 007; no rule is left in it); the
  test data is still at 6 and migrates at its next start. The profiles branch numbers its own
  migration 007 and would have to be renumbered. Earlier, both were taken back from the profiles
  schema to 6 after profiles were set aside: one set of chats and memory, nothing lost.
- A dev build (`pnpm app:dev`) that this session did not start was running during the work and was
  left running; it was used for the checks. The dev data holds the test conversations and 8 remembered
  items from the live checks, the speech and embedding models and three characters; the test data
  holds one remembered item and the embedding model.
- There is no personal data folder yet: the release build has not been started on this machine.
- A git-ignored shortcut `Franziska Studio.lnk` in the project root points at the release build.
- The unmerged branch `design/m0-openpencil` predates this structure. Do not merge it.

## Next steps
1. Use the packaged build and note what breaks or annoys; watch the character's motion and drag
   and resize it by hand.
2. Measure idle use once more with the orb shown and moving (`scripts/measure-idle.ps1`): an idle
   3D character with a moving orb is now drawn at 20 frames a second instead of 12.
3. M9 T1: run the `partial` scenarios as a user in the test profile and record each; T2 needs the
   owner. Decide the restore branch of S42 (T3).
4. Look at what was not seen running: Reviews and Reflection with Wellbeing off, the rule editor's
   other triggers and actions, the three new settings switches, a shortcut that runs a rule.
5. When a milestone finishes, set its status in PLAN.md and copy this handoff to
   `handoffs/archive/` ([record](history/records/2026-12-01-milestone-status-in-plan.md)).

## Blockers and open questions
- None blocking. Open by choice: whether a
  better model with authored animations should become the suggested character.

## Relevant files and records
- Plan: [PLAN.md](PLAN.md); finished plans in [plans/archive/](plans/archive/README.md).
- Decisions: [history/INDEX.md](history/INDEX.md).

## Run and verify
Commands are under Commands in [../AGENTS.md](../AGENTS.md); project specifics (data profiles,
testing as a user, the speech and embedding tests, the scripts) are in
[DEVELOPMENT.md](DEVELOPMENT.md), "This project".
Last verification run: 2026-12-01, `pnpm verify`, passed.

## Gotchas
- The core's database is one connection behind a mutex that is not re-entrant: read settings
  before taking `core.db()`, never while holding it, and inside a function that holds it call only
  functions that take the connection.
- `ort` needs ONNX Runtime 1.24 or newer; the DLL's source is pinned in `embed.rs`. A static
  ONNX Runtime cannot be linked beside the speech library's.
- A VRM 0.x model mirrors bone x and z; set generated rotations through `turn` in `VrmAvatar.tsx`.
  In a dev build `window.__avatar` in the character window plays a gesture and reports the right
  arm, palm, feet and orb position, for checking motion by numbers.
- In three.js a group's `renderOrder` applies to all inside it, nested groups included: the orb's
  inner group must share its order or the outlines cover the glow. The orb has no dark backing any
  more ([record](history/records/2026-12-01-orb-astral-look.md)); call `orb.resize` with the
  view's CSS size.
- A release build for the test profile (`pnpm tauri build --config src-tauri/tauri.test.conf.json
  --no-bundle`) overwrites the personal release executable; run `pnpm app:build` afterwards.
- Vite's watcher sometimes misses a file rewritten by a script followed by Prettier; touch the file
  if a change does not appear in the running dev app. The character window keeps its orb across a
  hot update: reload that window to see a change to `orb.ts`.
- A new window label needs a capability file in `src-tauri/capabilities/`, or it cannot receive
  events or call `op`. `main` and `config` share `default.json`.
- Identifier scheme: [README.md](README.md). Ids are permanent; N3 and AC4 are retired, and M14,
  R19, S48 and C13 are reserved for profiles.
